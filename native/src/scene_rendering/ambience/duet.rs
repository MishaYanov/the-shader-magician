//! Magic travels with the performed motion. Use the encounter clocks so a
//! late click, a repeated approach or a pause cannot play a second impact.
use super::{Frame, ease, mix};
use crate::scene_rendering::heart::{BEATS, PAIRS, runner};
use glam::Vec3;
use std::f32::consts::PI;

type Tint = [f32; 3];
const PEARL: Tint = [1., 0.94, 0.78];
const NULL: Tint = [0.57, 0.21, 1.];
const CHROMA: Tint = [1., 0.14, 0.46];
const TEXTURA: Tint = [0.12, 1., 0.46];
const TERRA: Tint = [1., 0.39, 0.065];
const LUMINA: Tint = [1., 0.82, 0.1];
const VELORA: Tint = [0.22, 0.86, 1.];
const SPECULA: Tint = [0.68, 0.32, 1.];
const IGNIS: Tint = [1., 0.105, 0.018];
pub(super) const SPELLS: [Tint; 7] = [CHROMA, TEXTURA, TERRA, LUMINA, VELORA, SPECULA, IGNIS];
pub(super) const HANDOFFS: [Tint; 6] = [TEXTURA, TERRA, LUMINA, SPECULA, IGNIS, PEARL];

pub(super) fn append(f: &mut Frame<'_>) {
    let limit = f.limit;
    f.limit = limit.min(f.out.len() + if f.low { 95 } else { 210 });
    match f.get("heart.phase") {
        3 => {
            if !f.reduced && f.get("heart.ms") < 840 {
                let age = f.get("heart.ms") as f32 / 840.;
                let t = age * 0.84;
                let n = if f.low { 17 } else { 41 };
                for upper in [false, true] {
                    let foot = Vec3::from_array(runner(t, t, upper));
                    let hue = if upper { CHROMA } else { NULL };
                    let side = if upper { 1. } else { -1. };
                    for i in 0..n {
                        let lag = i as f32 / n as f32;
                        let u = ease((age - lag * 0.51) / 0.46);
                        let bend = Vec3::new(side * 0.92, 1.43 * side, -0.5) * (PI * u).sin();
                        let p = Vec3::new(200. + 0.48 * side, 2.75, 0.)
                            .lerp(foot + Vec3::new(-0.38, 1.2, -0.33), u) + bend;
                        if age >= lag * 0.51 && u < 1. {
                            f.glow(p, 0.83, mix(VELORA, hue, u), 0.77 * (1. - lag));
                        }
                    }
                    f.glow(foot + Vec3::Y, 2.73, hue, 0.71 * (1. - age));
                }
            }
            exchange(f);
            // Fill only unused samples after contacts and spell work.
            corona(f);
        }
        4 => reunion(f),
        _ => (),
    }
    f.limit = limit;
}

