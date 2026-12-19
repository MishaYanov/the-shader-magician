//! Camera-distance limits for explicitly listed static vegetation. Only the
//! draw list changes, so gameplay objects, collision and saves are untouched.
use glam::Vec3;
use runtime::{EntityKey, scene::Scene};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

struct Plant {
    key: EntityKey,
    position: Vec3,
    limits: [u16; 2],
    hidden: bool,
}

#[derive(Default)]
pub(crate) struct Cache {
    revision: Option<(u64, (usize, u64))>,
    last: Option<(Vec3, bool)>,
    plants: Vec<Plant>,
    excluded: Arc<BTreeSet<EntityKey>>,
}

impl Cache {
    pub(super) fn exclusions(
        &mut self,
        scene: &Scene,
        generation: u64,
        eye: [f32; 3],
        ranges: &BTreeMap<String, [u16; 2]>,
        low: bool,
    ) -> Arc<BTreeSet<EntityKey>> {
        let revision = (generation, scene.visibility_topology());
        if self.revision != Some(revision) {
            self.plants = scene
                .entity_ids()
                .filter_map(|id| {
                    let limits = *ranges.get(scene.model_path(id)?)?;
                    let position = scene.world_matrix(id).ok()?.w_axis.truncate();
                    Some(Plant {
                        key: scene.key(id)?.clone(),
                        position,
                        limits,
                        hidden: false,
                    })
                })
                .collect();
            self.revision = Some(revision);
            self.last = None;
            self.excluded = Arc::default();
        }
        let eye = Vec3::from(eye);
        if self
            .last
            .is_some_and(|(p, l)| l == low && p.distance_squared(eye) < 0.25)
        {
            return self.excluded.clone();
        }
        let same = self.last.is_some_and(|(_, l)| l == low);
        for plant in &mut self.plants {
            let limit = f32::from(plant.limits[usize::from(low)]);
            let hidden = beyond(
                plant.position.distance_squared(eye),
                limit,
                same && plant.hidden,
            );
            if hidden != plant.hidden {
                let excluded = Arc::make_mut(&mut self.excluded);
                if hidden {
                    excluded.insert(plant.key.clone());
                } else {
                    excluded.remove(&plant.key);
                }
                plant.hidden = hidden;
            }
        }
        self.last = Some((eye, low));
        self.excluded.clone()
    }
}

fn beyond(distance_squared: f32, limit: f32, hidden: bool) -> bool {
    // Hysteresis prevents bob and small backsteps from blinking a tree on and off.
    let radius = if hidden { limit * 0.94 } else { limit };
    distance_squared > radius * radius
}

#[test]
fn crossing_the_limit_has_a_dead_band() {
    assert!(beyond(51. * 51., 50., false));
    assert!(beyond(49. * 49., 50., true));
    assert!(!beyond(49. * 49., 50., false));
    assert!(!beyond(46. * 46., 50., true));
}
