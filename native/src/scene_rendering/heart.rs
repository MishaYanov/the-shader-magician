use engine_core::{
    animation::{
        AnimationPose, MotionMode, animated_bounds, blend_poses, global_pose, mesh_local_palette,
        sample_local,
    },
    camera::Camera,
};
use runtime::{EntityKey, scene::Scene};
mod original;
pub(crate) use super::ambience::ascent::score as ascent_score;
pub(crate) use original::SPELLS;
pub(super) use original::identity;
use std::collections::BTreeMap;
fn ease(u: f32) -> f32 {
    let x = u.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
#[allow(dead_code)]
#[path = "../../../gameplay/areas/heart-of-creation/duet_score.rs"]
pub(crate) mod score;
pub(crate) const PAIRS: [(f32, bool); score::PAIRS.len()] = {
    let mut a = [(0., false); score::PAIRS.len()];
    let mut i = 0;
    while i < a.len() {
        a[i] = (score::PAIRS[i].0 as f32 / 1000., score::PAIRS[i].1);
        i += 1;
    }
    a
};
pub(crate) const BEATS: [f32; 3] = [
    score::BEATS[0] as f32 / 1000.,
    score::BEATS[1] as f32 / 1000.,
    score::BEATS[2] as f32 / 1000.,
];

// Track a missing length of deck in front of the camera. Stop the seam in
// place while the spell is held. On release this very slab travels underfoot.
fn deck(t: f32, travel: f32, restored: i32) -> (f32, f32) {
    let (distance, depth) = if t < 7. {
        ((7. - t) * 5.6, 0.)
    } else if t < 9.6 {
        (0., score::sink(t, false))
    } else if t < 14. {
        // Seven complete spans between the two demonstrations.
        ((14. - t) * (7. * 3.4 / 4.4), 0.)
    } else if t < 21. {
        (0., score::sink(t, restored >= 1))
    } else {
        (-(travel - 19.875) * 5.6, 0.)
    };
    ((distance + 1.7).rem_euclid(3.4) - 1.7, depth)
}

pub(super) fn causeway<'a>(
    scene: &'a Scene,
    objects: &mut Vec<renderer::vulkan::RenderObject<'a>>,
    values: &BTreeMap<String, i32>,
) {
    use glam::{Mat4, Quat, Vec3};
    use renderer::vulkan::{ModelPushConstants, RenderObject};
    let Some(item) = scene
        .entity_by_key(&EntityKey::new("heart-bridge").unwrap())
        .and_then(|id| scene.get(id))
    else {
        return;
    };
    let get = |k: &str| values.get(k).copied().unwrap_or_default();
    let t = get("heart.ms") as f32 * 0.001;
    let travel = get("heart.travel") as f32 * 0.001;
    let [x, y, z] = runner(t, travel, false);
    // Retries add travel time even while the lower platform is stopped.
    // Use the phase of this crossing, not the first possible crossing.
    let departure = get("heart.depart");
    let clock = if departure == 0 { travel } else { travel - departure as f32 * 0.001 + 19.875 };
    let (offset, depth) = deck(t, clock, get("heart.bridge"));
    let merge = ease((t - 42.) / 4.);
    for n in -5..=5 {
        let sink = if n == 1 { depth } else { 0. };
        let pose = Mat4::from_scale_rotation_translation(
            Vec3::new(1., 1., 1. - 0.48 * merge),
            Quat::from_rotation_z(sink * 0.17),
            Vec3::new(x + n as f32 * 3.4 + offset, y - 0.19 - sink * 6., z),
        );
        let tr = ModelPushConstants {
            model: pose.to_cols_array(),
            ..ModelPushConstants::identity()
        };
        let ink = if n == 1 { sink } else { 0. };
        let stone = Vec3::new(0.82 - 0.56 * ink, 0.87 + 0.23 * ink, 1. + 0.8 * ink);
        // The repaired joint passes a single wave back through the near
        // span. Measure in world space so the scrolling tiles cannot pop.
        let delta = (n as f32 * 3.4 + offset - 3.4).abs();
        let light = if get("heart.bridge") > 0 && (20.4..22.9).contains(&t) {
            let age = t - 20.4 - delta * 0.095;
            Vec3::new(0.24, 1.47, 1.88) * ease(age / 0.32) * ease((1.12 - age) / 0.80)
        } else if get("heart.erased") & score::FILM != 0 && (37.2..39.9).contains(&t) {
            let age = t - 37.2 - (n as f32 * 3.4 + offset).abs() * 0.10;
            Vec3::new(2.15, 0.64, 0.12) * ease(age / 0.2) * ease((1.1 - age) / 0.9)
        } else {
            Vec3::ZERO
        };
        for part in item.model().parts() {
            objects.push(
                RenderObject::new(part.mesh(), part.material(), tr)
                    .with_tint((stone + light).extend(1.).to_array()),
            );
        }
    }
}
#[test]
fn feet_stay_planted_until_the_span_is_back_even_after_a_failed_cast() {
    for (start,end) in [(7000,9470), (14000,21000)] {
        let x = runner(start as f32 / 1000., 0., false)[0];
        for ms in (start..=end).step_by(10) {
            let t = ms as f32 / 1000.;
            let travel = t + 2.73;
            assert!(score::brace(t) > 0.999);
            assert!((runner(t, travel, false)[0] - x).abs() < 0.001);
            assert!(deck(t, travel, (ms >= 19000) as i32).0.abs() < 0.001 || ms == 21000);
        }
    }
    assert_eq!(score::brace(21.3), 0.);
    assert_eq!(score::brace(9.8), 0.);
}

