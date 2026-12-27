//! Short, tapered trails in the plane of the crystal. The ward winds
//! around the actual hand-to-crystal axis as the staff tilts.
use super::*;
use std::f32::consts::TAU;

fn defense(v: &Values) -> Option<[f32; 3]> {
    if value(v, "specula.equipped") == 1 {
        Some(COLORS[5])
    } else if value(v, "lumina.equipped") == 1 {
        Some(COLORS[3])
    } else if value(v, "textura_unlocked") == 1 {
        Some(COLORS[1])
    } else {
        None
    }
}
pub(super) fn staff(
    f: &mut Frame,
    p: Vec3,
    grip: Option<Vec3>,
    color: [f32; 3],
    gain: f32,
    pose: i32,
) {
    let t = if f.reduced { 0. } else { f.t };
    let active = matches!(pose, 11 | 14..=21);
    let view = (f.eye - p).normalize_or_zero();
    let scale = p.distance(f.eye).clamp(0.48, 1.2);
    let x = view.cross(Vec3::Y).normalize_or_zero();
    let y = x.cross(view);
    let pulse = if active && !f.reduced {
        1. + 0.09 * (t * 11.).sin()
    } else {
        1.
    };
    let center = p + view * (0.024 * scale);
    f.glow(center, 0.43 * scale * pulse, color, 0.85 * gain);
    f.glow(center, 0.16 * scale, [1., 0.98, 0.85], 0.68 * gain);
    if let (Some(h), Some(c)) = (grip, defense(f.state)) {
        let axis = (p - h).normalize_or_zero();
        let a = axis.cross(view).normalize_or_zero();
        let b = axis.cross(a);
        let ward = matches!(pose, 17..=20) || f.get("forest.defend") == 1;
        let count = if f.low { 8 } else { 18 };
        for k in 0..count {
            let u = k as f32 / count as f32;
            let theta = TAU * 1.6 * u - t * if ward { 6. } else { 1.4 };
            let r = if ward { 0.046 } else { 0.024 };
            let q = h.lerp(p, 0.16 + u * 0.64) + (a * theta.cos() + b * theta.sin()) * r * scale;
            f.glow(
                q,
                if ward { 0.079 } else { 0.048 },
                c,
                (std::f32::consts::PI * u).sin() * if ward { 0.92 } else { 0.42 },
            );
        }
    }
    if !active || f.reduced {
        return;
    }
    let count = if f.low { 4 } else { 10 };
    let sign = if matches!(pose, 16 | 19 | 20) {
        -1.
    } else {
        1.
    };
    let arms = if matches!(pose, 15 | 16) { 3 } else { 2 };
    for j in 0..arms {
        for k in 0..count {
            let u = k as f32 / count as f32;
            let angle = TAU * j as f32 / arms as f32 + sign * (t * 5.8 - u * 1.8);
            let r = (0.083 + u * 0.039) * scale * pulse;
            let at = center + (x * angle.cos() + y * angle.sin()) * r;
            f.glow(at, (0.059 - u * 0.026) * scale, color, gain * (1. - u * u));
            if k == 0 {
                f.glow(at, 0.031 * scale, [1., 1., 0.94], 0.95 * gain)
            }
        }
    }
}
#[test]
fn shaft_tracks_equipment() {
    let mut v = Values::new();
    assert_eq!(defense(&v), None);
    for (key, i) in [
        ("textura_unlocked", 1),
        ("lumina.equipped", 3),
        ("specula.equipped", 5),
    ] {
        v.insert(key.into(), 1);
        assert_eq!(defense(&v), Some(COLORS[i]));
    }
}
