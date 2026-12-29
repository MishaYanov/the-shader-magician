//! Standalone presentation of the shared encounter heading. The script SDK
//! currently exposes position but not rotation. Awareness and pursuit volumes
//! are spheres and remain rotation independent in simulation.
use engine_core::animation::{
    AnimationAsset, AnimationPose, MotionMode, animated_bounds, global_pose, mesh_local_palette,
};
use glam::{Mat4, Quat, Vec3};
use runtime::{entity_key::EntityKey, scene::Scene};
use std::{collections::BTreeMap, f32::consts::TAU, sync::Arc};

mod stag;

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
    // On the safe lane the horse keeps reporting travel and yaw even
    // after deactivating pursuit. Never reuse its last attack or stagger.
    let escort = animal == "horse" && restored_horse(values);
    let mut yaw = if active || dead || departing || escort {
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

fn restored_horse(values: &BTreeMap<String, i32>) -> bool {
    values.get("forest.solved") == Some(&1)
        && values.get("horse.dead") != Some(&1)
        && values.get("lumina.bloom").copied().unwrap_or_default() == 0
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
    let rush = if scene == MOUNTAINS { 0.36 } else { 0.23 };
    match get("mode") {
        // Raise the head during the pause before investigating a sound.
        2 => -0.21 * ease((150. - remaining) / 9.) * (0.6 + 0.4 * ease((remaining - 118.) / 20.)),
        3 => if scene == MOUNTAINS { 0.18 } else { 0.085 },
        // Territorial display. Show the head high, then nod once, without
        // offering the long, levelled silhouette of a locked attack.
        10 => {
            let age = 72. - remaining;
            let raised = ease(age / 10.) * ease(remaining / 19.);
            let nod = ease((age - 16.) / 11.) * ease((49. - age) / 22.);
            -0.26 * raised + 0.32 * nod
        }
        4 => {
            // Plant on the half-second lock, hold the silhouette, then
            // drive the shoulder forward before the first damaging step.
            let brace = warning * ease((ticks - remaining) / (ticks - 30.));
            brace + (rush - brace) * ease((18. - remaining) / 18.)
        }
        5 => rush,
        6 => {
            // A deflected animal already rocked back from the ward. Don't
            // replay the forward skid after the counter window opens.
            let brake = if ward_recoil(values) {
                0.
            } else {
                rush * ease((remaining - 105.) / 15.)
            };
            let hp = values.get(&format!("{animal}.hp")).copied().unwrap_or(0);
            let weak = (1..=if scene == FOREST { 13 } else { 16 }).contains(&hp);
            let heave = ease((105. - remaining) / 24.) * ease((remaining - 20.) / 44.);
            // The horn tips sweep up through the follow-through. On a
            // parry the ward recoil already supplied this upswing.
            let toss = if ward_recoil(values) { 0. } else {
                let height = if scene == MOUNTAINS { 0.26 } else { 0.16 };
                height * ease((120. - remaining) / 14.) * ease((remaining - 84.) / 22.)
            };
            brake - toss + if weak { 0.15 * heave } else { 0. }
        }
        9 if remaining <= 18. && ward_recoil(values) => {
            let t = 1. - remaining / 18.;
            rush * (1. - ease(t * 3.)) - 0.29 * (std::f32::consts::PI * t).sin()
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

// A twitch rises and recoils before the direction locks. Using simulation
// ticks keeps the gesture aligned with the approach regardless of render rate.
fn flinch(scene: &str, mode: i32, timer: i32, reduced: bool) -> f32 {
    if reduced { return 0.; }
    let peak = match mode {
        2 => 142., // pricked ears, before the feet move
        4 => match scene {
            VALLEY => 47.,
            FOREST => 52.,
            _ => 55.,
        },
        6 => 78., // breath catches after the skid
        10 => 51., // short warning toss
        _ => return 0.,
    };
    let t = peak - timer as f32;
    let snap = ease((t + 6.) / 6.) * ease((6. - t) / 6.);
    let recoil = ease((t - 2.) / 6.) * ease((15. - t) / 7.);
    (snap - 0.58 * recoil) * if mode == 4 { 1. } else { 0.63 }
}

fn skin(
    asset: Arc<AnimationAsset>,
    scene: &str,
    values: &BTreeMap<String, i32>,
    placement: Mat4,
    reduced: bool,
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
    let walking = enabled || (!goat && restored_horse(values));
    let mm = if walking { get("speed") as f32 } else { 0. };
    let moving = (mm / 15.).min(1.).max(braking);
    let rush = ((mm - 24.) / 53.).clamp(0., 1.).max(braking);
    // Both lengths divide the 120 m distance accumulator exactly.
    let stride = if goat { 1.5 } else { 2. };
    let phase = (get("stride") as f32 / (1000. * stride)).fract();
    let bounce = -(phase * TAU * 2.).cos() * moving;
    let bias = Quat::from_rotation_y(axis(scene));
    let right = bias * Vec3::X;
    let forward = bias * Vec3::Z;
    let timer = get("timer");
    let countered = mode == 6 && get("via") == -2;
    let hit = enabled && values.get("stream.hit") == Some(&1);
    let impact = if hit && !reduced && !matches!(mode, 4 | 5) {
        // One body recoil per five damage pulses, fading into the next step.
        let beat = values.get("stream.clock").copied().unwrap_or_default() % 30;
        ease(beat as f32 / 4.) * ease((17 - beat) as f32 / 13.)
    } else { 0. };
    let tic = flinch(scene, mode, timer, reduced) + 0.72 * impact;
    let wheel = mode == 6 && (30..=102).contains(&timer) && get("slip") != 0;
    let turn = if mode == 6 && !reduced {
        let u = if wheel { (102 - timer) as f32 / 72. } else { (timer as f32 / 30.).min(1.) };
        get("slip") as f32 * (std::f32::consts::PI * u).sin()
    } else { 0. };
    // The legs push across the body in the turn and back up on the
    // counter. Keep the feet travelling correctly in reduced motion too.
    let reverse = countered || (mode == 4 && !goat && timer >= 56)
        || (mode == 6 && timer > 90 && !wheel && get("slip") == 0);
    let lean = pitch(scene, values) - if countered && !reduced { 0.19 * moving } else { 0. };
    // Bay and Goat have one neck pivot each. Ears and horns share its
    // weights. Push the poll along the heading and carry the shoulder
    // ahead without shifting a single hoof during the lock or the brake.
    let drive = match mode {
        3 => 0.40 * moving,
        4 => ease((18 - timer) as f32 / 18.) - 0.45 * ease((timer - 18) as f32 / 12.)
            * ease(((if goat { 66 } else { 72 }) - timer) as f32 / 27.),
        5 => 1.,
        6 if !countered && !ward_recoil(values) => ease((timer - 105) as f32 / 15.),
        9 if ward_recoil(values) => 1. - ease((18 - timer) as f32 / 6.),
        _ => 0.,
    };
    let reach = forward * (drive * if goat { 0.09 } else { 0.15 });
    let breath = (t * 3.1).sin();
    let glance = match mode {
        0 if enabled => 0.19 * (t * 1.6).sin().powi(3),
        7 => 0.32 * (t * 1.55).sin(),
        3..=5 => 0.,
        10 => 0.18 * (timer as f32 * 0.095).sin(),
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
                Quat::from_axis_angle(right, lean * 0.26 + 0.075 * tic)
                    * Quat::from_axis_angle(forward, 0.082 * turn),
                reach * 0.33 + Vec3::Y * (0.009 * breath + 0.033 * bounce - 0.04 * lean.abs()),
            ),
            "Neck" => (
                Quat::from_axis_angle(
                    right,
                    lean * if goat { 1.85 } else { 1.35 } + 0.037 * breath + 0.05 * bounce
                        + tic * if goat { 0.27 } else { -0.29 },
                ) * Quat::from_rotation_y(glance + 0.18 * turn + 0.24 * tic)
                    * Quat::from_axis_angle(forward, -0.20 * tic),
                reach + Vec3::Y * (0.022 * bounce - 0.15 * lean),
            ),
            "Tail" => (
                Quat::from_axis_angle(forward, 0.22 * (t * 4.).sin())
                    * Quat::from_axis_angle(right, 0.14 * rush + 0.29 * tic.abs()),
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
                let step = travel * stride * moving;
                let across = if wheel { get("slip") as f32 * step * 0.52 } else { 0. };
                let reach = if wheel { 0. } else if reverse { -step } else { step }
                    + if front && left { rake } else { 0. };
                let height = lift * (0.12 + 0.12 * rush);
                let bend = lift * if front { 0.4 } else { -0.33 };
                let a = -(reach / rest.y).atan() - bend;
                let upper = Quat::from_axis_angle(forward, (across / rest.y).atan())
                    * Quat::from_axis_angle(right, a);
                let knee = upper * (-Vec3::Y * rest.y * 0.54);
                let shin = forward * reach + Vec3::Y * (height - rest.y) - knee;
                lower = Quat::from_axis_angle(right, (-shin.dot(forward)).atan2(-shin.y));
                // Compensate the small reach difference at the blended knee.
                knee_shift = forward * reach + right * across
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

pub(super) fn apply(scene: &mut Scene, scene_id: &str, values: &BTreeMap<String, i32>, reduced: bool) {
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
    // The custom stag pose always uses a forward-facing source clip.
    // GardenReturn's baked half-turn only belongs to the stock controller.
    let stag_override = scene_id == VALLEY && stag::active(values);
    let corrected = if stag_override {
        values.get("deer.ai.yaw").copied().unwrap_or_default() as f32 / 1000.
    } else {
        yaw - axis(scene_id)
    };
    let r = model.transform().rotation;
    if (r[1] - corrected).abs() > 0.0005 || (r[0] - tilt).abs() > 0.0005 {
        model.transform_mut().rotation[0] = tilt;
        model.transform_mut().rotation[1] = corrected;
    }
    if scene_id == VALLEY {
        if stag_override
            && let Some(asset) = model.model().animation_asset().cloned()
            && let Ok(pose) = stag::pose(asset, values, model.transform().matrix(), reduced)
            && model.set_animation_pose(&pose, false).is_ok()
        {
            return;
        }
        model.reset_animation_override();
    } else if let Some(asset) = rig {
        let result = skin(asset, scene_id, values, model.transform().matrix(), reduced)
            .and_then(|pose| model.set_animation_pose(&pose, false));
        if result.is_err() {
            model.reset_animation_override();
        }
    }
}


// Hoof contacts match the two existing audio cues at ticks 60 and 96.
fn home_stamp(sec: f32) -> f32 {
    [1., 1.6].into_iter().map(|at| {
        let u = ((sec - at + 0.32) / 0.32).clamp(0., 1.);
        (std::f32::consts::PI * u).sin().max(0.)
    }).sum()
}

// Keep the last choice in the actual grove. Let the three recovered animals
// pass at different depths. All motion is a pure function of the ending clock.
pub(super) fn homecoming(scene: &mut Scene, tick: i32, mask: i32, reveal: f32) -> Result<(), String> {
    use engine_core::animation::{blend_poses, sample_local};
    let sec = tick.max(0) as f32 / 60.;
    let time = (sec * 60.) as i32;
    for (i, (start, speed, x, z, size)) in [
        (2.67, 2.15, -1.57, 5.77, 0.84),
        (0.62, 2.87, -3.73, 3.02, 0.85),
        (5.2, 1.94, 3.80, 2.50, 0.65),
    ].into_iter().enumerate() {
        let key = EntityKey::new(format!("heart-return-{i}"))?;
        let Some(id) = scene.entity_by_key(&key) else { continue };
        let Some(model) = scene.get_mut(id) else { continue };
        let tr = model.transform_mut();
        if mask & (1 << i) != 0 || reveal <= 0. {
            tr.position = [400., -100., 0.];
            continue;
        }
        let dt = (sec - start).max(0.);
        let walk = ease(dt / 0.5);
        let distance = speed * if dt < 0.5 { dt * dt } else { dt - 0.25 };
        let direction = if i == 2 { -1. } else { 1. };
        let zone = if i == 2 { MOUNTAINS } else { FOREST };
        tr.position = [400. + x + direction * distance, 0.035 - 2.3 * (1. - reveal), z];
        tr.rotation = [0., direction * std::f32::consts::FRAC_PI_2 - axis(zone), 0.];
        tr.scale = [size; 3];
        let Some(asset) = model.model().animation_asset().cloned() else { continue };
        let placement = model.transform().matrix();
        let pose = if i == 0 {
            let mut idle = sample_local(&asset, 3, (sec % asset.clips[3].duration_seconds) as f64)?;
            let lift = home_stamp(sec);
            if lift > 0. {
                for (node, transform) in asset.nodes.iter().zip(&mut idle) {
                    let bend = match node.name.as_deref() {
                        Some("Shoulder_L") => 0.28,
                        Some("Elbow_L") => -0.72,
                        Some("Wrist_L") => 0.55,
                        Some("Neck1_M") => 0.082,
                        _ => continue,
                    };
                    transform.rotation_xyzw = (Quat::from_array(transform.rotation_xyzw)
                        * Quat::from_rotation_z(lift * bend)).normalize().to_array();
                }
            }
            // Bring the muzzle down as the flower leans over, then lift into the walk.
            let nibble = ease((sec - 1.62) / 0.51) * (1. - ease((sec - 2.36) / 0.47));
            let graze = sample_local(&asset, 2, (1.32 + (sec - 2.15) * 0.65).clamp(0., 3.) as f64)?;
            let idle = blend_poses(&idle, &graze, nibble)?;
            let stride = sample_local(&asset, 8, ((distance / 1.72).fract() * asset.clips[8].duration_seconds) as f64)?;
            let local = blend_poses(&idle, &stride, walk)?;
            let globals = global_pose(&asset, &local)?;
            let palette = mesh_local_palette(&asset, &globals)?;
            let mesh_matrix = globals[asset.skin.mesh_node as usize];
            let bounds = animated_bounds(&asset, &globals, placement)?;
            AnimationPose { asset, local, globals, palette, bounds, mesh_matrix,
                elapsed_ticks: time as u64, revision: time as u64, clip_index: 8, mode: MotionMode::Walk }
        } else {
            let (name,clock) = if i == 1 { ("horse","forest.tick") } else { ("goat","mountain.tick") };
            let values = BTreeMap::from([
                (clock.into(),time),
                (format!("{name}.ai.enabled"), 1),
                (format!("{name}.ai.speed"), (walk * 23.) as i32),
                (format!("{name}.ai.stride"), (distance * 1000.) as i32),
            ]);
            skin(asset, zone, &values, placement, true)?
        };
        model.set_animation_pose(&pose, false)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stamps_return_to_contact_on_the_sound_ticks() {
        for tick in [60, 96] {
            let contact = tick as f32 / 60.;
            assert!(home_stamp(contact - 0.16) > 0.99);
            assert!(home_stamp(contact) < 0.001);
        }
        assert_eq!(home_stamp(2.), 0.);
    }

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
                let pose = skin(asset.clone(), scene, &state, Mat4::IDENTITY, false).unwrap();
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
    fn wheel_crosses_the_hooves_and_counter_tosses_the_head_without_root_drift() {
        for (scene, name, file) in [(FOREST, "horse", "Bay"), (MOUNTAINS, "goat", "Goat")] {
            let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets");
            let asset = bridge::animation_asset::load_path(&root, &format!("models/encounters/{file}.glb")).unwrap();
            let pose = |slip, counter, reduced| {
                let state = BTreeMap::from([
                    (format!("{name}.ai.enabled"), 1),
                    (format!("{name}.ai.mode"), 6),
                    (format!("{name}.ai.timer"), 66),
                    (format!("{name}.ai.speed"), 25),
                    (format!("{name}.ai.slip"), slip),
                    (format!("{name}.ai.via"), counter),
                    ("stream.hit".into(), i32::from(counter != 0)),
                    ("stream.clock".into(), 5),
                ]);
                skin(asset.clone(), scene, &state, Mat4::IDENTITY, reduced).unwrap()
            };
            let left = pose(-1, 0, false);
            let right = pose(1, 0, false);
            let counter = pose(0, -2, false);
            let quiet = pose(0, -2, true);
            let index = |name| asset.nodes.iter().position(|n| n.name.as_deref() == Some(name)).unwrap();
            let leg = index("FrontL");
            let head = index("Neck");
            assert_ne!(left.local[leg].rotation_xyzw, right.local[leg].rotation_xyzw);
            assert_ne!(counter.local[head].rotation_xyzw, quiet.local[head].rotation_xyzw);
            for p in [left, right, counter, quiet] {
                assert_eq!(p.mesh_matrix, Mat4::IDENTITY);
                assert!(p.palette.iter().all(Mat4::is_finite));
            }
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
    fn warning_is_still_at_lock_and_in_reduced_motion() {
        for (scene, peak) in [(VALLEY, 47), (FOREST, 52), (MOUNTAINS, 55)] {
            assert_eq!(flinch(scene, 4, peak, false), 1.);
            assert!(flinch(scene, 4, peak - 8, false) < 0.);
            for tick in 0..=120 {
                assert_eq!(flinch(scene, 4, tick, true), 0.);
                if tick <= 30 {
                    assert_eq!(flinch(scene, 4, tick, false), 0.);
                }
            }
        }
    }

    #[test]
    fn antlers_shake_but_the_imported_hooves_stay_planted() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../assets/models/creatures/GardenDeer.glb");
        let rig = Arc::new(bridge::animation_asset::decode(&std::fs::read(path).unwrap()).unwrap());
        let original = engine_core::animation::sample_local(&rig, 0, 13. / 60.).unwrap();
        let original = global_pose(&rig, &original).unwrap();
        let values = BTreeMap::from([
            ("deer.ai.mode".to_owned(), 4),
            ("deer.ai.timer".to_owned(), 47),
        ]);
        let changed = stag::pose(rig.clone(), &values, Mat4::IDENTITY, false).unwrap();
        let joint = |name| rig.nodes.iter().position(|n| n.name.as_deref() == Some(name)).unwrap();
        for name in ["ToeFront_L", "ToeFront_R", "ToesBack_L", "ToesBack_R"] {
            let i = joint(name);
            assert_eq!(original[i], changed.globals[i]);
        }
        let i = joint("Head_M");
        assert_ne!(original[i], changed.globals[i]);
        assert!(changed.palette.iter().all(Mat4::is_finite));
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
    fn restored_horse_faces_its_walk_and_holds_the_stance_hoof_on_the_lane() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets");
        let asset = bridge::animation_asset::load_path(&path, "models/encounters/Bay.glb").unwrap();
        let mut state = BTreeMap::from([
            ("horse.ai.enabled".into(), -1),
            ("horse.ai.mode".into(), 5), // a stale charge must never run on the safe lane
            ("horse.ai.yaw".into(), 1571),
            ("horse.ai.speed".into(), 45),
            ("forest.solved".into(), 1),
        ]);
        assert_eq!(heading(FOREST, &state), Some(("forest-horse", 1.571)));
        assert_eq!(pitch(FOREST, &state), 0.);
        let knee = asset.nodes.iter().position(|n| n.name.as_deref() == Some("FrontLKnee")).unwrap();
        let joint = Vec3::from_array(asset.nodes[knee].rest.translation);
        let sole = -Vec3::Y * joint.y;
        for reduced in [false, true] {
            let mut feet = Vec::new();
            for distance in [90, 360, 1485] {
                state.insert("horse.ai.stride".into(), distance);
                let step = skin(asset.clone(), FOREST, &state, Mat4::IDENTITY, reduced).unwrap();
                feet.push(step.globals[knee].transform_point3(sole) + Vec3::Z * (distance as f32 * 0.001));
            }
            assert!(feet[0].distance(feet[1]) < 0.001);
            assert!(feet[2].y > 0.10);
        }
        state.insert("lumina.bloom".into(), 60);
        assert!(!restored_horse(&state));
    }

    #[test]
    fn chase_drives_the_poll_forward_and_horns_rise_after_the_strike() {
        for (scene, name, file) in [(FOREST, "horse", "Bay"), (MOUNTAINS, "goat", "Goat")] {
            let path = format!("models/encounters/{file}.glb");
            let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets");
            let asset = bridge::animation_asset::load_path(&root, &path).unwrap();
            let neck = asset.nodes.iter().position(|n| n.name.as_deref() == Some("Neck")).unwrap();
            let forward = Quat::from_rotation_y(axis(scene)) * Vec3::Z;
            let head = |mode, timer| {
                let state = BTreeMap::from([
                    (format!("{name}.ai.enabled"), 1),
                    (format!("{name}.ai.mode"), mode),
                    (format!("{name}.ai.timer"), timer),
                    (format!("{name}.ai.speed"), if mode == 3 { 63 } else { 0 }),
                ]);
                let blink = skin(asset.clone(), scene, &state, Mat4::IDENTITY, false).unwrap();
                assert!(blink.palette.iter().all(Mat4::is_finite));
                blink.globals[neck].transform_point3(forward * 0.48 + Vec3::Y * 0.33)
            };
            let alert = head(2, 138);
            let pursuit = head(3, 0);
            let strike = head(5, 12);
            let follow = head(6, 106);
            assert!(strike.y + 0.2 < alert.y);
            assert!(strike.dot(forward) > pursuit.dot(forward));
            assert!(follow.y > strike.y + 0.2);
            assert!(head(10, 56).y > head(10, 44).y + 0.12);
        }
    }

    #[test]
    fn stag_plants_on_second_stamp_and_keeps_antlers_low_through_the_lunge() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets");
        let rig = bridge::animation_asset::load_path(&root, "models/creatures/GardenDeer.glb").unwrap();
        let joint = |name| rig.nodes.iter().position(|n| n.name.as_deref() == Some(name)).unwrap();
        let poll = joint("Head_M");
        let feet = [joint("ToeFront_L"), joint("ToeFront_R")];
        let sample = |mode, timer, distance| {
            let state = BTreeMap::from([
                ("deer.ai.enabled".into(), 1),
                ("deer.ai.mode".into(), mode),
                ("deer.ai.timer".into(), timer),
                ("deer.ai.speed".into(), if distance == 0 { 0 } else { 115 }),
                ("deer.ai.stride".into(), distance),
            ]);
            assert!(stag::active(&state));
            stag::pose(rig.clone(), &state, Mat4::IDENTITY, false).unwrap()
        };
        let alert = sample(2, 137, 0).globals[poll].w_axis.y;
        let lock = sample(4, 38, 0);
        assert!(lock.globals[poll].w_axis.y < alert - 0.25);
        assert!(feet.iter().all(|&i| lock.globals[i].w_axis.y < 0.07));
        for tick in 0..35 {
            let pose = sample(5, 38 - tick, tick * 115);
            assert!(pose.globals[poll].w_axis.y < alert - 0.15);
            assert!(feet.iter().all(|&i| pose.globals[i].w_axis.y < 0.35));
        }
        assert!(sample(10, 60, 0).globals[poll].w_axis.y > alert - 0.07);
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