#[test]
fn the_returned_stroke_supports_the_runner() {
    for (t, bridge, expected) in [
        (8., 0, 1.),
        (9.6, 0, 0.),
        (16., 0, 1.),
        (19., 1, 1.),
        (21., 2, 0.),
        (22., 2, 0.),
    ] {
        assert!((deck(t, t, bridge).1 - expected).abs() < 0.001);
    }
    assert!(deck(20., 20., 1).1 < deck(19.8, 19.8, 1).1);
    assert_eq!(deck(20., 20., 0).1, 1.);
}
pub(crate) fn spell_phase(t: f32, travel: f32) -> f32 {
    BEATS
        .into_iter()
        .find_map(|beat| {
            let u = (t - beat + 1.) / 2.5;
            (0. ..=1.).contains(&u).then_some(u)
        })
        .unwrap_or_else(|| (travel / 2.8).fract())
}

// The HUD, actor, moving course and obstacle share one contact point.
// Separation is vertical so neither runner can hide behind the other's track.
pub(crate) fn runner(t: f32, travel: f32, upper: bool) -> [f32; 3] {
    let meet = ease((t - 42.) / 4.);
    let drift = (travel * 0.86).sin() * (1. - meet);
    if upper {
        [
            201. + 0.61 * drift - 0.44 * meet,
            3.47 - 3.3 * meet,
            -1.5 + 0.94 * meet,
        ]
    } else {
        [score::lower_x(t, travel, meet), 0.17, 1.5 - 0.94 * meet]
    }
}

#[test]
fn crossing_alignment() {
    for (t, _) in PAIRS {
        let a = runner(t, t, false);
        let b = runner(t, t, true);
        assert!((b[1] - a[1] - 3.3).abs() < 0.001);
        assert!(a[2] > b[2] && b[0] > a[0]);
    }
    for t in [46., 47., 48.] {
        let a = runner(t, t, false);
        let b = runner(t, t, true);
        assert!((b[1] - a[1]).abs() < 0.001 && (a[0] + b[0] - 400.).abs() < 0.001);
    }
}
// Return angular recoil (radians) and dolly (metres). Use simulation time,
// so pauses and variable render rates cannot add impulses to a single contact.
fn recoil(phase: i32, success_ms: i32, land_ms: i32, cut: f32, reduced: bool) -> [f32; 3] {
    if reduced {
        return [0.; 3];
    }
    let (age, duration, gain) = match phase {
        4 => (cut, 0.48, 1.21),
        3 if (1..=750).contains(&success_ms) => ((750 - success_ms) as f32 * 0.001, 0.36, 1.),
        3 if land_ms > 0 => ((210 - land_ms) as f32 * 0.001, 0.21, 0.37),
        _ => return [0.; 3],
    };
    let f = age / duration;
    if !(0. ..1.).contains(&f) {
        return [0.; 3];
    }
    let envelope = gain * (1. - f).powi(2);
    [
        0.016 * envelope * (f * 23.7).sin(),
        -0.032 * envelope * (f * 19.).cos(),
        0.59 * envelope * (f * 9.).cos(),
    ]
}

#[test]
fn recoil_is_contact_driven_and_accessible() {
    assert_eq!(recoil(3, 751, 0, 0., false), [0.; 3]);
    let hit = recoil(3, 750, 0, 0., false);
    assert!(hit[1].abs() > recoil(3, 0, 210, 0., false)[1].abs());
    assert!(hit[1].abs() < recoil(4, 1100, 0, 0., false)[1].abs());
    assert_eq!(recoil(3, 270, 0, 0., false), [0.; 3]);
    assert_eq!(recoil(4, 1100, 0, 0.5, false), [0.; 3]);
    for phase in [3, 4] {
        assert_eq!(recoil(phase, 750, 210, 0., true), [0.; 3]);
    }
}

