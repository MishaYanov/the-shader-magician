//! Spend the existing local-light slots on the space the player occupies.
//! The regular scene light pass restores the authored grove at phase 5.
use super::{
    Frame,
    duet::{HANDOFFS, SPELLS},
    ease, mix,
};
use crate::scene_rendering::heart::runner;
use glam::Vec3;
use renderer::vulkan::Light;

const DAWN: [f32; 3] = [1., 0.52, 0.14];
const NULL: [f32; 3] = [0.38, 0.14, 1.];
const ICE: [f32; 3] = [0.055, 0.64, 1.];

fn pool(lights: &mut Vec<Light>, position: [f32; 3], color: [f32; 3], intensity: f32, range: f32) {
    if lights.len() < 16 && intensity > 0.01 {
        lights.push(Light::Point {
            position,
            color,
            intensity,
            range,
        });
    }
}

pub(in crate::scene_rendering) fn light(f: &Frame<'_>, lights: &mut Vec<Light>) -> bool {
    let phase = f.get("heart.phase");
    if !(0..=4).contains(&phase) {
        return false;
    }
    lights.retain(|l| !matches!(l, Light::Point { .. }));
    let t = f.get("heart.ms") as f32 * 0.001;
    if phase == 3 {
        let travel = f.get("heart.travel") as f32 * 0.001;
        let merge = ease((t - 42.) / 4.);
        let upper = Vec3::from_array(runner(t, travel, true));
        let lower = Vec3::from_array(runner(t, travel, false));
        let color = SPELLS[(f.get("heart.shader").clamp(1, 7) - 1) as usize];
        let done = f.get("heart.done").clamp(1, 3) as usize;
        let success = f.get("heart.success") as f32;
        // The returning wave hits both paths 350 ms after the accepted input.
        let pulse = if f.reduced {
            0.
        } else {
            ease((1100. - success) / 350.) * ease(success / 750.)
        };
        let heart = mix(HANDOFFS[done - 1], DAWN, merge);
        for (origin, base) in [(upper, color), (lower, NULL)] {
            pool(
                lights,
                (origin + Vec3::new(0.69, 1.23, 0.85)).into(),
                mix(base, heart, pulse.max(merge)),
                (0.72 + 1.15 * pulse) * (1. - 0.88 * merge),
                4.9,
            );
        }
        for side in [-1., 1.] {
            pool(
                lights,
                [200. + side * 2.7, 2.75 - 1.4 * merge, 0.],
                heart,
                6. * pulse * (1. - 0.72 * merge) + 0.35 * merge,
                7.6,
            );
        }
        pool(
            lights,
            [200., 2.75 - 1.4 * merge, 0.7],
            mix(ICE, heart, pulse.max(merge)),
            1.8 - 1.66 * merge,
            5.2,
        );
    } else if phase == 2 {
        let cut = f.get("heart.cut") as f32 / 60.;
        let approach = f.get("heart.approach");
        let lift = crate::scene_rendering::heart::reach(cut, approach, f.get("heart.raise"));
        let extra = f.get("heart.extra") as f32 / 20. * (1. - approach as f32 / 120.).clamp(0., 1.);
        let z = -74. + approach as f32 / 36. + extra;
        pool(lights, [-1.78, 18.7, z + 1.15], ICE, 2.6 + lift * 2., 4.1);
        pool(lights, [0.78, 17.7, z - 1.23], NULL, 5. + lift * 2.1, 4.3);
        pool(
            lights,
            [1.49, 17.1, -68.6],
            mix(ICE, DAWN, lift),
            2.4 + lift * 4.,
            5.8,
        );
    } else if phase == 4 {
        let release = if phase == 4 {
            ease(f.get("heart.cut") as f32 / 90.)
        } else {
            0.
        };
        pool(
            lights,
            [0., 18.3, -68.6],
            mix(ICE, DAWN, release),
            3.2 + 5. * release,
            7.5,
        );
        pool(lights, [-3., 19., -70.], mix(NULL, DAWN, release), 8., 7.);
    } else {
        // Halfway between the capstones in tools/heart_procession.py and the
        // central path. Light the carved face that looks back at the player.
        for (i, color) in SPELLS.into_iter().enumerate() {
            let d = 10. + 8. * i as f32;
            let side = if i % 2 == 0 { -1. } else { 1. };
            let rise = [3.6, 4.8, 3.5, 3.7, 3.8, 3.8, 5.][i];
            let proximity = ease((24. - (d + f.eye.z).abs()) / 17.);
            pool(
                lights,
                [side * 6.85, d * 0.25 + rise, -d + 2.5],
                color,
                1.6 + 4.1 * proximity,
                8.8,
            );
        }
        let heat = if phase == 1 && !f.reduced {
            ease((t - 4.) / 16.) * ease((24. - t) / 2.)
        } else {
            0.
        };
        let d = (3.5 - f.eye.z).clamp(0., 64.);
        pool(
            lights,
            [f.eye.x, d * 0.25 + 1.55, -d],
            mix(ICE, DAWN, heat),
            3.6 + heat * 2.,
            5.6,
        );
        for side in [-1., 1.] {
            pool(
                lights,
                [side * 3.5, 18., -65.],
                mix(NULL, DAWN, heat),
                6.,
                8.,
            );
            let n = ((-f.eye.z / 8.).floor() * 8.).clamp(0., 56.);
            for z in [n, n + 8.] {
                pool(
                    lights,
                    [side * 4.48, z * 0.25 + 1.43, -z],
                    if side > 0. { DAWN } else { ICE },
                    4.5 * ease((8. - (z + f.eye.z).abs()) / 5.),
                    6.5,
                );
            }
        }
        let shot = f.get("heart.shot");
        if phase == 1 && shot > 0 && !f.reduced {
            let d = 64. * t / 24. + 1. + (300 - shot) as f32 * 0.018;
            pool(
                lights,
                [(f.get("heart.lane") - 1) as f32 * 3.25, 1.44 + d * 0.25, -d],
                [1., 0.14, 0.018],
                13. * ease(shot as f32 / 125.),
                5.,
            );
        }
    }
    true
}

#[test]
fn heart_lights_fit_with_sun_and_hand_back_the_grove() {
    use std::collections::BTreeMap;
    for phase in 0..=5 {
        let state = BTreeMap::from([
            ("heart.phase".to_string(), phase),
            ("heart.shot".to_string(), 250),
            ("heart.success".to_string(), 750),
        ]);
        let mut out = Vec::new();
        let f = Frame {
            out: &mut out,
            state: &state,
            eye: Vec3::ZERO,
            vp: glam::Mat4::IDENTITY,
            t: 0.,
            low: false,
            reduced: false,
            wave: 0.,
            limit: 0,
        };
        let mut lights = vec![];
        assert_eq!(light(&f, &mut lights), phase < 5);
        assert!(lights.len() <= 15);
        assert_eq!(lights.is_empty(), phase == 5);
    }
}
