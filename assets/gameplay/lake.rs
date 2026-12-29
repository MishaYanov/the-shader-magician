//! Mirror Lake. Probe contacts report camera aim, not body facing.
//! A single projectile slot keeps the pair staggered and prevents duplicates.
use crate::{
    hands, inventory,
    lake_route::{self, Intent, aim, caster, obstructed},
    motor::{self, Motion},
    paint_fx,
};
use engine_script_sdk::{Game, behavior::Sphere};
const PARK: [f32; 3] = [0., -120., 0.];
const SPAWN: [f32; 3] = [-8., 2.17, 0.];
const POTIONS: [(&str, f32, f32, usize); 3] = [
    ("lake-health", -5.4, -2., 0),
    ("lake-mana", -5., 2., 1),
    ("lake-health-2", 11., -8., 0),
];
const HITS: [&str; 3] = ["lake.h0", "lake.h1", "lake.h2"];
// One transient clock at 60 Hz. Positive ticks arm the catch, negative ticks
// show its afterglow. An active catch prevents the twins from making a quick follow-up.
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
    set(g, "lake.shards", 0);
    set(g, "lake.broken", 0);
    set(g, "lake.bells", stage);
}
fn stagger(g: &Game<'_>, slot: usize) -> i32 {
    if g.get("lake.sender") == slot as i32 + 1 { g.get("lake.stun") } else { 0 }
}

fn center(g: &Game<'_>, slot: usize) -> [f32; 3] {
    caster(slot, g.get(lake_route::TRACK[slot]), stagger(g, slot))
}

fn sees(g: &Game<'_>, slot: usize, eye: [f32; 3], tracking: bool) -> bool {
    // A small range margin keeps a running caster from dropping the warning
    // at the boundary. Stone cover still breaks sight immediately.
    let sight = Sphere {
        center: center(g, slot),
        radius: if tracking { 9.25 } else { 9. },
    };
    let [sx, _, sz] = sight.center;
    sight.contains(eye) && !obstructed(sx, sz, eye[0], eye[2])
}

fn shooter(g: &Game<'_>, mask: i32, eye: [f32; 3]) -> Option<usize> {
    let order = if g.get("lake.turn") == 1 { [0, 2, 1] } else { [0, 1, 2] };
    order
        .into_iter()
        .find(|&slot| mask & (1 << slot) != 0 && sees(g, slot, eye, false))
}

fn place(g: &mut Game<'_>, slot: usize, step: i32) {
    let old = g.get(lake_route::TRACK[slot]);
    // Ease only the gait and facing. The probes always move to the
    // exact simulated position, including on a sudden interruption.
    let speed = g.get(lake_route::SPEED[slot]);
    set(g, lake_route::SPEED[slot], speed + (step - old - speed).clamp(-10, 10));
    set(g, lake_route::TRACK[slot], step);
    let p = center(g, slot);
    g.position(&format!("lake-target-{}", 3 + slot), p);
    g.position(&format!("lake-target-{}", 6 + slot), p);
}

// The other twin runs past the caster and flanks the crossing during
// flight. Its own windup brings it back out to fire across the causeway.
// The shooter never evades a reflected bolt by moving after commitment.
fn run_banks(g: &mut Game<'_>, mask: i32, sender: usize) {
    let wind = g.get("lake.wind");
    for slot in 1..=2 {
        if mask & (1 << slot) == 0 { continue; }
        let old = g.get(lake_route::TRACK[slot]);
        let next = if slot == sender {
            if wind > 20 {
                // With both twins alive the second shoots across the
                // bridge. A stolen charge or a lone survivor stays wide.
                let station = if slot == 1 {
                    3300
                } else if mask == 6 && g.get("lake.relay") == 0 {
                    5650
                } else {
                    3000
                };
                old + (station - old).clamp(-100, 100)
            } else {
                old
            }
        } else if g.get("lake.sender") != 0 {
            (old + 58).min(6800)
        } else {
            old
        };
        if next != old || g.get(lake_route::SPEED[slot]) != 0 || stagger(g, slot) > 0 {
            place(g, slot, next);
        }
    }
}

