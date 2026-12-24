//! One kick per cast. Sustained input sends smaller pulses down the existing beam.
use super::*;
use renderer::vulkan::Light;
use std::f32::consts::TAU;

#[derive(Default)]
pub(super) struct Surge {
    pose: i32,
    onset: Option<f32>,
    surface: Option<(f32, Contact)>,
}

impl Surge {
    pub(super) fn step(&mut self, v: &Values, t: f32, reset: bool) {
        let pose = value(v, "fps.pose");
        if reset || matches!(pose, 7..=10 | 13) {
            *self = Self::default();
        } else if self.pose != pose && matches!(pose, 14..=20) {
            self.onset = Some(t);
        }
        self.pose = pose;
    }
    pub(super) fn kick(&self, base: Mat4, t: f32, pose: i32) -> Mat4 {
        let Some(start) = self.onset else { return base };
        let u = (t - start) / 0.28;
        if !(0.0..1.).contains(&u) || matches!(pose, 7..=10 | 13) {
            return base;
        }
        let force = if matches!(pose, 17..=20) {
            0.019
        } else {
            0.041
        };
        let zoom = 1. - force * (u * TAU).sin() * (1. - u).powi(2);
        Mat4::from_scale(Vec3::new(zoom, zoom, 1.)) * base
    }
    pub(super) fn draw(
        &mut self,
        f: &mut Frame,
        tip: Option<Vec3>,
        hit: Option<Contact>,
        lights: &mut Vec<Light>,
    ) {
        if f.reduced {
            return;
        }
        if let Some((p, color, n)) = hit {
            self.surface = if f.get("stream.hit") == 0 {
                Some((f.t, (p, color, n)))
            } else {
                None
            };
            let Some(start) = tip else { return };
            let age = (f.t - self.onset.unwrap_or(f.t)).max(0.);
            let phase = (age * 2.15).fract();
            let delta = p - start;
            let Some(dir) = delta.try_normalize() else {
                return;
            };
            let side = dir.any_orthonormal_vector();
            let up = dir.cross(side);
            let count = if f.low { 6 } else { 15 };
            for i in 0..count {
                let tail = i as f32 / count as f32;
                let u = phase - tail * 0.31;
                if u < 0. {
                    continue;
                }
                let a = TAU * (u * 1.7 - age * 2.4);
                let radius = 0.064 * (u * std::f32::consts::PI).sin() * delta.length().min(2.);
                let q = start + delta * u + radius * (side * a.cos() + up * a.sin());
                f.glow(q, 0.18 - 0.11 * tail, color, 0.85 * (1. - tail));
                if i == 0 {
                    f.glow(q, 0.075, [1., 1., 0.96], 0.98);
                }
            }
            if age < 0.31 {
                let u = age / 0.31;
                let force = (1. - u).powi(2);
                spells::light(lights, f.eye, p + n * 0.4, color, 3.2 * force, 3.3);
                let span = (f.eye.distance(p) * 0.15).clamp(0.19, 1.15);
                let x = n.any_orthonormal_vector();
                let y = n.cross(x);
                for i in 0..if f.low { 6 } else { 13 } {
                    let a = i as f32 * 2.4;
                    let ray = x * a.cos() + y * a.sin();
                    let reach = span * (0.32 + u.sqrt()) * (1. + 0.26 * a.cos());
                    let q = p + ray * reach + n * (0.06 + u * 0.32);
                    f.glow(q, span * 0.24, color, 1. - u);
                    f.glow(q - ray * span * 0.065, span * 0.12, [1., 0.97, 0.83], force);
                }
            }
        } else if let Some((stamp, (p, color, n))) = self.surface {
            let u = (f.t - stamp) / 0.44;
            if !(0.0..1.).contains(&u) {
                self.surface = None;
                return;
            }
            let fade = (1. - u).powi(2);
            f.glow(p + n * 0.05, 0.76 + u * 0.38, color, 0.75 * fade);
            spells::light(lights, f.eye, p + n * 0.28, color, 1.5 * fade, 2.2);
        }
    }
}
#[test]
fn sustained_beam_kicks_once_and_preserves_aim() {
    let mut s = Surge::default();
    let v = Values::from([("fps.pose".into(), 14)]);
    s.step(&v, 1., false);
    s.step(&v, 1.05, false);
    let m = s.kick(Mat4::IDENTITY, 1.05, 14);
    assert!(m.x_axis.x < 0.99);
    assert_eq!(m.w_axis, glam::Vec4::W);
    s.step(&v, 1.6, false);
    assert_eq!(s.kick(Mat4::IDENTITY, 1.65, 14), Mat4::IDENTITY);
    s.step(&v, 2., true);
    assert!(s.onset.is_none() && s.surface.is_none());
}
