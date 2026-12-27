//! The apparition and its offering move in opposite passes of the water.
//! Combat keeps its hit centres, timers and projectile slot in the script.
use super::{Draw, ECHOES, GOLD, SILVER, VIOLET, face, water_contact};
use glam::{Mat4, Quat, Vec3};
use renderer::vulkan::{ModelPushConstants, RenderObject};
use runtime::EntityKey;
use std::{
    collections::BTreeMap,
    f32::consts::{PI, TAU},
};

const PEARL: [f32; 4] = [0.95, 1., 1., 1.];
const ORCHID: [f32; 4] = [1., 0.36, 0.82, 1.];

pub(in crate::scene_rendering) struct Motion<'a> {
    pub eye: Vec3,
    pub state: &'a BTreeMap<String, i32>,
    pub clock: f32,
    pub low: bool,
    pub reduced: bool,
}

fn ease(t: f32) -> f32 {
    let u = t.clamp(0., 1.);
    u * u * (3. - 2. * u)
}

impl Motion<'_> {
    fn get(&self, key: &str) -> i32 {
        self.state.get(key).copied().unwrap_or_default()
    }

    fn point(&self, keys: [&str; 3]) -> Vec3 {
        Vec3::from_array(keys.map(|k| self.get(k) as f32 * 0.001))
    }

    pub(super) fn offering(&self, d: &mut Draw, vp: Mat4) {
        let Some(mage) = d
            .scene
            .entity_by_key(&EntityKey::new("lake-mage").unwrap())
            .and_then(|id| d.scene.get(id))
        else {
            return;
        };
        let taken = self.get("specula_unlocked") != 0;
        let t = if taken {
            1. - self.get("lake.flash") as f32 / 42.
        } else {
            0.
        };
        let proximity = ease((self.eye.x + 6.8) / 5.6);
        let breathe = if self.reduced {
            0.
        } else {
            (self.clock * 2.65).sin()
        };
        let anchor = Vec3::new(2.65, 0.06, 0.);
        let facing = face(self.eye, anchor);
        let lean = if self.reduced {
            0.
        } else {
            0.18 * proximity + 0.045 * breathe
        };
        let turn = facing * Quat::from_rotation_x(-lean);
        let shrink = (1. - ease(t * 1.57)).max(0.001);
        let pose = Mat4::from_scale_rotation_translation(
            Vec3::splat(shrink),
            turn,
            anchor + Vec3::Y * (0.038 * breathe + 0.3 * t),
        );
        // Vellum and ink are the last two primitives of the authored mage.
        // Lift the actual page away from the hand, keeping its inscription.
        let pivot = Vec3::new(-0.4, 1.34, -0.48);
        let hand = anchor + turn * pivot + Vec3::Y * (0.038 * breathe);
        let offered = hand + facing * Vec3::new(-0.06, 0.11 + 0.05 * breathe, -0.14 * proximity);
        let hit = water_contact(self.eye, offered).with_y(0.022);
        let through = t >= 0.29;
        let u = ease((t - 0.29) / 0.71);
        let inverse = vp.inverse();
        let palm = self.eye
            + (inverse.project_point3(Vec3::new(-0.49, -0.48, 0.5)) - self.eye).normalize_or_zero()
                * 0.72;
        let paper = if through {
            hit.lerp(palm, u) + Vec3::Y * (u * (1. - u) * 1.24)
        } else {
            offered.lerp(hit, ease(t / 0.29))
        };
        let page = Mat4::from_scale_rotation_translation(
            Vec3::splat((1.36 + 0.3 * proximity) * (1. - 0.96 * u)),
            facing
                * Quat::from_rotation_y(0.22 * breathe + TAU * u)
                * Quat::from_rotation_z(0.16 * breathe - 0.74 * u),
            paper,
        ) * Mat4::from_translation(-pivot);
        for (i, part) in mage.model().parts().iter().enumerate() {
            let leaf = i >= 48;
            if taken && (self.reduced || (!leaf && shrink < 0.02)) {
                continue;
            }
            let transform = ModelPushConstants {
                model: if leaf { page } else { pose }.to_cols_array(),
                ..ModelPushConstants::identity()
            };
            let direct = leaf && through;
            d.objects.push(
                RenderObject::new(part.mesh(), part.material(), transform)
                    .unlit()
                    .with_pass_visibility(direct, false)
                    .with_reflection_visibility(!direct),
            );
        }
        // A ribbon over the end of the jetty is visible even before looking
        // down. It funnels into the page's actual pixel as the walker nears.
        let pool = Vec3::new(1.25, 0.022, 0.32).lerp(hit, proximity);
        let radius = if taken {
            0.3 + 1.54 * ease(t)
        } else {
            0.37 + 0.064 * breathe
        };
        d.ring(
            pool,
            Vec3::X * radius,
            Vec3::Z * radius,
            0.016 * (1. - t),
            SILVER,
        );
        if self.reduced {
            return;
        }
        let count = if self.low { 10 } else { 21 };
        for i in 0..count {
            let s = (i as f32 / count as f32 - self.clock * 0.39).rem_euclid(1.);
            let phase = s * TAU * 1.45 + self.clock * 1.8;
            let (x, z) = phase.sin_cos();
            let offset = Vec3::new(x, 0., z);
            let at = if through {
                hit.lerp(palm, u * s)
                    + offset * (0.19 * (1. - u * s))
                    + Vec3::Y * (u * s * (1. - u * s) * 1.24)
            } else {
                pool + offset * (0.28 + 0.24 * s)
                    + Vec3::Y * s * (2.6 - 1.94 * proximity) * (1. - t)
            };
            let scale = (0.016 + 0.027 * (s * PI).sin()) * (1. - t);
            d.spark(at, scale, if i % 3 == 0 { GOLD } else { SILVER });
        }
    }

    pub(in crate::scene_rendering) fn echo(&self, d: &mut Draw, i: usize, alive: bool, r: f32) {
        let center = ECHOES[i];
        let active = self.get("lake.sender") == i as i32 + 1 && alive;
        let casting = active && self.get("lake.wind") > 0;
        let bolt = if active { self.get("lake.bolt") } else { 0 };
        let charge = if casting {
            1. - self.get("lake.wind") as f32 / 72.
        } else {
            0.
        };
        let birth = if self.reduced || !alive {
            1.
        } else {
            ease(1. - self.get("lake.flash") as f32 / 45.)
        };
        let recoil = if bolt == 1 {
            ease((self.get("lake.life") as f32 - 128.) / 17.)
        } else {
            0.
        };
        let hit = self.get("stream.hit") == 1 && self.get("lake.mask") & (8 << i) != 0;
        let struck = if hit {
            1. - (self.get("stream.clock") % 12) as f32 / 12.
        } else {
            0.
        };
        let phase = self.clock * 2.63 + i as f32 * 2.16;
        let face = face(self.eye, center);
        let still = if self.reduced { 0. } else { 1. };
        let release = if bolt == 0 { 1. } else { 0. };
        let pull = (charge * PI).sin();
        let drift = Vec3::new(
            0.22 * phase.cos() * release * (1. - charge),
            0.185 * (phase * 1.2).sin() * release + 0.31 * pull - 0.19 * recoil,
            0.31 * pull + 0.39 * recoil + 0.17 * struck,
        );
        let p = center + face * drift * still - Vec3::Y * (1. - birth) * 2.34;
        let roll = still * (0.16 * phase.sin() + 0.43 * pull - 0.36 * recoil + 1.65 * (1. - r));
        let q = face
            * Quat::from_rotation_z(roll)
            * Quat::from_rotation_x(still * (-0.25 * pull + 0.3 * struck + 0.26 * recoil));
        let body = Vec3::new(1. - 0.18 * pull, 1. + 0.15 * pull - 0.12 * recoil, 1.)
            * r
            * (0.3 + 0.7 * birth);
        d.model(
            "lake-echo",
            Mat4::from_scale_rotation_translation(body, q, p),
            if hit { [1., 0.7, 0.84, 1.] } else { [1.; 4] },
            true,
            true,
        );
        let ring = p - q * Vec3::Z * (0.8 * body.z);
        let return_hit = bolt == 2;
        let count = if self.low { 8 } else { 14 };
        // The orbit converges on the exact firing tick, tears open after
        // release, and breaks outward as the returning spell folds the body.
        for j in 0..count {
            let a = TAU * j as f32 / count as f32
                + self.clock * 1.36
                + still * (TAU * charge * charge + 2.3 * (1. - r));
            let axis = q * Quat::from_rotation_z(a);
            let spread = 0.62 - 0.49 * charge + 0.17 * recoil + 1.22 * (1. - r);
            let pos = ring + axis * Vec3::Y * spread * (0.55 + 0.45 * birth);
            let length = if casting {
                0.13 + 0.18 * pull
            } else {
                0.084 + 0.06 * recoil
            };
            let color = if return_hit || !alive {
                if j % 2 == 0 { GOLD } else { SILVER }
            } else if casting {
                if charge > 0.72 { PEARL } else { ORCHID }
            } else {
                VIOLET
            };
            d.model(
                "lake-spark",
                Mat4::from_scale_rotation_translation(
                    Vec3::new(0.042, length, 0.047) * r,
                    axis,
                    pos,
                ),
                color,
                true,
                true,
            );
        }
        if casting {
            d.spark(ring, 0.046 + charge * 0.163, PEARL);
        }
        if !self.reduced && (birth < 1. || casting || recoil > 0.) {
            let radius = 0.32
                + 1.22
                    * (if casting {
                        1. - charge
                    } else if recoil > 0. {
                        1. - recoil
                    } else {
                        birth
                    });
            let origin = p.with_y(0.026);
            for j in 0..count {
                let a = self.clock * 1.39 + j as f32 * TAU / count as f32;
                let (s, c) = a.sin_cos();
                let root = origin + Vec3::new(c, 0., s) * radius;
                let u = (j as f32 * 0.618 + self.clock * 1.43).fract();
                let tip = root.lerp(ring, if casting { u * u } else { 0. })
                    + Vec3::Y * (u * (1. - u) * 0.69);
                d.stroke(
                    tip,
                    tip + Vec3::Y * (0.045 + 0.16 * charge),
                    0.026,
                    if casting { ORCHID } else { SILVER },
                );
            }
        }
    }

    pub(super) fn bolt(&self, d: &mut Draw, bolt: i32) {
        let p = self.point(["lake.bx", "lake.by", "lake.bz"]);
        let v = self
            .point(["lake.dx", "lake.dy", "lake.dz"])
            .normalize_or_zero();
        let right = v.cross(Vec3::Y).normalize_or_zero();
        let up = right.cross(v);
        let age = (145 - self.get("lake.life")) as f32;
        let pulse = 0.5 + 0.5 * (self.clock * 13.).sin();
        let radius = (self.eye.distance(p) * 0.1).min(0.19) * (0.84 + 0.24 * pulse);
        let (primary, secondary) = if bolt == 1 {
            (VIOLET, ORCHID)
        } else {
            (SILVER, GOLD)
        };
        if bolt != 1 && self.get("lake.guard") < 0 {
            d.ripple(self.eye, p, -self.get("lake.guard"), self.low, self.reduced);
        }
        d.spark(p, radius * 0.41, PEARL);
        d.ring(p, right * radius, up * radius, radius * 0.092, primary);
        if self.reduced {
            return;
        }
        let count = if self.low { 6 } else { 12 };
        let distance = (age * 0.1).min(1.34);
        for side in [-1., 1.] {
            for j in 0..count {
                let t = j as f32 / count as f32;
                let (s, c) = (self.clock * 9.8 - t * 5.7).sin_cos();
                let q = p - v * t * distance + (right * c + up * s) * side * radius * (1. - t);
                // Skip the part of a returning trail that would cross the eye.
                if self.eye.distance(q) < 0.41 {
                    continue;
                }
                d.stroke(
                    q,
                    q - v * (distance / count as f32) * 0.89,
                    radius * 0.19 * (1. - t),
                    if side < 0. { secondary } else { primary },
                );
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
