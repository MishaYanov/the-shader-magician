use super::*;
use renderer::vulkan::Light;
use std::f32::consts::TAU;

fn ring(f: &mut Frame, p: Vec3, r: f32, color: [f32; 3], a: f32) {
    for i in 0..if f.low { 16 } else { 32 } {
        let q = TAU * i as f32 / if f.low { 16. } else { 32. };
        f.glow(
            p + Vec3::new(r * q.cos(), 0.025, r * q.sin()),
            0.065 + r * 0.18,
            color,
            a,
        )
    }
}
fn steps(f: &mut Frame, map: usize, prints: &[Print]) {
    for step in prints.iter().rev().take(3) {
        let u = f.t - step.stamp;
        let p = step.p;
        let ground = step.kind & 7;
        let pace = (step.kind >> 3) & 3;
        if map == 5 && p.x > -5. && p.x < 33. {
            ring(
                f,
                Vec3::new(p.x, 0., p.z),
                0.23 + u * 1.12,
                COLORS[5],
                0.48 * (1. - u),
            );
            continue;
        }
        let c = match ground {
            0 => [0.57, 0.63, 0.32],
            1 => [0.7, 0.48, 0.28],
            4 => [0.59, 0.41, 0.26],
            _ if map == 2 => [0.64, 0.78, 0.95],
            _ => [0.67, 0.63, 0.54],
        };
        let power = [0.26, 0.52, 0.87, 1.][pace as usize];
        let dust = if matches!(ground, 2 | 3 | 4) {
            0.14
        } else {
            0.34
        };
        f.mist(
            p + Vec3::Y * (0.04 + u * 0.22),
            0.31 + u * power,
            c,
            dust * power * (1. - u).powi(2),
        );
        if u < 0.47 {
            for i in 0..if f.low { 3 } else { 7 } {
                let a = step.stamp * 3. + i as f32 * 2.4;
                let offset = Vec3::new(a.sin(), (0.47 - u) * 2.6, a.cos()) * u * power;
                f.mote(
                    p + offset + Vec3::Y * 0.036,
                    0.026 + power * 0.014,
                    c,
                    (1. - u * 2.) * power,
                );
            }
        }
    }
}

