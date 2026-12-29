//! Depth-tested effects for the clock bridge. All animation uses simulation time.
use super::{Frame, ease, mix};
use glam::Vec3;
use std::f32::consts::TAU;

const GLASS: Vec3 = Vec3::new(0., 22., -69.);
const ICE: [f32; 3] = [0.19, 0.87, 1.];
const ROSE: [f32; 3] = [1., 0.085, 0.28];
const VIOLET: [f32; 3] = [0.45, 0.15, 1.];
const AMBER: [f32; 3] = [1., 0.43, 0.075];

#[path = "../../../../gameplay/areas/heart-of-creation/fragment_score.rs"]
pub(crate) mod score;
mod spells;

// Slot order follows the authored anchors. Preserve row bits for the audio,
// bolt and contact consumers, including the empty rows with missing steps.
pub(crate) const FRAGMENT_COLORS: [[f32; 3]; 7] = [
    [1., 0.10, 0.24], // Chroma
    [0.15, 1., 0.62], // Textura
    [1., 0.49, 0.13], // Terra
    [1., 0.91, 0.43], // Lumina
    [0.20, 0.66, 1.], // Velora
    [0.71, 0.87, 1.], // Specula
    [1., 0.15, 0.028], // Ignis
];

pub(crate) const ASCENT_ECHOES: [(usize, f32, i32, [f32; 3]); 7] = {
    let mut out = [(0, 0., 0, [0.; 3]); 7];
    let mut spell = 0;
    while spell < score::WAVES.len() {
        let row = score::WAVES[spell];
        let (ms, pattern) = score::ROWS[row];
        let mut mask = 0;
        let mut lane = 0;
        while lane < 3 {
            if pattern.as_bytes()[lane] == b'E' {
                mask |= 1 << lane;
            }
            lane += 1;
        }
        out[spell] = (row, ms as f32 * 0.001, mask, FRAGMENT_COLORS[spell]);
        spell += 1;
    }
    out
};

pub(crate) const FRAGMENTS: [(i32, usize); 11] = {
    let mut actors = [(0, 0); 11];
    let mut slot = 0;
    let mut spell = 0;
    while spell < ASCENT_ECHOES.len() {
        let (row, _, lanes, _) = ASCENT_ECHOES[spell];
        let mut lane = 0;
        while lane < 3 {
            if lanes & (1 << lane) != 0 {
                actors[slot] = (score::ROWS[row].0, spell);
                slot += 1;
            }
            lane += 1;
        }
        spell += 1;
    }
    assert!(slot == actors.len());
    actors
};

pub(super) fn append(f: &mut Frame<'_>) {
    let phase = f.get("heart.phase");
    if !matches!(phase, 1 | 2) {
        return;
    }
    let limit = f.limit;
    f.limit = limit.min(f.out.len() + if f.low { 95 } else { 210 });
    if phase == 2 {
        threshold(f);
        f.limit = limit;
        return;
    }
    let t = f.get("heart.ms") as f32 * 0.001;

    // Preserve the projectile cue with reduced motion. The portal stays dark
    // at the foot, and the last safe steps let the reflection take the stage.
    spells::ignis(f);
    spells::incoming(f);
    if !f.reduced && t < 23.6 {
        let pressure =
            0.32 * ease((t - 5.) / 3.) + 0.43 * ease((t - 13.) / 3.) + 0.25 * ease((t - 18.) / 3.);
        let release = ease((23.6 - t) / 1.6);
        let mut charge: f32 = 0.;
        for (row, contact, lanes, color) in ASCENT_ECHOES {
            let left = contact - t;
            // The glass draws breath just before each two-second dive.
            charge = charge.max(ease((2.86 - left) / 0.86) * ease((left - 1.43) / 0.57));
            if (-0.16..0.74).contains(&left) {
                let live = lanes & !(f.get("heart.kills") >> (3 * row));
                flyby(f, contact, left, live, color);
            }
        }
        let strength = ease(t / 0.76) * release;
        mirror(f, t, pressure, charge, strength);
        rails(f, t, pressure, strength);
    }
    f.limit = limit;
}

