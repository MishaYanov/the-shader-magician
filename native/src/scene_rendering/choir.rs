//! The same magician appears as heat retained by the street and as shards
//! thrown by the portal. The game script supplies every damaging position.
mod afterimage;
mod fragment;

use super::{
    ambience::Frame,
    magician::{self, Skin},
};
use engine_core::animation::AnimationAsset;
use glam::{Mat4, Quat, Vec3};
use renderer::vulkan::{ModelPushConstants, RenderObject};
use runtime::{EntityKey, scene::Scene};

pub(super) const CITY: &str = "fd94bb67-c207-4d27-ada0-7b66316288a4";

fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

fn point(scene: &Scene, key: &str) -> Option<Vec3> {
    let id = scene.entity_by_key(&EntityKey::new(key).ok()?)?;
    let p = scene.world_matrix(id).ok()?.w_axis.truncate();
    (p.y > -50.).then_some(p)
}

pub(super) struct CopyPose {
    skin: Skin,
    tint: Vec3,
    hot: f32,
    split: f32,
    seed: f32,
    city: bool,
}
impl CopyPose {
    // Preserve the real facial features, hat folds and gold filigree.
    // Only the crystal, eyes, clasps and stitched borders are self lit.
    fn finish(&self, part: usize, base: [f32; 4]) -> ([f32; 4], bool) {
        let raw = Vec3::new(base[0], base[1], base[2]);
        let tone = raw.max_element();
        let trim = matches!(
            part,
            0 | 8..=14 | 23 | 30 | 32 | 39 | 41 | 49 | 51 | 55 | 56 | 58
        );
        let inner = if self.city {
            Vec3::new(0.135, 0.013, 0.011)
        } else {
            Vec3::new(0.022, 0.039, 0.083)
        };
        let pale = if self.city {
            Vec3::new(1., 0.71, 0.20)
        } else {
            Vec3::new(0.91, 0.99, 1.)
        };
        let glow = self
            .tint
            .lerp(pale, if self.city { 0.43 } else { 0.16 } + 0.52 * self.hot);
        let target = match part {
            39 | 41 => pale,
            9..=14 => glow,
            42 | 44 => inner * 1.45 + self.tint * (if self.city { 0.69 } else { 0.36 }),
            34..=38 | 43 => inner * (0.43 + tone) + self.tint * (0.24 * tone),
            47 | 48 | 50 | 54 => inner * (0.54 + tone) + self.tint * (0.11 + 0.1 * self.hot) * tone,
            _ if trim => self.tint.lerp(glow, 0.42 + tone * 0.3),
            _ => inner * (0.34 + tone) + self.tint * 0.32 * tone,
        };
        (
            (target / raw.max(Vec3::splat(0.001))).extend(1.).to_array(),
            trim,
        )
    }

    fn transform(&self, part: usize) -> Mat4 {
        if self.split == 0. {
            return self.skin.matrix;
        }
        // Keep the face and grip intact. Pull alternate folds, gilding and
        // page edges apart as if the image were on several planes of glass.
        let band = match part {
            0..=14 => 0.,
            15..=32 => 1.,
            33..=46 => 2.,
            47 | 48 | 50 | 54 => 3.,
            49..=58 => 4.,
            _ => 5.,
        };
        let angle = band * 2.39996 + self.seed;
        let offset = Vec3::new(angle.cos(), 0.66 * (angle * 1.71).sin(), angle.sin());
        Mat4::from_translation(offset * self.split) * self.skin.matrix
    }
}

pub(super) fn draw<'a>(
    scene: &'a Scene,
    objects: &mut Vec<RenderObject<'a>>,
    poses: &'a mut Vec<CopyPose>,
    f: &mut Frame<'_>,
    id: &str,
) -> Result<(), String> {
    let city = id == CITY;
    if (city && (f.get("city.solved") != 0 || f.get("city.echo") & 3 == 3))
        || (!city && f.get("heart.phase") != 1)
    {
        return Ok(());
    }
    let key = if city { "city-mage" } else { "heart-null" };
    let source = scene
        .entity_by_key(&EntityKey::new(key)?)
        .and_then(|id| scene.get(id))
        .ok_or_else(|| format!("Missing actor {key}"))?;
    let rig = source
        .model()
        .animation_asset()
        .ok_or_else(|| format!("Missing rig {key}"))?;
    if city {
        afterimage::bolt(scene, objects, f)?;
        afterimage::cast(scene, rig, poses, f)?
    } else {
        fragment::cast(scene, rig, poses, f)?
    }
    for actor in poses.iter() {
        for (i, part) in source.model().parts().iter().enumerate() {
            let (tint, emissive) = actor.finish(i, part.material().base_color_factor());
            let transform = ModelPushConstants {
                model: actor.transform(i).to_cols_array(),
                ..ModelPushConstants::identity()
            };
            let object = RenderObject::new(part.mesh(), part.material(), transform)
                .with_skin_palette(&actor.skin.bones)
                .with_tint(tint)
                .with_pass_visibility(true, false)
                .with_local_shadow_visibility(0)
                .with_reflection_visibility(false);
            objects.push(if emissive { object.unlit() } else { object });
        }
    }
    Ok(())
}
