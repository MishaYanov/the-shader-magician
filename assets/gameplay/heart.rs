//! One entrance and two permanent commits. Presentation never decides the ending.
use crate::{painting, passage, run};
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
        g.set("fps.page", 3);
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
    for (row, &(at, cells)) in run::ROWS.iter().enumerate() {
        for (i, c) in cells.bytes().enumerate() {
            if c != b'E' {
                continue;
            }
            let z = at as f32 * 0.064 / 24.;
            let p = if phase == 1
                && (0..=2000).contains(&(at - g.get("heart.ms")))
                && run::alive(g, row, i)
            {
                [
                    (i as f32 - 1.) * 3.25,
                    z * 0.25 + 1.08 + 0.16 * (t * 5. + i as f32).sin(),
                    -z,
                ]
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
                (run::lane(g) - 1.) * 3.25,
                1.68 + run::lift(g) + z * 0.25 + 0.025 * (t * 12.).sin(),
                -z,
            ]
        }
        2 => [0., 17.68, -64. - g.get("heart.approach") as f32 / 36.],
        _ => [0., 1.68, 5.9],
    };
    if phase == 1 && g.get("heart.shot") > 0 {
        let d = 1. + (300 - g.get("heart.shot")) as f32 * 0.018;
        put(g, "heart-fire", [p[0], p[1] + d * 0.25 - 0.24, p[2] - d]);
    } else {
        put(g, "heart-fire", OFF)
    }
    if phase == 1 {
        p[1] -= g.get("heart.stumble") as f32 * 0.0004;
    }
    put(g, "heart-camera", p);
    put(g, "walker", p);
}
fn wheels(g: &mut Game<'_>) {
    let ms = g.get("heart.ms");
    let t = ms as f32 / 1000.;
    let merge = ((t - 103.) / 16.).clamp(0., 1.);
    let spread = 6.8 - 6.24 * merge * merge * (3. - 2. * merge);
    for i in 0..2 {
        let upper = i == 1;
        let z = if upper { -spread } else { spread };
        let (h, slide) = run::pose(g, upper);
        put(
            g,
            if upper {
                "heart-original"
            } else {
                "heart-null"
            },
            [200., 0.17 + h, z],
        );
        let k = if upper { "heart.upper" } else { "heart.lower" };
        let pose = if slide { -1 } else { (h * 1000.) as i32 };
        if g.get(k) != pose {
            g.set(k, pose);
        }
        let mut gap = OFF;
        let mut arch = OFF;
        for (j, &(at, leap)) in run::PAIRS.iter().enumerate() {
            let dt = (at - ms) as f32 / 1000.;
            if (-1.3..=2.6).contains(&dt) {
                // The rim is 2.4 times larger. Obstacles and tread travel at the same speed.
                let a = dt * 0.30;
                let p = [200. + 13.032 * a.sin(), 13.202 - 13.032 * a.cos(), z];
                if leap ^ (upper && j >= 2) {
                    gap = p
                } else {
                    arch = p
                }
            }
        }
        put(g, &format!("heart-gap-{i}"), gap);
        put(g, &format!("heart-arch-{i}"), arch);
    }
    let done = g.get("heart.done");
    let bridge = g.get("heart.bridge") as f32 / 2400.;
    let beam = if (38. ..59.).contains(&t) {
        [200., 1.3 - 4. * (bridge * 3.14159).sin(), 0.]
    } else if t >= 102. {
        [200., 0., 0.]
    } else {
        OFF
    };
    put(g, "heart-bridge", beam);
    put(
        g,
        "heart-prism",
        if (38. ..51.).contains(&t) || (76. ..87.).contains(&t) {
            [201., 2.3 + 0.2 * (t * 2.).sin(), -2.]
        } else {
            OFF
        },
    );
    put(
        g,
        "heart-fire",
        if (90. ..99.).contains(&t) {
            [
                200.,
                1.6,
                if done < 2 {
                    -4.
                } else {
                    -4. + (t - 94.).max(0.) * 3.
                },
            ]
        } else {
            OFF
        },
    );
    put(
        g,
        "heart-clamp",
        if (76. ..86.).contains(&t) && done == 0 {
            [200., 2.3, 0.]
        } else {
            OFF
        },
    );
    put(
        g,
        "heart-barrier",
        if (89. ..96.).contains(&t) && done == 1 {
            [200., 1.7, 0.]
        } else {
            OFF
        },
    );
    put(
        g,
        "heart-glow",
        if t > 109. {
            [200., 1.3, 0.]
        } else if g.get("heart.cast") > 0 {
            [200.7, 1., spread - 1.]
        } else {
            [200.75, 1.25 + 0.15 * (t * 4.).sin(), -spread]
        },
    );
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
                let u = (g.get("heart.approach") + g.held("city_up") as i32 - back as i32)
                    .clamp(-36, 120);
                g.set("heart.approach", u);
                let extra = (g.get("heart.extra") + back as i32).min(30);
                g.set("heart.extra", extra);
                put(
                    g,
                    "heart-reflection",
                    [0., 16., -69.21 + extra as f32 / 50.],
                );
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
                g.set("heart.cut", 0);
            }
            stairs(g, p)
        }
        3 => wheels(g),
        4 => {
            put(g, "heart-camera", [0., 17.6, -65.5]);
            put(g, "heart-reflection", [0., 16., -69.21]);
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
