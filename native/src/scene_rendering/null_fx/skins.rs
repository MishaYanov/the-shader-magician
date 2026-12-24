//! Standalone rendering swaps draw parts only. The original rig drives every stage.
use super::{CITY, DEER, FOREST, MOUNTAINS, VALLEY};
use renderer::{WindowRenderer, vulkan::RenderObject};
use runtime::{
    EntityKey,
    assets::{AssetManager, Model},
    scene::Scene,
};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Default)]
pub(crate) struct Library {
    scene: String,
    variants: Vec<Arc<Model>>,
    pub(super) shard: Option<Arc<Model>>,
}
fn profile(id: &str) -> Option<(&'static str, &'static str, i32, &'static str)> {
    Some(match id {
        VALLEY => ("deer", DEER, 30, "valley_solved"),
        FOREST => ("horse", "forest-horse", 40, "forest.solved"),
        MOUNTAINS => ("goat", "mountain-goat", 50, "mountain.solved"),
        CITY => ("bull", "city-bull", 0, "city.solved"),
        _ => return None,
    })
}
impl Library {
    pub(in crate::scene_rendering) fn prepare(
        &mut self,
        id: &str,
        assets: Option<&mut AssetManager>,
        renderer: &WindowRenderer,
    ) -> Result<(), String> {
        if self.scene == id {
            return Ok(());
        }
        *self = Self::default();
        let Some((species, _, max, _)) = profile(id) else {
            return Ok(());
        };
        let Some(manager) = assets else { return Ok(()) };
        let root = "models/null_animals";
        self.shard = Some(
            manager
                .load_model_mesh(renderer, format!("{root}/shard.glb"), 0)
                .map_err(|e| e.to_string())?,
        );
        if max == 0 {
            self.variants.push(
                manager
                    .load_model_mesh(renderer, format!("{root}/bull.glb"), 0)
                    .map_err(|e| e.to_string())?,
            );
        } else {
            for hp in (10..=max).step_by(10) {
                let path = format!("{root}/{species}-{hp}.glb");
                let rig = bridge::animation_asset::load_path(manager.root(), &path)
                    .map_err(|e| format!("{path}: {e}"))?;
                self.variants.push(
                    manager
                        .load_animation(renderer, rig)
                        .map_err(|e| e.to_string())?,
                );
            }
        }
        self.scene = id.to_owned();
        Ok(())
    }
    pub(in crate::scene_rendering) fn apply<'a>(
        &'a self,
        scene: &'a Scene,
        state: &BTreeMap<String, i32>,
        objects: &mut [RenderObject<'a>],
        time: f32,
    ) {
        let Some((species, key, max, solved)) = profile(&self.scene) else {
            return;
        };
        let get = |k: &str| state.get(k).copied().unwrap_or_default();
        let clear = get(solved) != 0 || get(&format!("{species}.dead")) != 0;
        if clear && self.scene != MOUNTAINS {
            return;
        }
        let hp = if clear {
            0
        } else if max == 0 {
            1
        } else {
            get(&format!("{species}.hp")).clamp(0, max)
        };
        if hp == 0 && self.scene != MOUNTAINS {
            return;
        }
        let Some(source) = scene
            .entity_by_key(&EntityKey::new(key).unwrap())
            .and_then(|h| scene.get(h))
        else {
            return;
        };
        let skin = if hp == 0 {
            source.model()
        } else {
            &self.variants[((hp - 1) / 10) as usize]
        };
        let strength = hp as f32 / max.max(1) as f32;
        let pulse = 1. + 0.14 * strength * (time * 3.14).sin();
        for obj in objects {
            let Some(i) = source
                .model()
                .parts()
                .iter()
                .position(|part| std::ptr::eq(part.mesh(), obj.mesh()))
            else {
                continue;
            };
            let horns = self.scene == MOUNTAINS && i == 1;
            if hp == 0 && !horns {
                continue;
            }
            let Some(part) = skin.parts().get(i) else {
                continue;
            };
            let mut constants = *obj.transform();
            if horns {
                // The source horn pair was exported about a second pivot. Move its
                // measured base midpoint onto the skull in the posed neck frame.
                use glam::{Mat4, Vec3};
                let bind = Mat4::from_rotation_y(70_f32.to_radians());
                let roots = Vec3::new(0.449, 1.56, 0.518);
                let skull = Vec3::new(0., 1.49, 0.43);
                let correction = Mat4::from_translation(skull)
                    * Mat4::from_rotation_y(-20_f32.to_radians())
                    * Mat4::from_translation(-roots);
                let neck = source
                    .model()
                    .animation_asset()
                    .and_then(|a| {
                        a.skin
                            .joints
                            .iter()
                            .position(|&j| a.nodes[j as usize].name.as_deref() == Some("Neck"))
                    })
                    .and_then(|index| obj.skin_palette()?.get(index))
                    .map(Mat4::from_cols_array)
                    .unwrap_or(Mat4::IDENTITY)
                    * bind;
                constants.model =
                    (Mat4::from_cols_array(&constants.model) * neck * correction * neck.inverse())
                        .to_cols_array();
            }
            if hp > 0 {
                constants.base_color_factor = [1.; 4];
            }
            let mut replacement = RenderObject::new(part.mesh(), part.material(), constants)
                .with_tint([pulse, pulse, pulse * (1. + 0.22 * strength), 1.]);
            if let Some(palette) = obj.skin_palette() {
                replacement = replacement.with_skin_palette(palette);
            }
            *obj = replacement;
        }
    }
}
#[test]
fn skin_variants_match_original_rigs() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets");
    for (id, src) in [
        (VALLEY, "creatures/GardenDeer"),
        (FOREST, "encounters/Bay"),
        (MOUNTAINS, "encounters/Goat"),
    ] {
        let (name, _, max, _) = profile(id).unwrap();
        let original =
            bridge::animation_asset::load_path(&root, &format!("models/{src}.glb")).unwrap();
        for hp in (10..=max).step_by(10) {
            let variant = bridge::animation_asset::load_path(
                &root,
                &format!("models/null_animals/{name}-{hp}.glb"),
            )
            .unwrap();
            assert_eq!(original.skin.joints, variant.skin.joints);
            assert_eq!(original.primitives.len(), variant.primitives.len());
            for (a, b) in original.primitives.iter().zip(&variant.primitives) {
                assert_eq!(a.indices, b.indices);
                assert_eq!(a.vertices.len(), b.vertices.len());
                assert!(
                    a.vertices
                        .iter()
                        .zip(&b.vertices)
                        .all(|(a, b)| a.position == b.position
                            && a.joints == b.joints
                            && a.weights == b.weights)
                );
            }
        }
    }
}
