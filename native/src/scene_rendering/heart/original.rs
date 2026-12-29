//! The lake glass and foundry embers leave the same figure intact.
//! Work on the live animation palette so stair fragments that share a mesh
//! never acquire the Original's materials or spell effects.
use super::{BEATS, ease};
use crate::scene_rendering::ambience::Frame;
use engine_core::animation::{AnimationAsset, LocalTrs, global_pose};
use glam::{Mat4, Quat, Vec3};
use renderer::vulkan::RenderObject;
use runtime::{EntityKey, scene::Scene};
use std::f32::consts::PI;

pub(crate) const SPELLS: [[f32; 3]; 7] = [
    [1., 0.14, 0.46],
    [0.12, 1., 0.46],
    [1., 0.39, 0.065],
    [1., 0.82, 0.1],
    [0.22, 0.86, 1.],
    [0.68, 0.32, 1.],
    [1., 0.105, 0.018],
];

fn ramp(t: f32, start: f32, duration: f32) -> f32 {
    ease((t - start) / duration)
}

// Only change the joints above the waist. Casting a stationary spell while
// running must never pull a foot out of a stride or flatten a rolling robe.
pub(super) fn overlay(asset: &AnimationAsset, gait: &mut [LocalTrs], gesture: &[LocalTrs]) {
    for (i, node) in asset.nodes.iter().enumerate() {
        let mut root = Some(node);
        while let Some(bone) = root {
            if bone.name.as_deref() == Some("Chest") {
                gait[i] = gesture[i].clone();
                break;
            }
            root = bone.parent.map(|index| &asset.nodes[index as usize]);
        }
    }
}

// During a handoff he looks down the near track, winds the arm back,
// waits for Null, then drives through the stroke on the accepted input.
pub(super) fn answer(t: f32, done: i32, success: i32) -> (f32, f32) {
    let index = if success > 0 { done - 1 } else { done };
    if !(0..=1).contains(&index) {
        return (0., 0.);
    }
    let beat = BEATS[index as usize];
    let age = (1100 - success) as f32 / 1000.;
    let offer = ramp(t, beat - 1.5, 1.5);
    if success > 0 {
        (
            0.44 + 0.56 * ramp(age, 0., 0.83),
            1. - ramp(age, 0.36, 0.55),
        )
    } else {
        (offer * 0.44, offer)
    }
}

pub(super) fn glance(
    asset: &AnimationAsset,
    local: &mut [LocalTrs],
    amount: f32,
) -> Result<(), String> {
    if amount < 0.001 {
        return Ok(());
    }
    let Some(i) = asset
        .nodes
        .iter()
        .position(|n| n.name.as_deref() == Some("Head"))
    else {
        return Ok(());
    };
    let Some(parent) = asset.nodes[i].parent else {
        return Ok(());
    };
    let basis = global_pose(asset, local)?[parent as usize]
        .to_scale_rotation_translation()
        .1;
    let offset = Quat::from_rotation_y(-0.75 * amount) * Quat::from_rotation_x(0.34 * amount);
    local[i].rotation_xyzw =
        (basis.inverse() * offset * basis * Quat::from_array(local[i].rotation_xyzw))
            .normalize()
            .to_array();
    Ok(())
}

// The two shipped skins have identical geometry and share the first 33
// materials. The grey skin splits out its clothing from its still-colorful
// book and staff. Map those garment slots back to the actual Original.
const RESTORED: [usize; 31] = [
    33, 34, 29, 35, 31, 36, 37, 24, 38, 39, 40, 30, 41, 42, 7, 16, 0, 8, 43, 44, 19, 45, 23, 11,
    20, 21, 5, 46, 6, 27, 47,
];

fn peel(i: usize, progress: f32, base: Vec3, restored: Vec3, reduced: bool) -> (Vec3, bool) {
    let trim = matches!(i, 9..=14 | 30 | 39 | 41 | 49 | 51 | 55 | 56);
    let glass = match i {
        39 | 41 => Vec3::new(0.78, 1., 1.),
        9..=14 => Vec3::new(0.39, 0.23, 0.86),
        30 | 49 | 51 | 55 | 56 => Vec3::new(0.14, 0.64, 0.81),
        42 | 44 => Vec3::new(0.22, 0.34, 0.53),
        _ => Vec3::new(0.033, 0.088, 0.205) * (0.32 + base.max_element()),
    };
    // His book returns first, then the staff, then the robe and face.
    let delay = match i {
        15..=32 => 0.08,
        0..=14 => 0.19,
        33..=46 => 0.51,
        _ => 0.35,
    };
    let progress = ramp(progress, delay, 0.40);
    let edge = if trim && !reduced {
        (PI * progress).sin().powi(4)
    } else {
        0.
    };
    let color = glass
        .lerp(restored, progress)
        .lerp(Vec3::new(1., 0.45, 0.068), edge);
    (color, trim && progress < 0.80)
}

