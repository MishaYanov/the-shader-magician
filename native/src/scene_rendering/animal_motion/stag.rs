//! The imported Run is a bounding leap. Keep feet below the cloud during a
//! charge by driving Walk from distance and lowering the antlers independently.
use super::{VALLEY, ease, flinch, ward_recoil};
use engine_core::animation::{
    AnimationAsset, AnimationPose, MotionMode, animated_bounds, blend_poses, global_pose,
    mesh_local_palette, sample_local,
};
use glam::{Mat4, Quat};
use std::{collections::BTreeMap, sync::Arc};

pub(super) fn active(values: &BTreeMap<String, i32>) -> bool {
    values.get("deer.ai.enabled") == Some(&1)
        && values.get("deer.dead") != Some(&1)
        && matches!(values.get("deer.ai.mode"), Some(2..=7 | 9 | 10))
}

// The second hoof of Deer_Attack_1 reaches the ground at source tick 34.
// Meet the lock at age 22. Hold with head down, then throw the weight
// through the shoulders. Avoid the clip's premature lift at source tick 48.
fn windup(age: i32) -> f64 {
    let age = age as f32;
    let plant = (age - 13.).clamp(0., 9.) / 9.;
    let drive = ease((age - 44.) / 16.);
    (age.min(13.) + plant * (9. + 12. * plant) + 6. * drive) as f64 / 60.
}

pub(super) fn pose(
    asset: Arc<AnimationAsset>,
    values: &BTreeMap<String, i32>,
    placement: Mat4,
    reduced: bool,
) -> Result<AnimationPose, String> {
    let get = |k: &str| values.get(k).copied().unwrap_or_default();
    let mode = get("deer.ai.mode");
    let timer = get("deer.ai.timer");
    let tick = get("garden.tick").max(0);
    let t = tick as f32 / 60.;
    let slip = get("deer.ai.slip") as f32;
    let counter = mode == 6 && get("deer.ai.via") == -2;
    let return_step = mode == 9 || counter || (mode == 6 && timer > 90 && slip == 0.);
    let phase = (get("deer.ai.stride") as f32 / 1666.6666).fract();
    let walk = if return_step { 1. - phase } else { phase };
    let moving = ease(get("deer.ai.speed") as f32 / 20.);
    let attack_age = 60 - timer;
    let mut local = if mode == 4 {
        sample_local(&asset, 0, windup(attack_age))?
    } else {
        let gait = sample_local(
            &asset,
            8,
            walk as f64 * asset.clips[8].duration_seconds as f64,
        )?;
        // Keep a closed idle cycle on the garden's four-second clock.
        let idle = sample_local(
            &asset,
            3,
            t as f64 * 0.25 * asset.clips[3].duration_seconds as f64,
        )?;
        blend_poses(&idle, &gait, moving)?
    };

    let recoil = if mode == 9 && ward_recoil(values) {
        let u = (1. - timer as f32 / 18.).clamp(0., 1.);
        1. - ease(u * 3.) - 0.46 * (std::f32::consts::PI * u).sin()
    } else if mode == 9 || counter {
        -0.25
    } else {
        0.
    };
    let brake = if mode == 6 && !ward_recoil(values) && !counter {
        ease((timer - 105) as f32 / 15.)
    } else {
        0.
    };
    let attention = if matches!(mode, 2 | 7 | 10) { 1. } else { 0. };
    let drive = match mode {
        2 => -0.23,
        3 => 0.44,
        5 => 1.15,
        6 => 1.15 * brake + recoil,
        9 => recoil,
        10 => -0.17,
        _ => 0.,
    };
    let beat = flinch(VALLEY, mode, timer, reduced);
    let ears = 0.40 * attention + 0.15 * moving - 0.2 * drive;
    let side = if reduced {
        0.
    } else if mode == 6 {
        slip * 0.32 * ease((115 - timer) as f32 / 16.) * ease(timer as f32 / 30.)
    } else if mode == 7 {
        0.31 * (t * std::f32::consts::PI).sin()
    } else {
        0.
    };
    // The imported neck chain's local +Y is the animal's lateral axis.
    // Distribute pitch to keep the jaw, antlers and cheeks moving together.
    for (node, transform) in asset.nodes.iter().zip(&mut local) {
        let shift = match node.name.as_deref() {
            Some("Neck_M") => Quat::from_rotation_y(0.63 * drive),
            Some("Neck1_M") => Quat::from_rotation_y(0.36 * drive - 0.16 * beat),
            Some("Neck2_M") => Quat::from_rotation_y(0.27 * drive),
            Some("Head_M") => {
                Quat::from_rotation_z(0.18 * beat - side)
                    * Quat::from_rotation_y(0.05 * drive + 0.13 * beat)
            }
            Some("Ear1_L") => Quat::from_rotation_z(ears) * Quat::from_rotation_y(0.46 * beat),
            Some("Ear1_R") => Quat::from_rotation_z(ears) * Quat::from_rotation_y(-0.39 * beat),
            Some("JawJoint_M") => Quat::from_rotation_y(0.15 * beat.abs()),
            _ => continue,
        };
        transform.rotation_xyzw = (Quat::from_array(transform.rotation_xyzw) * shift)
            .normalize()
            .to_array();
    }
    if mode == 5 && timer > 30 {
        let plant = sample_local(&asset, 0, windup(60))?;
        local = blend_poses(&plant, &local, ease((38 - timer) as f32 / 8.))?;
    }
    let globals = global_pose(&asset, &local)?;
    let palette = mesh_local_palette(&asset, &globals)?;
    let mesh_matrix = globals[asset.skin.mesh_node as usize];
    let bounds = animated_bounds(&asset, &globals, placement)?;
    Ok(AnimationPose {
        asset,
        local,
        globals,
        palette,
        bounds,
        mesh_matrix,
        elapsed_ticks: tick as u64,
        revision: tick as u64,
        clip_index: if mode == 4 { 0 } else { 8 },
        mode: MotionMode::Walk,
    })
}