// On the safe landing the glass breathes with the figure. Both banks of
// light fold inward on the last step, leaving the face and hand unobscured.
// There is deliberately no targeting ring or projectile in the reflection.
fn threshold(f: &mut Frame<'_>) {
    let cut = f.get("heart.cut") as f32 / 60.;
    let approach = f.get("heart.approach");
    let progress = (approach as f32 / 120.).clamp(0., 1.);
    let greeting = crate::scene_rendering::heart::reach(cut, approach, f.get("heart.raise"));
    let extra = f.get("heart.extra") as f32 / 20. * (1. - progress);
    let figure = Vec3::new(0., 16., -74. + approach as f32 / 36. + extra);
    let step = ease(f.get("heart.pace") as f32 / 8.);
    let close = ease((progress - 0.65) / 0.35);
    let tone = mix(VIOLET, ICE, 0.31 + 0.63 * greeting);
    let back = figure + Vec3::new(0., 1.19, -0.58);
    f.glow(back, 3.16, tone, 0.53 + 0.28 * greeting);
    // Place the wake behind both boots, including the trailing foot in a long stride.
    f.glow(figure + Vec3::new(0., 0.18, -0.76), 1.43, ICE, 0.25 + 0.16 * step);
    if f.reduced {
        return;
    }
    let beat = ((figure.z + 74.) * 1.5).rem_euclid(1.);
    let foot = if ((figure.z + 74.) * 1.5).floor() as i32 % 2 == 0 { -1. } else { 1. };
    for i in 0..if f.low { 6 } else { 14 } {
        let a = i as f32 * 2.4;
        let p = figure + Vec3::new(foot * 0.16 + beat * a.cos() * 0.61,
            0.07 + 0.17 * (beat * TAU * 0.5).sin(), -0.65 - beat * (0.45 + a.sin() * 0.37));
        f.glow(p, 0.31, ICE, 0.20 * step * (1. - beat));
    }
    let n = if f.low { 14 } else { 31 };
    for side in [-1., 1.] {
        for band in [0., 1.] {
            for i in 0..n {
                let w = (i as f32 / n as f32 + cut * (0.16 + 0.14 * close) + band * 0.47).fract();
                let rise = w * w;
                let spread = 2.28 - 1.24 * close + 0.44 * band;
                let sway = 0.29 * (w * 8. + side * 1.5 + cut * 2.4).sin();
                let x = side * (spread + sway + 1.22 * (rise - 0.43).abs());
                let p = Vec3::new(x, 16. + 4.47 * rise, -69.28 + 0.47 * band);
                let gain = (TAU * 0.5 * w).sin() * (0.43 + 0.23 * greeting + 0.27 * close);
                let hue = if band > 0. { tone } else { mix(VIOLET, ICE, rise) };
                f.glow(p, 0.41 + 0.35 * rise, hue, gain);
                if i % 4 == 0 {
                    f.mote(p, 0.043, [0.8, 0.95, 1.], gain);
                }
            }
        }
        // The same pair of threads appears between the two tracks after the cut.
        let breath = (1. + (cut * 3.9).sin()) * 0.5;
        let origin = figure + Vec3::new(0.83 * side, 1.42, -0.16);
        let dest = Vec3::new(0.55 * side, 17.27, -69.);
        for k in 0..if f.low { 8 } else { 18 } {
            let u = (k as f32 * 0.618 + cut * 0.87).fract();
            let p = origin.lerp(dest, u) + Vec3::new(0.33 * side, 0.27, 0.) * (u * TAU * 0.5).sin();
            f.glow(p, 0.16 + 0.11 * breath, mix(tone, AMBER, close), greeting * (0.95 - 0.66 * u));
        }
    }
}

// Seven curved seams behind the bezel follow the cut stones of heart_ascent.
// As the Fragments arrive in pairs the centre contracts and the seams turn crimson.
// Fade the inner ends before the reflected magician appears at 20 seconds.
fn mirror(f: &mut Frame<'_>, t: f32, pressure: f32, charge: f32, strength: f32) {
    let n = if f.low { 5 } else { 10 };
    let color = mix(VIOLET, ROSE, pressure);
    let reveal = ease((20. - t) / 1.2);
    let throat = 4.65 - reveal * (1.8 + 1.15 * charge + 0.54 * pressure);
    let gain = strength * (0.55 + pressure * 0.23 + charge * 0.22);
    let hub = GLASS - Vec3::Z * 2.6;
    f.glow(hub, 10., [0.006, 0.001, 0.028], gain * reveal);
    f.glow(hub, 3.9, color, charge * gain * reveal * 0.73);
    for arm in 0..7 {
        let bearing = TAU * arm as f32 / 7. - 0.095 * t;
        let edge = GLASS + Vec3::new(bearing.cos(), bearing.sin(), 0.) * 7.22;
        f.glow(edge + Vec3::Z * 0.26, 2.8, ICE, gain * 0.73);
        f.mist(edge - Vec3::Z, 5.5, color, gain * 0.33);
        for i in 0..n {
            let u = (i as f32 + 0.5) / n as f32;
            let a = bearing + u * u * (0.8 + 1.07 * charge + 0.54 * pressure);
            let radius = 6.76 + (throat - 6.76) * u;
            let p = GLASS + Vec3::new(radius * a.cos(), radius * a.sin(), -2.2 * u);
            let pulse = (t * 0.67 + arm as f32 / 7. - u).rem_euclid(1.);
            let glint = (1. - (pulse - 0.5).abs() * 4.).max(0.).powi(2);
            let tint = mix(color, ICE, glint * 0.84);
            let opacity = gain * (0.45 + 0.42 * glint) * (1. - 0.49 * u);
            f.glow(p, if f.low { 2.78 } else { 1.91 }, tint, opacity);
            if !f.low && i % 3 == 0 {
                f.mote(p, 0.115, ICE, glint * gain);
            }
        }
    }
}

