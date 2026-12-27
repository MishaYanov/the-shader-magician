//! The seal, the crystals and the downhill wave share the baked hill coordinates.
use super::ambience::Frame;
use glam::Vec3;
use std::f32::consts::TAU;

#[allow(dead_code)]
#[path = "../../../assets/gameplay/chapel_map.rs"]
mod hill;

const GOLD: [f32; 3] = [1., 0.63, 0.16];
const SUN: [f32; 3] = [1., 0.87, 0.56];

fn crystal(rod: i32) -> Vec3 {
    hill::RODS[rod.clamp(0, 15) as usize].into()
}

// Small variations keep the motes anchored to the world as the camera turns.
fn seed(i: usize) -> f32 {
    let mut x = (i as u32).wrapping_mul(0x9e3779b9);
    x = (x ^ (x >> 16)).wrapping_mul(0x85ebca6b);
    (x >> 8) as f32 / 16777216.
}

fn arc(from: Vec3, to: Vec3, t: f32) -> Vec3 {
    from.lerp(to, t) + Vec3::Y * (4. * t * (1. - t) * 1.25)
}

fn flow(f: &mut Frame<'_>, target: Vec3, charge: f32) {
    let from = crystal(f.get("chapel.from"));
    let t = 1. - f.get("chapel.pulse").clamp(0, 30) as f32 / 30.;
    let n = if f.low { 12 } else { 24 };
    for i in 0..n {
        let u = i as f32 / n as f32;
        let phase = t * 1.32 - 0.32 * u;
        if !(0.0..=1.).contains(&phase) {
            continue;
        }
        let point = arc(from, target, phase);
        let size = 0.62 + 0.38 * charge;
        f.glow(point, (0.46 - u * 0.27) * size, GOLD, 0.33 * (1. - u));
        f.mote(point, (0.082 - u * 0.058) * size, SUN, 0.93 * (1. - u));
    }
}

// The six baked rays fan out from the core. The ray just spent is the
// first one no longer drawn. Follow its tip into a little shower of embers.
fn spent_ray(f: &mut Frame<'_>, target: Vec3, spent: i32, t: f32) {
    let angle = (spent as f32 - 2.5) * std::f32::consts::PI / 5.6;
    let (x, y) = angle.sin_cos();
    let radial = Vec3::new(x, y, 0.);
    let side = Vec3::new(y, -x, 0.);
    let tip = target + radial * 0.61;
    let ash = spent == 0;
    let tint = if ash { [1., 0.34, 0.08] } else { GOLD };
    let fade = (1. - t).powi(2);
    f.glow(tip, 1.35 + 0.8 * t, tint, 0.75 * fade);
    for i in 0..if f.low { 10 } else { 20 } {
        let age = (t - seed(i + 30) * 0.12) * 1.15;
        if !(0. ..1.).contains(&age) {
            continue;
        }
        let velocity = radial * (0.46 + seed(i + 4) * 0.88)
            + side * ((seed(i + 93) - 0.5) * 1.9)
            + Vec3::Z * (seed(i + 17) - 0.32);
        let p = tip + velocity * age - Vec3::Y * age * age * if ash { 2.1 } else { 1.25 };
        let light = (1. - age) * (1. - age);
        f.mote(p, 0.037 + seed(i) * 0.037, SUN, light);
        f.glow(p, 0.25, tint, 0.63 * light);
    }
}

// Six fans of sparks echo the six points of the seal. All motion is derived
// from the two-second door opening, so loading a solved hill never replays it.
fn sunburst(f: &mut Frame<'_>, t: f32) {
    let center = crystal(15) + Vec3::Z * 0.22;
    let age = (t * 2.2).min(1.);
    let fade = (1. - age).powi(2);
    if fade <= 0. {
        return;
    }
    f.glow(center, 1.8 + 4. * age, SUN, 0.68 * fade);
    let spokes = if f.low { 18 } else { 36 };
    for i in 0..spokes {
        let angle = (i % 6) as f32 * TAU / 6. + (seed(i + 2) - 0.5) * 0.4;
        let (x, y) = angle.sin_cos();
        let distance = 0.38 + (1. - fade) * (1.6 + 2.2 * seed(i + 5));
        let p = center + Vec3::new(x, y, 0.12 + seed(i) * 0.35) * distance;
        f.mote(p, 0.055, SUN, 0.95 * fade);
        f.glow(p, 0.46, GOLD, 0.38 * fade);
    }
}

fn shaft(f: &mut Frame<'_>, base: Vec3, radius: f32, strength: f32) {
    let n = if f.low { 10 } else { 20 };
    let step = 12. / n as f32;
    for i in 0..n {
        let h = i as f32 * step;
        let p = base + Vec3::new(-0.43, 1., -0.19) * h;
        let taper = (1. - h / 12.).sqrt();
        f.glow(p, radius * (1. - h * 0.035), SUN, strength * taper * step);
    }
}

