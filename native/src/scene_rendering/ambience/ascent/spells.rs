//! Stair spells use the gameplay anchor and collision width. Fire and glass
//! remain legible over the mirror, while the foot of the spell marks its lane.
use super::{AMBER, ASCENT_ECHOES, FRAGMENT_COLORS, Frame, ICE, ROSE, ease, mix, score};
use glam::Vec3;
use std::f32::consts::TAU;

const WHITE: [f32; 3] = [1., 0.96, 0.85];

pub(super) fn incoming(f: &mut Frame<'_>) {
    let kills = f.get("heart.kills");
    for (row, _, lanes, color) in ASCENT_ECHOES {
        let remaining = score::ROWS[row].0 - f.get("heart.ms");
        if !(1..=2000).contains(&remaining) {
            continue;
        }
        let live = lanes & !(kills >> (3 * row));
        if live.count_ones() == 2 && score::linked(remaining) {
            let mut pair = (0..3).filter(|i| live & (1 << i) != 0).map(|lane| {
                let lead = f.get("heart.lead") == lane as i32 + 1;
                Vec3::from_array(score::anchor(row, lane, lead, 1. - remaining as f32 / 2000.))
            });
            if let (Some(a), Some(b)) = (pair.next(), pair.next()) {
                let count = if f.low { 9 } else { 19 };
                for k in 0..=count {
                    let u = k as f32 / count as f32;
                    let y = 1.85 * u * (1. - u);
                    let pulse = if f.reduced { 0.5 } else { (u * TAU - remaining as f32 * 0.017).sin() };
                    f.glow(a.lerp(b, u) + Vec3::Y * y, 0.17 + pulse * 0.05, mix(AMBER, WHITE, u), 0.83);
                }
            }
        }
        for lane in 0..3 {
            if live & (1 << lane) == 0 {
                continue;
            }
            let lead = f.get("heart.lead") == lane as i32 + 1;
            let age = 1. - remaining as f32 / 2000.;
            let body = Vec3::from_array(score::anchor(row, lane, lead, age));
            let depth = score::ROWS[row].0 as f32 * 0.064 / 24.;
            let step = Vec3::new((lane as f32 - 1.) * 3.25, depth * 0.25 + 0.23, -depth);
            let spell = score::shader(row);
            let width = score::half_width(spell, lead) * 3.25;

            // Two broken strokes delimit the dangerous part of the step.
            // Leave the middle clear so the player can see a missing stair.
            let warning = ease(age / 0.12) * ease((1. - age) / 0.27);
            for side in [-1., 1.] {
                for i in 0..if f.low { 2 } else { 4 } {
                    let u = i as f32;
                    let p = step + Vec3::new(side * (width - 0.12), 0.07 * u, -0.28 * u);
                    f.glow(p, 0.54, color, warning * (0.79 - u * 0.12));
                }
            }
            let spool = ease(age / 0.35) * ease((0.82 - age) / 0.17);
            // Warm the staff side, then separate the cast from the body.
            let origin = body + Vec3::new(-0.44, 0.54, 0.52);
            f.glow(origin, 0.6 + 0.4 * spool, color, 0.55 * spool);
            if age < 0.54 {
                continue;
            }
            let u = ((age - 0.66) / 0.34).clamp(0., 1.);
            let expansion = ease((age - 0.54) / 0.26);
            let head = origin.lerp(step + Vec3::Y * 1.05, u);
            let gain = ease((age - 0.54) / 0.095) * ease((1. - age) / 0.12);
            f.glow(head, 0.84, color, gain * 0.61);
            if f.reduced {
                continue;
            }
            let count = if f.low { 11 } else { 21 };
            let mut dot = |offset: Vec3, tint: [f32; 3], broad: bool| {
                let diam = if broad { 0.45 } else { 0.24 };
                f.glow(head + offset * expansion, diam, tint, gain * 0.78);
            };
            for j in 0..count {
                let k = j as f32 / (count - 1) as f32;
                let x = k * 2. - 1.;
                let a = k * TAU;
                let edge = mix(color, WHITE, 0.35 * (1. - x.abs()));
                match spell {
                    // Chroma splits one stroke into offset paint ribbons.
                    0 => {
                        let swatch = [ROSE, ICE, AMBER][j % 3];
                        let y = (a + age * 8. + (j % 3) as f32 * 2.1).sin();
                        dot(
                            Vec3::new(x * width * 0.83, y * 0.48, -x * x * 0.89),
                            swatch,
                            true,
                        );
                    }
                    // Textura folds a pair of green braces across the lane.
                    1 => {
                        let y = if j % 2 == 0 { 1. } else { -1. };
                        dot(
                            Vec3::new(x * width * 0.88, y * (0.91 - 0.64 * x.abs()), -0.04),
                            edge,
                            true,
                        );
                    }
                    // Terra's central spine pulls smaller splinters up behind it.
                    2 => {
                        let tooth = (j % 3) as f32 - 1.;
                        let y = -0.94 + (2.2 - 0.68 * tooth.abs()) * k;
                        dot(Vec3::new(tooth * 0.57, y, 0.4 * k), edge, true);
                    }
                    // Lumina contracts into a searing cross with a long arm.
                    3 => {
                        let ray = if j % 2 == 0 {
                            Vec3::X * width
                        } else {
                            Vec3::Y * 1.06
                        };
                        dot(ray * x, mix(WHITE, color, x.abs()), true);
                    }
                    // Velora descends in a corkscrew above a thin landing.
                    4 => {
                        let (s, c) = (2. * a + age * 15.).sin_cos();
                        dot(Vec3::new(c * width * 0.67, x * 1.19, s * 0.45), edge, false);
                    }
                    // Specula sends two opposing crescents across the mirror.
                    5 => {
                        let s = if j % 2 == 0 { 1. } else { -1. };
                        dot(
                            Vec3::new(s * width * (0.91 - 0.51 * x * x), x * 0.95, 0.23 * x),
                            edge,
                            true,
                        );
                    }
                    // Ignis sweeps a low flame front across the whole step.
                    _ => {
                        let h = 0.41 * (a * 4. + u * 6.).sin() + 0.61 * x * x;
                        dot(
                            Vec3::new(x * width * 0.89, h - 0.4, -h),
                            mix(color, AMBER, k),
                            true,
                        );
                    }
                }
            }
        }
    }
}

