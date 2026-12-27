//! Turn the baked +X silhouettes toward the same targets used for collisions.
use runtime::{EntityKey, scene::Scene};
use std::{collections::BTreeMap, f32::consts::TAU};

fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

// The null bull is one rigid, unskinned mesh. Plant a different shoulder
// with each stride, collect before the rush and catch its weight on the stop.
// Fore/aft displacement is a visual weight transfer around the collision root.
#[derive(Debug, PartialEq)]
struct Weight {
    roll: f32,
    yaw: f32,
    pitch: f32,
    forward: f32,
    lift: f32,
    side: f32,
}
fn carriage(mode: i32, remaining: f32, gait: f32, reduced: bool) -> Weight {
    let mut body = Weight { roll: 0., yaw: 0., pitch: 0., forward: 0., lift: 0., side: 0. };
    if reduced {
        body.pitch = match mode { 1 => -0.11, 2 => -0.06, _ => 0. };
        return body;
    }
    match mode {
        1 => {
            // Two scraping steps, then brace for the last half-second.
            let t = (90. - remaining) / 90.;
            let scrape = (t * TAU * 1.5).sin() * (1. - ease((t - 0.61) / 0.15));
            let load = ease(t * 2.6);
            body.roll = scrape * 0.068;
            body.yaw = scrape * 0.145;
            body.pitch = 0.073 * scrape - 0.166 * load;
            body.forward = -0.39 * load + 0.14 * scrape + 0.31 * ease((t - 0.91) / 0.09);
            body.side = 0.143 * scrape;
            body.lift = 0.119 * load + 0.07 * scrape.abs();
        }
        2 => {
            let a = TAU * gait / 4000.;
            body.roll = 0.063 * a.sin();
            body.pitch = -0.085 + 0.086 * a.cos();
            body.side = 0.074 * a.sin();
            body.forward = 0.101 * (a * 2.).sin();
            body.lift = 0.099 + 0.173 * (0.5 + 0.5 * a.sin());
        }
        3 => {
            let t = 150. - remaining;
            let skid = 1. - ease(t / 32.);
            let toss = (t * 0.16).sin();
            body.forward = 0.32 * (t * 0.33).sin() * skid;
            body.pitch = 0.176 * toss * skid + 0.035 * toss;
            body.yaw = 0.191 * (t * 0.119).sin() * (1. - ease((t - 116.) / 34.));
            body.lift = 0.18 * toss.abs() * skid;
        }
        _ => {
            let a = TAU * gait / 2000.;
            body.roll = 0.052 * a.sin();
            body.yaw = 0.067 * a.sin();
            body.pitch = -0.035 * (a * 2.).cos();
            body.side = 0.097 * a.sin();
            body.lift = 0.073 * (a * 2.).sin().abs();
        }
    }
    body
}

pub(super) fn pose(scene: &mut Scene, id: &str, state: &BTreeMap<String, i32>, reduced: bool) {
    if id != "fd94bb67-c207-4d27-ada0-7b66316288a4" {
        return;
    }
    let value = |k: &str| state.get(k).copied().unwrap_or_default() as f32;
    let t = value("city.tick");
    let aim = -value("city.dirz").atan2(value("city.dirx"));
    let mode = value("city.bull") as i32;
    let delay = value("city.delay");
    if let Some(entity) = scene.entity_by_key(&EntityKey::new("city-bull").unwrap())
        && let Some(model) = scene.get_mut(entity)
        && value("city.solved") == 0.
    {
        let body = carriage(mode, delay, value("city.gait"), reduced);
        let yaw = value("city.turn") * 0.001;
        let (s, c) = yaw.sin_cos();
        let tr = model.transform_mut();
        tr.position = [
            value("city.bx") * 0.001 + body.forward * c + body.side * s,
            body.lift,
            value("city.bz") * 0.001 - body.forward * s + body.side * c,
        ];
        tr.rotation = [body.roll, yaw + body.yaw, body.pitch];
    }
    if let Some(entity) = scene.entity_by_key(&EntityKey::new("city-charge").unwrap())
        && let Some(model) = scene.get_mut(entity)
    {
        let tr = model.transform_mut();
        tr.rotation = [0., aim, 0.];
        let ready = ease((90. - delay) / 90.);
        tr.scale = [1., 1., 0.82 + 0.64 * ready];
    }
    for i in 0..2 {
        let Some(entity) = scene.entity_by_key(&EntityKey::new(format!("city-echo-{i}")).unwrap()) else { continue };
        let Some(model) = scene.get_mut(entity) else { continue };
        let tr = model.transform_mut();
        if tr.position[1] < -10. {
            continue;
        }
        let charging = value("city.side") == i as f32 && value("city.wind") > 0.;
        let load = if charging { ease((66. - value("city.wind")) / 57.) } else { 0. };
        let surge = if value("city.side") == i as f32 && value("city.bolt") != 0. {
            ease((value("city.cool") - 122.) / 18.)
        } else { 0. };
        let tilt = if reduced { 0. } else { (t * 0.057 + i as f32 * 3.1).sin() };
        let sign = if i == 0 { 1. } else { -1. };
        tr.position[1] = 0.15 * tilt + 0.73 * load - 0.22 * surge;
        tr.rotation = [0.08 * tilt, 0.22 * tilt + sign * load * 0.59, sign * (0.22 * load - 0.31 * surge)];
        tr.scale = [1. + 0.14 * surge, 1. - 0.099 * load + 0.13 * surge, 1. + 0.18 * load];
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
            let turn = if reduced { 0. } else if shot { heat * TAU } else { t * 0.21 };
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
            let draft = if reduced || (value("city.solved") != 0. && value("journey.complete") == 0.) {
                0.
            } else {
                flame.sin() + 0.47 * (flame * 1.67).sin()
            };
            tr.rotation = [0.063 * draft, 0.31 * draft, 0.073 * draft];
            let width = if fading { 0.74 } else { 1. };
            tr.scale = [width, 1. + 0.13 * draft, width];
        }
    }
}