pub(in crate::scene_rendering) fn identity<'a>(
    scene: &'a Scene,
    objects: &mut [RenderObject<'a>],
    fog: &mut Frame<'_>,
) {
    let phase = fog.get("heart.phase");
    if !(2..=4).contains(&phase) {
        return;
    }
    let find = |key: &str| scene.entity_by_key(&EntityKey::new(key).ok()?);
    let Some(original) = find("heart-original").and_then(|id| scene.get(id)) else {
        return;
    };
    let Some(id) = find(if phase == 2 {
        "heart-null"
    } else {
        "heart-original"
    }) else {
        return;
    };
    let Some(actor) = scene.get(id) else { return };
    let (Some(palette), Some(rig)) = (actor.animation_palette(), actor.model().animation_asset())
    else {
        return;
    };
    let parts = actor.model().parts();
    let complete = original.model().parts();
    let progress = (fog.get("heart.approach") as f32 / 120.).clamp(0., 1.);
    let t = fog.get("heart.ms") as f32 * 0.001;
    let shader = fog.get("heart.shader");
    let hue = if phase == 3 && (1..=7).contains(&shader) {
        Vec3::from_array(SPELLS[shader as usize - 1])
    } else {
        Vec3::new(1., 0.72, 0.22)
    };
    let gain = if phase == 3 {
        let (_, hold) = answer(t, fog.get("heart.done"), fog.get("heart.success"));
        0.44 + 0.56 * hold
    } else {
        0.
    };
    for draw in objects {
        if !draw
            .skin_palette()
            .is_some_and(|p| std::ptr::eq(p, palette))
        {
            continue;
        }
        let Some(i) = parts
            .iter()
            .position(|part| std::ptr::eq(part.mesh(), draw.mesh()))
        else {
            continue;
        };
        let part = &parts[i];
        let base = Vec3::from_slice(&part.material().base_color_factor());
        let (color, emit) = if phase == 2 {
            let n = if i < 33 {
                i
            } else {
                RESTORED.get(i - 33).copied().unwrap_or(i)
            };
            let Some(source) = complete.get(n) else {
                continue;
            };
            let restored = Vec3::from_slice(&source.material().base_color_factor());
            peel(i, progress, base, restored, fog.reduced)
        } else {
            match i {
                9..=14 if phase == 3 => (hue * (0.26 + 0.8 * base.max_element()), true),
                0 | 8 | 15 | 23 | 43 if phase == 3 => (base.lerp(hue, 0.29 * gain), false),
                _ => continue,
            }
        };
        let tint = color / base.max(Vec3::splat(0.001));
        let placeholder = RenderObject::new(part.mesh(), part.material(), *draw.transform());
        let tinted = std::mem::replace(draw, placeholder).with_tint(tint.extend(1.).to_array());
        *draw = if emit { tinted.unlit() } else { tinted };
    }
    let Ok(world) = scene.world_matrix(id) else {
        return;
    };
    let model = world * actor.animation_mesh_matrix();
    let socket = |name: &str| {
        let i = rig
            .skin
            .joints
            .iter()
            .position(|j| rig.nodes[*j as usize].name.as_deref() == Some(name))?;
        let matrix = Mat4::from_cols_array(palette.get(i)?);
        Some(
            (model * matrix * rig.skin.inverse_bind[i].inverse())
                .w_axis
                .truncate(),
        )
    };
    if phase == 2 {
        let Some(p) = socket("Chest") else { return };
        let arrival = (progress * PI).sin();
        if fog.reduced {
            return;
        }
        // Match the fragments by drawing the seven colors inward instead
        // of scattering them. The hand and the face stay clear.
        for (index, tint) in SPELLS.into_iter().enumerate() {
            let side = if index % 2 == 0 { 1. } else { -1. };
            let u = ramp(progress, 0.06 * index as f32, 0.58);
            let n = if fog.low { 2 } else { 4 };
            for j in 0..n {
                let q = (u - 0.052 * j as f32).max(0.);
                let y = 0.74 * (index as f32 - 3.) * (1. - q) + (q * PI).sin() * side * 0.38;
                let offset = Vec3::new(side * (2.72 - 2.28 * q), y, -0.38 - 1.7 * (1. - q));
                let point = p + offset;
                fog.glow(
                    point,
                    0.46,
                    tint,
                    arrival * (1. - j as f32 / n as f32) * 0.83,
                );
                if j == 0 {
                    fog.mote(point, 0.061, tint, arrival)
                }
            }
        }
    } else if phase == 3 && t < 42. {
        if let Some(tip) = socket("Crystal") {
            let towards = (fog.eye - tip).normalize_or_zero();
            let hot = tip + towards * 0.09;
            fog.glow(hot, 0.59 + 0.53 * gain, hue.to_array(), 0.56);
            if !fog.reduced {
                let n = if fog.low { 5 } else { 12 };
                let travel = fog.get("heart.travel") as f32 * 0.001;
                for j in 0..n {
                    let u = (travel * 1.67 + j as f32 / n as f32).fract();
                    let angle = 7. * u + travel * 2.73;
                    let ember =
                        hot + Vec3::new(-u * 0.97, u * angle.cos() * 0.28, u * angle.sin() * 0.31);
                    fog.glow(ember, 0.16 + 0.13 * gain, hue.to_array(), (1. - u) * 0.67)
                }
            }
        }
    } else if phase == 4
        && let Some(hand) = socket("Hand.L")
    {
        let u = fog.get("heart.cut") as f32 / 180.;
        fog.glow(hand, 0.58, [1., 0.78, 0.21], 0.43 * (1. - u));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine_core::animation::sample_local;

    #[test]
    fn the_original_only_finishes_a_stroke_when_null_answers() {
        for i in 0..2 {
            let at = BEATS[i as usize];
            assert_eq!(answer(at - 1.5, i, 0), (0., 0.));
            let held = answer(at, i, 0);
            assert_eq!(held, answer(at + 1.47, i, 0));
            assert_eq!(held, answer(at + 1.47, i + 1, 1100));
            let (p, w) = answer(at + 1.82, i + 1, 750);
            assert!(p > held.0 && w > 0.98);
            assert_eq!(answer(at + 2.45, i + 1, 120).1, 0.);
        }
        assert_eq!(answer(BEATS[2], 2, 0), (0., 0.));
    }

    #[test]
    fn the_landing_returns_the_correct_palette_in_both_motion_modes() {
        let base = Vec3::new(0.17, 0.17, 0.17);
        let restored = Vec3::new(0.75, 0.22, 0.09);
        for reduced in [false, true] {
            for (i, source) in RESTORED.into_iter().enumerate() {
                assert!(source < 48);
                let (tone, emit) = peel(i + 33, 1., base, restored, reduced);
                assert!(!emit && tone.abs_diff_eq(restored, 0.0001));
            }
            assert_eq!(
                peel(39, 0., base, restored, reduced).0,
                Vec3::new(0.78, 1., 1.)
            );
        }
    }

    #[test]
    fn casting_preserves_each_foot_of_the_original_and_uses_the_live_staff() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../assets/models/magician/MagicianOriginal.glb");
        let asset = bridge::animation_asset::decode(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(asset.primitives.len(), 48);
        let joint = |name: &str| {
            asset
                .nodes
                .iter()
                .position(|node| node.name.as_deref() == Some(name))
                .unwrap()
        };
        let gait = sample_local(&asset, 16, 0.172).unwrap();
        let base = global_pose(&asset, &gait).unwrap();
        for clip in [3, 27, 25, 12, 28, 23, 8] {
            let action = sample_local(
                &asset,
                clip,
                asset.clips[clip].duration_seconds as f64 * 0.44,
            )
            .unwrap();
            let mut combined = gait.clone();
            overlay(&asset, &mut combined, &action);
            glance(&asset, &mut combined, 0.86).unwrap();
            let result = global_pose(&asset, &combined).unwrap();
            for name in ["Foot.L", "Foot.R"] {
                let j = joint(name);
                assert!(result[j].abs_diff_eq(base[j], 1e-5))
            }
            let staff = joint("Cast");
            assert!(result[staff].is_finite());
            assert!(!result[staff].abs_diff_eq(base[staff], 1e-5));
        }
    }
}
