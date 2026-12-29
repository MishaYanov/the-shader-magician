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
    // Sample the original anchors every frame, even during a rapid swap.
    // The trip through the collar is the same for every arrangement.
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
        let socket = occupied[1..].iter().position(|&id| id == piece);
        let seat = socket.and_then(|i| {
            scene
                .entity_by_key(&EntityKey::new(format!("forest-sigil-{i}")).ok()?)
                .and_then(|key| scene.get(key))
                .map(|sigil| (i as i32, sigil.transform().position))
        });
        let Some(model) = scene.get_mut(id) else {
            continue;
        };
        let tr = model.transform_mut();
        tr.scale = [1.; 3];
        tr.rotation = [0.; 3];
        if let Some((i, [x, y, z])) = seat {
            let fit = state("forest.fit");
            let left = if active && fit >> 5 == i { fit & 31 } else { 0 };
            let out = ((left as f32 - 16.) / 8.).clamp(0., 1.).powi(2);
            tr.position = [x, y, z + 0.025 + 0.156 * out];
            tr.rotation[2] = (if piece == 2 { -0.16 } else { 0.16 }) * out;
        } else if !occupied.contains(&piece) {
            // Turn the loose boughs toward the reading pocket, keeping the
            // pale cut edge just visible. A side-on ring looks like a line.
            let phase = piece as f32 * 2.094;
            tr.position = anchor;
            tr.rotation[1] = [-0.41, 1.04, 0.65][piece as usize - 1] + 0.062 * wave(phase);
            tr.position[1] = anchor[1] + 0.036 * wave(phase);
            tr.scale = [1. + 0.023 * wave(phase + 0.65); 3];
        }
    }
    Ok(())
}