// The dial is part of heart-vault, 20 m behind the meeting point. Seven
// embers sit in its engraving. Chroma opens the dial, Velora joins on the
// glide, and five more colors arrive on successful handoffs. The central
// crystal inherits this same palette as the two walkways converge.
fn corona(f: &mut Frame<'_>) {
    if f.reduced {
        return;
    }
    let t = f.get("heart.ms") as f32 * 0.001;
    let strength = ease(t / 1.5) * ease((55. - t) / 2.);
    if strength <= 0. {
        return;
    }
    let done = f.get("heart.done");
    let sun = Vec3::new(188.90, 8.35, -19.78);
    let active = SPELLS[(f.get("heart.shader").clamp(1, 7) - 1) as usize];
    let contact = f.get("heart.success") as f32 / 1100.;
    let impact = ease((1. - contact) * 3.) * ease(contact * 1.5);
    let colors = [CHROMA, TEXTURA, TERRA, VELORA, LUMINA, SPECULA, IGNIS];
    let gates = [0, 1, 2, 2, 3, 4, 5];
    for (i, color) in colors.into_iter().enumerate() {
        let entered = match i {
            0 => 1.,
            3 => ease(t - 23.5),
            _ if done == gates[i] => ease((1. - contact) * 2.),
            _ if done > gates[i] => 1.,
            _ => 0.,
        };
        if entered == 0. {
            continue;
        }
        let a = PI * 0.5 - 2. * PI * i as f32 / 7.;
        let dir = Vec3::new(a.cos(), a.sin(), 0.);
        let pos = sun + dir * 3.37;
        let gain = strength * entered;
        f.glow(pos, 3.4 + impact * 1.5, color, 0.96 * gain);
        f.mote(pos, 0.26, PEARL, gain);
        let n = if f.low { 3 } else { 6 };
        for k in 1..=n {
            let u = k as f32 / n as f32;
            let dist = (2.6 + 0.52 * (t * 1.6 + 3. * a).sin() + impact * 2.3) * u;
            f.glow(
                pos + dir * dist,
                1.21 - 0.82 * u,
                color,
                0.72 * gain * (1. - 0.64 * u),
            );
        }
    }
    // Two streams of sky light weave out of the dial behind the upper path.
    // Leave silhouettes and the lower obstacle cues completely in front.
    let n = if f.low { 22 } else { 48 };
    for side in [-1., 1.] {
        for i in 0..n {
            let u = i as f32 / n as f32;
            let a = u * 9.8 - t * 0.92;
            let y = 1.18 * (a * 0.6).sin() + side * (a.sin() * 1.86 + 0.64);
            let p = sun + Vec3::new(3.2 + 33. * u, y + (u * PI).sin() * 1.83, 0.64 + 2. * u);
            let spark = (u * 3. - 0.54 * t + side * 0.2).rem_euclid(1.);
            let gain = strength
                * (1. - ease((u - 0.71) / 0.29))
                * (0.31 + impact * 0.31 + 0.50 * spark.powi(5));
            let color = if side > 0. {
                active
            } else {
                mix(NULL, PEARL, 0.32)
            };
            f.glow(p, 2.4 + 0.68 * a.sin(), color, gain);
            if i % 4 == 0 {
                f.mote(p + Vec3::Y * (spark - 0.5) * 1.45, 0.104, PEARL, gain);
            }
        }
    }
}

