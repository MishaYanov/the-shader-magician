//! World-anchored shafts of light and sky color. These use the same depth test
//! as the spell particles so the canopy, walls and silhouettes cut into them.
use super::{CITY, FOREST, Frame, GEODE, HEART, HILL, LAKE, RIDGE, VALLEY, ease, mix};
use glam::Vec3;

const HONEY: [f32; 3] = [1., 0.68, 0.26];
const ICE: [f32; 3] = [0.18, 0.8, 1.];
const PEARL: [f32; 3] = [0.64, 0.42, 1.];

fn shaft(f: &mut Frame<'_>, base: Vec3, direction: Vec3, color: [f32; 3], power: f32) {
    let distance = f.eye.distance(base);
    if !(1.55..32.).contains(&distance) {
        return;
    }
    let power = power * ease((distance - 1.55) / 3.) * ease((32. - distance) / 10.);
    let count = if f.low { 12 } else { 23 };
    for i in 0..count {
        let u = (i as f32 + 0.5) / count as f32;
        let p = base + direction * u;
        let a = 4. * u * (1. - u) * power;
        f.glow(
            p,
            2.75 - 1.18 * u,
            color,
            a * if f.low { 0.147 } else { 0.079 },
        );
        if !f.low {
            f.glow(p + Vec3::X * 0.78, 1.16 - 0.32 * u, color, 0.098 * a);
        }
    }
}

// Broad folds behind the skyline. Use a fixed set of positions on both
// settings so lowering the budget never shifts the landmarks.
fn veil(f: &mut Frame<'_>, origin: Vec3, tangent: Vec3, a: [f32; 3], b: [f32; 3], power: f32) {
    let n = if f.low { 24 } else { 48 };
    for i in 0..n {
        let u = (i as f32 + 0.5) / n as f32;
        let v = u * 11. + f.t * 0.058;
        let hump = (v.sin() + 0.4 * (v * 2.43).sin()) * 1.85;
        let p = origin + tangent * (u - 0.5) + Vec3::Y * hump;
        let strength = power * (4. * u * (1. - u)).powi(2) * (0.79 + 0.21 * (v * 3.4).cos());
        let c = mix(a, b, u);
        f.glow(p, 8., c, strength * if f.low { 0.38 } else { 0.215 });
        f.glow(
            p + Vec3::Y * 2.8,
            10.,
            c,
            strength * if f.low { 0.15 } else { 0.09 },
        );
        if !f.low && i % 3 == 0 {
            f.mote(
                p + Vec3::Y * (2.1 * v).cos() * 2.4,
                0.072,
                [0.95, 1., 1.],
                0.81 * strength,
            );
        }
    }
}

