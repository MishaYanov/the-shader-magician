//! One entrance and two permanent commits. Presentation never decides the ending.
use crate::{duet_score::{self, CLAMP, FILM, PAIRS}, painting, passage, run};
use engine_script_sdk::Game;
const OFF: [f32; 3] = [0., -100., 0.];
pub fn enter(g: &mut Game<'_>) -> Result<(), String> {
    g.position("walker", [0., -120., 0.]);
    Ok(())
}
fn put(g: &mut Game<'_>, key: &str, p: [f32; 3]) {
    if g.local_position(key) != Some(p) {
        g.position(key, p)
    }
}
fn arrive(g: &mut Game<'_>) {
    g.set("heart.active", 1);
    g.set("heart.visited", 1);
    if g.get("journey.complete") == 1 {
        g.set("fps.page", 3);
    }
    if g.get("player.hp") <= 0 {
        g.set("player.hp", 100);
        g.set("player.mana", 100);
    }
    if g.get("time_restored") == 1 && g.get("journey.complete") == 0 {
        g.set("heart.phase", 6);
    } else {
        g.save();
    }
}
fn foot(g: &mut Game<'_>) {
    if passage::atlas(g) {
        return;
    }
    if g.pressed("journal") {
        g.set("fps.pose", if g.get("fps.pose") == 8 { 0 } else { 8 });
        if g.get("journey.complete") == 0 {
            g.set("fps.page", 3);
        }
        return;
    }
    if g.get("fps.pose") == 8 {
        let dx = g.pressed("page_right") as i32 - g.pressed("page_left") as i32;
        if dx != 0 {
            g.set(
                "fps.page",
                (g.get("fps.page") + dx).rem_euclid(if g.get("journey.complete") == 1 {
                    6
                } else {
                    5
                }),
            );
        }
    } else if g.pressed("interact") && g.get("time_restored") == 0 {
        run::begin(g)
    }
}
fn stairs(g: &mut Game<'_>, phase: i32) {
    let t = g.get("heart.ms") as f32 / 1000.;
    let mut echo = 0;
    let shot = g.get("heart.shot");
    let fracture = g.get("heart.fracture");
    for (row, &(at, cells)) in run::ROWS.iter().enumerate() {
        for (i, c) in cells.bytes().enumerate() {
            if c != b'E' {
                continue;
            }
            let remaining = at - g.get("heart.ms");
            let lead = g.get("heart.lead") == i as i32 + 1;
            let slot = (3 * row + i + 1) as i32;
            let p = if phase == 1 && ((shot >= crate::fragment_score::BURST && fracture == slot)
                || (shot >= crate::fragment_score::RETURN && g.get("heart.link") == slot))
            {
                // Cancel the threat instantly but hold the silhouette for the bolt.
                crate::fragment_score::shattered(row, i, lead, g.get("heart.ms") + shot - 300)
            } else if phase == 1 && (0..=2000).contains(&remaining) && run::alive(g, row, i) {
                let age = 1. - remaining as f32 / 2000.;
                crate::fragment_score::anchor(row, i, lead, age)
            } else {
                OFF
            };
            put(g, &format!("heart-echo-{echo}"), p);
            echo += 1;
        }
    }
    let mut p = match phase {
        1 => {
            let z = t * 64. / 24.;
            [
                (run::lane(g) - 1.) * 3.25 * (24. - t).clamp(0., 1.),
                1.68 + run::lift(g) + z * 0.25 + 0.025 * (t * 12.).sin(),
                -z,
            ]
        }
        2 => [0., 17.68, -64. - g.get("heart.approach") as f32 / 36.],
        _ => [0., 1.68, 5.9],
    };
    if phase == 1 && shot > 0 && (fracture == 0 || shot >= crate::fragment_score::BURST) {
        let lane = g.get("heart.firelane") as usize;
        let lead = g.get("heart.lead") == lane as i32 + 1;
        let fire = crate::fragment_score::fire(p, g.get("heart.ms"), shot, lane, lead, fracture);
        put(g, "heart-fire", fire);
    } else {
        put(g, "heart-fire", OFF)
    }
    if phase == 1 {
        p[1] -= g.get("heart.stumble") as f32 * 0.0004;
    }
    // Reflect the avatar across z=-69. The copy remains behind the glass.
    // Its only departure from symmetry is the extra step in the reveal.
    // Backing away by one metre should bring the silhouette a half-step
    // closer. Give that step back as the two hands meet at the glass.
    let extra = g.get("heart.extra") as f32 / 20.
        * (1. - g.get("heart.approach") as f32 / 120.).clamp(0., 1.);
    let reflected = if phase == 2 || (phase == 1 && t >= 20.) {
        [p[0], 16. + run::lift(g), -138. - p[2] + extra]
    } else {
        OFF
    };
    put(g, "heart-null", reflected);
    put(g, "heart-reflection", OFF);
    put(g, "heart-camera", p);
    put(g, "walker", p);
}
fn duet(g: &mut Game<'_>) {
    let ms = g.get("heart.ms");
    let travel = g.get("heart.travel") as f32 * 0.001;
    let u = ((ms - 42000) as f32 / 4000.).clamp(0., 1.);
    let meet = u * u * (3. - 2. * u);
    let drift = (travel * 0.86).sin() * (1. - meet);
    // Keep the fixed camera and causeways usable in script-only previews.
    let depth = 11.45 - 6.65 * meet;
    let aim = 3.37 - 2.03 * meet;
    put(
        g,
        "heart-camera",
        [200., aim + 0.298_f32.tan() * depth, depth],
    );
    put(g, "heart-spindle", [200. - (travel * 1.16) % 36., 0., 0.]);
    for i in 0..2 {
        let upper = i == 1;
        // Match the native host's runner() and use the same origin for collisions.
        let (x, floor, z) = if upper {
            (
                201. + 0.61 * drift - 0.44 * meet,
                3.47 - 3.3 * meet,
                -1.5 + 0.94 * meet,
            )
        } else {
            (duet_score::lower_x(ms as f32 * 0.001, travel, meet), 0.17, 1.5 - 0.94 * meet)
        };
        let (h, slide) = run::pose(g, upper);
        let (runner, track) = if upper {
            ("heart-original", "heart-wheel-original")
        } else {
            ("heart-null", "heart-wheel-null")
        };
        put(g, runner, [x, floor + h, z]);
        let t = ms as f32 * 0.001;
        let phase = (travel * 5.6) % 6.;
        let phase = if upper { phase } else {
            let brake = duet_score::brace(t);
            let held = if t < 12. { 3.2 } else { 0.4 };
            // Interpolate to the closest repeat of the six-metre track.
            phase + brake * ((held - phase + 9.) % 6. - 3.)
        };
        put(g, track, [200. - phase, floor, z]);
        if upper {
            let glow = if (29000..32000).contains(&ms) || ms >= 42000 {
                [200., 2.75 - 1.4 * meet, 0.]
            } else {
                [x + 0.98, floor + h + 1.65, z]
            };
            put(g, "heart-glow", glow);
        }
        let k = if upper { "heart.upper" } else { "heart.lower" };
        let pose = if slide { -1 } else { (h * 1000.) as i32 };
        if g.get(k) != pose {
            g.set(k, pose);
        }
        let mut gap = OFF;
        let mut arch = OFF;
        for (at, leap) in PAIRS {
            let remaining = at - ms;
            if !upper && (-800..=2150).contains(&remaining) {
                let p = [x + remaining as f32 * 0.0056, floor, z];
                if leap {
                    gap = p;
                } else {
                    arch = p;
                }
                break;
            }
        }
        put(g, &format!("heart-gap-{i}"), gap);
        put(g, &format!("heart-arch-{i}"), arch);
    }

    // Use the committed cast and track states even in script-only previews.
    // The demonstration span and the returned bridge carry the lower runner.
    let erased = g.get("heart.erased");
    let jammed = ms >= 14000 && erased & CLAMP == 0;
    let barrier = ms >= 30000 && erased & FILM == 0;
    let rise = if jammed {
        0.
    } else {
        // Even the final valid click must seat the prism before the return
        // beam starts. Shorten just the remaining lift for a late release.
        let elapsed = 750 - g.get("heart.success");
        let duration = (elapsed + 19000 - ms).clamp(1, 750);
        let t = (elapsed as f32 / duration as f32).clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    let span = if (8000..11200).contains(&ms) {
        Some(10000)
    } else if g.get("heart.bridge") != 0 && ms < 23500 {
        Some(22000)
    } else {
        None
    };
    let bridge = if let Some(at) = span {
        let t = ms as f32 * 0.001;
        let x = duet_score::lower_x(t, travel, meet);
        let gap = duet_score::sink(t, g.get("heart.bridge") != 0);
        [x + ((at - ms) as f32 * 0.0056).min(3.4), -0.16 - 6. * gap, 1.5]
    } else {
        [200., 1.48 - 1.67 * meet, 0.]
    };
    // The fire travels from the upper hand to the film. After the cut
    // it carries the light down to the missing half of the flower.
    let hand = if barrier {
        [201.65 + 0.61 * drift, 4.91, -1.5]
    } else {
        [197.65 - 0.39 * drift, 1.61, 1.5]
    };
    let charge = duet_score::charge(
        g.get("heart.offer") == 1 || g.get("heart.cast") > 0,
        g.get("heart.invoke"),
    );
    let fire = duet_score::flame(ms, charge, !barrier, hand);
    let visible = !(600..=duet_score::REPAIR).contains(&g.get("heart.repair"));
    for (key, active, p) in [
        ("heart-clamp", jammed, [200., 2.75, 0.]),
        ("heart-prism", visible && (14000..25000).contains(&ms), duet_score::prism(ms, if jammed { charge } else { 1. }, rise)),
        ("heart-bridge", span.is_some() || ms >= 42000, bridge),
        ("heart-fire", visible && (31000..38000).contains(&ms), fire),
        ("heart-barrier", barrier, [200., 2.75, 0.]),
    ] {
        put(g, key, if active { p } else { OFF });
    }
}
fn reunite(g: &mut Game<'_>) {
    let mask = g.get("deer.dead") | (g.get("horse.dead") << 1) | (g.get("goat.dead") << 2);
    g.set("ending.mask", mask);
    g.set("aeternum_unlocked", 1);
    g.set("time_restored", 1);
    g.set("heart.cut", 0);
    g.save();
}
pub fn step(g: &mut Game<'_>) -> Result<(), String> {
    if g.get("heart.active") == 0 {
        arrive(g);
    }
    let phase = g.get("heart.phase");
    let tick = g.get("heart.cut") + 1;
    match phase {
        0 => foot(g),
        1 | 3 => {
            run::step(g);
            if g.get("heart.phase") == 4 {
                reunite(g)
            }
        }
        2 | 4 | 5 => {
            g.set("heart.cut", tick);
            if phase == 2 {
                let back = g.held("city_down");
                let previous = g.get("heart.approach");
                let u = (previous + g.held("city_up") as i32 - back as i32).clamp(-36, 120);
                g.set("heart.approach", u);
                let pace = (g.get("heart.pace") + if u == previous { -1 } else { 1 }).clamp(0, 8);
                if pace != g.get("heart.pace") {
                    g.set("heart.pace", pace);
                }
                // The figure answers either hand without firing or spending mana.
                let raise = if g.pressed("cast") || g.pressed("defend") {
                    36
                } else {
                    let hold = g.held("cast") || g.held("defend");
                    (g.get("heart.raise") - 1).max(if hold { 18 } else { 0 })
                };
                if raise != g.get("heart.raise") {
                    g.set("heart.raise", raise);
                }
                let extra = (g.get("heart.extra") + back as i32).min(30);
                g.set("heart.extra", extra);
                if u == 120 {
                    run::mirror(g);
                }
            }
            if phase >= 4 && (g.pressed("skip_intro") || tick >= if phase == 4 { 180 } else { 420 })
            {
                g.set("heart.cut", 0);
                g.set(
                    "heart.phase",
                    if g.pressed("skip_intro") {
                        6
                    } else {
                        phase + 1
                    },
                );
            }
        }
        6..=8 => painting::step(g),
        _ => (),
    }
    match g.get("heart.phase") {
        p @ 0..=2 => {
            if phase != 2 && p == 2 {
                g.set("heart.approach", 0);
                g.set("heart.extra", 0);
                g.set("heart.pace", 0);
                g.set("heart.raise", 0);
                g.set("heart.cut", 0);
            }
            stairs(g, p)
        }
        3 => duet(g),
        4 => {
            put(g, "heart-camera", [0., 17.6, -65.5]);
            put(g, "heart-original", [0., 16., -71.]);
        }
        5 => {
            let t = g.get("heart.cut") as f32 / 60.;
            let u = t / 7.;
            put(g, "heart-camera", [401. - u, 1.6 + 0.4 * u, 8.3 + 3.7 * u]);
            put(
                g,
                "heart-bird",
                [402.4 - 0.85 * t, 2.75 + 0.16 * t * t, 2.6 + 0.28 * t],
            );
            put(
                g,
                "heart-leaf",
                [
                    401.35 + 0.32 * (3. * t).sin(),
                    (3.1 - 0.72 * t).max(0.11),
                    3.4 + 0.26 * t.min(4.2),
                ],
            );
            put(
                g,
                "heart-ripple",
                if t > 4.1 { [401., 0.085, 4.5] } else { OFF },
            );
        }
        _ => (),
    }
    Ok(())
}