fn exchange(f: &mut Frame<'_>) {
    let t = f.get("heart.ms") as f32 * 0.001;
    let travel = f.get("heart.travel") as f32 * 0.001;
    let merge = ease((t - 55.) / 4.);
    let heart = Vec3::new(200., 2.75 - 1.4 * merge, 0.);
    let lower = Vec3::from_array(runner(t, travel, false));
    let upper = Vec3::from_array(runner(t, travel, true));
    let done = f.get("heart.done") as usize;
    let success = f.get("heart.success");
    let Some(&beat) = BEATS.get(done) else { return };
    let charge = ease((t - beat + 1.72) / 1.72);
    let tint = HANDOFFS[done];
    let partner = SPELLS[(f.get("heart.shader").clamp(1, 7) - 1) as usize];
    if let Some(age) = crossing_age(t) {
        crossing(f, lower, upper, partner, age);
    }
    // The point of a failed click stays at the lower hand. A successful
    // exchange draws color in from both paths and reaches the shared relic.
    if success == 0 && f.get("heart.cast") > 0 {
        let p = lower + Vec3::new(0.65, 1.4 + f.get("heart.lower").max(0) as f32 * 0.001, 0.);
        let age = 1. - f.get("heart.cast") as f32 / 350.;
        for i in 0..if f.reduced { 1 } else { 6 } {
            let a = 2.4 * i as f32;
            let drift = if f.reduced { 0. } else { age };
            let offset = Vec3::new(0.43 + 0.36 * a.cos(), 0.4 * a.sin() - drift, 0.15);
            f.mote(p + offset * drift, 0.094, [0.06, 0.015, 0.13], 1. - age);
        }
    }

    if success > 0 && done > 0 {
        // Success is set at the accepted click, 350 ms before the obstacle clears.
        // Misses and early clicks can also set heart.cast. Never celebrate those.
        let color = HANDOFFS[done - 1];
        if f.reduced {
            f.glow(heart, 1.92, color, 0.42);
            return;
        }
        if success > 750 {
            let u = (1100 - success) as f32 / 350.;
            let hand =
                lower + Vec3::new(0.65, 1.4 + f.get("heart.lower").max(0) as f32 * 0.001, 0.);
            let other = upper + Vec3::new(0.91, 1.63 + f.get("heart.upper").max(0) as f32 * 0.001, 0.);
            // The original returns the partner color from the far side. Both
            // strands make contact exactly when the timed obstruction clears.
            let count = if f.low { 11 } else { 24 };
            for i in 0..count {
                let tail = i as f32 / count as f32;
                let v = u - 0.7 * tail;
                if v < 0. {
                    break;
                }
                let p = other.lerp(heart, v) + Vec3::new(0.89, -0.16, 0.47) * (PI * v).sin();
                let power = 1. - tail;
                f.glow(p, 0.43 + 0.48 * power, mix(color, PEARL, v), 0.71 * power);
                if i % 3 == 0 {
                    f.mote(p, 0.082, PEARL, power);
                }
            }
            // Draw the light out of the player's hand into the shared object.
            // The HUD already carries the two thin lines between the actors.
            f.glow(hand, 1.46, NULL, 0.68 * (1. - u));
            f.glow(heart, 1.1 + 1.9 * u, color, 0.63 * u);
            for side in [-1., 1.] {
                let count = if f.low { 15 } else { 30 };
                for i in 0..count {
                    let tail = i as f32 / count as f32;
                    let v = u - 0.56 * tail;
                    if v < 0. {
                        break;
                    }
                    let bow = (PI * v).sin();
                    let p = hand.lerp(heart, v)
                        + Vec3::new(0., 0.36 + side * 0.43, -1.12 + side * 0.41) * bow;
                    f.glow(
                        p,
                        0.35 + 0.48 * (1. - tail),
                        mix(NULL, color, v),
                        0.62 * (1. - tail),
                    );
                }
            }
        } else {
            release(f, heart, done, color, 1. - success as f32 / 750.);
        }
    } else if t >= 53. {
        gather(f, heart, t, charge);
    } else if charge > 0. {
        // A little reflected light behind the actual target. Leave the fracture,
        // glyph, closing timing marks and lower-right action prompt unobscured.
        f.glow(heart - Vec3::Z * 0.47, 2.4, tint, 0.38 * charge);
        f.glow(lower + Vec3::new(0.65, 1.38, 0.), 1.2, NULL, 0.46 * charge);
        if !f.reduced {
            for side in [-1., 1.] {
                let n = if f.low { 8 } else { 21 };
                for i in 0..n {
                    let q = (i as f32 / n as f32 - t * 0.61).rem_euclid(1.);
                    let p = heart
                        + Vec3::new(
                            side * (0.66 + 4.7 * q),
                            side * (q * PI).sin() * 0.6,
                            -1. - q * 1.3,
                        );
                    let a = charge * (PI * q).sin();
                    f.glow(p, 0.68, tint, 0.28 * a);
                    f.mote(p, 0.052, PEARL, 0.83 * a);
                }
            }
        }
    }
    if f.reduced || t >= 55. {
        return;
    }
    let shader = f.get("heart.shader");
    if shader == 5 && (23.5..25.5).contains(&t) && f.get("heart.upper") > 0 {
        // Velora: a short, glassy waterfall as the partner crosses the prism.
        let foot = upper + Vec3::Y * (f.get("heart.upper") as f32 * 0.001);
        let n = if f.low { 12 } else { 32 };
        for i in 0..n {
            let a = (i as f32 / n as f32 + travel * 1.37).fract();
            let p = foot - Vec3::new(0.15 + 2.25 * a, a * a * 0.96, 0.31 * (a * 12.).sin());
            f.glow(p, 0.55, mix(VELORA, NULL, a), 0.56 * (1. - a));
        }
    }
    footwork(f, lower, travel, shader);
}

// The encounter rewinds a missed slide and resets a missed jump in the
// crossing tick. Reaching this short interval therefore confirms both poses,
// even on the final pair or after a retry. Free jumps cannot trigger it.
fn crossing_age(t: f32) -> Option<f32> {
    PAIRS.iter().find_map(|&(at, _)| {
        let age = (t - at) / 0.83;
        (0. ..1.).contains(&age).then_some(age)
    })
}

