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

// Pivots of the paint surfaces in the artist's pails (paint_fx.rs).
const PAINT: [Vec3; 3] = [
    Vec3::new(0.806, 1.39, 3.666),
    Vec3::new(-6.19, 1.21, 0.529),
    Vec3::new(6.42, 0.97, -0.142),
];

// Follow the actual crystal after animation, wall clearance and recoil.
// The incoming stream rolls up from the pail. A shorter, flatter stroke
// throws the stored pigment back onto whichever seal the player chose.
pub(in crate::scene_rendering) fn paint(f: &mut Frame<'_>, tip: Vec3) {
    if f.get("chroma_unlocked") != 1 || f.get("stream.active") != 0 {
        return;
    }
    let pose = f.get("fps.pose");
    let age = 42 - f.get("fps.left");
    let shot = f.get("fx.shot");
    let target = shot / 4 - 2;
    let taking = (0..3).contains(&target);
    let view = (f.eye - tip).normalize_or_zero();
    let left = view.cross(Vec3::Y).normalize_or_zero();
    let up = left.cross(view);
    let bead = tip + left * 0.093 + view * 0.023 - up * 0.034;
    let held = f.get("chroma.sample");
    if (1..=3).contains(&held) && !matches!(pose, 7..=10 | 13)
        && (pose != 11 || !taking || age >= 31 || f.reduced)
    {
        let dye = PIGMENTS[held as usize - 1];
        let bob = if f.reduced { 0. } else { (f.t * 4.).sin() * 0.008 };
        let p = bead + up * bob;
        f.glow(p, 0.094, dye, 0.83);
        f.glow(p, 0.042, dye, 1.);
        f.mote(p + up * 0.004 + left * 0.003, 0.004, PEARL, 0.95);
    }
    if f.reduced || pose != 11 || !(0..6).contains(&target) || shot % 4 == 0 {
        return;
    }
    let color = PIGMENTS[(shot % 4 - 1) as usize];
    let (a, b, head, length) = if taking {
        (PAINT[target as usize], bead, (age - 14) as f32 / 18., 0.48)
    } else {
        (bead, plate((target - 3) as usize) + Vec3::Z * 0.09, (age - 6) as f32 / 10., 0.68)
    };
    if head <= 0. || head >= 1. + length {
        return;
    }
    let steps = if f.low { 15 } else { 30 };
    for j in 0..=steps {
        let lag = j as f32 / steps as f32;
        let u = head - lag * length;
        if !(0.0..=1.).contains(&u) {
            continue;
        }
        let bow = (u * PI).sin();
        let curve = if taking {
            Vec3::Y * (0.48 - 0.23 * u) + left * (0.13 * (u * PI * 2.).sin())
        } else {
            up * 0.15 - left * 0.085
        };
        let p = a.lerp(b, u) + curve * bow;
        let scale = p.distance(f.eye).clamp(0.55, 2.8);
        let taper = 1. - lag;
        f.glow(p, scale * (0.027 + 0.051 * taper), color, 0.86 * taper);
        if j == 0 {
            f.glow(p, scale * 0.147, color, 0.65);
            f.glow(p, scale * 0.029, PEARL, 0.93);
        } else if j % 4 == 1 {
            let fleck = p + left * (0.024 * (lag * 19.).cos() * scale) - up * (0.07 * lag);
            f.mote(fleck, 0.014 * scale, color, taper);
        }
    }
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

fn brush_path(i: usize, t: f32) -> Vec3 {
    let a = plate(i);
    let lift = (PI * t).sin();
    a.lerp(Vec3::new(0., 3.5, 0.), t)
        + Vec3::new(-0.28 * a.x, 1.53 + 0.42 * (1. - a.x.abs()), 0.) * lift
}

fn return_stroke(f: &mut Frame<'_>, t: f32) {
    let steps = if f.low { 14 } else { 28 };
    for (i, tint) in PIGMENTS.into_iter().enumerate() {
        let a = plate(i);
        f.glow(a, 1.1, tint, 0.65 * (1. - t));
        // A curve weighted toward the door keeps the launch visible from nearby.
        for j in 0..steps {
            let u = j as f32 / steps as f32;
            let v = t - 0.53 * u;
            if v < 0. { break; }
            let p = brush_path(i, v * v);
            let fade = (1. - u) * (1. - t.powi(6));
            f.glow(p, 0.17 + 0.29 * v, tint, 0.7 * fade);
            f.mote(p, 0.042 * (1. - u), PEARL, fade);
        }
    }
}

// When the pulse reaches the actual door the plates disappear. Let the
// three colors peel off the rosettes and clear the deer's route before
// it steps through. Only the live sweep crosses this range.
fn unbind(f: &mut Frame<'_>) {
    if f.reduced || !(9.0..16.0).contains(&f.wave) {
        return;
    }
    let age = (f.wave - 9.) / 7.;
    let petals = if f.low { 6 } else { 12 };
    for (i, color) in PIGMENTS.into_iter().enumerate() {
        let p = plate(i);
        f.glow(p, 1.6, color, 0.87 * (1. - 3. * age).max(0.));
        for j in 0..petals {
            let a = 2. * PI * j as f32 / petals as f32;
            let t = (age * (1. + 0.24 * a.cos())).min(1.);
            let radius = 0.12 + t * (1.7 - 0.84 * t);
            let (s, c) = (a + 0.83 * t).sin_cos();
            let side = if i == 1 { c.signum() } else { p.x.signum() };
            let point = p + Vec3::new(
                radius * c + side * 0.75 * t * t,
                radius * s + 0.7 * t,
                0.13 + 0.78 * t * (0.8 + 0.2 * s),
            );
            let fade = (1. - age) * (1. - t * t);
            f.glow(point, 0.32 - 0.14 * t, color, 0.96 * fade);
            f.mote(point, 0.045 - 0.02 * t, PEARL, fade);
        }
    }
}

pub(super) fn draw(f: &mut Frame<'_>) {
    if f.get("chroma_unlocked") != 1 || f.eye.distance(CENTER) > 20. {
        return;
    }
    if f.get("valley_solved") == 1 {
        let left = f.get("valley.stroke");
        if left > 0 && !f.reduced && f.wave == 0. {
            // Let the throw reach the last plate before it answers.
            if left > 14 {
                for (i, tint) in PIGMENTS.into_iter().enumerate() {
                    f.glow(plate(i), 0.9, tint, 0.10 + (30 - left.min(30)) as f32 * 0.032);
                }
            } else {
                return_stroke(f, 1. - left as f32 / 14.);
            }
            return;
        }
        // Re-entry and the silent checkpoint sweep both report 40 m.
        unbind(f);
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

// The three brushstrokes return around the now-bare antlers. Anchor them
// in the world so the animal can walk out of the player's view naturally.
pub(super) fn departure(f: &mut Frame<'_>, deer: Vec3) {
    if f.get("valley_solved") != 1 || f.get("deer.dead") != 0
        || !(1..=6).contains(&f.get("garden.departure")) || f.get("forest.visited") != 0
    {
        return;
    }
    let fade = ((-deer.z - 4.8) / 1.8).clamp(0., 1.)
        * ((deer.z + 13.) / 3.5).clamp(0., 1.);
    if fade <= 0. { return; }
    let yaw = f.get("deer.ai.yaw") as f32 / 1000.;
    let forward = Vec3::new(yaw.sin(), 0., yaw.cos());
    let side = forward.cross(Vec3::Y);
    let center = deer + forward * 0.52 + Vec3::Y * 1.82;
    let phase = if f.reduced { 0. } else { f.get("deer.ai.stride") as f32 * 0.0013 };
    let count = if f.low { 11 } else { 19 };
    for (i, color) in PIGMENTS.into_iter().enumerate() {
        for j in 0..count {
            let t = j as f32 / count as f32;
            let angle = phase + (i as f32 - 0.88 * t) * 2. * PI / 3.;
            let (s, c) = angle.sin_cos();
            let p = center + side * (0.6 * c) + forward * (0.68 * s)
                + Vec3::Y * (0.24 * s + 0.12 * c);
            let a = fade * (1. - 0.82 * t);
            f.glow(p, if f.low { 0.22 } else { 0.17 }, color, 0.72 * a);
            if j == 0 {
                f.glow(p, 0.35, color, a * 0.62);
                f.mote(p, 0.038, PEARL, a);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn paint_flows_in_both_directions_without_giving_away_the_answer() {
        let draw = |shot, age, low, reduced| {
            let state = [
                ("chroma_unlocked".into(), 1), ("fx.shot".into(), shot),
                ("fps.pose".into(), 11), ("fps.left".into(), 42 - age),
            ].into_iter().collect();
            let target = if shot == 9 { PAINT[0] } else { plate(0) };
            let eye = target + Vec3::Z * 3.;
            let mut out = Vec::new();
            let mut frame = Frame {
                out: &mut out, state: &state, low, reduced, eye, wave: 0., t: 0.,
                vp: glam::Mat4::perspective_rh(1.3, 16. / 9., 0.05, 80.)
                    * glam::Mat4::look_at_rh(eye, target, Vec3::Y),
                limit: 130,
            };
            paint(&mut frame, eye + Vec3::new(0.3, 0.1, -0.85));
            out
        };
        for low in [false, true] {
            // Draw gold from the pail, then throw blue at the crown.
            for (shot, launch, arrival, color) in [(9, 16, 30, PIGMENTS[0]), (22, 7, 15, PIGMENTS[1])] {
                let start = draw(shot, launch, low, false);
                let end = draw(shot, arrival, low, false);
                assert!(start[0].color == color && end[0].color == color);
                let dz = end[0].position[2] - start[0].position[2];
                assert!(if shot == 9 { dz > 1. } else { dz < -1. });
                assert!(end.len() <= if low { 23 } else { 42 });
                assert!(draw(shot, arrival, low, true).is_empty());
                assert!(draw(shot, 41, low, false).is_empty());
            }
            assert!(draw(20, 10, low, false).is_empty());
            assert!(draw(32, 10, low, false).is_empty());
        }
    }

    #[test]
    fn departing_deer_carries_all_three_pigments_through_the_open_gate() {
        let eye = Vec3::new(0.237, 1.64, -5.33);
        let draw = |cursor, dead, z, low, reduced| {
            let state = [
                ("valley_solved".into(), 1), ("deer.dead".into(), dead),
                ("garden.departure".into(), cursor), ("deer.ai.yaw".into(), -2100),
            ].into_iter().collect();
            let mut out = Vec::new();
            let mut frame = Frame {
                out: &mut out, state: &state, low, reduced, eye, wave: 36., t: 0.,
                vp: glam::camera::rh::proj::directx::perspective(1.18, 16. / 9., 0.045, 119.)
                    * glam::camera::rh::view::look_at_mat4(eye, eye - Vec3::Z, Vec3::Y),
                limit: 380,
            };
            departure(&mut frame, Vec3::new(0.32, 0.035, z));
            out
        };
        for low in [false, true] {
            for reduced in [false, true] {
                let halo = draw(4, 0, -7.76, low, reduced);
                for color in PIGMENTS {
                    assert!(halo.iter().any(|p| p.color == color));
                }
                assert!(halo.len() <= if low { 54 } else { 90 });
                assert!(draw(0, 1, -7.76, low, reduced).is_empty());
                assert!(draw(9, 0, -21.1, low, reduced).is_empty());
            }
        }
    }
}
