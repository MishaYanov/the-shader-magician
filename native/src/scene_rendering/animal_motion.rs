//! Standalone presentation of the shared encounter heading. The script SDK
//! currently exposes position but not rotation. Awareness and pursuit volumes
//! are spheres and remain rotation independent in simulation.
use engine_core::animation::{
    AnimationAsset, AnimationPose, MotionMode, animated_bounds, global_pose, mesh_local_palette,
};
use glam::{Mat4, Quat, Vec3};
use runtime::{entity_key::EntityKey, scene::Scene};
use std::{collections::BTreeMap, f32::consts::TAU, sync::Arc};

const VALLEY: &str = "646b333c-b1c7-5c5b-a6ea-c4e0c7519c12";
const FOREST: &str = "94e5f738-3bba-4e53-97c4-9245c135e403";
const MOUNTAINS: &str = "35b6c41b-38cb-4889-90e8-6da264305faa";

fn heading(scene: &str, values: &BTreeMap<String, i32>) -> Option<(&'static str, f32)> {
    let (animal, id) = match scene {
        VALLEY => ("deer", "1157fcff-355f-5dc2-98d9-b43c23e7b758"),
        FOREST => ("horse", "forest-horse"),
        MOUNTAINS => ("goat", "mountain-goat"),
        _ => return None,
    };
    let get = |field: &str| values.get(field).copied().unwrap_or_default();
    let active = get(&format!("{animal}.ai.enabled")) == 1;
    let dead = get(&format!("{animal}.dead")) == 1;
    let departing = animal == "deer" && get("valley_solved") == 1;
    let mut yaw = if active || dead || departing {
        get(&format!("{animal}.ai.yaw")) as f32 / 1000.
    } else {
        0.
    };
    // The authored return walk faces backward relative to the other clips.
    if (active || departing) && animal == "deer" && get("garden.pose") == 2 {
        yaw -= std::f32::consts::PI;
    }
    Some((id, yaw))
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub(super) fn ward_recoil(values: &BTreeMap<String, i32>) -> bool {
    values.get("ward.absorbed").is_some_and(|n| *n > 0)
        && values.get("player.invuln").is_some_and(|n| *n > 0)
}

// Gather, strike and settle on the same ticks as the collision window.
fn pitch(scene: &str, values: &BTreeMap<String, i32>) -> f32 {
    let (animal, ticks, warning) = match scene {
        FOREST => ("horse", 72., -0.31),
        MOUNTAINS => ("goat", 66., 0.25),
        _ => return 0.,
    };
    let get = |field: &str| {
        values
            .get(&format!("{animal}.ai.{field}"))
            .copied()
            .unwrap_or(0)
    };
    if get("enabled") != 1 {
        return 0.;
    }
    let remaining = get("timer") as f32;
    const RUSH: f32 = 0.135;
    match get("mode") {
        // Raise the head during the pause before investigating a sound.
        2 => -0.125 * ease((150. - remaining) / 10.) * ease((remaining - 118.) / 20.),
        4 => {
            // Plant on the half-second lock, hold the silhouette, then
            // drive the shoulder forward before the first damaging step.
            let brace = warning * ease((ticks - remaining) / (ticks - 30.));
            brace + (RUSH - brace) * ease((18. - remaining) / 18.)
        }
        5 => RUSH,
        6 => {
            // A deflected animal already rocked back from the ward. Don't
            // replay the forward skid after the counter window opens.
            let brake = if ward_recoil(values) {
                0.
            } else {
                RUSH * ease((remaining - 105.) / 15.)
            };
            let hp = values.get(&format!("{animal}.hp")).copied().unwrap_or(0);
            let weak = (1..=if scene == FOREST { 13 } else { 16 }).contains(&hp);
            let heave = ease((105. - remaining) / 24.) * ease((remaining - 20.) / 44.);
            brake + if weak { 0.15 * heave } else { 0. }
        }
        9 if remaining <= 18. && ward_recoil(values) => {
            let t = 1. - remaining / 18.;
            RUSH * (1. - ease(t * 3.)) - 0.29 * (std::f32::consts::PI * t).sin()
        }
        9 => -0.2 * (remaining / 60.).clamp(0., 1.),
        _ => 0.,
    }
}

// The goat source was baked at +70 degrees. The bones use the same mesh
// axes so that the existing UVs, positions and material seams stay intact.
fn axis(scene: &str) -> f32 {
    if scene == MOUNTAINS {
        70_f32.to_radians()
    } else {
        0.
    }
}

// Rotate from the resting mesh around its ground support while the flower opens.
fn rising_pose(scene: &str, remaining: i32) -> Mat4 {
    if remaining <= 38 || scene != FOREST {
        return Mat4::IDENTITY;
    }
    let u = ((90 - remaining) as f32 / 52.).clamp(0., 1.);
    let angle = (1. - u * u * (3. - 2. * u)) * std::f32::consts::FRAC_PI_2;
    Mat4::from_translation(Vec3::Y * 0.46 * angle.sin()) * Mat4::from_rotation_z(angle)
}

fn skin(
    asset: Arc<AnimationAsset>,
    scene: &str,
    values: &BTreeMap<String, i32>,
    placement: Mat4,
) -> Result<AnimationPose, String> {
    let goat = scene == MOUNTAINS;
    let name = if goat { "goat" } else { "horse" };
    let get = |field: &str| {
        values
            .get(&format!("{name}.ai.{field}"))
            .copied()
            .unwrap_or_default()
    };
    let enabled = get("enabled") == 1;
    let tick = values
        .get(if goat { "mountain.tick" } else { "forest.tick" })
        .copied()
        .unwrap_or_default()
        .max(0);
    let t = tick as f32 / 60.;
    let mode = if enabled { get("mode") } else { 0 };
    let braking = if mode == 6 && !ward_recoil(values) {
        ((get("timer") - 110) as f32 / 10.).clamp(0., 1.)
    } else {
        0.
    };
    let mm = if enabled { get("speed") as f32 } else { 0. };
    let moving = (mm / 15.).min(1.).max(braking);
    let rush = ((mm - 24.) / 53.).clamp(0., 1.).max(braking);
    // Both lengths divide the 120 m distance accumulator exactly.
    let stride = if goat { 1.5 } else { 2. };
    let phase = (get("stride") as f32 / (1000. * stride)).fract();
    let bounce = -(phase * TAU * 2.).cos() * moving;
    let bias = Quat::from_rotation_y(axis(scene));
    let right = bias * Vec3::X;
    let forward = bias * Vec3::Z;
    let lean = pitch(scene, values);
    let breath = (t * 3.1).sin();
    let glance = match mode {
        0 if enabled => 0.19 * (t * 1.6).sin().powi(3),
        7 => 0.32 * (t * 1.55).sin(),
        _ => 0.05 * (t * 1.55).sin(),
    };
    // Two short scrapes for the goat, one raised foreleg for the horse.
    // Both land on the lock tick. Let the normal stride win while advancing.
    let (paw, rake) = if mode == 4 && get("timer") > 30 {
        let beat = (get("timer") - 30) as f32;
        let free = 1. - moving;
        if goat {
            let phase = TAU * (1. - (beat % 18.) / 18.);
            (phase.sin().max(0.) * free, 0.10 * (1. - phase.cos()) * free)
        } else {
            let lift = (beat / 42. * std::f32::consts::PI).sin().max(0.) * free;
            (lift, 0.12 * lift)
        }
    } else {
        (0., 0.)
    };
    let mut local: Vec<_> = asset.nodes.iter().map(|n| n.rest.clone()).collect();
    let mut knee_shift = Vec3::ZERO;
    let mut lower = Quat::IDENTITY;
    for (node, pose) in asset.nodes.iter().zip(&mut local) {
        let joint = node.name.as_deref().unwrap_or_default();
        let rest = Vec3::from_array(pose.translation);
        let (rotation, shift) = match joint {
            "Body" => (
                Quat::from_axis_angle(right, lean * 0.26),
                Vec3::Y * (0.009 * breath + 0.033 * bounce - 0.04 * lean.abs()),
            ),
            "Neck" => (
                Quat::from_axis_angle(
                    right,
                    lean * if goat { 1.85 } else { 1.35 } + 0.037 * breath + 0.05 * bounce,
                ) * Quat::from_rotation_y(glance),
                Vec3::Y * (0.022 * bounce - 0.15 * lean),
            ),
            "Tail" => (
                Quat::from_axis_angle(forward, 0.22 * (t * 4.).sin())
                    * Quat::from_axis_angle(right, 0.14 * rush),
                Vec3::ZERO,
            ),
            "FrontL" | "FrontR" | "RearL" | "RearR" => {
                let front = joint.starts_with("Front");
                let left = joint.ends_with('L');
                let offset = if left { 0. } else { 0.5 };
                let beat = (phase + offset + if front { 0. } else { 0.72 - 0.22 * rush }).fract();
                // Stance slides backwards at body speed. The returning hoof
                // clears the ground in a bent-knee arc, never below the floor.
                let contact = 0.50 - 0.09 * rush;
                let swing = ((beat - contact) / (1. - contact)).clamp(0., 1.);
                let lift = (swing * std::f32::consts::PI).sin().max(0.) * moving
                    + if front && left { paw } else { 0. };
                let travel = if beat < contact {
                    0.5 * contact - beat
                } else {
                    (swing * swing * (3. - 2. * swing) - 0.5) * contact
                };
                let reach = travel * stride * moving + if front && left { rake } else { 0. };
                let height = lift * (0.12 + 0.12 * rush);
                let bend = lift * if front { 0.4 } else { -0.33 };
                let a = -(reach / rest.y).atan() - bend;
                let upper = Quat::from_axis_angle(right, a);
                let knee = upper * (-Vec3::Y * rest.y * 0.54);
                let shin = forward * reach + Vec3::Y * (height - rest.y) - knee;
                lower = Quat::from_axis_angle(right, (-shin.dot(forward)).atan2(-shin.y));
                // Compensate the small reach difference at the blended knee.
                knee_shift = forward * reach
                    + Vec3::Y * (height - rest.y * 0.46)
                    + lower * (Vec3::Y * rest.y * 0.46);
                (upper, Vec3::ZERO)
            }
            "FrontLKnee" | "FrontRKnee" | "RearLKnee" | "RearRKnee" => (lower, knee_shift),
            _ => continue,
        };
        pose.rotation_xyzw = rotation.normalize().to_array();
        pose.translation = (rest + shift).to_array();
    }
    let globals = global_pose(&asset, &local)?;
    let palette = mesh_local_palette(&asset, &globals)?;
    let rise = rising_pose(scene, values.get("lumina.bloom").copied().unwrap_or(0));
    let bounds = animated_bounds(&asset, &globals, placement * rise)?;
    let mesh_matrix = rise * globals[asset.skin.mesh_node as usize];
    Ok(AnimationPose {
        asset,
        local,
        globals,
        palette,
        bounds,
        mesh_matrix,
        elapsed_ticks: tick as u64,
        clip_index: 0,
        mode: MotionMode::Walk,
        revision: tick as u64,
    })
}

pub(super) fn apply(scene: &mut Scene, scene_id: &str, values: &BTreeMap<String, i32>) {
    let Some((key, yaw)) = heading(scene_id, values) else {
        return;
    };
    let Ok(key) = EntityKey::new(key) else {
        return;
    };
    let Some(id) = scene.entity_by_key(&key) else {
        return;
    };
    let Some(model) = scene.get_mut(id) else {
        return;
    };
    let rig = model
        .model()
        .animation_asset()
        .cloned()
        .filter(|_| scene_id == FOREST || scene_id == MOUNTAINS);
    let tilt = if rig.is_some() {
        0.
    } else {
        pitch(scene_id, values)
    };
    let corrected = yaw - axis(scene_id);
    let r = model.transform().rotation;
    if (r[1] - corrected).abs() > 0.0005 || (r[0] - tilt).abs() > 0.0005 {
        model.transform_mut().rotation[0] = tilt;
        model.transform_mut().rotation[1] = corrected;
    }
    if let Some(asset) = rig {
        let result = skin(asset, scene_id, values, model.transform().matrix())
            .and_then(|pose| model.set_animation_pose(&pose, false));
        if result.is_err() {
            model.reset_animation_override();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn revival_starts_at_rest_and_ends_on_all_four_feet() {
        let start = rising_pose(FOREST, 90);
        assert!((start.transform_point3(Vec3::ZERO).y - 0.46).abs() < 0.001);
        assert!((start.transform_vector3(Vec3::Y) + Vec3::X).length() < 0.001);
        assert_eq!(rising_pose(FOREST, 38), Mat4::IDENTITY);
        assert_eq!(rising_pose(MOUNTAINS, 90), Mat4::IDENTITY);
    }
    #[test]
    fn derived_animals_stride_without_root_drift() {
        for (scene, name, file) in [(FOREST, "horse", "Bay"), (MOUNTAINS, "goat", "Goat")] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("../assets/models/encounters/{file}.glb"));
            let asset =
                Arc::new(bridge::animation_asset::decode(&std::fs::read(path).unwrap()).unwrap());
            let mut state = BTreeMap::from([
                (format!("{name}.ai.enabled"), 1),
                (format!("{name}.ai.speed"), 20),
            ]);
            let mut peak = 0_f32;
            for d in (0..2400).step_by(30) {
                state.insert(format!("{name}.ai.stride"), d);
                let pose = skin(asset.clone(), scene, &state, Mat4::IDENTITY).unwrap();
                assert!(pose.palette.iter().all(Mat4::is_finite));
                assert_eq!(pose.mesh_matrix, Mat4::IDENTITY);
                for (i, node) in asset.nodes.iter().enumerate() {
                    if node.name.as_deref() == Some("FrontLKnee") {
                        let hoof = Vec3::from_array(node.rest.translation) * Vec3::new(1., 0., 1.);
                        let foot = (pose.globals[i]
                            * Mat4::from_translation(-Vec3::from_array(node.rest.translation)))
                        .transform_point3(hoof);
                        assert!(foot.y >= -0.0001);
                        peak = peak.max(foot.y);
                    }
                }
            }
            assert!(peak > 0.1);
        }
    }

    #[test]
    fn warning_pose_is_species_specific_and_clears_on_restoration() {
        for (scene, animal, half, direction) in
            [(FOREST, "horse", 36, -1.), (MOUNTAINS, "goat", 33, 1.)]
        {
            let mut values = BTreeMap::from([
                (format!("{animal}.ai.enabled"), 1),
                (format!("{animal}.ai.mode"), 4),
                (format!("{animal}.ai.timer"), half),
            ]);
            assert!(pitch(scene, &values) * direction > 0.2);
            values.insert(format!("{animal}.ai.enabled"), -1);
            assert_eq!(pitch(scene, &values), 0.);
        }
    }

    #[test]
    fn warning_lands_on_lock_and_recoil_is_visible_before_recovery() {
        for (scene, name) in [(FOREST, "horse"), (MOUNTAINS, "goat")] {
            let mut values = BTreeMap::from([
                (format!("{name}.ai.enabled"), 1),
                (format!("{name}.ai.mode"), 4),
                (format!("{name}.ai.timer"), 30),
            ]);
            let locked = pitch(scene, &values);
            values.insert(format!("{name}.ai.timer"), 20);
            assert!((pitch(scene, &values) - locked).abs() < 0.01);
            values.insert(format!("{name}.ai.timer"), 1);
            let launch = pitch(scene, &values);
            values.insert(format!("{name}.ai.mode"), 5);
            assert!((pitch(scene, &values) - launch).abs() < 0.02);
            values.insert(format!("{name}.ai.mode"), 9);
            values.insert(format!("{name}.ai.timer"), 10);
            values.insert("ward.absorbed".into(), 12);
            values.insert("player.invuln".into(), 40);
            assert!(pitch(scene, &values) < -0.2);
            values.insert(format!("{name}.ai.mode"), 6);
            values.insert(format!("{name}.ai.timer"), 120);
            assert!(pitch(scene, &values).abs() < 0.01);
        }
    }

    #[test]
    fn deer_return_clip_does_not_double_turn() {
        let values = BTreeMap::from([
            ("deer.ai.enabled".to_owned(), 1),
            ("deer.ai.yaw".to_owned(), 1571),
            ("garden.pose".to_owned(), 2),
        ]);
        let (_, yaw) = heading(VALLEY, &values).unwrap();
        assert!((yaw + std::f32::consts::FRAC_PI_2).abs() < 0.001);
    }

    #[test]
    fn restored_deer_follows_the_woodland_route_heading() {
        let values = BTreeMap::from([
            ("deer.ai.enabled".to_owned(), -1),
            ("deer.ai.yaw".to_owned(), -3142),
            ("valley_solved".to_owned(), 1),
            ("garden.pose".to_owned(), 2),
        ]);
        let (_, yaw) = heading(VALLEY, &values).unwrap();
        assert!(yaw.cos() > 0.999);
    }

    #[test]
    fn horse_heading_resets_after_restoration() {
        let mut values = BTreeMap::from([
            ("horse.ai.enabled".to_owned(), 1),
            ("horse.ai.yaw".to_owned(), -1571),
        ]);
        assert_eq!(heading(FOREST, &values), Some(("forest-horse", -1.571)));
        values.insert("horse.ai.enabled".to_owned(), -1);
        assert_eq!(heading(FOREST, &values), Some(("forest-horse", 0.)));
        assert!(heading("menu", &values).is_none());
    }
}
