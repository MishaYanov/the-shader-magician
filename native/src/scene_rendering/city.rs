//! Turn the baked +X silhouettes toward the same targets used for collisions.
use runtime::{EntityKey, scene::Scene};
use std::{collections::BTreeMap, f32::consts::TAU};
mod clockwork;
pub(super) use clockwork::{articulate, rush_distance};

fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

pub(super) fn pose(scene: &mut Scene, id: &str, state: &BTreeMap<String, i32>, reduced: bool) {
    if id != "fd94bb67-c207-4d27-ada0-7b66316288a4" {
        return;
    }
    let value = |k: &str| state.get(k).copied().unwrap_or_default() as f32;
    let t = value("city.tick");
    let aim = -value("city.dirz").atan2(value("city.dirx"));
    let delay = value("city.delay");
    if let Some(entity) = scene.entity_by_key(&EntityKey::new("city-bull").unwrap())
        && let Some(model) = scene.get_mut(entity)
        && value("city.solved") == 0.
    {
        // Only the collision root turns here. Individual shells move in
        // clockwork::articulate, before the matching Null variant is applied.
        let tr = model.transform_mut();
        tr.rotation = [0., value("city.turn") * 0.001, 0.];
    }
    if let Some(entity) = scene.entity_by_key(&EntityKey::new("city-charge").unwrap())
        && let Some(model) = scene.get_mut(entity)
    {
        let tr = model.transform_mut();
        tr.rotation = [0., aim, 0.];
        let ready = ease((90. - delay) / 90.);
        // The authored chevron tips run to +5.9 m along local X.
        let run = if value("city.bull") == 1. {
            rush_distance(
                [value("city.bx") * 0.001, value("city.bz") * 0.001],
                [value("city.goalx") * 0.001, value("city.goalz") * 0.001],
                value("city.cover") as i32,
            )
        } else {
            5.9
        };
        tr.scale = [(run / 5.9).clamp(0.01, 1.), 1., 0.82 + 0.64 * ready];
    }
    // Specula changes the endpoint in place. Use the new bearing on reflection.
    for (name, dx, dz, length) in [
        (
            "city-shot",
            value("city.tox") - value("city.fromx"),
            value("city.toz") - value("city.fromz"),
            1.85,
        ),
        (
            "city-bolt",
            value("city.endx") - value("city.shotx"),
            value("city.endz") - value("city.shotz"),
            if value("city.bolt") == 2. { 1.8 } else { 1.35 },
        ),
    ] {
        let Some(entity) = scene.entity_by_key(&EntityKey::new(name).unwrap()) else {
            continue;
        };
        if let Some(model) = scene.get_mut(entity) {
            let tr = model.transform_mut();
            let shot = name == "city-shot";
            let heat = if shot { value("city.flight") / 12. } else { 0. };
            let turn = if reduced {
                0.
            } else if shot {
                heat * TAU
            } else {
                t * 0.21
            };
            tr.rotation = [turn, -dz.atan2(dx), 0.];
            tr.scale = [length + heat * 0.47, 1. + 0.44 * heat, 0.9 + 0.48 * heat];
        }
    }

    // Keep the older flame readable from overhead even without seeing the sputter.
    for (i, name) in [
        "city-fire-0",
        "city-fire-1",
        "city-fire-2",
        "city-fire-3",
        "city-fire-4",
        "city-fire-5",
    ]
    .into_iter()
    .enumerate()
    {
        let Some(entity) = scene.entity_by_key(&EntityKey::new(name).unwrap()) else {
            continue;
        };
        if let Some(model) = scene.get_mut(entity) {
            let fading = value("city.solved") == 0. && value("city.old") == (i + 1) as f32;
            let tr = model.transform_mut();
            let flame = t * 0.24 + i as f32 * 1.79;
            let draft =
                if reduced || (value("city.solved") != 0. && value("journey.complete") == 0.) {
                    0.
                } else {
                    flame.sin() + 0.47 * (flame * 1.67).sin()
                };
            tr.rotation = [0.063 * draft, 0.31 * draft, 0.073 * draft];
            // Keep the foot of every flame in the coal bed as it changes height.
            let width = if fading { 0.61 } else { 1.07 };
            let height = if fading {
                0.54 + 0.095 * draft
            } else {
                1.12 + 0.054 * draft
            };
            tr.scale = [width, height, width];
            if tr.position[1] > -10. {
                tr.position[1] = 1.07 * (1. - height);
            }
        }
    }
}