fn crossing(f: &mut Frame<'_>, lower: Vec3, upper: Vec3, color: Tint, age: f32) {
    let power = 1. - ease((age - 0.45) / 0.55);
    let middle = lower.lerp(upper, 0.5) + Vec3::new(-0.58, 0.62, 0.);
    for (origin, sign, hue) in [(lower, -1., NULL), (upper, 1., color)] {
        // Trace the wake from behind each moving silhouette. The two colors
        // tie a knot in the clear space between the causeways.
        let p = origin + Vec3::new(-0.48, 0.63, 0.1);
        f.glow(p, 1.38, hue, 0.62 * power);
        if f.reduced {
            continue;
        }
        let n = if f.low { 13 } else { 27 };
        for k in 0..n {
            let lag = k as f32 / n as f32;
            let u = (age - lag * 0.4) / 0.56;
            if !(0. ..=1.).contains(&u) {
                continue;
            }
            let angle = PI * u;
            let curve = Vec3::new(-1.57, 0.83 * sign, 0.41 * sign) * angle.sin()
                + Vec3::Y * (0.43 * sign * (angle * 2.).sin());
            let point = p.lerp(middle, u) + curve;
            let strength = (1. - lag) * power;
            f.glow(point, 0.43 + strength * 0.4, mix(hue, PEARL, 0.64 * u), 0.76 * strength);
            if k % 4 == 0 {
                f.mote(point, 0.07, PEARL, strength);
            }
        }
    }
    let joined = ease((age - 0.4) / 0.16) * power;
    f.glow(middle, 2.46, color, 0.78 * joined);
    f.glow(middle, 0.76, PEARL, joined);
}

fn footwork(f: &mut Frame<'_>, foot: Vec3, travel: f32, shader: i32) {
    let land = f.get("heart.land");
    let slide = f.get("heart.slide");
    let jump = f.get("heart.jump");
    let (age, power) = if land > 0 {
        let u = 1. - land as f32 / 210.;
        (u, 1. - u * u)
    } else if slide > 0 || jump > 0 {
        let u = 1. - (slide + jump) as f32 / 900.;
        (u, (u * PI).sin())
    } else {
        return;
    };
    let color = if shader == 1 { CHROMA } else { NULL };
    let lift = f.get("heart.lower").max(0) as f32 * 0.001;
    let n = if f.low { 12 } else { 28 };
    for i in 0..n {
        let k = i as f32 * 2.399;
        let u = (i as f32 / n as f32 + travel * 1.8).fract();
        let d = if land > 0 {
            Vec3::new(
                (0.33 + age) * k.cos() - 0.6 * age,
                0.08 + 0.51 * (age * PI).sin() * u,
                k.sin() * 0.56,
            )
        } else {
            Vec3::new(
                -0.15 - 2.38 * u,
                0.08 + lift * (1. - u) + u * (0.19 + 0.17 * k.sin()),
                0.43 * k.cos(),
            )
        };
        let p = foot + d;
        let tint = if shader == 1 && i % 2 == 0 {
            VELORA
        } else {
            color
        };
        f.glow(p, 0.49, tint, 0.59 * power * (1. - u));
        f.mote(p, 0.065, PEARL, power * (1. - u));
    }
}