fn dawn(f: &mut Frame<'_>) {
    let t = if f.reduced {
        1.
    } else {
        1. - f.get("chapel.dawn").clamp(0, 120) as f32 / 120.
    };
    let s = t * t * (3. - 2. * t);
    let seal = crystal(15);
    if t < 1. {
        sunburst(f, t);
        let front = seal.lerp(hill::PRIEST.into(), s);
        for dx in [-4., 0., 4.] {
            let x = front.x + dx;
            let z = front.z - dx * dx * 0.06;
            let point = Vec3::new(x, hill::ground(x, z) + 0.45, z);
            let intensity = 4. * s * (1. - s);
            f.glow(point, 6., GOLD, intensity * 0.26);
            shaft(f, point, 3.8, intensity * 0.08);
        }
    }
    shaft(f, seal + Vec3::new(2.8, -1., 3.8), 3.8, s * 0.057);
    shaft(f, hill::PRIEST.into(), 2.2, s * s * 0.05);
}

pub(super) fn append(f: &mut Frame<'_>) {
    let solved = f.get("chapel.solved") == 1;
    let rays = f.get("chapel.rays").clamp(0, 6);
    let charge = if rays == 0 { 1. } else { rays as f32 / 6. };
    let source = if rays == 0 {
        hill::PRIEST.into()
    } else {
        crystal(f.get("chapel.rod"))
    };
    if !f.reduced && f.get("chapel.pulse") > 0 {
        let t = 1. - f.get("chapel.pulse").clamp(0, 30) as f32 / 30.;
        if f.get("chapel.fade") > 0 {
            // The final spark falls at the attempted transfer even though the
            // six rays have already reset at the foot of the hill.
            spent_ray(f, crystal(f.get("chapel.from")), 0, t);
            flow(f, crystal(f.get("chapel.return")), 0.);
        } else {
            spent_ray(f, source, rays, t);
            flow(f, source, charge);
            let arrival = 1. - (f.get("chapel.pulse") as f32 - 6.).abs() / 6.;
            if arrival > 0. {
                f.glow(source, 1.1 + 0.7 * arrival, SUN, arrival * 0.55);
            }
        }
    }
    if solved {
        dawn(f);
    } else {
        f.glow(
            source,
            0.85 + 1.3 * charge,
            GOLD,
            (0.14 + 0.17 * charge) * (1. + 0.14 * (f.t * 2.1).sin()),
        );
        f.glow(source, 0.38 + 0.43 * charge, SUN, 0.28 + 0.15 * charge);
    }
    // Separate the banks above the roof as the light reaches the hillside.
    let remaining = if !solved {
        1.
    } else if f.reduced {
        0.
    } else {
        f.get("chapel.dawn").clamp(0, 120) as f32 / 120.
    };
    let opening = 1. - remaining * remaining * (3. - 2. * remaining);
    // Stagger the edges and altitudes to leave a break over the bell tower.
    let banks = [
        (-13., 32., -54., 39.),
        (21., 29., -52., 36.),
        (-33., 26., -45., 34.),
        (4., 36., -47., 41.),
        (-27., 34., -43., 31.),
        (36., 33., -46., 42.),
        (11., 30., -55., 23.),
        (-17., 29., -53., 27.),
    ];
    for (i, &(x, y, z, width)) in banks.iter().enumerate() {
        let shadow = Vec3::new(0.12, 0.11, 0.21);
        let rim = Vec3::new(0.45, 0.28, 0.29);
        let tint = shadow
            .lerp(rim, (36. - y) / 12.)
            .lerp(Vec3::new(0.92, 0.69, 0.46), opening);
        let side = if x < 0. { -1. } else { 1. };
        let p = Vec3::new(x + side * opening * (16. + seed(i) * 8.), y, z);
        f.mist(p, width, tint.into(), 0.46 - opening * 0.29);
        if !f.low {
            f.mist(
                p + Vec3::new(side * 5., 1.8, 1.),
                width * 0.62,
                tint.into(),
                0.27 - opening * 0.19,
            );
        }
    }
    let count = if f.low { 40 } else { 80 };
    for i in 0..count {
        let drift = f.t * (0.26 + 0.18 * seed(i * 3)) + seed(i + 37) * TAU;
        let (x, z) = drift.sin_cos();
        let point = if i < count / 4 {
            let r = 0.38 + seed(i + 81) * 0.84;
            source + Vec3::new(x * r, (drift * 1.4).cos() * 0.83, z * r)
        } else {
            let wrap = |v: f32, eye: f32| eye + (v - eye + 8.).rem_euclid(16.) - 8.;
            let px = wrap(seed(i + 224) * 16. + x * 0.23, f.eye.x);
            let pz = wrap(seed(i + 67) * 16. + z * 0.23, f.eye.z);
            Vec3::new(
                px,
                hill::ground(px, pz) + 0.54 + seed(i + 1) * 3.2 + x * 0.22,
                pz,
            )
        };
        let d = point.distance(f.eye);
        let fade = if i < count / 4 {
            1.
        } else {
            ((8. - d) / 2.).clamp(0., 1.)
        };
        let strength = if i < count / 4 {
            0.35 + 0.65 * charge
        } else {
            1.
        };
        let power = fade * strength * (0.63 + (drift * 2.7).sin() * 0.27);
        f.mote(point, 0.014 + seed(i) * 0.013, SUN, power);
        if i < count / 4 {
            f.glow(point, 0.14, GOLD, power * 0.3);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn golden_arc_reaches_the_authored_crystals() {
        for route in [0, 1, 5, 8, 12, 15].windows(2) {
            let (a, b) = (crystal(route[0]), crystal(route[1]));
            assert_eq!(arc(a, b, 0.), a);
            assert_eq!(arc(a, b, 1.), b);
            assert!(arc(a, b, 0.5).y > a.lerp(b, 0.5).y);
        }
    }
}
