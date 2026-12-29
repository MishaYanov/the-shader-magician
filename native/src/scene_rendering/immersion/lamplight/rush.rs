//! City combat responses use the fixed simulation tick and committed target.
use super::{AMBER, CREAM, Frame, Light, rules, spells};
use glam::Vec3;
use std::f32::consts::TAU;

const HOT: [f32; 3] = [1., 0.074, 0.14];
const EMBER: [f32; 3] = [1., 0.22, 0.043];

pub(super) fn draw(f: &mut Frame, scattered: Option<(i32, Vec3)>, lights: &mut Vec<Light>) {
    let limit = f.limit;
    f.limit = limit.min(f.out.len() + if f.low { 37 } else { 81 });
    bellows(f);
    let tick = f.get("city.tick");
    if let Some((at, foot)) = scattered
        && (0..36).contains(&(tick - at))
    {
        let u = (tick - at) as f32 / 36.;
        let p = foot + Vec3::Y * 1.7;
        let power = 1. - u * u;
        f.glow(p, 3.75, EMBER, power * 0.81);
        spells::light(lights, f.eye, p, EMBER, 6.4 * power, 4.6);
        if !f.reduced {
            for i in 0..if f.low { 10 } else { 23 } {
                let a = i as f32 * 2.4;
                let ray = Vec3::new(a.cos(), 1.73 - 1.95 * u, a.sin());
                let q = p + ray * u.sqrt() * (1.57 + 0.7 * (a * 3.14).cos());
                f.glow(q, 0.69, EMBER, 0.82 * power);
                f.mote(q, 0.126 * power, CREAM, power);
            }
        }
    }
    if f.get("city.flight") > 0 && f.get("city.cast") > 16 {
        let origin = Vec3::new(
            f.get("city.fromx") as f32 * 0.001,
            1.27,
            f.get("city.fromz") as f32 * 0.001,
        );
        let target = Vec3::new(
            f.get("city.tox") as f32 * 0.001,
            1.27,
            f.get("city.toz") as f32 * 0.001,
        );
        let dir = (target - origin).normalize_or_zero();
        let u = f.get("city.flight") as f32 / 12.;
        let hand = origin + dir * 0.93;
        f.glow(hand, 2.83, AMBER, 0.89 * u);
        f.glow(hand, 0.94, CREAM, u);
        spells::light(lights, f.eye, hand, AMBER, 6.9 * u, 4.3);
    }
    let mode = f.get("city.bull");
    let delay = f.get("city.delay") as f32;
    let yaw = f.get("city.turn") as f32 * 0.001;
    let bull = Vec3::new(
        f.get("city.bx") as f32 * 0.001,
        0.14,
        f.get("city.bz") as f32 * 0.001,
    );
    let front = Vec3::new(yaw.cos(), 0., -yaw.sin());
    let across = front.cross(Vec3::Y);
    if mode == 1 || mode == 2 {
        let power = if mode == 1 { 1. - delay / 90. } else { 1. };
        let nose = bull + front * 2.16 + Vec3::Y * 1.68;
        spells::light(lights, f.eye, nose, HOT, 3.4 + power * 4.7, 4.8);
        for side in [-1., 1.] {
            let horn = nose + front * 0.18 + across * side * 1.32;
            f.glow(horn, 1.1 + 0.78 * power, HOT, 0.46 + power * 0.47);
            f.glow(horn, 0.48, CREAM, power);
        }
        // Keep the committed line on the paving while the bull moves.
        // Close approaches leave only the horns and chevrons visible.
        warning(f, bull, power);
    }
    if !f.reduced {
        let stride = f.get("city.gait") as f32 / if mode == 2 { 4000. } else { 2000. };
        let recovery = if f.get("city.bellows") > 0 {
            rules::BELLOWS
        } else {
            rules::RECOVERY
        };
        let skid = (recovery as f32 - delay) / 29.;
        for side in [-1., 1.] {
            let (foot, age, power) = match mode {
                0 | 2 => (
                    -1.,
                    (stride + 0.25 * side).rem_euclid(1.),
                    if mode == 2 { 1. } else { 0.44 },
                ),
                1 if delay >= 30. => (1., ((90. - delay) / 30.).fract(), 0.83),
                3 if skid < 1. => (1., skid, 1.),
                _ => continue,
            };
            let p = bull
                + front * (foot - age * if mode == 2 { 3.6 } else { 1.52 })
                + across * side * (0.83 + age * 0.71);
            let fade = (1. - age) * power;
            f.mist(p, 1.73 + 1.9 * age, [0.92, 0.64, 0.38], fade * 0.75);
            for i in 0..if f.low { 3 } else { 8 } {
                let a = i as f32 * 2.43;
                let q = p + Vec3::new(a.cos(), age * 1.6, a.sin()) * (0.27 + age * 0.45);
                f.glow(q, 0.37, AMBER, fade);
                f.mote(q, 0.072, CREAM, fade);
            }
        }
    }
    f.limit = limit;
}

