//! City combat responses use the fixed simulation tick and committed target.
use super::{AMBER, CREAM, Frame, Light, rules, spells};
use glam::Vec3;
use std::f32::consts::TAU;

const HOT: [f32; 3] = [1., 0.074, 0.14];
const VOID: [f32; 3] = [0.71, 0.23, 1.];

pub(super) fn draw(f: &mut Frame, scattered: Option<(i32, usize)>, lights: &mut Vec<Light>) {
    let limit = f.limit;
    f.limit = limit.min(f.out.len() + if f.low { 37 } else { 81 });
    let tick = f.get("city.tick");
    if let Some((at, index)) = scattered
        && let Some(&[x, z]) = rules::ECHO.get(index)
        && (0..36).contains(&(tick - at))
    {
        let u = (tick - at) as f32 / 36.;
        let p = Vec3::new(x, 2., z);
        let power = 1. - u * u;
        f.glow(p, 3.75, VOID, power * 0.81);
        spells::light(lights, f.eye, p, VOID, 6.4 * power, 4.6);
        if !f.reduced {
            for i in 0..if f.low { 10 } else { 23 } {
                let a = i as f32 * 2.4;
                let ray = Vec3::new(a.cos(), 1.73 - 1.95 * u, a.sin());
                let q = p + ray * u.sqrt() * (1.57 + 0.7 * (a * 3.14).cos());
                f.glow(q, 0.69, VOID, 0.82 * power);
                f.mote(q, 0.126 * power, [0.88, 0.76, 1.], power);
            }
        }
    }
    if f.get("city.flight") > 0 && f.get("city.cast") > 16 {
        let origin = Vec3::new(f.get("city.fromx") as f32 * 0.001, 1.27, f.get("city.fromz") as f32 * 0.001);
        let target = Vec3::new(f.get("city.tox") as f32 * 0.001, 1.27, f.get("city.toz") as f32 * 0.001);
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
    let bull = Vec3::new(f.get("city.bx") as f32 * 0.001, 0.14, f.get("city.bz") as f32 * 0.001);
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
        if mode == 1 {
            warning(f, bull, power);
        }
    }
    if !f.reduced {
        let stride = f.get("city.gait") as f32 / if mode == 2 { 4000. } else { 2000. };
        let skid = (150. - delay) / 29.;
        for side in [-1., 1.] {
            let (foot, age, power) = match mode {
                0 | 2 => (-1., (stride + 0.25 * side).rem_euclid(1.), if mode == 2 { 1. } else { 0.44 }),
                1 if delay >= 30. => (1., ((90. - delay) / 30.).fract(), 0.83),
                3 if skid < 1. => (1., skid, 1.),
                _ => continue,
            };
            let p = bull + front * (foot - age * if mode == 2 { 3.6 } else { 1.52 }) + across * side * (0.83 + age * 0.71);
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

// Extend the iron chevrons toward the committed point and stop the first
// time the rush would encounter stone, the fountain or Terra cover.
fn warning(f: &mut Frame, bull: Vec3, power: f32) {
    let goal = Vec3::new(f.get("city.goalx") as f32 * 0.001, bull.y, f.get("city.goalz") as f32 * 0.001);
    let delta = goal - bull;
    let direction = delta.normalize_or_zero();
    let distance = delta.length().min(23.);
    let n = if f.low { 16 } else { 34 };
    let cover = f.get("city.cover");
    for i in 1..=n {
        let u = i as f32 / n as f32;
        let p = bull + direction * (distance * u);
        let point = [p.x, p.z];
        if !rules::walkable(point, 0.65) || rules::COVER.iter().enumerate().any(|(i, &c)| {
            cover & (1 << i) != 0 && rules::dist(point, c) < 1.45
        }) {
            break;
        }
        if distance * u < 2.9 {
            continue;
        }
        let pulse = if f.reduced { 0. } else { (TAU * (u - power * 2.6)).cos() };
        f.glow(p, 0.74, HOT, 0.38 + 0.33 * power + 0.22 * pulse);
        if !f.low && i % 2 == 0 {
            f.mote(p, 0.087, HOT, 0.53 + 0.43 * power);
        }
    }
}
