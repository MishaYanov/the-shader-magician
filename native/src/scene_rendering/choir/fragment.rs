//! A fragment arrives suspended from the glass. Its cast completes the dive.
//! Material bands part along the robe's existing seams before the cast lands.
use super::*;
use crate::scene_rendering::ambience::ascent::{FRAGMENT_COLORS, FRAGMENTS};
use engine_core::animation::blend_poses;

const CLIPS: [&str; 7] = [
    "ChromaBolt",
    "TexturaWard",
    "TerraLift",
    "LuminaHeal",
    "VeloraHover",
    "SpeculaReflect",
    "IgnisSweep",
];

pub(super) fn cast(
    scene: &Scene,
    rig: &AnimationAsset,
    out: &mut Vec<CopyPose>,
    f: &mut Frame<'_>,
) -> Result<(), String> {
    for (i, (contact, spell)) in FRAGMENTS.into_iter().enumerate() {
        let t = (f.get("heart.ms") + 2000 - contact) as f32 / 2000.;
        if !(0.0..1.).contains(&t) {
            continue;
        }
        let Some(center) = point(scene, &format!("heart-echo-{i}")) else {
            continue;
        };
        let intact = if f.reduced {
            1.
        } else {
            ease(t / 0.09) * (1. - ease((t - 0.9) / 0.10))
        };
        if intact < 0.02 {
            continue;
        }
        let scale = 1.04 * intact;
        let phase = ease((t - 0.27) / 0.62);
        let attack = magician::pose(rig, CLIPS[spell], phase)?;
        let rise = magician::pose(rig, "VeloraHover", t)?;
        let load = ease((t - 0.14) / 0.42);
        let mut local = blend_poses(&rise, &attack, load)?;
        let side = if center.x < 0. { -1. } else { 1. };
        let bank = if f.reduced {
            0.
        } else {
            (1. - load) * side * 0.44
                + side * (t * std::f32::consts::TAU).cos() * 0.28 * (1. - phase)
        };
        magician::bend(
            rig,
            &mut local,
            "Head",
            Quat::from_rotation_x(0.28 * (1. - phase)),
        )?;
        let turn = Quat::from_rotation_y(-center.x * 0.065)
            * Quat::from_rotation_z(bank)
            * Quat::from_rotation_x(0.16 + 0.36 * (1. - load));
        let foot = center - turn * Vec3::Y * (1.06 * scale);
        let skin = magician::skin(
            rig,
            &local,
            Mat4::from_scale_rotation_translation(Vec3::splat(scale), turn, foot),
        )?;
        let tint = Vec3::from_array(FRAGMENT_COLORS[spell]);
        let hot = ease((t - 0.32) / 0.34) * (1. - ease((t - 0.69) / 0.23));
        let seed = i as f32 * 2.4 + if f.reduced { 0. } else { 4.1 * t };
        let split = if f.reduced {
            0.045
        } else {
            0.057 + 0.29 * (1. - load) + 0.62 * (1. - intact)
        };
        let tip = skin.tip + (f.eye - skin.tip).normalize_or_zero() * 0.17;
        f.glow(tip, 0.62 + 1.34 * hot, tint.to_array(), 0.37 + 0.56 * hot);
        for j in 0..if f.low { 4 } else { 10 } {
            let a = seed + 2.39996 * j as f32;
            let r = 0.74 + split * 0.83;
            let p = center + Vec3::new(a.sin() * r, (a * 1.13).cos() * 1.04, a.cos() * r);
            f.mote(p, 0.059 + 0.036 * hot, tint.to_array(), 0.84 * intact);
        }
        out.push(CopyPose {
            skin,
            tint,
            hot,
            split,
            seed,
            city: false,
        });
    }
    Ok(())
}
