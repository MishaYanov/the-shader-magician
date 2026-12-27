use engine_core::{
    animation::{
        AnimationPose, MotionMode, animated_bounds, blend_poses, global_pose, mesh_local_palette,
        sample_local,
    },
    camera::Camera,
};
use runtime::{EntityKey, scene::Scene};
use std::collections::BTreeMap;
fn ease(u: f32) -> f32 {
    let x = u.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
pub(crate) const PAIRS: [(f32, bool); 11] = [
    (3., true),
    (6., false),
    (13., false),
    (16., true),
    (23., true),
    (26., false),
    (33., false),
    (36., true),
    (43., true),
    (46., false),
    (54., true),
];
pub(crate) const BEATS: [f32; 6] = [10., 20., 30., 40., 50., 59.];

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
    let meet = ease((t - 55.) / 4.);
    let drift = (travel * 0.86).sin() * (1. - meet);
    if upper {
        [
            201. + 0.61 * drift - 0.44 * meet,
            3.47 - 3.3 * meet,
            -1.5 + 0.94 * meet,
        ]
    } else {
        [197. - 0.39 * drift + 2.44 * meet, 0.17, 1.5 - 0.94 * meet]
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
    for t in [59., 60., 60.5] {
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
    let merge = ease((t - 55.) / 4.);
    let success = get("heart.success") as f32 / 1100.;
    let [yaw_shake, pitch_shake, dolly_shake] =
        recoil(phase, get("heart.success"), get("heart.land"), cut, reduced);
    if phase == 3 {
        let motion = if reduced { 0. } else { 1. - merge };
        let dolly = if reduced { 0. } else { 1. - ease(t / 1.85) };
        let slide = (std::f32::consts::PI * get("heart.slide") as f32 / 900.).sin();
        let stumble = get("heart.stumble") as f32 / 550.;
        let approach = BEATS
            .into_iter()
            .map(|beat| ease((t - beat + 1.3) / 1.3) * (1. - ease((t - beat - 0.4) / 1.05)))
            .fold(0f32, f32::max);
        let impact = success.powi(3) * ((1. - success) * 27.).sin();
        let kick = cast * cast * 0.115 + impact * 0.16;
        let sway = motion * (travel * 0.34).sin();
        let z = 11.45 + dolly_shake + 2.3 * dolly - 6.65 * merge + 0.24 * sway
            - motion * (1.02 * approach + 0.29 * slide + kick);
        let x = 1.55 * sway + 0.7 * dolly + 1.31 * merge;
        let y = 4.55 + 1.75 * dolly + 0.21 * sway - 2.98 * merge
            + motion
                * (0.16 * stumble * (stumble * 12.).sin() - 0.21 * slide + 0.075 * impact
                    - 0.45 * approach);
        let aim = 3.37 - 2.03 * merge
            + motion * (get("heart.lower").max(0) as f32 * 0.00009 - 0.1 * slide);
        camera.position = [200. + x, y, z];
        camera.yaw = -x.atan2(z);
        camera.pitch = -(y - aim).atan2(z.hypot(x));
    }
    camera.yaw += yaw_shake;
    camera.pitch += pitch_shake;
    for name in [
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
                tr.position = [200. - (travel * 5.6).rem_euclid(6.), y, z];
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
            "ancient-crown" => tr.rotation[2] = 0.018 * (cut * 2.).sin(),
            "glow" if phase == 3 => {
                let [x, y, z] = runner(t, travel, true);
                let lift = get("heart.upper").max(0) as f32 * 0.001;
                let share = (1. - ease(((t - 30.).abs() - 0.75) / 1.6)).max(ease((t - 54.) / 2.));
                let p = [x + 0.98, y + 1.65 + lift + 0.14 * (travel * 3.2).sin(), z];
                tr.position = [
                    p[0] + (200. - p[0]) * share,
                    p[1] + (2.75 - 1.4 * merge - p[1]) * share,
                    p[2] * (1. - share),
                ];
                tr.rotation = [
                    0.13 * (travel * 1.7).cos(),
                    travel * 1.9,
                    0.18 * (travel * 1.6).sin(),
                ];
                tr.scale = [0.42 + 0.04 * (travel * 4.2).sin() + 0.26 * share + 0.17 * cast; 3];
            }
            "prism" if phase == 3 && (15. ..27.).contains(&t) => {
                let release = if get("heart.done") >= 2 {
                    ease(1. - success)
                } else {
                    0.
                };
                let arc = (release * std::f32::consts::PI).sin();
                tr.position = [
                    202.6 - 2.6 * release,
                    2.22 + 0.52 * release + 0.48 * arc + 0.085 * (travel * 3.).sin(),
                    -0.35,
                ];
                tr.rotation = [
                    0.14 * (travel * 1.9).sin(),
                    travel * 1.42,
                    0.17 * (travel * 1.4).cos(),
                ];
                tr.scale = [(0.61 + 0.042 * (travel * 4.9).sin() + 0.13 * cast)
                    * (1. - ease((t - 25.8) / 1.2)); 3];
            }
            "clamp" | "barrier" if phase == 3 && tr.position[1] > -20. => {
                tr.position = [200., 2.75 + 0.065 * (travel * 4.).sin(), 0.];
                tr.rotation = [0., 0.17 * (travel * 2.).sin(), 0.];
                tr.scale = [if name == "barrier" { 0.65 } else { 0.9 }; 3];
            }
            "fire" if phase == 3 && tr.position[1] > -20. => {
                let reflect = t < 45.;
                let start = if reflect { 40. } else { 50. };
                let sent = get("heart.done") >= if reflect { 4 } else { 5 };
                let u = if sent {
                    ease(1. - success)
                } else {
                    ease((start - t) / 2.)
                };
                let [x, y, z] = runner(t, travel, reflect || !sent);
                tr.position = [200. + u * (x - 200. + 0.58), 2.75 + u * (y - 1.26), z * u];
                tr.rotation = [travel * 2., travel * 3., 0.];
                tr.scale = [(0.74 + success * 0.7) * (1. - ease(t - start - 2.)).max(0.005); 3];
            }
            "bridge" if phase == 3 && tr.position[1] > -20. => {
                let lift = if t < 30. {
                    ease(1. - success)
                } else {
                    ease((t - 53.) / 2.)
                };
                tr.position = [200., -0.19 + 1.67 * lift * (1. - merge), 0.];
                tr.scale = [1., (1. - merge) * 0.75 + 0.1, 0.5];
            }
            "gap-0" | "gap-1" | "arch-0" | "arch-1" if phase == 3 => {
                let upper = name.ends_with('1');
                let [x, y, z] = runner(t, travel, upper);
                let is_arch = name.starts_with("arch");
                let arrival = PAIRS.iter().enumerate().find_map(|(i, &(at, jump))| {
                    let dt = at - t;
                    let leap = jump ^ (upper && i >= 2);
                    (leap != is_arch && (-0.8..=2.15).contains(&dt)).then_some(dt)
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
                let close = ease((t - 56.) / 3.);
                if phase == 3 {
                    tr.scale = [if upper { 1.22 - 0.22 * merge } else { 1. }; 3];
                    tr.position = runner(t, travel, upper);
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
                let mut local =
                    sample(16, (travel * 1.95 + if upper { 0.34 } else { 0. }).fract())?;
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
                    // Mask at the chest. Overlaying the entire Reunion clip
                    // would pin both knees and stop the approach animation.
                    for (index, node) in asset.nodes.iter().enumerate() {
                        let mut joint = Some(node);
                        while let Some(bone) = joint {
                            if bone.name.as_deref() == Some("Chest") {
                                local[index] = greeting[index].clone();
                                break;
                            }
                            joint = bone.parent.map(|i| &asset.nodes[i as usize]);
                        }
                    }
                    (18, 0., 0.)
                } else if phase == 4 {
                    local = sample(7, (cut * 0.38).fract())?;
                    (18, 1., 1.)
                } else if close > 0. {
                    (18, close, ease(close * 3.))
                } else if stance < 0 {
                    let p = if upper {
                        ((t + 0.45)
                            - PAIRS
                                .map(|(at, _)| at)
                                .into_iter()
                                .find(|at| (t - at).abs() < 0.46)
                                .unwrap_or(t))
                            / 0.9
                    } else {
                        1. - get("heart.slide") as f32 / 900.
                    };
                    (21, p, ease(p * 8.) * ease((1. - p) * 8.))
                } else if stance > 0 {
                    // Carry takeoff through the apex into a distinct landing.
                    let progress = if !upper {
                        1. - get("heart.jump") as f32 / 900.
                    } else if (23.5..25.5).contains(&t) {
                        0.48
                    } else {
                        let center = PAIRS
                            .map(|(at, _)| at)
                            .into_iter()
                            .find(|at| (t - at).abs() <= 0.46)
                            .unwrap_or(t);
                        0.5 + (t - center) / 0.9
                    };
                    (15, progress, ease(stance as f32 / 350.))
                } else if upper && shader > 0 {
                    let p = spell_phase(t, travel);
                    (
                        [16, 3, 27, 25, 12, 28, 23, 8][shader],
                        p,
                        0.84 * (std::f32::consts::PI * p).sin(),
                    )
                } else {
                    let p = 1. - get("heart.cast") as f32 / 350.;
                    (14, p, (3.14159 * p).sin().max(0.))
                };
                if weight > 0. {
                    local = blend_poses(&local, &sample(clip, p)?, weight)?;
                }
                // Let the two staves contract into the shared light before
                // turning to face one another. Leave the outstretched hands clear.
                if phase == 3 && close > 0. {
                    if let Some(i) = asset
                        .nodes
                        .iter()
                        .position(|n| n.name.as_deref() == Some("Staff.R"))
                    {
                        let factor = 1. - 0.998 * ease((t - 56.) / 1.32);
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
    Ok(())
}
