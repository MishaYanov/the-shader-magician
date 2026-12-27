//! Keep the stone pedestals, probes and link endpoints on the baked hill.
use runtime::{EntityKey, scene::Scene};
use std::collections::BTreeMap;

#[allow(dead_code)]
#[path = "../../../assets/gameplay/chapel_map.rs"]
mod hill;

pub(super) fn stage(
    scene: &mut Scene,
    values: &BTreeMap<String, i32>,
    time: f32,
    reduced: bool,
) -> Result<(), String> {
    let state = |key: &str| values.get(key).copied().unwrap_or_default();
    let rays = state("chapel.rays").clamp(0, 6);
    let offering = state("lumina_unlocked") == 0 && rays == 0;
    if !offering && rays == 0 {
        return Ok(());
    }
    let mut center = if offering {
        hill::PRIEST
    } else {
        hill::RODS[state("chapel.rod").clamp(0, 15) as usize]
    };
    // The final ray seats in the seal. Restore the authored pose when motion stops.
    let moving = !reduced && state("chapel.solved") == 0;
    let phase = time * 2.1;
    let pulse = if moving { phase.sin() } else { 0. };
    if moving {
        let lift = if offering { 0.065 } else { 0.045 };
        center[1] += lift * (phase - 0.7).sin();
    }
    let mut pose = |key: &str, scale: f32| -> Result<(), String> {
        if let Some(id) = scene.entity_by_key(&EntityKey::new(key)?) {
            if let Some(model) = scene.get_mut(id) {
                let tr = model.transform_mut();
                tr.position = center;
                tr.scale = [scale; 3];
            }
        }
        Ok(())
    };
    if offering {
        return pose("chapel-offering", 1. + 0.06 * pulse);
    }
    // Only the core dwindles. Keep the individual ray silhouettes legible.
    let core = if state("chapel.solved") == 1 {
        1.
    } else {
        0.62 + 0.38 * rays as f32 / 6.
    };
    pose("chapel-light", core * (1. + 0.085 * pulse))?;
    // Spent rays stay parked by gameplay.
    for index in 0..rays {
        pose(&format!("chapel-ray-{index}"), 1. + 0.04 * pulse)?;
    }
    Ok(())
}
