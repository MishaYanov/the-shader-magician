//! Still vegetation and insects are authored in the Valley scene. Only airborne
//! magic and haze move before Aeternum. Keep the ground plane and clues readable.
use super::{ambience::Frame, pollen};
use glam::Vec3;
use std::f32::consts::TAU;

mod carving;
mod memory;
mod seals;
pub(super) use seals::paint;
#[cfg(test)]
mod feedback_tests;

#[allow(dead_code)]
#[path = "../../../assets/gameplay/forest_map.rs"]
mod trail;

const TREE: Vec3 = Vec3::new(-7.8, 0., -41.5);
const BLUE: [f32; 3] = [0.49, 0.69, 0.91];
const JADE: [f32; 3] = [0.41, 1., 0.74];
const HONEY: [f32; 3] = [1., 0.85, 0.48];

fn random(i: usize) -> f32 {
    let x = (i as u32).wrapping_mul(0x9e3779b9);
    let h = (x ^ (x >> 15)).wrapping_mul(0x85ebca6b);
    (h >> 8) as f32 / 16777216.
}

fn trail_at(z: f32) -> Vec3 {
    let i = (((z - 17.) * 2.).round().max(0.) as usize).min(trail::ROAD.len() - 1);
    let [x, h, _] = trail::ROAD[i];
    Vec3::new(x, h, z)
}

// Group haze in banks on the shoulders. Avoid a screen-space veil while
// looking down, standing within the bank or aiming across a puzzle.
fn bank(f: &mut Frame<'_>, p: Vec3, phase: f32, color: [f32; 3]) {
    let fade = ((p.distance(f.eye) - 1.8) * 0.35).clamp(0., 1.);
    if fade == 0. {
        return;
    }
    for i in 0..if f.low { 2 } else { 4 } {
        let a = i as f32 * 2.4 + phase;
        let drift = 0.44 * (a + f.t * 0.13).sin();
        let point = p + Vec3::new(1.23 * a.cos() + drift, 0.18 * a.sin(), a.sin());
        f.mist(
            point,
            2.9 + 0.45 * a.cos(),
            color,
            fade * if f.low { 0.105 } else { 0.082 },
        );
    }
}

// A short tail on the four real pigment sparks. Keep their phase locked to
// the pickup script, even if a player stops to read at the easel.
pub(super) fn pigment(f: &mut Frame<'_>) {
    if f.reduced || f.wave > 0. || f.get("chroma_unlocked") != 0 {
        return;
    }
    let center = Vec3::new(-0.236, 1.84, 3.68);
    let distance = center.distance(f.eye);
    let strength = ((16. - distance) / 6.).clamp(0., 1.);
    if strength == 0. {
        return;
    }
    let phase = TAU * f.get("chroma.pulse") as f32 / 144.;
    let count = if f.low { 5 } else { 10 };
    for (i, color) in [HONEY, [0.18, 0.55, 1.], [1., 0.18, 0.13], HONEY]
        .into_iter()
        .enumerate()
    {
        for j in 0..count {
            let u = j as f32 / count as f32;
            let t = phase - 0.72 * u;
            let (s, c) = (t + i as f32 * TAU / 4.).sin_cos();
            let r = 0.31 + 0.045 * (2. * t + i as f32).sin();
            let p = center
                + Vec3::new(
                    r * c,
                    0.065 * t.sin() + r * (0.62 * s + 0.32 * c),
                    0.13 + 0.18 * s,
                );
            let a = strength * (1. - u).powi(2);
            f.glow(p, 0.087 - 0.05 * u, color, 0.65 * a);
            if j == 0 {
                f.glow(p, 0.25, color, 0.30 * a);
            }
        }
    }
}

