//! An Ignis cast leaves its previous footsteps burning in order. Once the
//! copy finishes the walk, only the marked direction can take damage.
use super::*;
use engine_core::animation::blend_poses;
use std::f32::consts::{PI, TAU};

const CINDER: Vec3 = Vec3::new(1., 0.126, 0.012);
const FLAME: [f32; 3] = [1., 0.23, 0.024];
const GOLD: [f32; 3] = [1., 0.72, 0.18];

fn trace(scene: &Scene, f: &mut Frame<'_>, elapsed: i32) -> (Vec3, f32) {
    let first = f.get("city.first");
    let sample = |j: i32| point(scene, &format!("city-print-{}", (first + j).rem_euclid(12)));
    let mut distance = 0.;
    let mut facing = Vec3::ZERO;
    for j in 0..6 {
        let (Some(a), Some(b)) = (sample(j), sample(j + 1)) else {
            continue;
        };
        let delta = (b - a).with_y(0.);
        let u = ((elapsed - 6 * j) as f32 / 6.).clamp(0., 1.);
        distance += delta.length() * u;
        if u > 0. && delta.length_squared() > 0.0001 {
            facing = delta
        }
        if u <= 0. || f.reduced {
            continue;
        }
        let p = a.lerp(b, 0.5).with_y(0.13);
        let after = 1. - ease((elapsed - 6 * j) as f32 / 31.);
        f.glow(p, 0.88, FLAME, after * 0.66);
        f.mote(p + Vec3::Y * 0.15, 0.12, GOLD, after);
    }
    (facing, distance)
}
fn mark(f: &mut Frame<'_>, start: Vec3, end: Vec3, charge: f32) {
    // Fixed world-space warning and a contracting ring on the remembered cast.
    let delta = (end - start).with_y(0.);
    let dir = delta.normalize_or_zero();
    let r = (0.74 + 0.59 * (1. - charge)).min(delta.length());
    if r < 0.02 {
        return;
    }
    for j in 0..12 {
        let a = TAU * j as f32 / 12.;
        f.mote(
            end.with_y(0.24) + Vec3::new(a.cos(), 0., a.sin()) * r,
            0.14,
            GOLD,
            0.94,
        );
    }
    let count = ((delta.length() / 0.7) as i32).min(16);
    for j in 1..count {
        f.glow(
            start.with_y(0.28) + dir * (j as f32 * delta.length() / count as f32),
            0.47,
            FLAME,
            0.70,
        );
    }
}
// The bull reuses the projectile mesh in its Null trail. Match the live
// shot's transform too, so only the bolt that can hit the player changes.
pub(super) fn bolt<'a>(
    scene: &'a Scene,
    objects: &mut [RenderObject<'a>],
    f: &Frame<'_>,
) -> Result<(), String> {
    let state = f.get("city.bolt");
    if state == 0 {
        return Ok(());
    }
    let Some(entity) = scene
        .entity_by_key(&EntityKey::new("city-bolt")?)
        .and_then(|id| scene.get(id))
    else {
        return Ok(());
    };
    let x = f.get("city.shotx") as f32 * 0.001;
    let z = f.get("city.shotz") as f32 * 0.001;
    for object in objects {
        let tr = *object.transform();
        if (tr.model[12] - x).abs() > 0.04 || (tr.model[14] - z).abs() > 0.04 {
            continue;
        }
        let Some(part) = entity
            .model()
            .parts()
            .iter()
            .find(|p| std::ptr::eq(p.mesh(), object.mesh()))
        else {
            continue;
        };
        let base = Vec3::from_slice(&part.material().base_color_factor());
        let hot = base.max_element().sqrt();
        let color = if state == 2 {
            Vec3::new(0.08, 0.81, 1.).lerp(Vec3::ONE, hot * 0.57)
        } else {
            CINDER.lerp(Vec3::from_array(GOLD), hot)
        };
        let blank = RenderObject::new(part.mesh(), part.material(), tr);
        *object = std::mem::replace(object, blank)
            .with_tint((color / base.max(Vec3::splat(0.001))).extend(1.).to_array())
            .unlit();
    }
    Ok(())
}

