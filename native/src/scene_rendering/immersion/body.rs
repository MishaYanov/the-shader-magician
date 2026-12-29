//! Camera and rig follow-through. Only the submitted palette moves.
use super::*;
use renderer::vulkan::RenderObject;

// Scale about the actual camera in skin space. This changes depth alone
// in the projected image, including the HUD anchored to the book joints.
fn hand_projection(world: Mat4, eye: Vec3, depth: f32) -> Mat4 {
    if depth == 1. {
        return Mat4::IDENTITY;
    }
    let center = world.inverse().transform_point3(eye);
    Mat4::from_translation(center * (1. - depth)) * Mat4::from_scale(Vec3::splat(depth))
}

// Follow the release in the authored clip. The ward takes the load in
// the book hand even when the other hand is channeling Chroma.
fn impulse(v: &Values, left: bool) -> Vec3 {
    let pulse = |age: i32, frames: f32| {
        let u = (age as f32 / frames).clamp(0., 1.);
        (u * 8.4).sin() * (1. - u).powi(2)
    };
    if left && value(v, "ward.absorbed") > 0 {
        return Vec3::new(0.038, -0.065, 0.053) * pulse(48 - value(v, "player.invuln"), 20.);
    }
    if left {
        return Vec3::ZERO;
    }
    match value(v, "fps.pose") {
        11 => Vec3::new(0.018, 0.027, 0.03) * pulse(30 - value(v, "fps.left"), 13.),
        15 | 16 => {
            let age = if value(v, "mountain.moving") > 0 {
                18 - value(v, "mountain.moving")
            } else {
                120 - value(v, "terra.cooldown")
            };
            let lift = if value(v, "fps.pose") == 15 {
                0.072
            } else {
                -0.072
            };
            Vec3::new(0.025, lift, 0.057) * pulse(age, 17.)
        }
        _ => Vec3::ZERO,
    }
}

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
    #[allow(clippy::too_many_arguments)]
    pub(super) fn hands<'a>(
        &'a mut self,
        scene: &'a Scene,
        objects: &mut Vec<RenderObject<'a>>,
        v: &Values,
        steady: bool,
        eye: Vec3,
        depth: f32,
        bank_view: Mat4,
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
        let world = bank_view * root * item.animation_mesh_matrix();
        if bank_view != Mat4::IDENTITY {
            // The higher frustum can cull the original hands completely. Submit
            // the same skinned mesh once at the new eye, including in steady
            // mode. The book HUD and the spell sockets use this same pose.
            use renderer::vulkan::ModelPushConstants;
            objects.retain(|obj| !obj.skin_palette().is_some_and(|p| std::ptr::eq(p, palette)));
            let transform = ModelPushConstants {
                model: world.to_cols_array(),
                ..ModelPushConstants::identity()
            };
            for part in item.model().parts() {
                objects.push(
                    RenderObject::new(part.mesh(), part.material(), transform)
                        .with_skin_palette(palette)
                        .with_pass_visibility(true, false),
                );
            }
        }
        let pose = value(v, "fps.pose");
        let reading = matches!(pose, 7..=10 | 13);
        if reading && depth == 1. {
            return (self.crystal, self.grip, self.book);
        }
        let projection = hand_projection(world, eye, depth);
        let left_kick = impulse(v, true);
        let right_kick = impulse(v, false);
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
            offset += if left { left_kick } else { right_kick };
            if steady || reading {
                offset = Vec3::ZERO
            }
            let m = Mat4::from_translation(offset) * Mat4::from_cols_array(raw);
            self.overlay.push((projection * m).to_cols_array());
            // Lights and spell trails still use the original world-space
            // sockets. Their size and trajectories are independent of depth.
            if !reading && matches!(name, "Crystal" | "Book.L" | "Staff.R") {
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
        if steady && depth == 1. {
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
    fn shove_and_absorbed_hit_move_separate_hands_and_settle() {
        let mut v = Values::from([
            ("fps.pose".into(), 15),
            ("terra.cooldown".into(), 117),
            ("player.invuln".into(), 45),
        ]);
        assert!(impulse(&v, false).y > 0.04);
        assert_eq!(impulse(&v, true), Vec3::ZERO);
        v.insert("ward.absorbed".into(), 15);
        assert!(impulse(&v, true).y < -0.035);
        v.insert("player.invuln".into(), 28);
        v.insert("terra.cooldown".into(), 103);
        assert_eq!(impulse(&v, true), Vec3::ZERO);
        assert_eq!(impulse(&v, false), Vec3::ZERO);
    }

    #[test]
    fn close_hands_keep_the_same_screen_rays() {
        let eye = Vec3::new(-13.50, 4.84, 23.8);
        let camera = Mat4::from_translation(eye)
            * Mat4::from_rotation_y(1.57)
            * Mat4::from_rotation_x(-0.36);
        let world = camera * Mat4::from_translation(Vec3::new(0., -0.024, -0.043));
        let depth = 0.24;
        let viewmodel = world * hand_projection(world, eye, depth);
        for joint in [
            Vec3::new(-0.49, -0.18, -0.75),
            Vec3::new(0.36, 0.07, -0.60),
            Vec3::new(0.07, -0.03, -0.41),
        ] {
            let before = world.transform_point3(joint) - eye;
            let after = viewmodel.transform_point3(joint) - eye;
            assert!((before * depth - after).length() < 1e-5);
            assert!(after.length() < 0.30);
            assert!(after.dot(-camera.z_axis.truncate()) > 0.045);
        }
    }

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