// Three pairs of strokes. Each spell has its own silhouette and acceleration.
// Keep the light behind the actors and away from the approaching obstacles.
fn release(f: &mut Frame<'_>, center: Vec3, done: usize, color: Tint, u: f32) {
    let life = 1. - u;
    let flare = center - Vec3::Z * 0.42;
    f.glow(flare, 5.1, color, life * life * 0.78);
    f.glow(flare, 1.9, PEARL, life.powi(4));
    let n = if f.low { 8 } else { 19 };
    for j in 0..6 {
        let side = if j % 2 == 0 { -1. } else { 1. };
        let tier = (j / 2) as f32;
        for i in 0..n {
            let trail = i as f32 / n as f32;
            let t = u - 0.46 * trail;
            if t < 0. {
                break;
            }
            let x = (1. - (1. - t).powi(3)) * side;
            let bow = (PI * t).sin();
            let (offset, hue) = match done {
                // The binding unravels into green curling tendrils.
                1 => (
                    Vec3::new(
                        x * (3.4 + tier * 1.27),
                        bow * ((t * 10. + tier * 2.1).sin() * 0.7 + 0.64 - tier * 0.65),
                        -t,
                    ),
                    LUMINA,
                ),
                // Three steps run up each side of the rising causeway.
                2 => (
                    Vec3::new(
                        x * (1.6 + tier * 0.64),
                        -2.52 * ease(t * 6.) + (1.47 + tier * 0.51) * ease((t - 0.15) / 0.65),
                        0.17 - tier * 0.33,
                    ),
                    VELORA,
                ),
                // Lumina opens a golden fan.
                3 => (
                    Vec3::new(
                        x * (1.4 + tier * 1.91),
                        (4.97 - 1.95 * tier) * t + 0.56 * bow,
                        -2.2 * t,
                    ),
                    PEARL,
                ),
                // The reflected bolt splits once and changes direction.
                4 => (
                    Vec3::new(
                        x * (4.15 + tier * 0.87),
                        side * (1.9 - 0.63 * tier) * (1. - (t * 3.8 - 1.).abs()),
                        -1.45 * bow,
                    ),
                    VELORA,
                ),
                // Ignis leaves the barrier as falling cinders.
                _ => (
                    Vec3::new(
                        x * (4.7 - tier * 0.86),
                        (3.9 + tier * 1.87) * t - 6.47 * t * t,
                        -2.1 * t,
                    ),
                    LUMINA,
                ),
            };
            let p = flare + offset;
            let alpha = (1. - trail) * ease(life * 2.4);
            f.glow(
                p,
                0.51 + 0.52 * alpha,
                mix(color, hue, 0.61 * t),
                alpha * 0.66,
            );
            if i % 4 == 0 {
                f.mote(p, 0.077, PEARL, alpha);
            }
        }
    }
}

// As the walkways draw together, seven trails arrive from the two horizons.
// Leave an open space at the heart for the reach cue and the bare hands.
fn gather(f: &mut Frame<'_>, center: Vec3, t: f32, ready: f32) {
    let arrival = ease((t - 53.) / 3.8);
    let halo = center - Vec3::Z * 0.6;
    f.glow(halo, 2.39, PEARL, arrival * (0.28 + 0.27 * ready));
    if f.reduced {
        return;
    }
    let n = match (f.low, t < 55.) {
        (true, true) => 7,
        (true, false) => 9,
        (false, true) => 16,
        (false, false) => 21,
    };
    for (j, tint) in SPELLS.into_iter().enumerate() {
        let offset = j as f32 * 0.13;
        let side = if j % 2 == 0 { 1. } else { -1. };
        let branch = (j / 2) as f32;
        let drift = (t - 53. - offset).max(0.);
        let power = ease(drift * 0.83);
        for i in 0..n {
            let q = (i as f32 / n as f32 + drift * 0.34).fract();
            let u = 1. - q;
            let a = power * (u * PI).sin();
            let height =
                (0.66 + branch * 0.92) * (u * 2.83).sin() + 0.24 * (8. * u + drift * 2.).sin();
            let reach = (1. - arrival) * 8.4 + 4.7;
            let p = halo
                + Vec3::new(
                    side * (0.29 + reach * u),
                    height * if j < 4 { 1. } else { -0.51 },
                    -2.85 * u,
                );
            f.glow(p, 0.36 + 0.55 * u, tint, 0.36 * a);
            if i % 4 == 0 {
                f.mote(p, 0.043, mix(tint, PEARL, 0.61), a);
            }
        }
    }
}

