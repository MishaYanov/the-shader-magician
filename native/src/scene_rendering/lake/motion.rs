//! The apparition and its offering move in opposite passes of the water.
//! Combat keeps its hit centres, timers and projectile slot in the script.
use super::{Draw, GOLD, SILVER, VIOLET, route};
use glam::{Mat4, Vec3};
use std::{collections::BTreeMap, f32::consts::PI};

const PEARL: [f32; 4] = [0.95, 1., 1., 1.];
const ORCHID: [f32; 4] = [1., 0.36, 0.82, 1.];

pub(in crate::scene_rendering) struct Motion<'a> {
    pub eye: Vec3,
    pub state: &'a BTreeMap<String, i32>,
    pub clock: f32,
    pub low: bool,
    pub reduced: bool,
}

pub(super) fn ease(t: f32) -> f32 {
    let u = t.clamp(0., 1.);
    u * u * (3. - 2. * u)
}

impl Motion<'_> {
    pub(super) fn get(&self, key: &str) -> i32 {
        self.state.get(key).copied().unwrap_or_default()
    }

    pub(super) fn point(&self, keys: [&str; 3]) -> Vec3 {
        Vec3::from_array(keys.map(|k| self.get(k) as f32 * 0.001))
    }

    pub(super) fn caster(&self, i: usize) -> Vec3 {
        let stun = if self.get("lake.sender") == i as i32 + 1 { self.get("lake.stun") } else { 0 };
        Vec3::from_array(route::caster(i, self.get(route::TRACK[i]), stun))
    }

    // A pointed shard on the side of the view that needs a turn. Use
    // the caster, not the travelling bolt, so it never flips on a miss.
    pub(super) fn threat(&self, d: &mut Draw, vp: Mat4) {
        let wind = self.get("lake.wind");
        let firing = self.get("lake.bolt") == 1;
        let slot = self.get("lake.sender");
        if !(1..=3).contains(&slot) || (wind == 0 && !firing) {
            return;
        }
        if firing {
            let incoming = self.eye - self.point(["lake.bx", "lake.by", "lake.bz"]);
            let velocity = self.point(["lake.dx", "lake.dy", "lake.dz"]);
            if incoming.dot(velocity) <= 0. {
                return;
            }
        }
        let i = (slot - 1) as usize;
        let clip = vp * self.caster(i).extend(1.);
        if clip.w > 0. && clip.x.abs() < 0.82 * clip.w && clip.y.abs() < 0.87 * clip.w {
            return;
        }
        let inverse = vp.inverse();
        let forward = (inverse.project_point3(Vec3::new(0., 0., 0.5)) - self.eye).normalize_or_zero();
        let right = forward.cross(Vec3::Y).normalize_or_zero();
        let up = right.cross(forward);
        let ray = (self.caster(i) - self.eye).normalize_or_zero();
        let side = if clip.x < 0. { -1. } else { 1. };
        let direction = if clip.w <= 0. {
            right * side
        } else {
            (right * right.dot(ray) + up * up.dot(ray)).normalize_or_zero()
        };
        let edge = direction.cross(forward);
        let tip = self.eye + forward * 0.72 + direction * 0.295;
        let locked = firing || route::intent(i, wind) == route::Intent::Commit;
        let tint = if locked { PEARL } else { ORCHID };
        for sign in [-1., 1.] {
            let corner = tip - direction * 0.035 + edge * sign * 0.018;
            d.stroke(tip, corner, 0.004, tint);
            d.stroke(corner, tip - direction * 0.026, 0.003, tint);
        }
        if locked {
            d.stroke(tip - direction * 0.052 - edge * 0.018,
                     tip - direction * 0.052 + edge * 0.018, 0.003, PEARL);
        }
    }

    pub(super) fn relay(&self, d: &mut Draw) {
        let Some(i @ 1..=2) = self.get("lake.sender").checked_sub(1).map(|n| n as usize) else {
            return;
        };
        let center = self.caster(i);
        let passing = self.get("lake.relay");
        if (37..=60).contains(&passing) {
            let from = self.caster(3 - i);
            let u = ((60 - passing) as f32 / 18.).min(1.);
            let beam = |s: f32| from.lerp(center, s) + Vec3::Y * (PI * s).sin() * 0.97;
            let end = if self.reduced { 1. } else { u };
            for j in 0..18 {
                let k = j as f32 / 18.;
                if !self.reduced && k > end {
                    break;
                }
                let opacity = if self.reduced {
                    0.45
                } else {
                    (1. - end + k).max(0.01)
                };
                d.stroke(
                    beam(k),
                    beam(k + 1. / 18.),
                    0.016 + opacity * 0.043,
                    if j % 3 == 0 { PEARL } else { ORCHID },
                );
            }
            d.spark(beam(end), 0.182, PEARL);
        }
    }

    pub(super) fn bolt(
        &self, d: &mut Draw, bolt: i32, origin: Option<Vec3>,
        fog: &mut crate::scene_rendering::ambience::Frame<'_>,
    ) {
        let p = self.point(["lake.bx", "lake.by", "lake.bz"]);
        let v = self
            .point(["lake.dx", "lake.dy", "lake.dz"])
            .normalize_or_zero();
        let right = v.cross(Vec3::Y).normalize_or_zero();
        let up = right.cross(v);
        let age = (145 - self.get("lake.life")) as f32;
        // Join the launch from the crystal to the simulated trajectory.
        // By the catch window the visual and the scripted collision agree.
        let p = if let (1, Some(tip)) = (bolt, origin) {
            tip.lerp(
                p,
                ease(age / 16.).max(1. - ease((p.distance(self.eye) - 0.65) / 1.15)),
            )
        } else {
            p
        };
        let pulse = 0.5 + 0.5 * (self.clock * 13.).sin();
        let fade = if bolt == 3 {
            ease((42. - age) / 12.)
        } else {
            1.
        };
        let distance = self.eye.distance(p);
        let radius = (distance * 0.058).min(0.147) * (0.91 + 0.12 * pulse) * fade;
        let (primary, secondary, light) = match bolt {
            1 => (VIOLET, ORCHID, [0.71, 0.21, 1.]),
            2 => (SILVER, GOLD, [0.18, 0.91, 1.]),
            _ => (SILVER, PEARL, [0.69, 0.78, 1.]),
        };
        if bolt != 1 && self.get("lake.guard") < 0 {
            d.ripple(self.eye, p, -self.get("lake.guard"), self.low, self.reduced);
        }
        // A single hot core keeps the face behind the spell visible. The
        // wings contract during flight and lift apart on the way back.
        let head = if bolt == 1 { 0.72 } else { 0.9 };
        d.spark(p, radius * 0.31, PEARL);
        fog.glow(p, radius * 9., light, 0.74 * fade);
        for side in [-1., 1.] {
            let fin = right * side * radius;
            let top = up * radius * head;
            d.stroke(p + fin, p + top, radius * 0.16, primary);
            d.stroke(p + fin, p - top, radius * 0.16, secondary);
            if bolt == 2 {
                d.stroke(p + top * side, p + top * side * 1.9, radius * 0.145, GOLD);
            }
        }
        if self.reduced {
            return;
        }
        // Two continuous ribbons instead of isolated dots pointed down
        // the view axis. The reflected wings open out in the other direction.
        let count = if self.low { 5 } else { 9 };
        let length = (age * 0.1).min(1.7);
        let sweep = if bolt == 1 { 1. } else { -1. };
        for side in [-1., 1.] {
            let trail = |t: f32| {
                let (s, c) = (sweep * t * 2.41).sin_cos();
                let wing = (right * c + up * s) * side;
                let spread = if bolt == 1 { 1. + 0.61 * t } else { 1. + 1.65 * t };
                p - v * t * length + wing * (radius * spread)
            };
            for j in 0..count {
                let t = j as f32 / count as f32;
                let a = trail(t);
                let b = trail((j + 1) as f32 / count as f32);
                if self.eye.distance(a).min(self.eye.distance(b)) < 0.45 {
                    continue;
                }
                d.stroke(a, b, radius * 0.16 * (1. - t),
                    if side < 0. { secondary } else { primary });
            }
        }
    }

    pub(super) fn glints(&self, d: &mut Draw) {
        if self.reduced {
            return;
        }
        for i in 0..if self.low { 10 } else { 23 } {
            let seed = i as f32 * 2.39996;
            let t = (self.clock * 0.48 + seed).fract();
            let p = Vec3::new(
                2.2 + (seed * 3.11).fract() * 27.,
                0.027,
                -4.8 + 10. * seed.cos(),
            );
            let span = Vec3::new(0.13, 0., 0.22) * (t * PI).sin();
            let center = p + Vec3::new(0.19, 0., 0.46) * t;
            d.stroke(
                center - span,
                center + span,
                0.015 * (t * PI).sin(),
                if i % 4 == 0 { GOLD } else { SILVER },
            );
        }
    }
}
