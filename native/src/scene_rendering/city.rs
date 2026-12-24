//! Turn the baked +X silhouettes toward the same targets used for collisions.
use runtime::{EntityKey, scene::Scene};
use std::collections::BTreeMap;

pub(super) fn pose(scene: &mut Scene, id: &str, state: &BTreeMap<String, i32>) {
    if id != "fd94bb67-c207-4d27-ada0-7b66316288a4" {
        return;
    }
    let value = |k: &str| state.get(k).copied().unwrap_or_default() as f32;
    let t = value("city.tick");
    let bull = -value("city.dirz").atan2(value("city.dirx"));
    for (name, yaw, lean) in [
        (
            "city-bull",
            bull,
            match value("city.bull") as i32 {
                1 => -0.12 + 0.02 * (t * 0.6).sin(),
                2 => 0.05 * (t * 0.7).sin(),
                _ => 0.,
            },
        ),
        ("city-charge", bull, 0.),
    ] {
        let Some(entity) = scene.entity_by_key(&EntityKey::new(name).unwrap()) else {
            continue;
        };
        if let Some(model) = scene.get_mut(entity) {
            model.transform_mut().rotation = [0., yaw, lean];
        }
    }
}