pub(super) fn cast(
    scene: &Scene,
    rig: &AnimationAsset,
    out: &mut Vec<CopyPose>,
    f: &mut Frame<'_>,
) -> Result<(), String> {
    let player = Vec3::new(f.get("city.x") as f32, 0., f.get("city.z") as f32) * 0.001;
    let endpoint = Vec3::new(f.get("city.endx") as f32, 0., f.get("city.endz") as f32) * 0.001;
    let tick = f.get("city.tick") as f32;
    let shot = f.get("city.bolt");
    if shot != 0 {
        let bolt = Vec3::new(
            f.get("city.shotx") as f32 * 0.001,
            1.07,
            f.get("city.shotz") as f32 * 0.001,
        );
        f.glow(
            bolt,
            1.59,
            if shot == 1 { FLAME } else { [0.12, 0.97, 1.] },
            0.94,
        );
    }
    for i in 0..2 {
        if f.get("city.echo") & (1 << i) != 0 {
            continue;
        }
        let Some(foot) = point(scene, &format!("city-echo-{i}")) else {
            continue;
        };
        let foot = foot.with_y(0.06);
        let active = f.get("city.side") == i;
        let wind = if active { f.get("city.wind") } else { 0 };
        let burn = active && f.get("city.imprint") != 0;
        let tracing = burn && f.get("city.trace") > 0;
        let loading = wind > 0;
        let recoil = if active && shot != 0 {
            ease((f.get("city.cool") as f32 - 121.) / 19.)
        } else {
            0.
        };
        let charge = if loading {
            1. - wind as f32 / if burn { 54. } else { 66. }
        } else {
            recoil
        };
        let mut forward = if (loading && (burn || wind <= 18)) || recoil > 0. {
            endpoint - foot
        } else {
            player - foot
        };
        let mut stride = 0.;
        if burn && loading && f.get("city.first") >= 0 {
            let elapsed = 54 - wind;
            let (dir, distance) = trace(scene, f, elapsed);
            stride = distance;
            if tracing && dir.length_squared() > 0.0001 {
                forward = dir.lerp(
                    forward.normalize_or_zero() * dir.length(),
                    ease((elapsed as f32 - 28.) / 8.),
                );
            }
        }
        let mut local = magician::pose(rig, "Idle", (tick / 160. + i as f32 * 0.4).fract())?;
        if tracing && stride > 0. {
            let walk = magician::pose(rig, "Sprint", (stride / 2.34).fract())?;
            local = blend_poses(&local, &walk, ease(f.get("city.trace") as f32 / 7.))?;
        } else if active && f.get("city.footwork") != 0 {
            // The arcade copy faces the threat even while giving ground.
            // Drive the legs from resolved metres, reversing the walk on a retreat.
            let step = f.get("city.footwork") as f32;
            let metres = f.get("city.press") as f32 * 0.001;
            let phase = (metres * step.signum() * 0.56).rem_euclid(1.);
            let walk = magician::pose(rig, "Walk", phase)?;
            local = blend_poses(&local, &walk, ease(step.abs() / 45.))?;
        }
        if loading || recoil > 0. {
            let phase = if loading {
                0.57 * ease((charge - 0.35) / 0.65)
            } else {
                1. - 0.43 * recoil
            };
            let cast = magician::pose(rig, "IgnisSweep", phase)?;
            let blend = if loading {
                ease((charge - 0.48) * 2.4)
            } else {
                ease(recoil * 1.65)
            };
            local = blend_poses(&local, &cast, blend)?;
            if loading && wind <= 18 {
                mark(
                    f,
                    foot,
                    point(scene, "city-mark").unwrap_or(endpoint),
                    charge,
                )
            }
        }
        let angle = forward.x.atan2(forward.z);
        let rotation = Quat::from_rotation_y(angle);
        let skin = magician::skin(
            rig,
            &local,
            Mat4::from_scale_rotation_translation(Vec3::splat(1.50), rotation, foot),
        )?;
        let tip = skin.tip;
        let clock = if f.reduced { 0. } else { tick / 60. };
        let heat = 0.5 + 0.5 * (clock * 7.4 + i as f32).sin();
        let glow = if f.reduced { 0.40 } else { 0.51 + heat * 0.12 };
        f.glow(tip, 0.98 + 1.51 * charge, GOLD, glow + charge * 0.5);
        f.glow(foot + Vec3::Y * 1.5, 2.76, FLAME, 0.50);
        // Bright coals rise off the silhouette opposite the copied step.
        for j in 0..if f.low { 5 } else { 11 } {
            let seed = j as f32 * 2.39996;
            let u = (seed + clock * 1.41).fract();
            let plume = 0.35 + (seed * 0.98).fract() * 0.52;
            let back = if tracing { 0.67 + 1.71 * u } else { 0.37 };
            let p = foot
                + rotation
                    * Vec3::new(
                        seed.cos() * plume,
                        0.17 + u * 3.51,
                        seed.sin() * 0.41 - back,
                    );
            let strength = (PI * u).sin();
            if j % 3 == 0 {
                f.glow(p, 1.01, FLAME, strength * 0.49);
            }
            f.mote(
                p,
                0.053 + 0.11 * strength,
                if j % 2 == 0 { GOLD } else { FLAME },
                strength,
            );
        }
        out.push(CopyPose {
            skin,
            tint: CINDER.lerp(Vec3::new(1., 0.41, 0.04), charge),
            hot: charge,
            split: 0.,
            seed: 0.,
            city: true,
        });
    }
    Ok(())
}