// The derivative rises from 3.1 to 4.9 footfalls per second. Keep the lens,
// contact bob and sound on the simulation clock, including after a retry.
pub(crate) fn stride(ms: i32) -> f32 {
    let t = ms as f32 * 0.001;
    t * (3.1 + 0.0375 * t)
}

pub(super) fn lens(vp: glam::Mat4, values: &BTreeMap<String, i32>) -> glam::Mat4 {
    if values.get("heart.phase") != Some(&1) {
        return vp;
    }
    let t = values.get("heart.ms").copied().unwrap_or_default() as f32 * 0.001;
    let pull = (0.057 * ease(t / 1.2) + 0.114 * ease((t - 5.) / 15.)) * ease((23.95 - t) / 2.);
    glam::Mat4::from_scale(glam::Vec3::new(1. - pull, 1. - pull, 1.)) * vp
}

// Reunion returns to rest at its last key. Use its outstretched middle
// pose, keep the live footwork beneath it and answer a raised hand even
// if the visitor stops for a long look before crossing the glass.
pub(super) fn reach(cut: f32, approach: i32, raise: i32) -> f32 {
    let greeting = ease((cut - 0.22) / 0.69) * (1. - ease((cut - 1.13) / 0.88));
    let answer = ease((36 - raise) as f32 / 14.) * ease(raise as f32 / 16.);
    let crossing = ease((approach as f32 - 58.) / 53.);
    (0.7 * greeting).max(answer).max(crossing)
}

fn joining(done: i32, success_ms: i32) -> f32 {
    if done == 3 {
        ease((1100 - success_ms) as f32 / score::FLIGHT as f32)
    } else {
        0.
    }
}

pub(crate) fn join_offset(t: f32, done: i32, success_ms: i32, upper: bool) -> f32 {
    let joined = joining(done, success_ms);
    let distance = 0.285 * ease((t - 43.) / 2.) * (1. - joined);
    if upper { distance } else { -distance }
}
// The far figure offers a hand. Null's arm stays at rest until the
// player's stroke, even if they stay abreast for a long time.
fn hand_pose(done: i32, success: i32, upper: bool) -> f32 {
    let wait = if upper { 0.405 } else { 0. };
    wait + (0.53 - wait) * joining(done, success)
}

#[test]
fn the_hands_wait_for_a_real_click() {
    assert_eq!(hand_pose(2, 0, false), 0.);
    assert!(hand_pose(2, 0, true) > 0.4);
    assert_eq!(hand_pose(3, 1100, false), 0.);
    assert!(hand_pose(3, 925, false) > 0.2);
    assert_eq!(hand_pose(3, 750, false), hand_pose(3, 750, true));
    assert_eq!(join_offset(42., 2, 0, false), 0.);
    assert!(join_offset(46., 2, 0, true) > 0.27);
    assert_eq!(
        join_offset(46., 3, 1100, false),
        -join_offset(46., 2, 0, true)
    );
    assert_eq!(join_offset(47., 3, 750, true), 0.);
    assert_eq!(join_offset(47.9, 3, 0, false), 0.);
}

