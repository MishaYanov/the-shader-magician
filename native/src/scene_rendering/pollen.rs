//! A repeating patch of airborne pollen and finer dust. Only the patch
//! boundary follows the camera. Individual motes keep their world positions.
use engine_core::{
    components::ParticleSpriteBlend,
    particles::{MAX_PARTICLES, ParticleSample},
};
use glam::{Mat4, Vec3};

pub(super) fn append(
    out: &mut Vec<ParticleSample>,
    eye: Vec3,
    vp: Mat4,
    seconds: f64,
    low: bool,
    reduced: bool,
) {
    let t = if reduced { 0. } else { seconds as f32 };
    let scale = vp.row(1).truncate().length();
    let wrap = |x: f32, center: f32| center + (x - center + 9.).rem_euclid(18.) - 9.;
    let mut seed = 0x54ac2f11_u32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    for i in 0..if low { 240 } else { 480 } {
        if out.len() >= MAX_PARTICLES {
            break;
        }
        let pollen = i % 3 != 0;
        let phase = random() * std::f32::consts::TAU;
        let drift = t * (0.28 + random() * 0.34) + phase;
        let point = Vec3::new(
            wrap(random() * 18. + 0.21 * drift.sin() + t * 0.045, eye.x),
            0.28 + random() * 4.8 + 0.14 * (drift * 1.3).cos(),
            wrap(random() * 18. + 0.19 * drift.cos(), eye.z),
        );
        let size: f32 = if pollen { 0.010 } else { 0.006 } * (0.75 + random() * 0.5);
        let clip = vp * point.extend(1.);
        if clip.w <= 0.6 || clip.x.abs() > clip.w || clip.y.abs() > clip.w {
            continue;
        }
        let distance = eye.distance(point);
        let fade = ((9. - distance) / 2.).clamp(0., 1.)
            * ((distance - 0.8) / 1.6).clamp(0., 1.)
            * ((clip.x.hypot(clip.y) / clip.w - 0.06) / 0.16).clamp(0., 1.);
        if fade <= 0. {
            continue;
        }
        out.push(ParticleSample {
            position: point.to_array(),
            // Cap the projected diameter at two pixels on a 1080-line viewport.
            size: size.min(clip.w * (4. / 1080.) / scale),
            color: if pollen {
                [1., 0.82, 0.38]
            } else {
                [0.86, 0.9, 0.94]
            },
            opacity: fade * if pollen { 0.72 } else { 0.42 },
            sprite_asset_id: None,
            sprite_blend: ParticleSpriteBlend::Alpha,
            sprite_frame: None,
            rotation_radians: phase,
            sprite_down: None,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiny_motes_clear_the_reticle_and_respect_settings() {
        let eye = Vec3::new(-4.5, 1.64, 39.35);
        let vp = Mat4::perspective_rh(1.1, 16. / 9., 0.1, 100.) * Mat4::from_translation(-eye);
        let samples = |time, low, reduced| {
            let mut out = Vec::new();
            append(&mut out, eye, vp, time, low, reduced);
            out
        };
        let full = samples(0., false, false);
        assert!(full.len() > 20 && full.len() > samples(0., true, false).len());
        assert_eq!(full[0].position, samples(1., false, true)[0].position);
        assert_ne!(full[0].position, samples(1., false, false)[0].position);
        for m in full {
            let clip = vp * Vec3::from_array(m.position).extend(1.);
            assert!(m.size * vp.y_axis.y * 540. / clip.w <= 2.001);
            assert!(clip.x.hypot(clip.y) / clip.w > 0.06);
        }
    }
}