// Only the falling leaf breaks the stillness. The first ripple passes
// through the lilies, then pinpricks of light lift off the water.
pub(super) fn spring(f: &mut Frame<'_>) {
    let t = f.get("heart.cut") as f32 / 60.;
    if f.get("heart.phase") == 7 && !f.reduced {
        let seconds = f.get("painting.tick") as f32 / 60.;
        let rgb = f.get("flower.rgb");
        let paint = [16,8,0].map(|shift| ((rgb >> shift) & 255) as f32 / 255.);
        for i in 0..if f.low {32} else {88} {
            let age = seconds - 0.44 * random(i + 27);
            if age <= 0. {continue;}
            let t = (age / (4. + 4.8*random(i + 31))).min(1.);
            let alpha = (8.*t).min(1.) * ((1.-t)*3.).min(1.);
            let theta = i as f32 * 2.39996 + t*3.;
            let r = 0.28 + t.sqrt() * (3. + 4.*random(i));
            let p = Vec3::new(400.+theta.sin()*r, 0.87 + t*t*6.4, 6.2-6.8*t+theta.cos()*r*0.54);
            let col=if i%4==0 {HONEY} else {paint};
            f.mote(p,0.026,col,alpha);
            f.glow(p,0.16,col,alpha*0.51);
        }
        return;
    }
    if f.reduced || f.get("heart.phase") != 5 || !(4.1..7.).contains(&t) {
        return;
    }
    let center = Vec3::new(401., 0.091, 4.5);
    let count = if f.low { 32 } else { 68 };
    for i in 0..count {
        let a = i as f32 * 2.39996;
        let d = t - 4.1 - 0.78 * random(i + 8);
        if d <= 0. {
            continue;
        }
        let u = (d / (1.1 + random(i + 19))).min(1.);
        let alpha = (4. * u * (1. - u)).powi(2);
        let r = 0.12 + 0.64 * random(i + 8) + u * 0.41;
        let (s, c) = (a + 0.65 * u).sin_cos();
        let y = u * u * (0.45 + 1.53 * random(i + 77));
        let p = center + Vec3::new(1.56 * r * c, y, 0.91 * r * s);
        let hue = if i % 3 == 0 { JADE } else { HONEY };
        f.mote(p, 0.024, hue, alpha);
        f.glow(p, 0.19, hue, alpha * 0.61);
    }
    let pulse = (1. - (t - 4.1) / 0.84).max(0.);
    f.glow(center, 0.84 - 0.54 * pulse, HONEY, pulse * 0.61);
}

pub(super) fn valley(f: &mut Frame<'_>, deer: Option<Vec3>) {
    seals::draw(f);
    if let Some(position) = deer {
        seals::departure(f, position);
    }
    pigment(f);
    let radius = f.wave;
    // The same front as the existing statue arcs. Gold, blue and red echo
    // the crown, mantle and flower without marking a correct seal for the player.
    if !f.reduced && f.get("valley_solved") == 1 && radius > 0. && radius < 40. {
        let n = if f.low { 72 } else { 144 };
        for i in 0..n {
            let angle = TAU * i as f32 / n as f32;
            let p = Vec3::new(
                angle.cos() * radius,
                0.18 + random(13 + i) * 0.86,
                angle.sin() * radius,
            );
            let color = [HONEY, [0.25, 0.58, 1.], [1., 0.22, 0.14]][i % 3];
            f.glow(p, 0.21, color, (1. - radius / 40.) * 0.53);
        }
    }
    for i in 0..10 {
        let z = 19. + 5. * i as f32;
        let p = trail_at(z);
        bank(
            f,
            p + Vec3::X * if i % 2 == 0 { 2.45 } else { -2.45 },
            i as f32,
            BLUE,
        );
    }
    for (i, (x, z)) in [
        (-4., 65.),
        (4., 69.),
        (-5., 10.),
        (5., 10.),
        (-8., -2.),
        (8., -1.),
        (-3., -12.),
        (3., -12.),
    ]
    .into_iter()
    .enumerate()
    {
        bank(
            f,
            Vec3::new(x, if z >= 64. { 18.26 } else { 0.08 }, z),
            i as f32,
            BLUE,
        );
    }
    // Dust is monochrome until the wave reaches each mote.
    for i in 0..if f.low { 128 } else { 256 } {
        let wrap = |u: f32, c: f32| c + (u * 16. - c).rem_euclid(16.) - 8.;
        let x = wrap(
            random(i * 3) + 0.015 * (f.t * 0.28 + i as f32).sin(),
            f.eye.x,
        );
        let z = wrap(random(i * 3 + 1), f.eye.z);
        let h = if z >= 64. {
            18.2
        } else if z >= 17. {
            trail_at(z).y
        } else {
            2.2 * ((z - 10.) / 7.).clamp(0., 1.)
        };
        let p = Vec3::new(
            x,
            h + 0.32 + random(i * 3 + 2) * 3.74 + 0.12 * (f.t * 0.6 + x).sin(),
            z,
        );
        let fade = ((8. - p.distance(f.eye)) * 0.63).clamp(0., 1.);
        let warm = radius > 0. && (radius >= 40. || x.hypot(z) <= radius);
        f.mote(p, 0.008, if warm { HONEY } else { [0.92; 3] }, 0.59 * fade);
    }
}

