//! FPS feedback is sampled from fixed-step game state. No render-frame timer
//! survives a retry, and the world and held-item HUD use the same projection.
use glam::{Mat4, Vec4};
use std::collections::BTreeMap;
use std::f32::consts::TAU;

/// A short impulse with a smaller counter-swing, settling at zero.
fn pulse(age: i32, duration: i32) -> f32 {
    if !(0..duration).contains(&age) {
        return 0.;
    }
    let t = age as f32 / duration as f32;
    (1. - t).powi(2) * (t * TAU * 1.35).sin()
}

pub(super) fn projection(base: Mat4, aspect: f32, values: &BTreeMap<String, i32>) -> Mat4 {
    let get = |key: &str| values.get(key).copied().unwrap_or_default();
    let pose = get("fps.pose");
    if get("player.hp") <= 0 || matches!(pose, 7..=10 | 13) {
        return base;
    }
    let damage = pulse(48 - get("player.invuln").clamp(0, 48), 18);
    let (zoom, roll) = if get("stream.active") == 1 {
        // Two complete harmonics of the wrapping 600-tick cast clock.
        let t = get("stream.clock") as f32 * TAU / 600.;
        (0.0035 * (t * 54.).sin(), 0.0025 * (t * 41.).sin())
    } else {
        // The discrete paint shot releases on frame 12 of the 42-frame clip.
        let release = if pose == 11 {
            pulse(30 - get("fps.left").clamp(0, 42), 14)
        } else {
            pulse(12 - get("hud.release").clamp(0, 12), 12)
        };
        (0.017 * release, -0.008 * release)
    };
    let scale = 1. + (zoom - damage * 0.04).clamp(-0.03, 0.03);
    let angle = (roll + damage * 0.022).clamp(-0.015, 0.015);
    if scale == 1. && angle == 0. {
        return base;
    }
    // Rotate in pixel space around the reticle. Clip Z/W and the center
    // ray remain unchanged, including at non-square aspect ratios.
    let (sin, cos) = angle.sin_cos();
    Mat4::from_cols(
        Vec4::new(scale * cos, scale * sin * aspect, 0., 0.),
        Vec4::new(-scale * sin / aspect, scale * cos, 0., 0.),
        Vec4::Z,
        Vec4::W,
    ) * base
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paint_recoil_follows_release_and_settles() {
        let mut v = BTreeMap::from([("player.hp".into(), 100), ("fps.pose".into(), 11)]);
        for left in 0..=42 {
            v.insert("fps.left".into(), left);
            let m = projection(Mat4::IDENTITY, 16. / 9., &v);
            assert_eq!(m != Mat4::IDENTITY, (17..30).contains(&left));
        }
    }

    #[test]
    fn sustained_cast_release_and_damage_preserve_aim() {
        let mut v = BTreeMap::from([
            ("player.hp".into(), 85),
            ("stream.active".into(), 1),
            ("stream.clock".into(), 4),
        ]);
        let render = |v: &_| projection(Mat4::IDENTITY, 21. / 9., v);
        let hold = render(&v);
        v.insert("stream.active".into(), 0);
        v.insert("hud.release".into(), 10);
        let release = render(&v);
        v.insert("player.invuln".into(), 45);
        let combined = render(&v);
        assert_ne!(hold, release);
        assert_ne!(release, combined);
        for m in [hold, release, combined] {
            let aim = Vec4::new(0., 0., 0.5, 1.);
            assert_eq!(m * aim, aim);
            assert_ne!(m, Mat4::IDENTITY);
            assert!((0.97..=1.03).contains(&m.x_axis.x.hypot(m.x_axis.y * 9. / 21.)));
        }
        v.insert("fps.pose".into(), 8);
        assert_eq!(render(&v), Mat4::IDENTITY);
        v.clear();
        assert_eq!(render(&v), Mat4::IDENTITY);
    }
}
