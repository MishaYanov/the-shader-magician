//! Keep the visible ray, stone strike and wet highlight on the same line as
//! the camera probe. A held cast snaps only inside a bell's target volume.
use super::{Draw, GOLD, Motion, SILVER, route, water_contact};
use crate::scene_rendering::ambience::Frame;
use glam::Vec3;

const EMBER: [f32; 4] = [1., 0.3, 0.09, 1.];
const PEARL: [f32; 4] = [0.95, 1., 1., 1.];

fn endpoint(eye: Vec3, forward: Vec3, bell: Vec3, aim: i32) -> (Vec3, bool) {
    let end = if aim != 0 {
        water_contact(eye, bell)
    } else {
        let range = if forward.y < -0.001 {
            (-eye.y / forward.y).min(29.)
        } else {
            29.
        };
        eye + forward * range
    };
    if let Some(p) = route::stone_hit(eye.to_array(), end.to_array()) {
        return (Vec3::from_array(p), true);
    }
    (end, aim == 2)
}

impl Motion<'_> {
    // The crescent sits on the water in front of the reflection, several
    // metres closer to the walker than the position of the virtual bell.
    pub(super) fn reflection(&self, d: &mut Draw, bell: Vec3) {
        let hit = water_contact(self.eye, bell).with_y(0.024);
        let outward = (hit - self.eye).with_y(0.).normalize_or_zero();
        let side = outward.cross(Vec3::Y);
        let lit = self.get("lake.aim") == 1;
        let lock = self.get("lake.lock") as f32 / 10.;
        let pulse = (self.clock * 2.8).sin();
        let radius = 0.59 + 0.035 * pulse - 0.22 * lock;
        let color = if lit { GOLD } else { SILVER };
        d.split_arc(hit, side, outward, radius, 0.021 + lock * 0.012, color);
        for sign in [-1., 1.] {
            let p = hit + side * radius * sign;
            let h = 0.055 + 0.022 * pulse + 0.115 * lock;
            d.stroke(p, p + Vec3::Y * h, 0.025, color);
            if !self.low {
                d.spark(p + Vec3::Y * h, 0.035, PEARL);
            }
        }
    }

    // The ring on the lake throws up a little crown of reflected light.
    // Scale for the long view of the final bell without moving its image.
    pub(super) fn chime_spray(&self, fog: &mut Frame, bell: Vec3) {
        let age = (route::CHIME - self.get("lake.flash")) as f32 / route::CHIME as f32;
        let hit = water_contact(self.eye, bell).with_y(0.07);
        let scale = (self.eye.distance(hit) / 6.).clamp(1., 2.15);
        let fade = (1. - age).clamp(0., 1.);
        fog.glow(
            hit,
            2.3 * scale,
            [1., 0.72, 0.26],
            fade * if self.reduced { 0.18 } else { 0.53 },
        );
        if self.reduced {
            return;
        }
        let count = if self.low { 8 } else { 22 };
        for i in 0..count {
            let a = i as f32 * 2.39996;
            let t = age / (0.72 + 0.28 * (a * 1.77).fract());
            if t >= 1. {
                continue;
            }
            let rise = 4. * t * (1. - t);
            let radial = Vec3::new(a.cos(), 0., a.sin());
            let height = (0.14 + 0.43 * (a * 0.68).fract()) * scale;
            let p = hit + radial * (0.21 + 1.8 * age) + Vec3::Y * (rise * height);
            let light = if i % 3 == 0 {
                [1., 0.83, 0.48]
            } else {
                [0.56, 0.95, 1.]
            };
            fog.glow(p, scale * (0.12 + 0.21 * rise), light, fade * 0.94);
        }
    }

    pub(super) fn moonlight(
        &self,
        d: &mut Draw,
        center: Vec3,
        forward: Vec3,
        bell: Vec3,
        lock: f32,
        fog: &mut Frame,
    ) {
        let aim = self.get("lake.aim");
        let (end, blocked) = endpoint(self.eye, forward, bell, aim);
        let moon = Vec3::new(107., 26., 31.5);
        let incoming = (moon - center).normalize();
        let length = if incoming.dot(forward) > 0. { 3. } else { 0.45 };
        let sky = center + incoming * length;
        let source =
            route::stone_hit(center.to_array(), sky.to_array()).map_or(sky, Vec3::from_array);
        d.stroke(center, source, 0.0045, SILVER);
        let color = if blocked {
            EMBER
        } else if aim == 1 {
            GOLD
        } else {
            SILVER
        };
        d.stroke(center, end, 0.009 + 0.008 * lock, color);
        if !self.reduced {
            for j in 0..9 {
                let u = (self.clock * 0.66 + j as f32 / 9.).fract();
                d.spark(center.lerp(end, u), 0.009 + u * 0.02, PEARL);
            }
        }
        if blocked {
            // Two crossed cuts and a shower of short sparks read differently
            // from a water ring even in silence or without the warm tint.
            let normal = (self.eye - end).normalize_or_zero();
            let side = normal.cross(Vec3::Y).normalize_or_zero();
            let up = side.cross(normal);
            let hit = end + normal * 0.075;
            let scale = (self.eye.distance(end) * 0.031).clamp(0.08, 0.23);
            // Keep the impact on the near side of the buttress, distinct
            // from the cool water and the sunlight behind the stone.
            fog.glow(hit + normal * 0.12, scale * 8., [1., 0.29, 0.055], 0.75);
            for v in [side + up, side - up] {
                d.stroke(hit - v * scale, hit + v * scale, 0.018, EMBER);
            }
            d.spark(hit, 0.046, PEARL);
            if self.reduced || self.low {
                return;
            }
            for i in 0..7 {
                let age = (self.clock * 2.2 + i as f32 * 0.38).fract();
                let (s, c) = (i as f32 * 2.4).sin_cos();
                let delta = (side * c + up * s + normal * 0.8) * scale * 2.6;
                let p = hit + delta * age - Vec3::Y * age * age * 0.29;
                d.stroke(p, p + delta * 0.13, 0.014 * (1. - age), GOLD);
            }
        } else if end.y.abs() < 0.001 {
            if aim == 1 {
                fog.glow(
                    end.with_y(0.08),
                    0.77 + 0.92 * lock,
                    [1., 0.83, 0.41],
                    0.34 + 0.31 * lock,
                );
            }
            let r = 0.11 + 0.016 * (self.clock * 6.).sin();
            d.ring(end.with_y(0.018), Vec3::X * r, Vec3::Z * r, 0.017, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene_rendering::lake::BELLS;

    #[test]
    fn aimed_and_free_light_stop_at_the_same_buttress() {
        let eye = Vec3::new(12., 2.17, -7.);
        let bell = BELLS[1];
        let ray = (water_contact(eye, bell) - eye).normalize();
        let (hit, blocked) = endpoint(eye, ray, bell, 2);
        assert!(blocked && hit.distance(Vec3::new(15.85, 1.08, -8.78)) < 0.12);
        let (free, blocked) = endpoint(eye, ray, bell, 0);
        assert!(blocked && free.distance(hit) < 0.001);
    }

    #[test]
    fn an_accepted_aim_snaps_to_the_reflection_even_off_center() {
        for eye in [Vec3::new(13., 2.17, -12.), Vec3::new(16., 2.17, -7.)] {
            let bell = BELLS[1];
            let hit = water_contact(eye, bell);
            let forward = (hit - eye + Vec3::X * 0.2).normalize();
            assert_eq!(endpoint(eye, forward, bell, 1), (hit, false));
        }
    }
}
