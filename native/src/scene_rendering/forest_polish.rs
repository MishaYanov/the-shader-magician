//! Presentation only. Forest time is frozen, but loose magic can still breathe.
use runtime::{EntityKey, scene::Scene};
use std::collections::BTreeMap;

pub(super) fn stage(
    scene: &mut Scene,
    values: &BTreeMap<String, i32>,
    time: f32,
    reduced: bool,
) -> Result<(), String> {
    let state = |key: &str| values.get(key).copied().unwrap_or_default();
    let active = !reduced && state("forest.solved") == 0;
    let wave = |phase: f32| {
        if active {
            (time * 2.35 + phase).sin()
        } else {
            0.0
        }
    };
    // The relief sits directly over the cabin post. Keep its journal silhouette upright.
    if let Some(id) = scene.entity_by_key(&EntityKey::new("forest-relief")?) {
        if let Some(model) = scene.get_mut(id) {
            let tr = model.transform_mut();
            let strength = if state("textura_unlocked") == 0 {
                1.0
            } else {
                0.25
            };
            tr.position[1] = 1.55 + 0.042 * strength * wave(0.);
            tr.scale = [1. + 0.035 * strength * wave(0.65); 3];
        }
    }
    // Always sample the fixed stand, never the previous frame's animated pose.
    // Once taken, the script owns placement and the socket must fit exactly.
    let occupied = [
        "forest.held",
        "forest.bottom",
        "forest.middle",
        "forest.top",
    ]
    .map(state);
    for piece in 1..=3 {
        let Some(id) = scene.entity_by_key(&EntityKey::new(format!("forest-piece-{piece}"))?)
        else {
            continue;
        };
        let Some(anchor) = scene
            .entity_by_key(&EntityKey::new(format!("forest-stand-{piece}"))?)
            .and_then(|k| scene.get(k))
            .map(|m| m.transform().position)
        else {
            continue;
        };
        let Some(model) = scene.get_mut(id) else {
            continue;
        };
        let tr = model.transform_mut();
        tr.scale = [1.; 3];
        if !occupied.contains(&piece) {
            let phase = piece as f32 * 2.094;
            tr.position[1] = anchor[1] + 0.036 * wave(phase);
            tr.scale = [1. + 0.023 * wave(phase + 0.65); 3];
        }
    }
    Ok(())
}
