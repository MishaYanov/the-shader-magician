//! Mirror Lake. Probe contacts report camera aim, not body facing.
//! A single projectile slot keeps the pair staggered and prevents duplicates.
use crate::{
    hands, inventory,
    lake_route::{ECHOES, aim, obstructed},
    motor::{self, Motion},
    paint_fx,
};
use engine_script_sdk::Game;
const PARK: [f32; 3] = [0., -120., 0.];
const SPAWN: [f32; 3] = [-8., 2.17, 0.];
const POTIONS: [(&str, f32, f32, usize); 3] = [
    ("lake-health", -5.4, -2., 0),
    ("lake-mana", -5., 2., 1),
    ("lake-health-2", 11., -8., 0),
];
const HITS: [&str; 3] = ["lake.h0", "lake.h1", "lake.h2"];
// One transient clock at 60 Hz. Positive ticks arm the catch, negative ticks
// show its afterglow. Neither timer affects whether the mirror protects.
const GUARD_TICKS: i32 = 12;
const RIPPLE_TICKS: i32 = 24;
fn set(g: &mut Game<'_>, k: &str, v: i32) {
    if g.get(k) != v {
        g.set(k, v)
    }
}
fn tick(g: &mut Game<'_>, k: &str) {
    if g.get(k) > 0 {
        g.set(k, g.get(k) - 1)
    }
}
fn checkpoint(g: &mut Game<'_>) {
    inventory::commit(g);
    g.save();
}
pub fn holding(g: &Game<'_>) -> bool {
    g.scene() == crate::LAKE
        && g.get("specula_unlocked") == 1
        && g.get("specula.equipped") == 1
        && hands::defending(g)
}
fn spans(g: &mut Game<'_>, stage: i32) {
    for i in 1..=3 {
        g.position(
            &format!("lake-span-{i}"),
            if stage >= i { [0.; 3] } else { PARK },
        );
    }
    set(g, "lake.bells", stage);
}
fn stop(g: &mut Game<'_>) {
    for k in [
        "lake.bolt",
        "lake.wind",
        "lake.sender",
        "lake.cooldown",
        "lake.guard",
    ] {
        set(g, k, 0)
    }
}
fn reset(g: &mut Game<'_>) {
    stop(g);
    for k in [
        "lake.echo",
        "lake.turn",
        "lake.chime",
        "lake.lock",
        "lake.aim",
        "lake.reset",
        "lake.flash",
        "lake.mirror",
    ]
    .into_iter()
    .chain(HITS)
    {
        set(g, k, 0)
    }
    spans(g, if g.get("lake.solved") == 1 { 3 } else { 0 });
}
fn arrive(g: &mut Game<'_>) {
    for k in [
        "forest.active",
        "mountain.active",
        "chapel.active",
        "caverns.active",
        "mountain.attack",
        "forest.defend",
        "ward.age",
        "ward.hint",
        "motor.x",
        "motor.z",
        "motor.vy",
        "motor.jump",
        "motor.glide",
        "motor.stance",
        "audio.distance",
        "player.invuln",
        "player.regen",
        "fps.pose",
        "fps.left",
        "fps.page",
        "chroma.aim",
        "chroma.sample",
        "chroma.lift",
        "fx.shot",
        "fx.phase",
        "stream.active",
        "stream.hit",
        "stream.splash",
        "chapter.end",
        "atlas.target",
        "lumina.mode",
        "lumina.channel",
        "lumina.body",
        "lumina.bloom",
        "lumina.equipped",
        "lake.mask",
        "lake.offer",
    ] {
        set(g, k, 0)
    }
    inventory::clear_feedback(g);
    for k in [
        "chroma_unlocked",
        "textura_unlocked",
        "terra_unlocked",
        "lumina_unlocked",
        "velora.unlocked",
        "valley_solved",
        "forest.visited",
        "forest.solved",
        "mountain.visited",
        "mountain.solved",
        "chapel.visited",
        "chapel.solved",
        "caverns.visited",
        "caverns.solved",
        "lake.active",
        "lake.visited",
    ] {
        set(g, k, 1)
    }
    if g.get("player.hp") <= 0 {
        set(g, "player.hp", 100);
        set(g, "player.mana", 100);
    }
    if g.get("lake.solved") == 1 {
        set(g, "specula_unlocked", 1)
    }
    set(g, "specula.equipped", g.get("specula_unlocked"));
    if g.get("lake.float") == 1 {
        g.position("lake-float", PARK)
    }
    for (i, (id, _, _, _)) in POTIONS.into_iter().enumerate() {
        if g.get("lake.taken") & (1 << i) != 0 {
            g.position(id, PARK)
        }
    }
    reset(g);
    g.position("walker", SPAWN);
    checkpoint(g);
}
fn pickup(g: &mut Game<'_>, m: &Motion) {
    let [x, _, z] = m.eye;
    let ready = inventory::use_potions(g) && m.grounded;
    let offer = if !ready || m.sprinting {
        0
    } else if g.get("specula_unlocked") == 0 && (-2.4..=0.2).contains(&x) && z.abs() <= 1.2 {
        1
    } else if g.get("lake.float") == 0 && (x + 4.7).hypot(z + 1.9) < 1.95 {
        2
    } else {
        0
    };
    if offer != 0 && g.pressed("interact") {
        if offer == 1 {
            set(g, "specula_unlocked", 1);
            set(g, "specula.equipped", 1);
            set(g, "lumina.equipped", 0);
            // Before the first bell, the same transient clock animates
            // the offered page. A quick cast can interrupt it immediately.
            set(g, "lake.flash", 42);
        } else {
            set(g, "lake.float", 1);
            g.position("lake-float", PARK)
        }
        set(g, "lake.offer", 0);
        checkpoint(g);
    } else {
        set(g, "lake.offer", offer)
    }
    let mut near = 0;
    if ready {
        for (i, (id, px, pz, kind)) in POTIONS.into_iter().enumerate() {
            let dist = (x - px).hypot(z - pz);
            if g.get("lake.taken") & (1 << i) != 0 || dist > 1.35 {
                continue;
            }
            let stock = ["inventory.health", "inventory.mana"][kind];
            if dist <= 0.78 && g.get(stock) < 3 {
                set(g, stock, g.get(stock) + 1);
                set(g, "lake.taken", g.get("lake.taken") | (1 << i));
                set(g, "inventory.notice", kind as i32 + 1);
                set(g, "inventory.ticks", 60);
                g.position(id, PARK);
            } else {
                near = kind as i32 + if g.get(stock) >= 3 { 3 } else { 1 }
            }
            break;
        }
    }
    set(g, "inventory.near", near);
}
fn probe(g: &mut Game<'_>, z: f32) {
    g.position("lake-aim", [0., 0., if z < -17. { -17. } else { -17.0001 }]);
    let mut mask = g.get("lake.mask");
    for i in 0..9 {
        let k = format!("lake-target-{i}");
        if g.exited(&k, "lake-aim") {
            mask &= !(1 << i)
        }
        if g.entered(&k, "lake-aim") {
            mask |= 1 << i
        }
    }
    set(g, "lake.mask", mask);
}
fn bells(g: &mut Game<'_>, m: &Motion) {
    let [x, _, z] = m.eye;
    let stage = g.get("lake.bells");
    let mirror = holding(g) && !m.sprinting && !hands::reading(g);
    // A held button crossing the end of a sprint, a page turn or an equip
    // change cannot prime the window. A confirmed catch survives release.
    let guard = g.get("lake.guard");
    let next = if guard < 0 {
        guard + 1
    } else if !mirror || g.get("lake.echo") == 0 {
        0
    } else if g.pressed("defend") && g.get("lake.mirror") == 0 {
        GUARD_TICKS
    } else {
        (guard - 1).max(0)
    };
    set(g, "lake.guard", next);
    set(g, "lake.mirror", mirror as i32);
    let aimed =
        if stage < 3 && g.get("specula.equipped") == 1 && g.get("lake.mask") & (1 << stage) != 0 {
            aim(stage, x, z)
        } else {
            0
        };
    set(g, "lake.aim", aimed);
    let lock = if aimed == 1 && mirror && m.grounded {
        g.get("lake.lock") + 1
    } else {
        0
    };
    if lock < 10 {
        set(g, "lake.lock", lock);
        return;
    }
    set(g, "lake.lock", 0);
    set(g, "lake.aim", 0);
    set(g, "lake.flash", 45);
    spans(g, stage + 1);
    stop(g);
    set(
        g,
        "lake.echo",
        match stage {
            0 => 1,
            1 => 6,
            _ => 0,
        },
    );
    if stage == 2 {
        set(g, "lake.solved", 1);
        checkpoint(g);
    }
}
pub fn target(g: &Game<'_>) -> Option<usize> {
    let [x, _, z] = g.local_position("walker")?;
    (0..3).find(|&i| {
        g.get("lake.echo") & (1 << i) != 0
            && g.get("lake.mask") & (8 << i) != 0
            && !obstructed(x, z, ECHOES[i][0], ECHOES[i][2])
    })
}
const POS: [&str; 3] = ["lake.bx", "lake.by", "lake.bz"];
const VEL: [&str; 3] = ["lake.dx", "lake.dy", "lake.dz"];
fn publish(g: &mut Game<'_>, keys: [&str; 3], p: [f32; 3]) {
    for i in 0..3 {
        set(g, keys[i], (1000. * p[i]).round() as i32)
    }
}
fn read(g: &Game<'_>, keys: [&str; 3]) -> [f32; 3] {
    keys.map(|k| g.get(k) as f32 / 1000.)
}
fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}
fn fire(g: &mut Game<'_>, mode: i32, start: [f32; 3], end: [f32; 3]) {
    let d = distance(start, end).max(0.001);
    publish(g, POS, start);
    publish(
        g,
        VEL,
        std::array::from_fn(|i| (end[i] - start[i]) * 6. / d),
    );
    set(g, "lake.bolt", mode);
    set(g, "lake.life", 145);
}
fn disperse(g: &mut Game<'_>, i: usize) {
    set(g, "lake.echo", g.get("lake.echo") & !(1 << i));
    if g.get("lake.sender") == i as i32 + 1 {
        set(g, "lake.wind", 0);
        set(g, "lake.bolt", 0)
    }
}
fn projectile(g: &mut Game<'_>, m: &Motion, i: usize) {
    let p = read(g, POS);
    let v = read(g, VEL);
    let q = std::array::from_fn(|k| p[k] + v[k] * g.step_seconds());
    tick(g, "lake.life");
    if g.get("lake.life") == 0 || obstructed(p[0], p[2], q[0], q[2]) || q[1] < 0. {
        set(g, "lake.bolt", 0);
        return;
    }
    publish(g, POS, q);
    match g.get("lake.bolt") {
        2 if distance(q, ECHOES[i]) < 0.2 => disperse(g, i),
        1 if distance(q, m.eye) < 0.55 => {
            let aligned = g.get("lake.mask") & (8 << i) != 0;
            let frontal = aligned || g.get("lake.mask") & (64 << i) != 0;
            let mana = g.get("player.mana");
            let mode =
                crate::lake_route::reflection(frontal && g.get("lake.mirror") == 1, mana, aligned);
            if mode != 0 {
                set(g, "player.mana", mana - 10);
                set(g, "player.regen", -60);
                if g.get("lake.guard") > 0 {
                    set(g, "lake.guard", -RIPPLE_TICKS);
                }
                let goal = if mode == 2 {
                    ECHOES[i]
                } else {
                    [q[0] - v[0], q[1] + 3., q[2] - v[2]]
                };
                fire(g, mode, q, goal);
            } else {
                set(g, "lake.bolt", 0);
                if g.get("player.invuln") == 0 {
                    set(g, "player.hp", (g.get("player.hp") - 15).max(0));
                    set(g, "player.invuln", 45);
                }
            }
        }
        _ => {}
    }
}
fn encounter(g: &mut Game<'_>, m: &Motion) {
    let [x, _, z] = m.eye;
    let mask = g.get("lake.echo");
    if mask == 0 {
        return;
    }
    if g.get("stream.hit") == 1 && g.get("stream.clock") % 6 == 0 {
        if let Some(i) = target(g) {
            let n = g.get(HITS[i]) + 1;
            set(g, HITS[i], n);
            if n >= 30 {
                disperse(g, i);
                return;
            }
        }
    }
    let danger = match g.get("lake.bells") {
        1 => (0.7..8.7).contains(&x),
        2 => (17.75..25.45).contains(&x),
        _ => false,
    };
    if !danger {
        stop(g);
        return;
    }
    tick(g, "lake.cooldown");
    let sender = (g.get("lake.sender") - 1).max(0) as usize;
    if g.get("lake.bolt") != 0 {
        projectile(g, m, sender);
        return;
    }
    if g.get("lake.wind") > 0 {
        tick(g, "lake.wind");
        if g.get("lake.wind") == 0 {
            fire(g, 1, ECHOES[sender], m.eye);
            set(g, "lake.cooldown", 138);
        }
    } else if g.get("lake.cooldown") == 0 {
        if let Some(i) = crate::lake_route::shooter(mask, g.get("lake.turn"), x, z) {
            set(g, "lake.turn", (i == 1) as i32);
            set(g, "lake.sender", i as i32 + 1);
            set(g, "lake.wind", 72);
        }
    }
}
pub fn step(g: &mut Game<'_>) -> Result<(), String> {
    let probe_z = g.local_position("lake-aim").ok_or("Missing lake probe")?[2];
    if probe_z > -16.995 {
        arrive(g)
    }
    probe(g, probe_z);
    if g.get("lake.reset") != 0 {
        reset(g);
        return Ok(());
    }
    tick(g, "lake.flash");
    tick(g, "player.invuln");
    let m = motor::update(g)?;
    if m.eye[1] < 1.0 || g.get("player.hp") <= 0 {
        // Remove support only after the walker has landed on the next frame.
        g.position("walker", SPAWN);
        set(g, "lake.reset", 1);
        set(g, "motor.vy", 0);
        set(g, "motor.jump", 0);
        set(g, "motor.glide", 0);
        set(g, "motor.stance", 0);
        stop(g);
        if g.get("player.hp") <= 0 {
            set(g, "player.hp", 100);
            set(g, "player.mana", 100);
        }
        return Ok(());
    }
    hands::equip(g);
    pickup(g, &m);
    hands::update(g, &m);
    paint_fx::update(g);
    bells(g, &m);
    set(
        g,
        "lake.chime",
        (g.get("lake.bells") == 2 && m.eye[0] >= 25.5) as i32,
    );
    encounter(g, &m);
    if g.get("player.mana") < 100 && g.get("stream.active") == 0 {
        let t = g.get("player.regen") + 1;
        if t >= 13 {
            set(g, "player.mana", g.get("player.mana") + 1);
            set(g, "player.regen", 0)
        } else {
            set(g, "player.regen", t)
        }
    }
    if g.get("lake.solved") == 1 && m.eye[0] >= 34.7 && (m.eye[2] + 3.5).abs() < 1.7 {
        if !crate::chapters::CITY {
            set(g, "chapter.end", 1);
        } else if g.get("player.hp") > 0 && !hands::reading(g) {
            inventory::commit(g);
            set(g, "lake.active", 0);
            set(g, "lake.mirror", 0);
            set(g, "specula.equipped", 0);
            g.travel(crate::CITY);
        }
    }
    Ok(())
}
