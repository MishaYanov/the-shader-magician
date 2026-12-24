//! Camera and rig follow-through. Only the submitted palette moves.
use super::*;
use renderer::vulkan::RenderObject;
const HANDS: &str = "2803b04b-7407-583a-b9eb-a1a3983672e6";

#[derive(Default)]
pub(super) struct Body {
    velocity: Vec3,
    lateral: f32,
    effort: f32,
    turn: f32,
    fall: f32,
    bounce: f32,
    phase: f32,
    tilt: f32,
    overlay: Vec<[f32; 16]>,
    pub(super) grip: Option<Vec3>,
    pub(super) crystal: Option<Vec3>,
    pub(super) book: Option<Vec3>,
}

impl Body {
    pub(super) fn update(&mut self, step: Vec3, dir: Vec3, prev: Vec3, dt: f32, v: &Values) {
        let get = |key| value(v, key);
        let pose = get("fps.pose");
        let k = 1. - (-dt * 9.).exp();
        let speed = step / dt.max(0.001);
        self.velocity = self.velocity.lerp(speed.clamp_length_max(12.), k);
        let right = dir.cross(Vec3::Y).normalize_or_zero();
        self.lateral = self.velocity.dot(right).clamp(-5., 5.) / 5.;
        self.tilt += k * (dir.y - self.tilt);
        self.turn +=
            k * ((dir - prev).dot(right).clamp(-0.16, 0.16) / dt.max(0.001) * 0.24 - self.turn);
        let running = matches!(pose, 2 | 21);
        let target = if running { 1. } else { 0. };
        self.effort +=
            (target - self.effort) * (1. - (-dt * if running { 2.4 } else { 0.85 }).exp());
        self.phase += dt * (2.2 + 3.1 * self.effort);
        let vy = get("motor.vy") as f32 * 0.001;
        if vy == 0. && self.fall < -1.5 {
            self.bounce = (-self.fall / 10.).min(1.);
        }
        self.bounce *= (-dt * 9.).exp();
        self.fall = vy;
    }
    pub(super) fn lens(&self, base: Mat4, aspect: f32, pose: i32) -> Mat4 {
        if matches!(pose, 7..=10 | 13) {
            return base;
        }
        let zoom = 1. - 0.024 * self.effort + 0.014 * self.bounce + 0.001 * self.phase.sin();
        let (s, c) = (-0.009 * self.lateral - 0.004 * self.turn.clamp(-1., 1.)).sin_cos();
        Mat4::from_cols(
            glam::Vec4::new(zoom * c, zoom * s * aspect, 0., 0.),
            glam::Vec4::new(-zoom * s / aspect, zoom * c, 0., 0.),
            glam::Vec4::Z,
            glam::Vec4::W,
        ) * base
    }
    pub(super) fn hands<'a>(
        &'a mut self,
        scene: &'a Scene,
        objects: &mut [RenderObject<'a>],
        v: &Values,
        steady: bool,
    ) -> (Option<Vec3>, Option<Vec3>, Option<Vec3>) {
        self.grip = None;
        self.crystal = None;
        self.book = None;
        let Some(h) = entity(scene, HANDS) else {
            return (self.crystal, self.grip, self.book);
        };
        let Some(item) = scene.get(h) else {
            return (None, None, None);
        };
        let Some(rig) = item.model().animation_asset() else {
            return (self.crystal, self.grip, self.book);
        };
        let Some(palette) = item.animation_palette() else {
            return (self.crystal, self.grip, self.book);
        };
        let Ok(root) = scene.world_matrix(h) else {
            return (self.crystal, self.grip, self.book);
        };
        let world = root * item.animation_mesh_matrix();
        let pose = value(v, "fps.pose");
        let reading = matches!(pose, 7..=10 | 13);
        if reading {
            return (self.crystal, self.grip, self.book);
        }
        self.overlay.clear();
        let breathe = self.phase.sin() * (0.002 + 0.005 * self.effort);
        let strafe = 0.012 * self.lateral + 0.014 * self.turn.clamp(-1., 1.);
        let sink = 0.023 * self.bounce + 0.033 * (-self.tilt).max(0.);
        let shake = if value(v, "stream.active") == 1 {
            0.0028 * (value(v, "stream.clock") as f32 * 0.86).sin()
        } else {
            0.
        };
        for (i, raw) in palette.iter().enumerate() {
            let name = rig.nodes[rig.skin.joints[i] as usize]
                .name
                .as_deref()
                .unwrap_or("");
            let left = name.ends_with(".L") || matches!(name, "Page" | "Cover" | "Potion.R");
            let mut offset = if left {
                Vec3::new(
                    -strafe * 1.18,
                    breathe * 0.8 - sink + 0.002 * (self.phase * 0.73).sin(),
                    0.005 * self.effort,
                )
            } else {
                Vec3::new(
                    -strafe * 0.65 + shake,
                    breathe - sink + shake,
                    -self.fall.clamp(-8., 8.) * 0.0012,
                )
            };
            if steady {
                offset = Vec3::ZERO
            }
            let m = Mat4::from_translation(offset) * Mat4::from_cols_array(raw);
            self.overlay.push(m.to_cols_array());
            if matches!(name, "Crystal" | "Book.L" | "Staff.R") {
                let point = (world * m * rig.skin.inverse_bind[i].inverse())
                    .w_axis
                    .truncate();
                if name == "Staff.R" {
                    self.grip = Some(point)
                } else if name == "Crystal" {
                    self.crystal = Some(point)
                } else {
                    self.book = Some(point)
                }
            }
        }
        if steady {
            return (self.crystal, self.grip, self.book);
        }
        for obj in objects {
            if obj.skin_palette().is_some_and(|p| std::ptr::eq(p, palette)) {
                let old = std::mem::replace(
                    obj,
                    RenderObject::new(
                        item.model().parts()[0].mesh(),
                        item.model().parts()[0].material(),
                        *obj.transform(),
                    ),
                );
                *obj = old.with_skin_palette(&self.overlay);
            }
        }
        (self.crystal, self.grip, self.book)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bank_preserves_cast_ray_and_settles() {
        let mut b = Body::default();
        let v = Values::from([("fps.pose".into(), 2)]);
        for _ in 0..60 {
            b.update(Vec3::X * 0.09, Vec3::NEG_Z, Vec3::NEG_Z, 1. / 60., &v);
        }
        let m = b.lens(Mat4::IDENTITY, 1.6, 2);
        assert!(m.x_axis.y.abs() > 0.005 && m.x_axis.x < 0.99);
        assert_eq!(m * glam::Vec4::W, glam::Vec4::W);
        assert_eq!(b.lens(Mat4::IDENTITY, 1.6, 8), Mat4::IDENTITY);
        for _ in 0..420 {
            b.update(
                Vec3::ZERO,
                Vec3::NEG_Z,
                Vec3::NEG_Z,
                1. / 60.,
                &Values::new(),
            );
        }
        assert!(b.lateral.abs() < 0.001 && b.effort < 0.01);
    }
}
