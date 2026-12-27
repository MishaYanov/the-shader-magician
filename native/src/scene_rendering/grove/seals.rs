//! Chroma traces the narrow studded rims on the gate. A single transfer
//! uses the player's pigment, even when it belongs on a different seal.
use super::{Frame, Vec3};
use std::f32::consts::PI;

const PIGMENTS: [[f32; 3]; 3] = [
    [1., 0.66, 0.09],
    [0.14, 0.48, 1.],
    [1., 0.12, 0.12],
];
const RESET: [f32; 3] = [1., 0.32, 0.19];
const PEARL: [f32; 3] = [1., 0.94, 0.71];
// The flower relief is deeper, but all three brass rims end at Z -8.727.
const CENTER: Vec3 = Vec3::new(0., 2.13, -8.70);
const RADIUS: f32 = 0.539;

fn plate(i: usize) -> Vec3 {
    CENTER + Vec3::X * ((i as f32 - 1.) * 1.23)
}

fn rim(f: &mut Frame<'_>, p: Vec3, hue: [f32; 3], progress: f32, fade: f32, drain: bool) {
    let n = if f.low { 10 } else { 18 };
    let end = if f.reduced { 1. } else { progress.clamp(0., 1.) };
    let sign = if drain { -1. } else { 1. };
    for side in [-1., 1.] {
        for i in 0..n {
            let u = (i as f32 + 0.5) / n as f32;
            if u > end {
                break;
            }
            let (s, c) = (PI * u).sin_cos();
            let q = p + Vec3::new(side * s, -sign * c, 0.) * RADIUS;
            let tail = if f.reduced { 0.63 } else { 0.4 + 0.6 * (1. - end + u).powi(5) };
            f.glow(q, if f.low { 0.24 } else { 0.19 }, hue, tail * fade);
        }
        if !f.reduced && progress < 1. {
            let (s, c) = (PI * end).sin_cos();
            let head = p + Vec3::new(side * s, -sign * c, 0.) * RADIUS;
            f.glow(head, 0.31, hue, 0.74 * fade);
            f.mote(head, 0.037, PEARL, fade);
        }
    }
}

// The three colored threads leave their bezels together and meet above
// the door seam just before the restoration wave removes the seals.
fn join(f: &mut Frame<'_>, i: usize, t: f32, fade: f32) {
    let start = plate(i) + Vec3::Y * RADIUS;
    let end = CENTER + Vec3::Y * 1.46;
    let front = if f.reduced { 1. } else { ((t - 0.4) / 0.37).clamp(0., 1.) };
    let n = if f.low { 12 } else { 24 };
    for j in 0..=n {
        let u = j as f32 / n as f32;
        if u > front {
            break;
        }
        let p = start.lerp(end, u)
            + Vec3::Y * (0.29 * start.x.abs() * (PI * u).sin());
        let a = if f.reduced { 0.53 } else { 0.31 + 0.64 * (1. - front + u).powi(3) };
        f.glow(p, if f.low { 0.22 } else { 0.16 }, PIGMENTS[i], a * fade);
    }
    if i == 1 && front >= 1. {
        f.glow(end, 0.63, PEARL, 0.71 * fade);
        for ray in [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y] {
            for k in 1..=4 {
                let u = k as f32 * 0.2;
                f.glow(end + ray * u * 0.28, 0.17 * (1. - u), PEARL, fade * (1. - u));
            }
        }
    }
}

pub(super) fn draw(f: &mut Frame<'_>) {
    if f.get("chroma_unlocked") != 1 || f.eye.distance(CENTER) > 20. {
        return;
    }
    if f.get("valley_solved") == 1 {
        // Re-entry and the silent checkpoint sweep both report 40 m.
        let t = f.wave / 9.;
        if !(0.0..1.).contains(&t) {
            return;
        }
        let fade = (t * 8.).min(1.) * ((1. - t) * 5.).min(1.);
        for (i, color) in PIGMENTS.into_iter().enumerate() {
            rim(f, plate(i), color, t / 0.4, fade, false);
            if t >= 0.4 || f.reduced {
                join(f, i, t, fade);
            }
        }
    } else if f.get("valley.reject") > 0 {
        let t = 1. - f.get("valley.reject") as f32 / 42.;
        let fade = (t * 7.).min(1.) * ((1. - t) * 3.).min(1.);
        for i in 0..3 {
            let p = plate(i);
            rim(f, p, RESET, t / 0.64, fade, true);
            if !f.reduced && t > 0.64 {
                let u = (t - 0.64) / 0.36;
                for side in [-1., 0., 1.] {
                    let drop = Vec3::new(side * 0.11, -RADIUS - u * u * (0.58 - side.abs() * 0.23), 0.);
                    f.glow(p + drop, 0.16, RESET, fade);
                    f.mote(p + drop, 0.032, PEARL, fade);
                }
            }
        }
    } else if f.get("fps.pose") == 11 {
        let shot = f.get("fx.shot");
        let seal = shot / 4 - 5;
        let pigment = shot % 4 - 1;
        let age = 42 - f.get("fps.left");
        if (0..3).contains(&seal) && (0..3).contains(&pigment) && (15..=40).contains(&age) {
            let t = (age - 15) as f32 / 26.;
            let fade = (t * 7.).min(1.) * ((1. - t) * 4.).min(1.);
            rim(f, plate(seal as usize), PIGMENTS[pigment as usize], t / 0.72, fade, false);
        }
    }
}