pub(super) fn stage(
    scene: &mut Scene,
    camera: &mut Camera,
    values: &BTreeMap<String, i32>,
    reduced: bool,
) -> Result<(), String> {
    let get = |k: &str| values.get(k).copied().unwrap_or_default();
    let phase = get("heart.phase");
    let t = get("heart.ms") as f32 * 0.001;
    let cut = get("heart.cut") as f32 / 60.;
    let travel = get("heart.travel") as f32 * 0.001;
    camera.yaw = 0.;
    camera.pitch = match phase {
        0 => 0.22,
        1 => 0.20 - 0.245 * ease((t - 21.) / 3.),
        2 => -0.045 - 0.11 * ease(get("heart.approach") as f32 / 120.),
        4 => -0.094,
        // Follow the first falling leaf down, then settle on both the oak and its pool.
        5 if reduced => -0.065,
        5 => 0.12 - 0.235 * ease((cut - 0.25) / 3.95) + 0.105 * ease((cut - 4.35) / 2.65),
        _ => 0.,
    };
    let progress = get("heart.approach") as f32 / 120.;
    let pace = ease(get("heart.pace") as f32 / 8.);
    let step = progress * 2.5 * std::f32::consts::TAU;
    if phase == 2 && !reduced {
        let near = ease((progress - 0.67) / 0.33);
        camera.position[0] += step.sin() * 0.048 * pace;
        camera.position[1] += (step * 2.).cos() * 0.029 * pace - 0.064 * near;
        camera.position[2] -= 0.28 * near;
        camera.pitch += 0.028 * near;
    }
    let cast = get("heart.cast") as f32 / 350.;
    let repair = get("heart.repair");
    let invoked = score::charge(true, get("heart.invoke"));
    let charge = score::charge(
        get("heart.offer") == 1 || get("heart.cast") > 0,
        get("heart.invoke"),
    );
    let energy = |exchange| {
        if (get("heart.done") > exchange && cast <= 0.) || (0 < repair && repair <= score::REPAIR) {
            1.
        } else {
            0.36 + 0.64 * charge
        }
    };
    let rebuilt = if repair > score::REPAIR {
        1.
    } else {
        ease(1. - repair as f32 / 600.)
    };
    if phase == 1 && !reduced {
        let kick = get("heart.shot") as f32 / 300.;
        let hit = get("heart.stumble") as f32 / 440.;
        let hop = get("heart.hop") as f32 / 350.;
        let lateral = (get("heart.lane") - get("heart.from")) as f32;
        // Carry the eye from the waiting platform into the first stride.
        camera.position[2] += 5.9 * (1. - ease(t / 1.3));
        let stride = stride(get("heart.ms")) * std::f32::consts::PI;
        let planted =
            (1. - (hop * std::f32::consts::PI).sin()) * ease(t / 0.7) * ease((24. - t) / 1.4);
        let drive = planted * (0.60 + 0.40 * ease(t / 19.));
        camera.position[0] += 0.044 * stride.sin() * drive;
        camera.position[1] += -0.025 * (t * 12.).sin() - 0.038 * (stride * 2.).cos() * drive;
        camera.pitch +=
            0.027 * kick * kick - 0.044 * hit * hit + 0.0038 * (2. * stride).sin() * drive;
        camera.yaw +=
            0.019 * lateral * (hop * std::f32::consts::PI).sin() + 0.021 * hit * (hit * 9.).sin();
    }
    let merge = ease((t - 42.) / 4.);
    let success = get("heart.success") as f32 / 1100.;
    let [yaw_shake, pitch_shake, dolly_shake] =
        recoil(phase, get("heart.success"), get("heart.land"), cut, reduced);
    if phase == 3 {
        let motion = if reduced { 0. } else { 1. - merge };
        // Reveal the restored upper magician first and pull back in time
        // to see the first gap. No time is taken from the input window.
        let dolly = if reduced { 0. } else { 1. - ease(t / 1.65) };
        let slide = (std::f32::consts::PI * get("heart.slide") as f32 / 900.).sin();
        let stumble = get("heart.stumble") as f32 / 550.;
        let approach = BEATS
            .into_iter()
            .map(|beat| ease((t - beat + 1.3) / 1.3) * (1. - ease((t - beat - 0.4) / 1.05)))
            .fold(0f32, f32::max);
        let impact = success.powi(3) * ((1. - success) * 27.).sin();
        let kick = cast * cast * 0.115 + impact * 0.16;
        let sway = motion * (travel * 0.34).sin();
        let after = if !reduced && get("heart.done") == 3 {
            ease((750. - get("heart.success") as f32) / 750.)
        } else {
            0.
        };
        let z = 11.45 - after * 0.85 + dolly_shake - 4.55 * dolly - 6.65 * merge + 0.24 * sway
            - motion * (1.02 * approach + 0.29 * slide + kick);
        let x = 1.55 * sway + 1.34 * dolly + 1.31 * merge;
        let y = 4.55 + 0.61 * dolly + 0.21 * sway - 2.98 * merge
            + motion
                * (0.16 * stumble * (stumble * 12.).sin() - 0.21 * slide + 0.075 * impact
                    - 0.45 * approach);
        let aim = 3.37 + 0.92 * dolly - 2.03 * merge
            + motion * (get("heart.lower").max(0) as f32 * 0.00009 - 0.1 * slide);
        camera.position = [200. + x, y, z];
        camera.yaw = -(x - dolly).atan2(z);
        camera.pitch = -(y - aim).atan2(z.hypot(x));
    }
    if phase >= 5 {
        let clock = get("painting.tick");
        let sec = if phase == 7 { clock as f32 / 60. } else { 0. };
        let drift = if reduced { 0. } else { ease(sec / 8.25) };
        let reveal = if phase == 5 {
            ease((cut - 4.6) / 1.9)
        } else {
            1.
        };
        if phase >= 6 {
            camera.position = [400. + 1.7 * drift, 2. + 0.72 * drift, 12. - 1.1 * drift];
            camera.pitch = -0.01 - 0.092 * drift;
            camera.yaw = -0.14 * drift;
        }
        super::animal_motion::homecoming(
            scene,
            if phase == 7 { clock } else { 0 },
            get("ending.mask"),
            reveal,
        )?;
    }
    camera.yaw += yaw_shake;
    camera.pitch += pitch_shake;
    let mut jewel = None;
    for name in [
        "silver-glass",
        "iris",
        "veil",
        "manacle",
        "reach-hand",
        "vault",
        "bridge",
        "fire",
        "clamp",
        "barrier",
        "mirror",
        "spindle",
        "lanterns",
        "wheel-null",
        "wheel-original",
        "leaf",
        "bird",
        "ripple",
        "ancient-crown",
        "glow",
        "prism",
        "gap-0",
        "gap-1",
        "arch-0",
        "arch-1",
        "null",
        "original",
        "reflection",
    ] {
        let Some(id) = scene.entity_by_key(&EntityKey::new(format!("heart-{name}"))?) else {
            continue;
        };
        let Some(model) = scene.get_mut(id) else {
            continue;
        };
        let tr = model.transform_mut();
        match name {
            "wheel-null" | "wheel-original" => {
                let upper = name == "wheel-original";
                let [_, y, z] = runner(t, travel, upper);
                tr.scale = [1., 1., 1. - 0.42 * merge];
                tr.position = if upper || phase != 3 {
                    [200. - (travel * 5.6).rem_euclid(6.), y, z]
                } else {
                    [0., -100., 0.]
                };
                tr.rotation = [0.; 3];
            }
            "vault" => {
                tr.position = [200., 0., 0.];
            }
            "spindle" => {
                tr.position = [200. - (travel * 1.16).rem_euclid(36.), 0., 0.];
                tr.rotation = [0.; 3];
            }
            "mirror" => {
                tr.position = [0., 22., -69.];
                tr.rotation[2] = if reduced {
                    0.
                } else {
                    -0.095 * (if phase == 2 { 24. + cut } else { t })
                };
            }
            "lanterns" => {
                tr.position[1] = if reduced {
                    0.
                } else {
                    0.085 * ((t + cut) * 2.1).sin()
                }
            }
            "leaf" if phase == 5 => {
                let u = ease((cut - 3.28) / 0.82);
                let spin = cut.min(4.1);
                tr.rotation = [
                    1.57 + (1. - u) * (0.73 * (spin * 3.2).sin() - 1.25),
                    spin * 1.51,
                    (1. - u) * (spin * 2.36).sin(),
                ];
                // The leaf floats on its back once the first ripple reaches it.
                tr.position[0] = tr.position[0] * (1. - u) + 401. * u;
                tr.position[1] = tr.position[1] * (1. - u) + 0.111 * u;
                tr.position[2] = tr.position[2] * (1. - u) + 4.5 * u;
            }
            "bird" => tr.rotation[2] = 0.29 * (cut * 16.).sin(),
            "ripple" => tr.scale = [0.01 + 0.65 * (cut - 4.1).max(0.); 3],
            "ancient-crown" => {
                let breeze = cut + get("painting.tick") as f32 / 60.;
                tr.rotation[2] = if reduced {
                    0.
                } else {
                    0.018 * (breeze * 2.).sin()
                };
            }
            "silver-glass" if phase == 2 || (phase == 1 && t > 18.) => {
                tr.position = [0., 16., -69.];
            }
            "reach-hand" if phase == 2 => {
                let hand = ease((progress - 0.32) / 0.63).max(
                    ease((36 - get("heart.raise")) as f32 / 14.)
                        * ease(get("heart.raise") as f32 / 16.),
                );
                let [x, y, z] = camera.position;
                tr.position = [
                    x - 0.34 + 0.258 * hand,
                    y - 0.68 + 0.446 * hand,
                    z - 0.49 - 0.22 * hand,
                ];
                tr.rotation = [-0.36 + 0.29 * hand, -0.33, -0.38 + 0.19 * hand];
                tr.scale = [0.785; 3];
            }
            "glow" if phase == 3 && t < 42. => {
                let [x, y, z] = runner(t, travel, true);
                tr.position = [
                    x + 0.9,
                    y + 1.62 + get("heart.upper").max(0) as f32 * 0.001,
                    z,
                ];
                tr.scale = [0.26 + 0.035 * (travel * 4.2).sin(); 3];
                tr.rotation = [0., travel * 1.9, 0.];
            }
            "manacle" if phase == 3 && t >= 14. && get("heart.erased") & score::CLAMP == 0 => {
                tr.position = [200., 2.75, 0.28];
                tr.scale = [ease((t - 14.) / 0.8).max(0.002); 3];
                tr.rotation = [0., 0.12 * (travel * 2.).sin(), 0.];
            }
            "prism" if phase == 3 && (14. ..25.).contains(&t) => {
                let release = if get("heart.erased") & score::CLAMP != 0 {
                    ease((750. - get("heart.success") as f32) / 720.).max(ease((t - 18.8) / 0.2))
                } else {
                    0.
                };
                let seated = get("heart.erased") & score::CLAMP != 0;
                tr.position = score::prism(get("heart.ms"), if seated { 1. } else { charge }, release);
                tr.rotation = [
                    0.12,
                    travel * 0.97 + release * 2.,
                    0.09 * (travel * 1.4).cos(),
                ];
                tr.scale = [(rebuilt * energy(0) * 0.72 * ease(t - 14.) * (1. - ease((t - 22.6) / 2.4)))
                    .max(0.002); 3];
            }
            "veil" if phase == 3 && t >= 30. && get("heart.erased") & score::FILM == 0 => {
                tr.position = [200., 2.75, 0.19];
                tr.rotation = [0., 0., travel * 0.12];
                tr.scale = [ease(t - 30.).max(0.002); 3];
            }
            "iris" if phase == 3 && t >= 29. => {
                let open = if get("heart.erased") & score::FILM != 0 {
                    ease((750. - get("heart.success") as f32) / 740.).max(ease(t - 36.))
                } else {
                    0.
                };
                let finish = if get("heart.done") == 3 {
                    ease((880. - get("heart.success") as f32) / 610.)
                } else {
                    0.
                };
                tr.position = [
                    200.,
                    2.75 - 1.72 * merge + 0.28 * finish,
                    -0.31 - merge * 0.78,
                ];
                tr.rotation = [0., 0., 0.27 * (t - 29.) + open * 1.4 + merge * 0.8];
                tr.scale = [((0.89 + open * 0.31 - merge * 0.85 + 1.31 * finish) * ease(t - 29.))
                    .max(0.002); 3];
            }
            "fire" if phase == 3 && (31. ..38.).contains(&t) => {
                let sent = get("heart.erased") & score::FILM != 0;
                let [x, y, z] = runner(t, travel, !sent);
                tr.position = score::flame(get("heart.ms"), charge, sent, [x + 0.65, y + 1.44, z]);
                tr.rotation = [travel * 2., travel * 3., 0.];
                tr.scale = [(rebuilt * energy(1) * (0.71 + 0.21 * success)
                    * ease((t - 31.) / 0.63)
                    * (1. - ease((t - 37.1) / 0.9)))
                .max(0.002); 3];
            }
            "clamp" | "barrier" | "bridge" | "veil" | "manacle" | "silver-glass" | "reach-hand"
            | "iris" => {
                tr.position = [0., -100., 0.];
            }
            "fire" | "prism" | "glow" if phase == 3 => tr.position = [0., -100., 0.],
            "gap-0" | "gap-1" | "arch-0" | "arch-1" if phase == 3 => {
                let upper = name.ends_with('1');
                let [x, y, z] = runner(t, travel, upper);
                let is_arch = name.starts_with("arch");
                let arrival = PAIRS.iter().find_map(|&(at, jump)| {
                    let dt = at - t;
                    (!upper && jump != is_arch && (-0.8..=2.15).contains(&dt)).then_some(dt)
                });
                if let Some(dt) = arrival {
                    let show = (ease((dt + 0.8) / 0.33) * ease((2.15 - dt) / 0.23)).max(0.002);
                    tr.position = [x + dt * 5.6, y, z];
                    tr.rotation = [0.; 3];
                    tr.scale = [show, show * (if upper { 1.17 } else { 1. }), show];
                } else {
                    tr.position = [0., -100., 0.];
                }
            }
            "null" | "original"
                if phase == 3
                    || (name == "null" && (phase == 2 || (phase == 1 && t >= 20.)))
                    || (name == "original" && phase == 4) =>
            {
                let upper = name == "original";
                let stance = get(if upper { "heart.upper" } else { "heart.lower" });
                let close = ease((t - 43.) / 3.);
                if phase == 3 {
                    tr.scale = [if upper { 1.22 - 0.22 * merge } else { 1. }; 3];
                    tr.position = runner(t, travel, upper);
                    tr.position[0] +=
                        join_offset(t, get("heart.done"), get("heart.success"), upper);
                    tr.position[1] += stance.max(0) as f32 * 0.001;
                    tr.rotation[0] = if upper {
                        0.
                    } else {
                        0.19 * get("heart.stumble") as f32 / 550.
                    };
                    tr.rotation[1] =
                        std::f32::consts::FRAC_PI_2 + close * if upper { -2.36 } else { 0.79 };
                } else {
                    tr.rotation = [0.; 3];
                    tr.scale = [1.; 3];
                }
                let Some(asset) = model.model().animation_asset().cloned() else {
                    continue;
                };
                let sample = |i: usize, p: f32| {
                    sample_local(
                        &asset,
                        i,
                        (asset.clips[i].duration_seconds * p.clamp(0., 1.)) as f64,
                    )
                };
                // Let the upper caster pull ahead of the runner after the first two crossings.
                let lead = if upper {
                    0.34 * ease((t - 6.45) / 1.12)
                } else {
                    0.
                };
                let mut local = sample(16, (travel * 1.95 + lead).fract())?;
                if phase == 3 && !upper {
                    let brake = score::brace(t);
                    if brake > 0. {
                        let idle = sample(7, (travel * 0.38).fract())?;
                        local = blend_poses(&local, &idle, brake)?;
                        // Hold the staff toward the missing link with both feet on
                        // the intact tile. The cast can still overlay this stance.
                        let ready = sample(14, 0.24 + (travel * 2.5).sin() * 0.024)?;
                        let brace = blend_poses(&local, &ready, 0.72 * brake)?;
                        original::overlay(&asset, &mut local, &brace);
                    }
                }
                let shader = get("heart.shader") as usize;
                let (clip, p, weight) = if phase == 1 {
                    local = sample(16, (t * 1.38).fract())?;
                    let shot = 1. - get("heart.shot") as f32 / 300.;
                    (14, shot, (std::f32::consts::PI * shot).sin().max(0.))
                } else if phase == 2 {
                    let distance = model.transform().position[2] + 74.;
                    let walk = sample(31, (distance * 0.75).rem_euclid(1.))?;
                    local = blend_poses(&sample(7, (cut * 0.38).fract())?, &walk, pace)?;
                    let lift = reach(cut, get("heart.approach"), get("heart.raise"));
                    let reach_pose = sample(18, 0.32 + 0.21 * lift + 0.033 * (cut * 3.7).sin())?;
                    let greeting = blend_poses(&local, &reach_pose, lift)?;
                    original::overlay(&asset, &mut local, &greeting);
                    (18, 0., 0.)
                } else if phase == 4 {
                    local = sample(7, (cut * 0.38).fract())?;
                    // Start at the actual open-hand contact pose. Lower
                    // the hand and return to breathing once time moves.
                    let release = ease((cut - 0.28) / 2.26);
                    (18, 0.53 + 0.47 * release, 1. - release * release)
                } else if close > 0. {
                    (
                        18,
                        hand_pose(get("heart.done"), get("heart.success"), upper && (get("heart.offer") == 1 || get("heart.done") == 3)) * close,
                        ease(close * 3.),
                    )
                } else if upper && (23. ..24.45).contains(&t) {
                    // The hover clip is a full-body pose, unlike the casts.
                    (28, (t - 23.) / 1.45, ease(stance.max(0) as f32 / 440.))
                } else if stance < 0 {
                    let p = 1. - get("heart.slide") as f32 / 900.;
                    (21, p, ease(p * 8.) * ease((1. - p) * 8.))
                } else if stance > 0 {
                    // Carry takeoff through the apex into a distinct landing.
                    let progress = 1. - get("heart.jump") as f32 / 900.;
                    (15, progress, ease(stance as f32 / 350.))
                } else if upper && shader > 0 {
                    let (held, weight) =
                        original::answer(t, get("heart.done"), get("heart.success"));
                    let p = match shader {
                        1 => (t - 0.07) / 2.08,
                        2 => (t - 7.) / 2.33,
                        3 => (t - 14.) / 1.69,
                        4 => (t - 28.45) / 2.55,
                        5 => (t - 26.) / 1.52,
                        6 => (t - 19.05) / 2.36,
                        7 => (t - 31.) / 1.7,
                        _ => 0.,
                    }
                    .clamp(0., 1.);
                    let phrase = if get("heart.offer") == 1 { 0.32 + invoked * 0.2 + 0.05 * (travel * 6.).sin() } else if weight > 0. { held } else { p };
                    let strength = if get("heart.offer") == 1 { 1. } else if weight > 0. {
                        weight
                    } else {
                        (std::f32::consts::PI * p).sin()
                    };
                    (
                        [16, 3, 27, 25, 12, 28, 23, 8][shader],
                        phrase,
                        strength.max(0.),
                    )
                } else {
                    let p = 1. - get("heart.cast") as f32 / 350.;
                    (14, p, (3.14159 * p).sin().max(0.))
                };
                if weight > 0. {
                    let gesture = blend_poses(&local, &sample(clip, p)?, weight)?;
                    if phase == 3 && stance == 0 {
                        original::overlay(&asset, &mut local, &gesture);
                    } else {
                        local = gesture;
                    }
                }
                if phase == 3 && upper && stance == 0 && close == 0. {
                    let (_, offer) = original::answer(t, get("heart.done"), get("heart.success"));
                    let watch = ease((t - 7.) / 0.76) * (1. - ease((t - 8.8) / 0.88));
                    let answer = ease((t - 19.) / 0.75) * (1. - ease((t - 20.8) / 0.82));
                    original::glance(&asset, &mut local, offer.max(watch).max(answer))?;
                }
                // Let the two staves contract into the shared light before
                // turning to face one another. Leave the outstretched hands clear.
                if phase == 3 && close > 0. {
                    if let Some(i) = asset
                        .nodes
                        .iter()
                        .position(|n| n.name.as_deref() == Some("Staff.R"))
                    {
                        let factor = 1. - 0.998 * ease((t - 43.) / 1.32);
                        local[i].scale = local[i].scale.map(|v| v * factor);
                    }
                }
                // Pin the book to a hovering world-up frame through jumps and slides.
                if let Some(i) = asset
                    .nodes
                    .iter()
                    .position(|n| n.name.as_deref() == Some("Book.L"))
                {
                    use glam::{Mat4, Vec3};
                    let globals = global_pose(&asset, &local)?;
                    let parent = asset.nodes[i]
                        .parent
                        .map_or(Mat4::IDENTITY, |p| globals[p as usize]);
                    let yaw = model.transform().rotation[1];
                    let anchor = Vec3::new(
                        if phase == 3 {
                            -0.79 + if upper { 1.72 * merge } else { 0. }
                        } else {
                            0.79
                        },
                        1.39 + 0.05 * (if phase == 3 { travel } else { cut + t } * 4.).sin(),
                        0.34,
                    );
                    let upright = Mat4::from_rotation_y(-yaw) * Mat4::from_translation(anchor);
                    let (scale, rotation, translation) =
                        (parent.inverse() * upright).to_scale_rotation_translation();
                    local[i].scale = scale.to_array();
                    local[i].rotation_xyzw = rotation.normalize().to_array();
                    local[i].translation = translation.to_array();
                }
                let globals = global_pose(&asset, &local)?;
                if phase == 3 && upper && t < 42. {
                    if let Some(index) = asset
                        .nodes
                        .iter()
                        .position(|node| node.name.as_deref() == Some("Cast"))
                    {
                        jewel = Some(
                            (model.transform().matrix() * globals[index])
                                .w_axis
                                .truncate()
                                .to_array(),
                        );
                    }
                }
                let mut palette = mesh_local_palette(&asset, &globals)?;
                let mesh_matrix = globals[asset.skin.mesh_node as usize];
                // Mirror the fully posed, double-sided skin in actor space. The
                // rig, root and world transform remain ordinary positive similarities.
                let mut placement = model.transform().matrix();
                if phase != 3 {
                    let mirror = glam::Mat4::from_scale(glam::Vec3::new(-1., 1., 1.));
                    let in_mesh = mesh_matrix.inverse() * mirror * mesh_matrix;
                    for m in &mut palette {
                        *m = in_mesh * *m;
                    }
                    placement *= mirror;
                }
                let bounds = animated_bounds(&asset, &globals, placement)?;
                let tick = if phase == 3 {
                    get("heart.travel") as u64
                } else {
                    (phase as u64) << 32 | (get("heart.cut") + get("heart.ms")) as u64
                };
                model.set_animation_pose(
                    &AnimationPose {
                        asset,
                        local,
                        globals,
                        palette,
                        bounds,
                        mesh_matrix,
                        elapsed_ticks: tick,
                        clip_index: 16,
                        mode: MotionMode::Walk,
                        revision: tick,
                    },
                    false,
                )?;
            }
            _ => (),
        }
    }
    // Attach the floating crest to the moving tip, including the slide.
    if let Some(point) = jewel
        && let Some(id) = scene.entity_by_key(&EntityKey::new("heart-glow")?)
        && let Some(glow) = scene.get_mut(id)
    {
        glow.transform_mut().position = point;
    }
    Ok(())
}