pub(super) fn ignis(f: &mut Frame<'_>) {
    let remaining = f.get("heart.shot");
    if !(1..=300).contains(&remaining) {
        return;
    }
    let lane = f.get("heart.firelane").clamp(0, 2) as usize;
    let lead = f.get("heart.lead") == lane as i32 + 1;
    let event = f.get("heart.fracture");
    let eye = f.eye + Vec3::Y * (f.get("heart.stumble") as f32 * 0.0004);
    let head = Vec3::from_array(score::fire(
        eye.to_array(),
        f.get("heart.ms"),
        remaining,
        lane,
        lead,
        event,
    ));
    let age = 1. - remaining as f32 / 300.;
    if event > 0 && remaining < score::BURST {
        let spell = score::shader((event - 1) as usize / 3);
        let tint = FRAGMENT_COLORS[spell];
        let burst = 1. - remaining as f32 / score::BURST as f32;
        f.glow(head, 2.4, WHITE, (1. - burst) * 0.69);
        let linked = f.get("heart.link");
        if linked > 0 {
            let peer = ((linked - 1) % 3) as usize;
            let body = score::shattered((linked - 1) as usize / 3, peer,
                f.get("heart.lead") == peer as i32 + 1, f.get("heart.ms") + remaining - 300);
            let end = Vec3::from_array(body);
            let progress = ((score::BURST - remaining) as f32 / (score::BURST - score::RETURN) as f32).min(1.);
            let n = if f.low || f.reduced { 8 } else { 20 };
            for j in 0..=n {
                let u = progress * j as f32 / n as f32;
                f.glow(head.lerp(end,u) + Vec3::Y * (1.85 * u * (1. - u)), 0.38,
                    mix(AMBER, WHITE, u), 0.92 * (1. - burst));
            }
            f.glow(end, 2.5, AMBER, (1. - (remaining - score::RETURN).abs() as f32 / 55.).max(0.) * 0.7);
        }
        if f.reduced {
            return;
        }
        for i in 0..if f.low { 7 } else { 17 } {
            let (s, c) = (i as f32 * 2.39996).sin_cos();
            let radius = 0.48 + burst * (0.7 + (i % 5) as f32 * 0.16);
            let p = head + Vec3::new(c, s, 0.48 * c) * radius;
            f.glow(p, 0.41, mix(tint, AMBER, burst), 0.93 * (1. - burst));
        }
        return;
    }
    let gain = ease((1. - age) * 3.);
    f.glow(head, 0.86 + 0.92 * age, AMBER, gain * 0.63);
    if f.reduced {
        return;
    }
    let n = if f.low { 6 } else { 14 };
    for i in 0..n {
        let u = i as f32 / n as f32;
        let (s, c) = (i as f32 * 2.4 + age * 1.85).sin_cos();
        let radius = 0.13 + u * age * 0.29;
        let tail = age * u * 2.6;
        let p = head + Vec3::new(c * radius, s * radius - tail * 0.25, tail);
        f.glow(p, 0.19 - 0.09 * u, mix(AMBER, ROSE, u), gain * (1. - u));
    }
}
