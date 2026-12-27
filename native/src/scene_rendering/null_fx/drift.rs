//! Short-lived shards and glints rise on independent elliptical paths.
use super::{Draw, Frame};
use crate::scene_rendering::ambience;
use glam::{Mat4, Quat, Vec3};
use renderer::vulkan::{ModelPushConstants, RenderObject};
use runtime::assets::Model;

pub(super) fn strength(hp: i32, max: i32) -> f32 {
    (hp as f32 / max as f32).clamp(0., 1.)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn rise<'a>(
    d: &mut Draw<'a, '_>,
    f: &Frame<'_>,
    fog: &mut ambience::Frame<'_>,
    shard: Option<&'a Model>,
    center: Vec3,
    turn: Quat,
    size: f32,
    power: f32,
    top: bool,
) {
    if power <= 0.01 || center.distance_squared(f.eye) > 36. * 36. {
        return;
    }
    let low = f.low || center.distance_squared(f.eye) > 18. * 18.;
    let (pieces, dust) = if low { (7, 14) } else { (18, 42) };
    for i in 0..pieces + dust {
        let large = i < pieces;
        let j = if large { i } else { i - pieces };
        let seed = j as f32 + if large { 1. } else { 41. };
        let amount = if large { pieces } else { dust };
        let opacity = (power * amount as f32 - j as f32).clamp(0., 1.);
        if opacity == 0. {
            continue;
        }
        let rate = if large { 0.27 } else { 0.48 };
        let u = (seed * 0.618034 + f.drift * rate * (1. + 0.23 * (seed * 7.).sin())).fract();
        let envelope = (std::f32::consts::PI * u).sin().powi(2);
        let a = seed * 2.4 + (1.9 + 0.72 * seed.sin()) * u + 0.16 * (u * 6. + seed).sin();
        let r = 0.94 + 0.13 * (seed * 3.2).sin() + 0.08 * (u * 8. + seed).cos();
        let local = Vec3::new(0.79 * r * a.cos(), 1.87 * u - 0.87, 1.28 * r * a.sin());
        let p = center + turn * local * size;
        let view = (center - f.eye).normalize_or_zero();
        let radial = (p - center).cross(view).length() / size;
        let keep = if top {
            1.
        } else {
            ((radial - 0.32) / 0.34).clamp(0., 1.)
        };
        let fade = opacity * keep * (envelope * 2.4).min(1.) * power.sqrt();
        if fade < 0.02 {
            continue;
        }
        if large {
            let Some(model) = shard else { continue };
            let spin = Quat::from_euler(
                glam::EulerRot::XYZ,
                seed + u * 2.,
                a + u * 4.,
                seed.sin() + 0.57 * (u * 5. + seed).sin(),
            );
            let scale = Vec3::new(0.8 + 0.25 * seed.cos(), 1., 1.)
                * (0.068 + 0.024 * (seed * 2.).cos())
                * size
                * fade;
            piece(d, model, scale, spin, p);
        } else {
            fog.glow(
                p,
                size * (0.042 + 0.018 * seed.sin()),
                [0.69, 0.24, 1.],
                fade * 0.94,
            )
        }
    }
}
fn piece<'a>(d: &mut Draw<'a, '_>, model: &'a Model, scale: Vec3, spin: Quat, p: Vec3) {
    let constants = ModelPushConstants {
        model: Mat4::from_scale_rotation_translation(scale, spin, p).to_cols_array(),
        ..ModelPushConstants::identity()
    };
    for part in model.parts() {
        d.objects.push(
            RenderObject::new(part.mesh(), part.material(), constants)
                .unlit()
                .with_pass_visibility(true, false),
        );
    }
}

// Detach the broken layer at the point of contact. Later hits and lunges
// move the animal but never pull fragments back towards its coat.
#[derive(Default)]
pub(super) struct Fracture {
    start: Option<f32>,
    point: Vec3,
    normal: Vec3,
}

impl Fracture {
    pub fn at(time: f32, center: Vec3, offset: Vec3) -> Self {
        Self {
            start: Some(time),
            point: center + offset,
            normal: offset.normalize_or_zero(),
        }
    }

    pub fn append<'a>(
        &self,
        d: &mut Draw<'a, '_>,
        f: &Frame<'_>,
        fog: &mut ambience::Frame<'_>,
        shard: Option<&'a Model>,
        size: f32,
        proximity: f32,
    ) {
        let remaining = super::fade(self.start, f.time, 0.38);
        if remaining <= 0. || proximity <= 0.01 {
            return;
        }
        let u = 1. - remaining;
        fog.glow(
            self.point,
            size * 0.76,
            [0.75, 0.32, 1.],
            remaining * proximity * 0.82,
        );
        let Some(model) = shard else { return };
        if fog.reduced {
            return;
        }
        let side = self.normal.cross(Vec3::Y).normalize_or_zero();
        let count = if f.low || self.point.distance_squared(f.eye) > 18. * 18. {
            3
        } else {
            7
        };
        for i in 0..count {
            let a = i as f32 * 2.4;
            let speed = 1.1 + 0.26 * (a * 3.).cos();
            let fly = side * a.cos() + Vec3::Y * (0.94 + 0.72 * a.sin()) + self.normal * 0.25;
            let p = self.point + size * u * (speed * fly - Vec3::Y * (0.82 * u));
            let near = ((f.eye.distance(p) - 0.55) / 0.65).clamp(0., 1.);
            let radius = 0.112 * size * remaining * proximity * near;
            if radius < 0.003 {
                continue;
            }
            let spin = Quat::from_euler(glam::EulerRot::XYZ, a + u * 5., a + u * 3., a - u * 6.);
            piece(d, model, Vec3::new(0.72, 1.34, 1.) * radius, spin, p);
        }
    }
}

#[test]
fn every_damage_tick_weakens_the_veil() {
    for max in [30, 40, 50] {
        assert_eq!(strength(0, max), 0.);
        assert_eq!(strength(max, max), 1.);
        for hp in 1..=max {
            assert!(strength(hp - 1, max) < strength(hp, max));
        }
    }
}