fn stop(g: &mut Game<'_>) {
    let fallen = g.get("lake.stun") > 0;
    set(g, "lake.stun", 0);
    for slot in 0..3 {
        if fallen || g.get(lake_route::TRACK[slot]) != 0 {
            place(g, slot, 0);
        }
        set(g, lake_route::SPEED[slot], 0);
    }
    for k in [
        "lake.bolt",
        "lake.wind",
        "lake.sender",
        "lake.relay",
        "lake.cooldown",
        "lake.guard",
        "lake.life",
    ].into_iter().chain(POS).chain(VEL) {
        set(g, k, 0)
    }
}
fn reset(g: &mut Game<'_>) {
    stop(g);
    if g.get("lake.intro") != 0 {
        show_hands(g, true);
    }
    // A fall rebuilds the crossings but never replays the first encounter.
    for k in [
        "lake.intro",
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
            aim(stage, m.eye)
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
    set(g, "lake.flash", lake_route::CHIME);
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
    if stage == 1 {
        // The new starting positions are already targetable from the
        // quiet island, before either twin has begun its first run.
        place(g, 1, 0);
        place(g, 2, 0);
    }
    if stage == 2 {
        set(g, "lake.solved", 1);
        checkpoint(g);
    }
}
// Until the walker reaches the first stone, the teacher is just a reflection.
// Jumping over the trigger or aiming from the pier cannot start combat early.
fn active_echoes(g: &Game<'_>) -> i32 {
    if g.get("lake.bells") == 1 && (g.get("lake.witnessed") == 0 || g.get("lake.intro") > 0) {
        0
    } else {
        g.get("lake.echo")
    }
}
pub fn target(g: &Game<'_>) -> Option<usize> {
    let [x, _, z] = g.local_position("walker")?;
    let mask = active_echoes(g);
    (0..3).find(|&i| {
        let [sx, _, sz] = center(g, i);
        mask & (1 << i) != 0
            && g.get("lake.mask") & (8 << i) != 0
            && !obstructed(x, z, sx, sz)
    })
}

pub(crate) fn target_center(g: &Game<'_>) -> Option<[f32; 3]> {
    target(g).map(|slot| center(g, slot))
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
    set(g, "lake.broken", i as i32 + 1);
    set(g, "lake.shards", lake_route::SHARDS);
    if g.get("lake.sender") == i as i32 + 1 {
        set(g, "lake.wind", 0);
        set(g, "lake.relay", 0);
        set(g, "lake.bolt", 0)
    }
}
fn knock_down(g: &mut Game<'_>) {
    set(g, "lake.wind", 0);
    set(g, "lake.relay", 0);
    set(g, "lake.bolt", 0);
    set(g, "lake.life", 0);
    set(g, "lake.stun", lake_route::EXPOSED);
    set(g, "lake.cooldown", lake_route::EXPOSED + 18);
}

fn projectile(g: &mut Game<'_>, m: &Motion, i: usize) {
    let p = read(g, POS);
    let v = read(g, VEL);
    let q = std::array::from_fn(|k| p[k] + v[k] * g.step_seconds());
    tick(g, "lake.life");
    // Glancing catches send the projectile skyward. Release the shared slot
    // after its visible arc rather than waiting for it behind the player.
    let clear = g.get("lake.bolt") == 3 && g.get("lake.life") <= 103;
    if clear || g.get("lake.life") == 0 || lake_route::stone_hit(p, q).is_some() || q[1] < 0. {
        set(g, "lake.bolt", 0);
        return;
    }
    publish(g, POS, q);
    match g.get("lake.bolt") {
        2 if distance(q, center(g, i)) < 0.2 => disperse(g, i),
        1 if distance(q, m.eye) < lake_route::CONTACT => {
            let aligned = g.get("lake.mask") & (8 << i) != 0;
            let frontal = aligned || g.get("lake.mask") & (64 << i) != 0;
            let mana = g.get("player.mana");
            let mode =
                crate::lake_route::reflection(frontal && g.get("lake.mirror") == 1, mana, aligned);
            if mode != 0 {
                set(g, "player.mana", mana - lake_route::CATCH_COST);
                set(g, "player.regen", -60);
                if g.get("lake.guard") > 0 {
                    set(g, "lake.guard", -RIPPLE_TICKS);
                } else if mode == 3 && g.get("lake.echo") == 6 {
                    // A passive, off-axis block invites the other twin to
                    // answer as soon as this bolt clears. The full windup
                    // still plays. A timed parry buys the normal recovery.
                    set(g, "lake.cooldown", 0);
                }
                let goal = if mode == 2 {
                    center(g, i)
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
        // A close sidestep lets the spent shot pull its caster down.
        // Count only the instant it passes, never a distant miss.
        1 if i > 0 && g.get("lake.mirror") == 0 && distance(q, m.eye) < 2.25 => {
            let along = |a: [f32; 3]| (0..3).map(|k| (m.eye[k] - a[k]) * v[k]).sum::<f32>();
            if along(p) > 0. && along(q) <= 0. {
                knock_down(g);
            }
        }
        _ => {}
    }
}
fn observe(g: &mut Game<'_>, i: usize, eye: [f32; 3]) {
    // The single projectile slot is free until release. Its position and
    // velocity store the observed walker, then the committed aim point.
    publish(g, POS, eye);
    publish(g, VEL, [0.; 3]);
    set(g, "lake.life", 0);
    set(g, "lake.sender", i as i32 + 1);
    set(g, "lake.wind", lake_route::WIND);
}

fn wind_up(g: &mut Game<'_>, i: usize, eye: [f32; 3]) {
    let remaining = g.get("lake.wind");
    let [x, _, z] = eye;
    if lake_route::intent(i, remaining) != Intent::Commit {
        if !sees(g, i, eye, true) {
            // Breaking sight during acquisition forces a fresh warning.
            set(g, "lake.sender", 0);
            set(g, "lake.wind", 0);
            set(g, "lake.relay", 0);
            set(g, "lake.cooldown", 24);
            return;
        }
        // A raised mirror gives away the first hand. Its twin steals the
        // charge, buying the player a full second to turn or walk clear.
        // The lone teacher never feints, and a relay cannot pass it back.
        if i > 0 && remaining == 42 && g.get("lake.relay") == 0
            && g.get("lake.mirror") == 1 && g.get("lake.mask") & (8 << i) != 0
        {
            let partner = 3 - i;
            if g.get("lake.echo") & (1 << partner) != 0 && sees(g, partner, eye, false) {
                set(g, "lake.sender", partner as i32 + 1);
                set(g, "lake.wind", 60);
                set(g, "lake.relay", 60);
                publish(g, POS, eye);
                publish(g, VEL, [0.; 3]);
                return;
            }
        }
        // Plant both feet at the flash. A moving return target would break
        // an accurate catch, so the pair holds formation through impact.
        if i == 0 {
            let step = lake_route::footwork(x, z, g.get("lake.step"), remaining);
            place(g, 0, step);
        }
        let old = read(g, POS);
        let last = read(g, VEL);
        let stride = std::array::from_fn(|axis| {
            let sample = (eye[axis] - old[axis]) / g.step_seconds();
            0.72 * last[axis] + 0.28 * sample.clamp(-6., 6.)
        });
        let aim = if lake_route::intent(i, remaining - 1) == Intent::Commit {
            let lead = lake_route::commitment(i, eye, stride);
            if sees(g, i, lead, true) { lead } else { eye }
        } else {
            eye
        };
        publish(g, POS, aim);
        publish(g, VEL, stride);
    }
    tick(g, "lake.relay");
    tick(g, "lake.wind");
    if remaining == 1 {
        let aim = read(g, POS);
        fire(g, 1, center(g, i), aim);
        // A feint or broken sightline doesn't consume the partner's turn.
        set(g, "lake.turn", (i == 1) as i32);
        set(g, "lake.cooldown", lake_route::RECOVERY);
    }
}

fn encounter(g: &mut Game<'_>, m: &Motion) {
    let [x, _, z] = m.eye;
    let mask = active_echoes(g);
    if mask == 0 {
        return;
    }
    if g.get("stream.hit") == 1 && g.get("stream.clock") % 6 == 0 {
        if let Some(i) = target(g) {
            let n = g.get(HITS[i]) + if stagger(g, i) > 0 { 3 } else { 1 };
            set(g, HITS[i], n);
            if n >= 30 {
                disperse(g, i);
                return;
            }
            // Each third of the shell can crack once under sustained paint.
            // Interrupt the watching attacker only, never a committed shot.
            let wind = g.get("lake.wind");
            if n % 10 == (if i == 0 { 5 } else { 3 }) && wind > 0 && g.get("lake.sender") == i as i32 + 1
                && lake_route::intent(i, wind) != Intent::Commit
                && lake_route::exposed(g.get("lake.bells"), x, z)
            {
                if i > 0 {
                    knock_down(g);
                    set(g, "lake.turn", (i == 1) as i32);
                } else {
                    set(g, "lake.wind", 0);
                    set(g, "lake.relay", 0);
                    set(g, "lake.cooldown", lake_route::STAGGER);
                }
                return;
            }
        }
    }
    if !lake_route::exposed(g.get("lake.bells"), x, z) {
        stop(g);
        return;
    }
    tick(g, "lake.cooldown");
    let sender = (g.get("lake.sender") - 1).max(0) as usize;
    if mask == 1 && g.get("lake.wind") <= 12 {
        set(g, lake_route::SPEED[0], 0);
    }
    if mask & 6 != 0 {
        let rises = g.get("lake.stun") == 1;
        tick(g, "lake.stun");
        run_banks(g, mask, sender);
        if rises && sender > 0 {
            place(g, sender, g.get(lake_route::TRACK[sender]));
        }
    }
    if g.get("lake.bolt") != 0 {
        projectile(g, m, sender);
        return;
    }
    if g.get("lake.wind") > 0 {
        wind_up(g, sender, m.eye);
    } else if g.get("lake.cooldown") == 0 {
        if let Some(i) = shooter(g, mask, m.eye) {
            observe(g, i, m.eye);
        }
    }
}

fn show_hands(g: &mut Game<'_>, visible: bool) {
    g.visible(hands::HANDS, visible);
    g.visible("chroma-marker", visible);
}

fn begin_reveal(g: &mut Game<'_>, m: &Motion) -> bool {
    if g.get("lake.witnessed") != 0 || g.get("lake.bells") != 1
        || !lake_route::exposed(1, m.eye[0], m.eye[2]) || !m.grounded
        || hands::reading(g) || g.pressed("journal")
    {
        return false;
    }
    set(g, "lake.witnessed", 1);
    if g.held("reduce_motion") {
        return false;
    }
    stop(g);
    crate::stream::stop(g);
    if g.get("lumina.mode") != 0 {
        g.light("lumina-light", false, 4., [1., 0.84, 0.47]);
    }
    for k in [
        "lake.offer", "lake.mirror", "lake.aim", "lake.lock", "motor.jump", "motor.glide",
        "forest.defend", "ward.age", "ward.hint", "lumina.mode", "lumina.channel",
        "lumina.bloom", "fx.shot",
    ] {
        set(g, k, 0);
    }
    paint_fx::update(g);
    inventory::clear_feedback(g);
    show_hands(g, false);
    set(g, "lake.intro", lake_route::INTRO);
    true
}

// The walker stays on the exact triggering footprint. Only the native shot
// moves the view. The last tick starts the normal warning without taking a
// second step. Specula resumes its held defense without synthesizing a press
// for the timed catch. Other casts still need to be released after the shot.
fn reveal(g: &mut Game<'_>) -> Result<(), String> {
    if g.get("lake.intro") > 1 && !g.pressed("skip_intro") && !g.held("reduce_motion") {
        tick(g, "lake.intro");
        return Ok(());
    }
    let [sx, _, sz] = g.local_position("stride").ok_or("Missing stride controller")?;
    let eye = g.local_position("walker").ok_or("Missing walker")?;
    // The isolated native intent plane keeps moving during the shot. Consume
    // its current sample in the motor's 0.1 mm units before relinquishing it.
    set(g, "motor.x", (sx * 10000.).round() as i32);
    set(g, "motor.z", (sz * 10000.).round() as i32);
    let resume = g.get("specula.equipped") == 1 && g.get("specula_unlocked") == 1;
    set(g, "ward.rearm", (g.held("defend") && !resume) as i32);
    set(g, "lake.mirror", holding(g) as i32);
    set(g, "lake.intro", 0);
    show_hands(g, true);
    if let Some(i) = shooter(g, active_echoes(g), eye) {
        observe(g, i, eye);
    }
    Ok(())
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
    if g.get("lake.intro") > 0 {
        return reveal(g);
    }
    tick(g, "lake.shards");
    if g.get("lake.shards") == 0 {
        set(g, "lake.broken", 0);
    }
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
    if begin_reveal(g, &m) {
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
        (g.get("lake.bells") == 2 && lake_route::across_seam(m.eye[0], m.eye[2])) as i32,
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