pub(super) fn append(id: &str, f: &mut Frame<'_>) {
    match id {
        VALLEY => {
            let hue = mix([0.95, 0.97, 1.], HONEY, ease(f.wave / 35.));
            for p in [
                [-0.9, 18.35, 64.7],
                [6.7, 12.1, 51.8],
                [0.96, 3.22, 21.],
                [2., 0.2, 6.7],
            ] {
                shaft(f, p.into(), Vec3::new(5.4, 7.7, -3.7), hue, 0.88)
            }
        }
        FOREST => {
            for p in [
                [-3.65, 0.1, 33.2],
                [2.84, 0.1, 22.3],
                [-1.71, 0.12, 17.2],
                [-23., 0.12, -4.],
                [22.3, 0.1, -23.],
                [-6., 0.1, -39.],
            ] {
                shaft(
                    f,
                    p.into(),
                    Vec3::new(6.25, 7.4, -3.4),
                    [1., 0.785, 0.38],
                    1.28,
                )
            }
        }
        RIDGE => {
            for p in [
                [-3.5, 0.8, 49.],
                [0., 2.3, 42.],
                [-23.7, 2.9, 34.3],
                [-10., 3., 24.],
                [28., 14.1, -27.],
            ] {
                shaft(
                    f,
                    p.into(),
                    Vec3::new(9., 10., -4.8),
                    [1., 0.68, 0.36],
                    0.91,
                )
            }
        }
        HILL => {
            let light = if f.get("chapel.solved") == 0 {
                0.
            } else {
                ease(1. - f.get("chapel.dawn") as f32 / 120.)
            };
            veil(
                f,
                Vec3::new(-8., 21., -44.),
                Vec3::new(69., 7., 0.),
                PEARL,
                [1., 0.41, 0.32],
                0.74 * (1. - light),
            );
            if light > 0. {
                shaft(
                    f,
                    Vec3::new(-3.7, 10., -51.),
                    Vec3::new(7.8, 14., -3.4),
                    HONEY,
                    light,
                )
            }
        }
        GEODE => {
            // Stay behind the track. The stationary points span the full chase.
            let cell = (f.eye.x / 13.).floor() as i32;
            for j in cell - 1..=cell + 1 {
                let x = j as f32 * 13. + 3.7;
                let c = if j % 2 == 0 { ICE } else { PEARL };
                shaft(
                    f,
                    Vec3::new(x, -3.3, -4.2),
                    Vec3::new(3.6, 10., 0.),
                    c,
                    1.36,
                );
                f.mist(Vec3::new(x - 1., -1.28, -4.4), 9., c, 0.22);
            }
        }
        LAKE => {
            veil(
                f,
                Vec3::new(42., 13.2, -4.6),
                Vec3::new(0., 2., 67.),
                [0.062, 0.975, 0.836],
                PEARL,
                1.,
            );
            for (x, y, z) in [
                (-5.55, 2.2, -2.44),
                (-0.49, 1.58, -1.),
                (10.6, 1.46, -6.3),
                (12., 1.46, -12.1),
                (16.2, 1.46, -6.1),
                (34., 1.86, -1.64),
                (34., 1.86, -5.36),
            ] {
                f.glow(Vec3::new(x, y, z), 1.74, HONEY, 0.46);
            }
        }
        CITY => {
            for x in [-1., 1.] {
                for (u, z) in [(2.48, 14.13), (8.15, 5.42), (14.92, -5.3)] {
                    let p = Vec3::new(x * u, 1.95, z);
                    f.glow(p, 2.15, HONEY, 0.24);
                    f.mist(p - Vec3::Y * 0.8, 3.6, [1., 0.48, 0.17], 0.09);
                }
                // Cold roof haze stays beyond the street warnings.
                for (u, z) in [(9., -15.2), (19., -12.), (24., 10.), (12., 17.), (3., 21.)] {
                    let p = Vec3::new(x * u, 5.45, z);
                    f.mist(p, 11.9, [0.23, 0.38, 0.91], 0.16);
                    f.glow(p, 7.6, [0.16, 0.31, 0.91], 0.105);
                }
            }
        }
        HEART => match f.get("heart.phase") {
            0..=2 => {
                for step in (0..=8).filter(|n| *n != 4) {
                    let d = step as f32 * 8.;
                    for s in [-1., 1.] {
                        let p = Vec3::new(5.57 * s, 2.24 + d * 0.25, -d);
                        f.glow(p, 3.6, ICE, 0.42);
                        f.glow(p, 1.7, [0.78, 0.95, 1.], 0.4);
                    }
                }
                veil(
                    f,
                    Vec3::new(1., 23.2, -58.),
                    Vec3::new(59., 7.7, 0.),
                    ICE,
                    PEARL,
                    1.15,
                );
            }
            3 => {
                veil(
                    f,
                    Vec3::new(200., 6.1, -13.),
                    Vec3::new(60., 5., 0.),
                    PEARL,
                    ICE,
                    0.65,
                );
            }
            5 => {
                for p in [[396.1, 0.18, 1.6], [402.45, 0.11, 2.6], [406., 0.28, -1.]] {
                    shaft(
                        f,
                        p.into(),
                        Vec3::new(4.1, 8., -2.6),
                        [1., 0.81, 0.43],
                        1.08,
                    );
                }
            }
            _ => {}
        },
        _ => {}
    }
}
