//! Project-only Chroma contact. Use the submitted static meshes and the
//! centered camera ray. Animated animal hits remain gameplay-owned.
use glam::{Mat4, Quat, Vec3};
use renderer::vulkan::{ModelPushConstants, RenderObject};
use runtime::{
    EntityKey,
    scene::{RenderVisibility, Scene},
};
use std::{collections::BTreeMap, sync::Arc};

const REACH: f32 = 15.;
const START: f32 = 0.881;
const LENGTH: f32 = 3.78;
const BEAM: &str = "paint-stream";
const MOTE: &str = "paint-tail-0";
const SOURCE: Vec3 = Vec3::new(0.228, -0.092, -START);

// Follow the animated transition from idle or ward to a channel. The
// original mesh begins at a fixed socket in the fully extended pose.
fn crystal(scene: &Scene, camera: Mat4) -> Option<Vec3> {
    let id = scene.entity_by_key(&EntityKey::new(super::immersion::HANDS).ok()?)?;
    let item = scene.get(id)?;
    let rig = item.model().animation_asset()?;
    let i = rig
        .skin
        .joints
        .iter()
        .position(|&j| rig.nodes[j as usize].name.as_deref() == Some("Crystal"))?;
    let joint = Mat4::from_cols_array(item.animation_palette()?.get(i)?)
        * rig.skin.inverse_bind[i].inverse();
    let local =
        camera.inverse() * scene.world_matrix(id).ok()? * item.animation_mesh_matrix() * joint;
    let tip = local.w_axis.truncate();
    (tip.is_finite() && tip.z < -0.1 && tip.length_squared() < 4.).then_some(tip)
}

pub(super) struct Stream {
    camera: Mat4,
    reduced: bool,
    tip: Vec3,
    tick: f32,
    dye: [f32; 4],
    animal: Option<(Vec3, f32)>,
}

impl Stream {
    pub(super) fn prepare(
        scene: &Scene,
        visibility: &mut RenderVisibility,
        state: &BTreeMap<String, i32>,
        reduced: bool,
    ) -> Option<Self> {
        if state.get("stream.active") != Some(&1) {
            return None;
        }
        let beam = EntityKey::new(BEAM).ok()?;
        let id = scene.entity_by_key(&beam)?;
        let camera = scene
            .world_matrix(scene.entity_by_key(scene.parent(id)?)?)
            .ok()?;
        scene.entity_by_key(&EntityKey::new(MOTE).ok()?)?;
        let dye = match state.get("chroma.sample").copied() {
            Some(1) => [1., 0.62, 0.035, 1.],
            Some(2) => [0.04, 0.25, 1., 1.],
            Some(3) => [1., 0.045, 0.04, 1.],
            _ => [0.32, 0.95, 1., 1.],
        };
        // Replace only the native view of the script's fixed-length ribbon.
        let hidden = Arc::make_mut(visibility.excluded_meshes.get_or_insert_with(Arc::default));
        hidden.insert(beam);
        // The camera-mounted aiming diamond lies directly on the casting ray.
        hidden.insert(EntityKey::new("chroma-marker").ok()?);
        for i in 0..5 {
            hidden.insert(EntityKey::new(format!("paint-tail-{i}")).ok()?);
        }
        // Gameplay owns damage and line of sight. End the visible beam
        // at the near side of the confirmed target, before the wall behind it.
        let animal = if state.get("stream.hit") == Some(&1) {
            [
                (
                    "deer.ai.enabled",
                    "1157fcff-355f-5dc2-98d9-b43c23e7b758",
                    1.0,
                    0.48,
                ),
                ("horse.ai.enabled", "forest-horse", 1.25, 0.65),
                ("goat.ai.enabled", "mountain-goat", 0.8, 0.45),
            ]
            .into_iter()
            .find_map(|(active, key, h, r)| {
                if state.get(active) != Some(&1) {
                    return None;
                }
                let p = scene
                    .world_matrix(scene.entity_by_key(&EntityKey::new(key).ok()?)?)
                    .ok()?
                    .w_axis
                    .truncate();
                Some((p + Vec3::Y * h, r))
            })
        } else {
            None
        };
        Some(Self {
            animal,
            camera,
            reduced,
            tip: crystal(scene, camera).unwrap_or(Vec3::new(1.53 * SOURCE.x, SOURCE.y, SOURCE.z)),
            dye,
            tick: if reduced {
                0.
            } else {
                state.get("stream.clock").copied().unwrap_or_default() as f32
            },
        })
    }