// Phase four cuts to the mirror landing. The hand is left of the original's
// face. Fan the colors out behind him and let them fall to the stones as gold.
fn reunion(f: &mut Frame<'_>) {
    let t = f.get("heart.cut") as f32 / 60.;
    let hand = Vec3::new(-0.36, 17.03, -70.6);
    let fade = ease((3. - t) / 0.68);
    f.glow(hand, 0.88, LUMINA, 0.51 * fade);
    f.glow(hand, 0.21, PEARL, 0.92 * fade);
    if f.reduced {
        for side in [-1., 1.] {
            f.glow(Vec3::new(side * 1.45, 17.6, -71.9), 3.1, PEARL, 0.16 * fade);
        }
        return;
    }
    // Reach lights the hand immediately. The streamers linger after the
    // screen-space contact spark, clear of the expression and caption.
    let n = if f.low { 8 } else { 18 };
    let embers = if f.low { 4 } else { 10 };
    let origin = hand - Vec3::Z * 0.93;
    f.glow(origin, 4.63, LUMINA, 0.61 * fade * (1. - ease(t / 1.15)));
    for (j, tint) in SPELLS.into_iter().enumerate() {
        let k = j as f32;
        let side = if j % 2 == 0 { -1. } else { 1. };
        let tier = (j / 2) as f32;
        let delay = 0.06 * k;
        let arc = |u: f32| {
            let x = side * (1.2 + 1.18 * tier) * (1. - (1. - u).powi(3));
            let y = (5.6 + 0.78 * tier) * u - (3.45 + 1.56 * tier) * u * u;
            origin + Vec3::new(x + 0.36 * u, y, -u * (2.5 + 0.44 * tier))
        };
        for i in 0..n {
            let lag = i as f32 / n as f32;
            let u = (t - delay - 0.54 * lag) / 1.35;
            if !(0. ..1.).contains(&u) {
                continue;
            }
            let p = arc(u);
            let power = (1. - lag) * ease((1. - u) * 3.3);
            f.glow(
                p,
                0.38 + power * 0.51,
                mix(tint, PEARL, u * 0.64),
                0.73 * power,
            );
            if i == 0 {
                f.mote(p, 0.079, PEARL, power);
            }
        }
        for i in 0..embers {
            let v = (i as f32 + 0.5) / embers as f32;
            let phase = k * 2.43 + v * 21.37;
            let age = t - delay - v * 1.29;
            if age < 0. {
                continue;
            }
            let mut p = arc(v);
            let drift = Vec3::new(
                side * (0.41 + 0.34 * phase.sin()),
                0.43 * phase.cos() - age * 0.87,
                0.82,
            );
            p += drift * age;
            p.y = p.y.max(16.07);
            let a = fade * ease(age * 6.) * (0.76 + 0.24 * (4. * age + phase).cos());
            f.glow(p, 0.18 + 0.163 * v, mix(tint, LUMINA, ease(age)), a);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Mat4;
    use std::collections::BTreeMap;

    #[test]
    fn crossing_only_rewards_completed_pairs() {
        for (t, jump) in PAIRS {
            assert_eq!(crossing_age(t), Some(0.));
            assert!(crossing_age(t + 0.47).is_some());
            assert_eq!(crossing_age(t + 0.84), None);
            assert_eq!(crossing_age(t - 0.02), None);
            // A missed arch rewinds 1.5 seconds. Missing a jump exits the duet.
            assert_eq!(crossing_age(if jump { 0. } else { t - 1.5 }), None);
        }
    }

    #[test]
    fn performed_handoffs_and_reunion_respect_the_particle_budget() {
        for low in [false, true] {
            for reduced in [false, true] {
                for (i, beat) in BEATS.into_iter().enumerate() {
                    let eye = if i == 5 {
                        Vec3::new(0., 17.6, -65.5)
                    } else {
                        Vec3::new(200., 4.55, 11.45)
                    };
                    let vp = Mat4::perspective_rh(1.18, 16. / 9., 0.05, 120.)
                        * Mat4::look_at_rh(eye, eye - Vec3::Z, Vec3::Y);
                    for age in [0, 210, 350, 580, 960, 1760, 2600] {
                        let state = BTreeMap::from([
                            ("heart.phase".into(), if i == 5 { 4 } else { 3 }),
                            ("heart.ms".into(), (beat * 1000.) as i32 + age),
                            ("heart.cut".into(), age * 60 / 1000),
                            ("heart.done".into(), i as i32 + 1),
                            ("heart.success".into(), (1100 - age).max(0)),
                        ]);
                        let mut out = Vec::new();
                        let mut f = Frame {
                            out: &mut out,
                            eye,
                            vp,
                            state: &state,
                            t: 0.,
                            wave: 0.,
                            low,
                            reduced,
                            limit: 512,
                        };
                        append(&mut f);
                        assert_eq!(f.limit, 512);
                        if age <= 960 || i == 5 {
                            assert!(!out.is_empty());
                        }
                        assert!(
                            out.len()
                                <= if reduced {
                                    4
                                } else if low {
                                    95
                                } else {
                                    210
                                }
                        );
                        assert!(out.iter().all(|p| p.position.iter().all(|x| x.is_finite())
                            && (0.0..=1.).contains(&p.opacity)));
                    }
                }
            }
        }
    }
}