// Short trains of starlight descend past the outer rails. Their velocity
// increases smoothly, and the warm layer joins only after the practice wave.
fn rails(f: &mut Frame<'_>, t: f32, pressure: f32, strength: f32) {
    let travel = 4.8 * t + 0.28 * t * t;
    let count = if f.low { 2 } else { 4 };
    let length = if f.low { 4 } else { 6 };
    for side in [-1., 1.] {
        for i in 0..count {
            let seed = i as f32 * 12.27 + side * 3.2;
            let d = (seed - travel).rem_euclid(25.) - f.eye.z;
            let fade = ease((d + f.eye.z - 1.) / 3.)
                * ease((25. - d - f.eye.z) / 4.)
                * ease((65. - d) / 5.);
            let warm = i % 2 == 1;
            let color = if warm {
                mix(AMBER, ROSE, pressure)
            } else {
                ICE
            };
            let gain = strength * fade * if warm { pressure } else { 0.8 };
            let head = Vec3::new(
                side * (5.66 + 0.73 * i as f32),
                d * 0.25 + 2.87 + seed.sin(),
                -d,
            );
            f.mote(head, 0.098, color, gain);
            for j in 0..length {
                let u = j as f32 / length as f32;
                let p = head + Vec3::new(0., 0.25, -1.) * u * (1.2 + pressure);
                f.glow(p, 0.59 - 0.24 * u, color, gain * (1. - u));
            }
        }
    }
}

// A live Fragment grazing the next lane kicks up a fan of splinters at the
// contact step. Keep them on its side of the seam and off the walking surface.
fn flyby(f: &mut Frame<'_>, contact: f32, left: f32, live: i32, color: [f32; 3]) {
    let age = (0.74 - left) / 0.9;
    let count = if f.low { 4 } else { 9 };
    for lane in 0..3 {
        let x = (lane as f32 - 1.) * 3.25;
        let dx = x - f.eye.x;
        if live & (1 << lane) == 0 || !(1.63..4.87).contains(&dx.abs()) {
            continue;
        }
        let profile = 4. * age * (1. - age);
        for i in 0..count {
            let u = i as f32 / count as f32;
            let d = contact * 8. / 3. + 0.5 + u * 1.8 - age;
            let height = 1.15 + profile * (0.35 + 1.2 * u);
            let p = Vec3::new(x - dx.signum() * (0.66 + 0.82 * age), d * 0.25 + height, -d);
            f.glow(p, 0.29 + u * 0.36, mix(ICE, color, u), profile * 0.66);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Mat4;
    use std::collections::BTreeMap;

    #[test]
    fn ascent_respects_phase_motion_and_quality() {
        let eye = Vec3::new(0., 12., -41.6);
        let vp = Mat4::perspective_rh(1.18, 16. / 9., 0.05, 120.)
            * Mat4::look_at_rh(eye, eye + Vec3::new(0., 0.2, -1.), Vec3::Y);
        let sample = |phase, low, reduced, shot, kills| {
            let state = BTreeMap::from([
                ("heart.phase".into(), phase),
                ("heart.ms".into(), 15600),
                ("heart.firelane".into(), 1),
                ("heart.shot".into(), shot),
                ("heart.kills".into(), kills),
            ]);
            let mut out = Vec::new();
            let mut f = Frame {
                out: &mut out,
                eye,
                vp,
                t: 0.,
                low,
                reduced,
                wave: 0.,
                state: &state,
                limit: 380,
            };
            append(&mut f);
            assert_eq!(f.limit, 380);
            assert!(out.iter().all(|p| p.position.iter().all(|v| v.is_finite())));
            out.len()
        };
        for phase in [0, 3, 5] {
            assert_eq!(sample(phase, false, false, 150, 0), 0);
        }
        for low in [false, true] {
            let n = sample(2, low, false, 0, 0);
            assert!(n > 2 && n <= if low { 95 } else { 210 });
            assert_eq!(sample(2, low, true, 0, 0), 2);
        }
        let full = sample(1, false, false, 150, 0);
        let low = sample(1, true, false, 150, 0);
        assert!(low > 0 && low < full && low <= 95 && full <= 210);
        // Reduced motion retains the caster and projectile cues with no
        // spinning trails. Killing one lane removes only its warning.
        let both = sample(1, false, true, 0, 0);
        let one = sample(1, false, true, 0, 1 << 15);
        assert!(one > 0 && one < both && both < full);
        assert_eq!(sample(1, false, true, 0, 3 << 15), 0);
        assert_eq!(sample(1, false, true, 150, 0), both + 1);
    }
}