fn city(scene: &Scene, f: &mut Frame, lights: &mut Vec<Light>) {
    let t = if f.reduced { 0. } else { f.t };
    for i in 0..9 {
        let key = if i < 6 {
            format!("city-fire-{i}")
        } else {
            format!("city-jet-{}", i - 6)
        };
        let Some(p) = point(scene, &key) else {
            continue;
        };
        let still = f.get("city.solved") == 1 && f.get("journey.complete") == 0;
        let fading = i < 6 && f.get("city.solved") == 0 && f.get("city.old") == i + 1;
        let c = if i < 6 {
            [1., 0.41, 0.054]
        } else {
            [1., 0.14, 0.02]
        };
        spells::light(
            lights,
            f.eye,
            p + Vec3::Y * 1.7,
            c,
            if fading {
                2.4
            } else if i < 6 {
                6.5
            } else {
                6.2
            },
            4.2,
        );
        if i < 6 {
            let strength = if fading {
                0.47 + 0.11 * (t * 14.).cos()
            } else {
                0.83
            };
            f.glow(p + Vec3::Y * 2.08, 4.6, c, strength);
            f.glow(p + Vec3::Y * 2.11, 1.46, [1., 0.78, 0.19], strength);
        }
        if still {
            continue;
        }
        for k in 0..if f.low { 4 } else { 9 } {
            let seed = (i * 9 + k) as f32 * 2.399;
            let u = (seed + t * (0.36 + 0.09 * seed.cos())).fract();
            let r = if i < 6 { 0.48 } else { 1.5 };
            let off = Vec3::new(
                seed.cos() * r + u * 0.44,
                if fading {
                    1.83 - 1.48 * u
                } else {
                    0.8 + u * 2.24
                },
                seed.sin() * 0.39 + 0.15 * (seed + t).sin(),
            );
            f.mote(p + off, 0.095 * (1. - 0.62 * u), c, 0.92 * (1. - u * u));
        }
    }
    if let Some(p) = point(scene, "city-shot") {
        let fire = f.get("city.cast") > 16;
        let heat = if fire { COLORS[6] } else { COLORS[5] };
        spells::light(lights, f.eye, p, heat, 5., 3.2);
        if !f.reduced {
            let start = Vec3::new(
                f.get("city.fromx") as f32 / 1000.,
                1.,
                f.get("city.fromz") as f32 / 1000.,
            );
            let count = if f.low { 7 } else { 16 };
            for k in 0..count {
                let u = k as f32 / count as f32;
                let a = u * TAU * 1.8 + t * 10.;
                let q = p.lerp(start, 0.42 * u) + Vec3::new(a.cos(), 0.65, a.sin()) * 0.28 * u;
                f.mote(q, 0.26 * (1. - 0.75 * u), heat, 0.97 * (1. - u));
            }
        }
        for i in 0..6 {
            let a = t * 7. + i as f32;
            f.mote(
                p + Vec3::new(a.cos(), 0., a.sin()) * 0.19,
                0.11,
                if fire {
                    [1., 0.61, 0.12]
                } else {
                    [0.56, 1., 1.]
                },
                0.88,
            );
        }
    } else if !f.reduced && (30..=48).contains(&f.get("city.cast")) {
        let u = (48 - f.get("city.cast")) as f32 / 19.;
        let p = Vec3::new(
            f.get("city.tox") as f32 / 1000.,
            1.,
            f.get("city.toz") as f32 / 1000.,
        );
        spells::light(lights, f.eye, p, COLORS[6], 6. * (1. - u), 3.5);
        for k in 0..if f.low { 10 } else { 22 } {
            let a = k as f32 * 2.4;
            let radius = (0.38 + 1.25 * u.sqrt()) * (0.9 + 0.14 * (a * 4.).cos());
            let q = p + Vec3::new(a.cos() * radius, u * (1. - u) * 3., a.sin() * radius);
            f.mote(
                q,
                0.21 * (1. - 0.6 * u),
                [1., 0.24 + 0.44 * (1. - u), 0.05],
                1. - u,
            );
        }
    }
}
fn lake(f: &mut Frame) {
    let t = if f.reduced { 0. } else { f.t };
    for i in 0..if f.low { 6 } else { 14 } {
        let seed = i as f32 * 2.4;
        let x = 16. + seed.cos() * 19.;
        let z = if i % 2 == 0 { -15.5 } else { 4.6 };
        f.mist(
            Vec3::new(x + (seed + t * 0.12).sin(), 0.21, z + seed.cos() * 1.7),
            5.7,
            [0.46, 0.7, 0.85],
            0.15,
        );
    }
    let bells = f.get("lake.bells").clamp(0, 3) as usize;
    if let Some(p) = super::super::lake::BELLS.get(bells) {
        let u = (t * 0.65).fract();
        ring(
            f,
            Vec3::new(p.x, 0., p.z),
            0.45 + u * 1.3,
            COLORS[5],
            (1. - u) * 0.48,
        );
    }
}
pub(super) fn draw(
    scene: &Scene,
    f: &mut Frame,
    map: usize,
    wave: Option<(f32, Vec3)>,
    prints: &[Print],
    lights: &mut Vec<Light>,
) {
    if map != 6
        && let Some((start, p)) = wave
    {
        let u = (f.t - start) / 2.45;
        if (0. ..1.).contains(&u) {
            let c = COLORS[map];
            spells::light(lights, f.eye, p + Vec3::Y * 1.4, c, 2.8 * (1. - u), 5.);
            if !f.reduced {
                let n = if f.low { 22 } else { 48 };
                for i in 0..n {
                    let angle = i as f32 * TAU / n as f32;
                    let radius = (0.4 + 10. * u) * (1. + 0.06 * (angle * 5.).cos());
                    let offset = if map == 4 {
                        Vec3::new(radius * angle.cos(), radius * angle.sin(), 0.6)
                    } else {
                        Vec3::new(
                            radius * angle.cos(),
                            0.3 + u * (1.9 + 0.6 * (angle * 3.).sin()),
                            radius * angle.sin(),
                        )
                    };
                    let p = p + offset;
                    f.glow(p, 0.33, c, 0.76 * (1. - u))
                }
            }
        }
    }
    if !f.reduced {
        steps(f, map, prints)
    }
    let t = if f.reduced { 0. } else { f.t };
    match map {
        5 => lake(f),
        6 => city(scene, f, lights),
        4 => {
            let p = Vec3::new(
                f.get("cav.x") as f32 / 1000.,
                f.get("cav.y") as f32 / 1000. + 1.,
                0.,
            );
            let color = if f.get("cav.vx").abs() > 5800 {
                COLORS[4]
            } else {
                COLORS[5]
            };
            spells::light(lights, f.eye, p + Vec3::Z, color, 1.2, 3.6);
            for i in 0..24 {
                let a = i as f32 * 2.4;
                let u = (t * 0.38 + a).fract();
                let x = (p.x / 12.).floor() * 12. + (i % 12) as f32 * 2. - 6.;
                let fade = (1. - ((x - p.x) / 6.).abs()).clamp(0., 1.);
                f.mote(
                    Vec3::new(x + u * 0.35, 6. - u * 7., -1.6 - a.cos()),
                    0.055,
                    color,
                    fade * 0.71 * (u * 3.14).sin(),
                );
            }
        }
        3 => {
            if let Some(p) = point(scene, "chapel-offering") {
                spells::light(lights, f.eye, p + Vec3::Y * 0.32, COLORS[3], 2., 4.);
            }
        }
        2 => {
            if !f.reduced {
                for i in 0..16 {
                    let a = i as f32 * 2.4;
                    let u = (a + t * 0.23).fract();
                    f.mote(
                        f.eye + Vec3::new((u - 0.5) * 20., a.sin() * 4. - u * 1.6, 8. * a.cos()),
                        0.034,
                        [0.66, 0.84, 1.],
                        0.51 * (u * 3.14).sin(),
                    );
                }
            }
        }
        1 => {
            for i in 0..4 {
                let origin = Vec3::new(-7.8, 0., -41.5) + Vec3::new(i as f32 * 1.35 - 2., 0., 3.);
                for j in 0..7 {
                    let y = j as f32 * 1.14;
                    f.mist(
                        origin + Vec3::new(y * 0.38, y + 0.6, 0.),
                        1.5 + y * 0.16,
                        [1., 0.87, 0.55],
                        0.047,
                    );
                }
            }
        }
        _ => {}
    }
}
