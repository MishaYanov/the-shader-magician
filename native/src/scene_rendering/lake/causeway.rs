//! The cap and its submerged plinth are two parts of the same stone.
//! Their final frame and the motor's first supported frame share seat_tick.
use super::{BELLS, Draw, GOLD, Motion, SILVER, motion::ease, route, water_contact};
use glam::{Mat4, Vec3};
use renderer::vulkan::{ModelPushConstants, RenderObject};
use runtime::EntityKey;
use std::f32::consts::PI;

impl Draw<'_, '_> {
    pub(super) fn split_arc(
        &mut self,
        center: Vec3,
        x: Vec3,
        y: Vec3,
        radius: f32,
        width: f32,
        color: [f32; 4],
    ) {
        for side in [-1., 1.] {
            let p = |i: i32| {
                let (s, c) = (-1.19 + 2.38 * i as f32 / 7.).sin_cos();
                center + (x * c + y * s) * side * radius
            };
            for i in 0..7 {
                self.stroke(p(i), p(i + 1), width, color);
            }
        }
    }
}

impl Motion<'_> {
    pub(super) fn causeway(&self, draw: &mut Draw, stage: usize, flash: i32) {
        let elapsed = route::CHIME - flash;
        if stage == 2 && elapsed >= route::seat_tick(route::SPANS[1].4 - 1) {
            self.chime_stone(draw);
        }
        if stage == 3 && elapsed >= route::seat_tick(2) {
            self.dial(draw);
        }
        if flash <= 0 {
            return;
        }
        let Some(entity) = draw
            .scene
            .entity_by_key(&EntityKey::new(format!("lake-span-{stage}")).unwrap())
            .and_then(|key| draw.scene.get(key))
        else {
            return;
        };
        let parts = entity.model().parts();
        let (ax, az, bx, bz, n) = route::SPANS[stage - 1];
        if parts.len() != 2 * n as usize {
            return;
        }
        // Replace just this span for the duration of its assembly. Suppress
        // its static shadows and reflected copy too, including on a retry.
        draw.objects.retain(|obj| {
            !parts
                .iter()
                .any(|part| std::ptr::eq(obj.mesh(), part.mesh()))
        });
        let start = Vec3::new(ax, 0.025, az);
        let step = Vec3::new(bx - ax, 0., bz - az) / n as f32;
        let across = step.cross(Vec3::Y).normalize();
        let hit = water_contact(self.eye, BELLS[stage - 1]).with_y(0.025);
        if elapsed <= 14 && !self.reduced {
            // Only the reflected bell moves before the crest reaches land.
            let t = elapsed as f32 / 14.;
            let radius = hit.distance(start) * t;
            let toward = (start - hit).normalize_or_zero();
            let tangent = toward.cross(Vec3::Y);
            let count = if self.low { 12 } else { 24 };
            let point = |i: i32| {
                let (s, c) = (-PI + 2. * PI * i as f32 / count as f32).sin_cos();
                hit + (toward * c + tangent * s) * radius
            };
            for j in 0..count {
                draw.stroke(point(j), point(j + 1), 0.022, SILVER);
            }
        }
        for (i, part) in parts.iter().enumerate() {
            let index = i as i32 % n;
            let age = elapsed - route::seat_tick(index);
            let lift = if self.reduced {
                if age < 0 { 0. } else { 1. }
            } else {
                ease(1. + age as f32 / 8.)
            };
            if lift <= 0. {
                continue;
            }
            let pos = Vec3::Y * (-0.66 * (1. - lift));
            let pose = ModelPushConstants {
                model: Mat4::from_translation(pos).to_cols_array(),
                ..ModelPushConstants::identity()
            };
            let wet = ease((age as f32 + 1.) / 10.);
            let sheen = if i < n as usize {
                [0.37 + 0.63 * wet, 0.56 + 0.44 * wet, 0.78 + 0.22 * wet, 1.]
            } else {
                [0.21 + 0.79 * wet, 0.38 + 0.62 * wet, 0.56 + 0.44 * wet, 1.]
            };
            draw.objects
                .push(RenderObject::new(part.mesh(), part.material(), pose).with_tint(sheen));
            if i >= n as usize || age > 11 || self.reduced {
                continue;
            }
            // A wet seam follows the leading edge, not the camera.
            let joint = start + step * (index + 1) as f32;
            let radius = (1. - wet) * 0.034;
            for side in [-1., 1.] {
                let p = joint + across * side * 1.08;
                draw.stroke(p, p - step * 0.62, radius, SILVER);
                if !self.low {
                    let h = (1. - wet) * lift * 0.29;
                    draw.stroke(p, p + Vec3::Y * h, radius, GOLD);
                }
            }
        }
    }

    // An inlaid line follows the actual joint. The two silver arcs close in
    // gold when the chime sounds, echoing the reflection behind the player.
    fn chime_stone(&self, d: &mut Draw) {
        let ([x, z], [dx, dz]) = route::final_stone();
        let seam = Vec3::new(x, 0.579, z);
        let step = Vec3::new(dx, 0., dz);
        let forward = step.normalize();
        let side = forward.cross(Vec3::Y);
        let struck = self.get("lake.chime") == 1;
        let color = if struck { GOLD } else { SILVER };
        let center = seam + step * 0.5;
        for sign in [-1., 1.] {
            let p = seam + side * sign;
            d.stroke(p, seam + side * sign * 0.19, 0.022, color);
            d.stroke(p, p + forward * 0.25, 0.022, color);
        }
        if struck {
            d.ring(center, side * 0.6, forward * 0.6, 0.035, color);
        } else {
            d.split_arc(center, side, forward, 0.6, 0.031, color);
        }
        for sign in [-1., 1.] {
            let p = center + side * sign * 0.93;
            let lift = if struck { 0.36 } else { 0.17 + 0.06 * (self.clock * 2.8).sin() };
            d.stroke(p, p + Vec3::Y * lift, 0.015, color);
            d.spark(p + Vec3::Y * lift, 0.043, color);
        }
    }

    fn dial(&self, d: &mut Draw) {
        // Turn back from the empty glove. The wake resolves into half of
        // the dial across the final three stones as the player approaches.
        let amount = if self.reduced {
            1.
        } else {
            ease((self.eye.x - 26.95) / 1.63)
        };
        if amount <= 0. {
            return;
        }
        let hub = Vec3::new(32.91, 0.59, -3.5);
        if !self.reduced && amount < 1. {
            // Pick up the chime on the water outside the left edge, then
            // follow the crest to the first silver mark on top of the stone.
            let lead = hub + Vec3::new(-3.65 * (1. - amount), -0.56, -1.77);
            let height = ease((amount - 0.54) / 0.46);
            let tip = lead + Vec3::new(0., 0.56, 0.44) * height;
            d.stroke(lead - Vec3::X * 0.57, lead, 0.022, SILVER);
            d.stroke(lead, tip, 0.022, SILVER);
            d.spark(tip, 0.042, SILVER);
        }
        let radial = |t: f32| {
            let (s, c) = (PI * t).sin_cos();
            Vec3::new(-s, 0., -c)
        };
        let n = if self.low { 18 } else { 30 };
        for i in 0..n {
            let t = i as f32 / n as f32;
            if t >= amount {
                break;
            }
            let b = ((i + 1) as f32 / n as f32).min(amount);
            d.stroke(
                hub + radial(t) * 1.33,
                hub + radial(b) * 1.33,
                0.021,
                SILVER,
            );
        }
        for j in 0..=12 {
            let t = j as f32 / 12.;
            if t > amount {
                break;
            }
            let v = radial(t);
            let major = j % 2 == 0;
            d.stroke(
                hub + v * 1.28,
                hub + v * if major { 1.01 } else { 1.17 },
                if major { 0.026 } else { 0.018 },
                if major { GOLD } else { SILVER },
            );
        }
        d.spark(hub, 0.065, GOLD);
        d.stroke(hub, hub + radial(amount * 0.6667) * 0.91, 0.027, SILVER);
        d.stroke(hub, hub + radial(0.33) * 0.62, 0.036, GOLD);
    }
}
