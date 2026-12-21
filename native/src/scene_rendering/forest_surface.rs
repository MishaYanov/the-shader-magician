//! Textura presentation for the early regions. Original tree meshes and alpha
//! silhouettes are kept; only color texture and normal strength are controlled.
use renderer::{
    WindowRenderer,
    vulkan::{RenderObject, SurfaceControls, VulkanMesh},
};
use runtime::{
    assets::{AssetManager, Model},
    scene::Scene,
};
use std::collections::{BTreeMap, HashMap, HashSet};

const VALLEY: &str = "646b333c-b1c7-5c5b-a6ea-c4e0c7519c12";
pub(super) const FOREST: &str = "94e5f738-3bba-4e53-97c4-9245c135e403";
const ANCIENT_TREE: [f32; 2] = [-7.8, -41.5];

type Tint = [f32; 3];
const LEAF: Tint = [1., 1., 1.];
// Linear sample averages of each source color texture, measured over its
// opaque pixels. Use the same palette for the base and both LODs so the
// faceted silhouettes keep their restored Chroma colors across transitions.
const BARK: Tint = [0.415, 0.209, 0.072];
const PINE: Tint = [0.138, 0.182, 0.053];
const SPECIES: [(&str, &[Tint]); 7] = [
    ("WoodSMTree01001", &[[0.220, 0.149, 0.050], LEAF]),
    ("WoodSMTree03001", &[[0.209, 0.104, 0.068], LEAF]),
    ("WoodSMTree06001", &[[0.370, 0.134, 0.069], LEAF]),
    ("WoodSMPineBig1001", &[PINE, BARK]),
    ("WoodSMPineMedium1001", &[BARK, PINE]),
    ("WoodSMPineSmall1001", &[BARK, PINE]),
    ("WoodSMFALLENTree1", &[BARK]),
];

#[derive(Clone, Copy, Debug)]
pub(crate) struct SurfaceState {
    reveal: bool,
    wave_radius: Option<f32>,
}

impl SurfaceState {
    pub(crate) fn from_progress(scene: &str, values: &BTreeMap<String, i32>) -> Option<Self> {
        if scene != VALLEY && scene != FOREST {
            return None;
        }
        let get = |k: &str| values.get(k).copied().unwrap_or(0);
        if get("forest.solved") == 1 {
            return (scene == FOREST && get("forest.root") > 0).then(|| Self {
                reveal: false,
                // Start beyond the local reveal radius so the detail the
                // player already revealed never disappears on success.
                wave_radius: Some(
                    17. + 143. * (1. - get("forest.root").clamp(0, 100) as f32 / 100.),
                ),
            });
        }
        Some(Self {
            reveal: scene == FOREST && get("forest.defend") == 1,
            wave_radius: None,
        })
    }

    fn detail(self, object: [f32; 3], eye: [f32; 3]) -> f32 {
        let smooth = |x: f32| {
            let t = x.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        if let Some(radius) = self.wave_radius {
            let distance = (object[0] - ANCIENT_TREE[0]).hypot(object[2] - ANCIENT_TREE[1]);
            return smooth((radius - distance) / 9.);
        }
        if self.reveal {
            let distance = (object[0] - eye[0]).hypot(object[2] - eye[2]);
            return smooth((9. - distance) / 1.5);
        }
        0.
    }
}

#[derive(Default)]
pub(crate) struct ForestSurfaces {
    owner: Option<(u64, bool)>,
    parts: HashMap<usize, Tint>,
    terrain: HashSet<usize>,
}

fn mesh_key(mesh: &VulkanMesh) -> usize {
    std::ptr::from_ref(mesh) as usize
}

impl ForestSurfaces {
    pub(crate) fn clear(&mut self) {
        self.owner = None;
        self.parts.clear();
        self.terrain.clear();
    }

    pub(crate) fn prepare(
        &mut self,
        scene: &Scene,
        mut assets: Option<&mut AssetManager>,
        renderer: &WindowRenderer,
        generation: u64,
        lods: bool,
    ) {
        if self.owner == Some((generation, lods)) {
            return;
        }
        self.parts.clear();
        self.terrain.clear();
        self.owner = Some((generation, lods));
        let mut seen = HashSet::new();
        for id in scene.entity_ids() {
            let Some(path) = scene.model_path(id) else {
                continue;
            };
            let slots = match &path[..] {
                "models/forgotten-forest/Earth.glb" => 2, // Preserve the pond.
                "models/forgotten-forest/Shortcut.glb" => 1,
                "models/forestwalk/TrailFit.glb" | "models/stillwind/Path.glb"
                | "models/stillwind/Square.glb" => usize::MAX,
                _ => 0,
            };
            if slots > 0 {
                if let Some(instance) = scene.get(id) {
                    for part in instance.model().parts().iter().take(slots) {
                        self.terrain.insert(mesh_key(part.mesh()));
                    }
                }
                continue;
            }
            let Some(stem) = path
                .strip_prefix("models/forestwalk/")
                .and_then(|p| p.strip_suffix(".glb"))
            else {
                continue;
            };
            let Some((_, colors)) = SPECIES.iter().find(|(name, _)| *name == stem) else {
                continue;
            };
            let Some(instance) = scene.get(id) else {
                continue;
            };
            if seen.insert(stem) {
                self.register(instance.model(), colors);
                // LOD variants use the same source materials in the same order.
                // The scene has already prepared the cataloged variants, and
                // the asset manager returns the existing cached mesh allocations.
                if lods && let Some(manager) = assets.as_deref_mut() {
                    for level in [1, 2] {
                        let variant = format!("models/forestwalk/{stem}LOD{level}.glb");
                        if !manager.root().join(&variant).is_file() {
                            continue;
                        }
                        match manager.load_model_mesh(renderer, &variant, 0) {
                            Ok(model) => self.register(&model, colors),
                            Err(error) => {
                                tracing::warn!(%error, %variant, "Could not prepare tree surface LOD")
                            }
                        }
                    }
                }
            }
        }
    }