    pub(super) fn append<'a>(
        &self,
        scene: &'a Scene,
        objects: &mut Vec<RenderObject<'a>>,
    ) -> Option<super::immersion::Contact> {
        let eye = self.camera.w_axis.truncate();
        let forward = -self.camera.z_axis.truncate().normalize();
        let mut distance = REACH;
        let mut normal = None;
        for object in objects.iter() {
            if object.skin_palette().is_some() {
                continue;
            }
            let Some(surface) = object.mesh().editor_pick_geometry() else {
                continue;
            };
            let inverse = Mat4::from_cols_array(&object.transform().model).inverse();
            if !inverse.is_finite() {
                continue;
            }
            // Do not normalize local direction. Its parameter stays in world meters.
            let Some((d, n)) = surface.ray_surface(
                inverse.transform_point3(eye),
                inverse.transform_vector3(forward),
                distance,
            ) else {
                continue;
            };
            if d < 0.12 || d >= distance {
                continue;
            }
            let Some(n) = inverse.transpose().transform_vector3(n).try_normalize() else {
                continue;
            };
            distance = d;
            normal = Some(if n.dot(forward) > 0. { -n } else { n });
        }
        if let Some((center, r)) = self.animal {
            let along = (center - eye).dot(forward);
            let d = (along - r).max(0.28);
            if along > 0. && d < distance {
                distance = d;
                normal = Some(-forward);
            }
        }
        let mut draw = |key: &str, pose: Mat4, tint: [f32; 4]| {
            let Some(id) = scene.entity_by_key(&EntityKey::new(key).unwrap()) else {
                return;
            };
            let Some(instance) = scene.get(id) else {
                return;
            };
            for part in instance.model().parts() {
                let transform = ModelPushConstants {
                    model: pose.to_cols_array(),
                    ..ModelPushConstants::identity()
                };
                objects.push(
                    RenderObject::new(part.mesh(), part.material(), transform)
                        .with_tint(tint)
                        .unlit()
                        .with_pass_visibility(true, false)
                        .with_reflection_visibility(false),
                );
            }
        };
        let pose = self.camera * ribbon(distance, self.tip);
        draw(BEAM, pose, self.dye);
        for i in 0..if self.reduced { 0 } else { 5 } {
            let u = (self.tick / 25. + i as f32 * 0.2).fract();
            let angle = u * 15. + self.tick * 0.28;
            let r = 0.009 + 0.025 * u;
            let v = (1. - u).powi(3);
            let offset = Vec3::new(
                0.228 * v + r * angle.cos(),
                -0.092 * v + r * angle.sin(),
                -START - 3.5 * u * u - 0.28 * u,
            );
            draw(
                MOTE,
                Mat4::from_scale_rotation_translation(
                    Vec3::splat(0.024),
                    Quat::from_rotation_z(angle),
                    pose.transform_point3(offset),
                ),
                self.dye,
            );
        }
        let n = normal?;
        let extent = (distance * 0.19).clamp(0.26, 1.7);
        let point = eye + forward * distance + n * (0.012 * extent);
        let tangent = n.any_orthonormal_vector();
        let bitangent = n.cross(tangent);
        let pulse = 0.115 + 0.025 * (self.tick * 0.55).sin();
        draw(
            MOTE,
            Mat4::from_scale_rotation_translation(
                Vec3::new(pulse, pulse, 0.02) * extent,
                Quat::from_rotation_arc(Vec3::Z, n) * Quat::from_rotation_z(self.tick * 0.09),
                point,
            ),
            self.dye,
        );
        for i in 0..if self.reduced { 0 } else { 12 } {
            let age = (self.tick / 20. + i as f32 * 0.37).fract();
            let angle = i as f32 * 2.4 + self.tick * 0.027;
            let radial = tangent * angle.cos() + bitangent * angle.sin();
            let velocity = radial * (0.2 + 0.05 * (i % 4) as f32) + n * 0.25;
            let p = point + extent * age * (velocity - Vec3::Y * (0.22 * age));
            let size = extent * (1. - age) * 0.035;
            let tint = if i % 4 == 0 { [1.; 4] } else { self.dye };
            draw(
                MOTE,
                Mat4::from_scale_rotation_translation(
                    Vec3::new(size, size, size * 2.3),
                    Quat::from_rotation_arc(Vec3::Z, velocity.normalize()),
                    p,
                ),
                tint,
            );
        }
        Some((point, [self.dye[0], self.dye[1], self.dye[2]], n))
    }
}

// Shear the three authored filaments together. The far end stays on
// the reticle even when the staff moves sideways or a hit is very close.
fn ribbon(distance: f32, tip: Vec3) -> Mat4 {
    let end = Vec3::NEG_Z * distance;
    let mut axis = (tip - end - Vec3::new(1.53 * SOURCE.x, SOURCE.y, 0.)) / LENGTH;
    if axis.z.abs() < 0.001 {
        axis.z = 0.001;
    }
    Mat4::from_cols(
        (Vec3::X * 1.53).extend(0.),
        Vec3::Y.extend(0.),
        axis.extend(0.),
        (end + axis * (START + LENGTH)).extend(1.),
    )
}

#[test]
fn staff_stays_fixed_for_close_and_distant_contacts() {
    for d in [0.3, START, 2., 4.661, REACH] {
        for tip in [Vec3::new(0.36, 0.07, -0.6), Vec3::new(0.37, -0.11, -START)] {
            let pose = ribbon(d, tip);
            assert!(pose.inverse().is_finite());
            assert!(pose.transform_point3(SOURCE).distance(tip) < 0.004);
            let end = pose.transform_point3(Vec3::NEG_Z * (START + LENGTH));
            assert!(end.distance(Vec3::NEG_Z * d) < 0.00001);
        }
    }
}