// The brass plate rings on impact. The piston vents start only when
// the charging bull actually reaches it, never on a blocked diversion.
fn bellows(f: &mut Frame) {
    let ring = f.get("city.ring");
    if ring > 0 {
        let u = 1. - ring as f32 / 45.;
        let p = super::SIGN + Vec3::Y * 1.73;
        f.glow(p, 3.6, CREAM, 0.95 * (1. - u));
        if !f.reduced {
            let n = if f.low { 12 } else { 24 };
            for i in 0..n {
                let a = TAU * i as f32 / n as f32;
                let dir = Vec3::new(a.cos(), 0.27, a.sin());
                f.glow(p + dir * (0.91 + 2.26 * u), 0.54, CREAM, 1. - u);
            }
        }
    }
    let rest = f.get("city.bellows");
    if rest <= 0 {
        return;
    }
    let p = super::SIGN + Vec3::Y * 1.4;
    let breath = 1. - rest as f32 / rules::BELLOWS as f32;
    let n = if f.low { 9 } else { 18 };
    // Coal flecks around the folded plate fall away as it recovers.
    for i in 0..n {
        let u = i as f32 / n as f32;
        if u < breath {
            continue;
        }
        let a = TAU * u;
        f.mote(
            p + Vec3::new(a.cos() * 2.17, 0.68, a.sin() * 2.17),
            0.12,
            CREAM,
            0.87,
        );
    }
    if f.reduced || rest < 168 {
        return;
    }
    let age = (rules::BELLOWS - rest) as f32 / 72.;
    for i in 0..n {
        let a = i as f32 * 2.4;
        let side = if i % 2 == 0 { 1. } else { -1. };
        let u = (age - 0.22 * i as f32 / n as f32).max(0.);
        let puff = Vec3::new(
            2.86 + u.sqrt() * (1.7 + a.cos()),
            -0.5 + u * (2.7 + a.sin()),
            side * (0.54 + u * (1.3 + a.sin())),
        );
        let fade = (1. - age) * (u * 14.).min(1.);
        f.mist(p + puff, 1.3 + u * 3.2, [0.108, 0.076, 0.123], 0.87 * fade);
        if !f.low {
            f.mote(p + puff, 0.094, AMBER, 0.84 * fade);
        }
    }
}

// Extend the iron chevrons toward the committed point and stop the first
// time the rush would encounter stone, the fountain or Terra cover.
fn warning(f: &mut Frame, bull: Vec3, power: f32) {
    let goal = Vec3::new(
        f.get("city.goalx") as f32 * 0.001,
        bull.y,
        f.get("city.goalz") as f32 * 0.001,
    );
    let delta = goal - bull;
    let direction = delta.normalize_or_zero();
    let distance = crate::scene_rendering::city::rush_distance(
        [bull.x, bull.z],
        [goal.x, goal.z],
        f.get("city.cover"),
    );
    if distance <= 2.9 {
        return;
    }
    let n = ((distance - 2.9) / 0.34)
        .ceil()
        .clamp(1., if f.low { 18. } else { 35. }) as i32;
    for i in 1..=n {
        let u = i as f32 / n as f32;
        let p = bull + direction * (2.9 + (distance - 2.9) * u);
        let pulse = if f.reduced {
            0.
        } else {
            (TAU * (u - power * 2.6)).cos()
        };
        f.glow(p, 0.74, HOT, 0.50 + 0.31 * power + 0.14 * pulse);
        if !f.low && i % 2 == 0 {
            f.mote(p, 0.087, HOT, 0.53 + 0.43 * power);
        }
    }
}