fn shaft(f: &mut Frame<'_>, base: Vec3, phase: f32) {
    let d = f.eye.distance(base);
    if !(1.5..32.).contains(&d) {
        return;
    }
    let fade = ((32. - d) / 7.).clamp(0., 1.) * ((d - 1.5) * 0.33).clamp(0., 1.);
    let count = if f.low { 13 } else { 24 };
    for i in 0..count {
        let s = i as f32 / count as f32;
        let p = base + Vec3::new(3.8, 7., 5.3) * s;
        let intensity = (1. - (s * 2. - 1.).powi(2)) * fade;
        f.glow(
            p,
            2.0 - 0.86 * s,
            HONEY,
            intensity * if f.low { 0.059 } else { 0.033 },
        );
        if !f.low {
            f.glow(p + Vec3::X * 0.87, 0.69, HONEY, 0.038 * intensity);
        }
        let t = s * TAU + phase;
        f.mote(
            p + Vec3::new(t.cos() * 0.4, 0.13 * (f.t * 0.2 + t).sin(), t.sin() * 0.32),
            0.011,
            HONEY,
            intensity * 0.74,
        );
    }
}

pub(super) fn forest(f: &mut Frame<'_>) {
    carving::draw(f);
    memory::draw(f);
    if f.eye.distance(TREE) < 25. {
        let revealing = f.get("forest.defend") == 1 || f.get("forest.solved") == 1;
        for i in 0..if f.low { 26 } else { 52 } {
            let a = random(i + 13) * TAU + f.t * 0.084;
            let r = 2.35 + random(i + 88) * 2.6;
            let y = 0.32 + random(i + 39) * 4.8 + 0.22 * (f.t * 0.6 + a).sin();
            let p = TREE + Vec3::new(a.cos() * r, y, a.sin() * r);
            // Leave the front of the carving clear.
            if p.z > TREE.z && (p.x - TREE.x).abs() < 1.62 {
                continue;
            }
            let color = if revealing { JADE } else { HONEY };
            f.mote(p, 0.014, color, 0.86);
            f.glow(p, 0.16, color, if revealing { 0.36 } else { 0.17 });
        }
    }
    let remaining = f.get("forest.root");
    if !f.reduced && remaining > 0 && f.get("forest.solved") == 1 {
        // Carry the tree's glow through the already revealed area while
        // the material wave restores the land beyond its seventeen metres.
        let t = 1. - remaining.clamp(0, 100) as f32 / 100.;
        let n = if f.low { 32 } else { 64 };
        for i in 0..n {
            let a = TAU * i as f32 / n as f32;
            let r = 1.16 + (15.84 + random(i) * 0.5) * t;
            let lift = (1. - t) * (0.13 + random(i + 12) * 1.88);
            let p = TREE + Vec3::new(a.cos() * r, 0.22 + lift, a.sin() * r);
            f.glow(p, 0.32 + 0.16 * t, JADE, 0.61 * (1. - t));
        }
    }
    // Keep ambient pollen in the budget before adding distant shaft detail.
    pollen::append(f.out, f.eye, f.vp, f.t as f64, f.low, f.reduced);
    for (i, (x, z)) in [
        (-7.8, 29.),
        (5.4, 20.),
        (-12.8, 14.),
        (-19., -2.),
        (-6., -16.),
        (-16., -32.),
        (-13., -43.),
        (-2.9, -44.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec3::new(x, 0.07, z);
        bank(f, p, i as f32, [0.54, 0.72, 0.68]);
        shaft(f, p, i as f32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valley_haze_uses_authored_grade() {
        assert!((trail_at(17.).y - 2.2).abs() < 0.001);
        assert!(trail_at(63.).y > 17.);
        for i in 0..256 {
            assert!((0.0..1.0).contains(&random(i)))
        }
    }
}