    fn register(&mut self, model: &Model, colors: &[Tint]) {
        if model.parts().len() != colors.len() {
            tracing::warn!("Tree surface palette no longer matches source primitives");
            return;
        }
        for (part, &color) in model.parts().iter().zip(colors) {
            self.parts.insert(mesh_key(part.mesh()), color);
        }
    }

    pub(crate) fn apply<'a>(
        &self,
        objects: Vec<RenderObject<'a>>,
        state: SurfaceState,
        eye: [f32; 3],
    ) -> Vec<RenderObject<'a>> {
        objects
            .into_iter()
            .map(|object| {
                // A floor is one mesh spanning the map. Its origin cannot
                // represent the player's distance to a patch of ground.
                if self.terrain.contains(&mesh_key(object.mesh())) {
                    // Retain enough grain to distinguish paving, trail and turf before Textura.
                    let wave = state.wave_radius.map_or(0., |r| ((r - 17.) / 143.).clamp(0., 1.));
                    let detail = 0.55 + 0.45 * wave;
                    return object.with_surface_controls(SurfaceControls {
                        texture_contribution: detail,
                        normal_strength: detail,
                        ..SurfaceControls::default()
                    });
                }
                let Some(&flat) = self.parts.get(&mesh_key(object.mesh())) else {
                    return object;
                };
                let model = object.transform().model;
                let detail = state.detail([model[12], model[13], model[14]], eye);
                if detail >= 0.999 {
                    return object;
                }
                object
                    .with_tint(average_preserving_tint(flat, detail))
                    .with_surface_controls(SurfaceControls {
                        texture_contribution: detail,
                        normal_strength: detail,
                        ..SurfaceControls::default()
                    })
            })
            .collect()
    }
}

// Since the engine blends source RGB with white, this tint keeps the average
// color stable during the transition rather than brightening the whole forest.
fn average_preserving_tint(flat: Tint, detail: f32) -> [f32; 4] {
    let compensate = |v: f32| v / (1. - detail + detail * v).max(0.001);
    [
        compensate(flat[0]),
        compensate(flat[1]),
        compensate(flat[2]),
        1.,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detail_is_local_until_region_is_solved() {
        let mut progress = BTreeMap::new();
        let state = SurfaceState::from_progress(FOREST, &progress).unwrap();
        assert_eq!(state.detail([0.; 3], [0.; 3]), 0.);
        progress.insert("forest.defend".into(), 1);
        let state = SurfaceState::from_progress(FOREST, &progress).unwrap();
        assert_eq!(state.detail([0.; 3], [0.; 3]), 1.);
        assert_eq!(state.detail([15., 0., 0.], [0.; 3]), 0.);
        assert_eq!(
            SurfaceState::from_progress(VALLEY, &progress)
                .unwrap()
                .detail([0.; 3], [0.; 3]),
            0.
        );
        progress.insert("forest.solved".into(), 1);
        assert!(SurfaceState::from_progress(FOREST, &progress).is_none());
        assert!(SurfaceState::from_progress(VALLEY, &progress).is_none());
        progress.insert("forest.root".into(), 50);
        let wave = SurfaceState::from_progress(FOREST, &progress).unwrap();
        assert_eq!(
            wave.detail([ANCIENT_TREE[0], 0., ANCIENT_TREE[1]], [0.; 3]),
            1.
        );
    }

    #[test]
    fn flat_colors_do_not_flash_white_during_restoration() {
        assert_eq!(
            average_preserving_tint(BARK, 0.),
            [BARK[0], BARK[1], BARK[2], 1.]
        );
        assert_eq!(average_preserving_tint(BARK, 1.), [1.; 4]);
        for (v, tint) in BARK.into_iter().zip(average_preserving_tint(BARK, 0.5)) {
            assert!((tint * (0.5 + 0.5 * v) - v).abs() < 1e-5);
        }
    }
}
