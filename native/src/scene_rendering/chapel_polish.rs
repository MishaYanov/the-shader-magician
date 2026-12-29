//! Keep the stone pedestals, probes and link endpoints on the baked hill.
use runtime::{EntityKey, scene::Scene};
use std::collections::BTreeMap;

#[allow(dead_code)]
#[path = "../../../assets/gameplay/chapel_map.rs"]
mod hill;

// Time is measured from the final transfer, in fixed simulation ticks.
fn dial_pose(elapsed: f32) -> (f32, f32) {
    let ease = |x: f32| {
        let u = x.clamp(0., 1.);
        u * u * (3. - 2. * u)
    };
    let twist = ease((elapsed - 22.) / 31.);
    let shrink = ease((elapsed - 39.) / 26.);
    let size = (1. + 0.11 * (twist * std::f32::consts::PI).sin()) * (1. - shrink);
    (twist * std::f32::consts::FRAC_PI_3, size)
}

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
    let solved = state("chapel.solved") == 1;
    let flight = !reduced && state("chapel.pulse") > 0 && state("chapel.fade") == 0;
    if solved {
        let age = if reduced { 120. } else { (120 - state("chapel.dawn")) as f32 };
        if let Some(id) = scene.entity_by_key(&EntityKey::new("chapel-seal")?) {
            if let Some(model) = scene.get_mut(id) {
                let tr = model.transform_mut();
                let (spin, size) = dial_pose(age);
                if age < 120. {
                    tr.position = if size > 0. { hill::RODS[15] } else { [0., -100., 0.] };
                    tr.rotation = [0., 0., spin];
                    tr.scale = [size.max(0.002); 3];
                } else {
                    // Gameplay moves the seal behind the surviving ray on the altar.
                    tr.rotation = [0.; 3];
                    tr.scale = [1.; 3];
                }
            }
        }
        // Preserve the positions animated by the area script, including the
        // immediate settled pose on reduced motion and solved revisits.
        if !flight && age > 30. {
            return Ok(());
        }
    }
    let mut center = if offering {
        hill::PRIEST
    } else {
        hill::RODS[state("chapel.rod").clamp(0, 15) as usize]
    };
    let moving = !reduced;
    let phase = time * 2.1;
    let pulse = if moving { phase.sin() } else { 0. };
    let bloom = if flight {
        let (p, bloom) = super::dawn::flying_lamp(
            state("chapel.from"), state("chapel.rod"), state("chapel.pulse")
        );
        center = p;
        bloom
    } else {
        1.
    };
    if moving && !solved {
        let lift = if offering { 0.065 } else { 0.045 };
        center[1] += bloom * lift * (phase - 0.7).sin();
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
    let core = if solved { 1. } else { 0.62 + 0.38 * rays as f32 / 6. };
    let breath = if solved { 0. } else { pulse };
    pose("chapel-light", core * (1. + 0.085 * breath))?;
    // Spent rays stay parked by gameplay.
    for index in 0..rays {
        pose(&format!("chapel-ray-{index}"), bloom.max(0.002) * (1. + 0.04 * breath))?;
    }
    Ok(())
}

#[test]
fn sun_lock_waits_for_contact_and_clears_the_threshold() {
    assert_eq!(dial_pose(22.), (0., 1.));
    assert!(dial_pose(38.).0 > 0.45 && dial_pose(38.).1 > 1.);
    assert_eq!(dial_pose(65.).1, 0.);
    assert_eq!(dial_pose(120.).1, 0.);
}
