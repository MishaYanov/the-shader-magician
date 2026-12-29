//! Overhead market. Runtime positions are millimetres in checkpoint-free visit state.
#[path = "city_afterimages.rs"]
mod afterimages;
#[path = "city_rules.rs"]
mod rules;
use crate::{inventory, movement_audio};
use engine_script_sdk::behavior::{Awareness, Blueprint, Intent, Sphere};
use engine_script_sdk::Game;
use rules::*;
const HOME: Point = [0., 17.];
const SIGN: Point = WORKS[6];
// The bull hears further than it sees. Sight is broad at the shoulders,
// with a blind spot behind the horns outside the immediate trampling radius.
const BULL: Blueprint = Blueprint {
    awareness: 7.,
    chase: 10.,
    near: 2.35,
    view_cos: -0.18,
    memory: 54,
};
const CAST_HEARING: f32 = 24.;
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
fn read(g: &Game<'_>, k: &str) -> Point {
    [
        g.get(&format!("city.{k}x")) as f32 / 1000.,
        g.get(&format!("city.{k}z")) as f32 / 1000.,
    ]
}
fn write(g: &mut Game<'_>, k: &str, p: Point) {
    for (s, v) in ["x", "z"].into_iter().zip(p) {
        set(g, &format!("city.{k}{s}"), (v * 1000.).round() as i32)
    }
}
fn place(g: &mut Game<'_>, key: &str, p: Point, y: f32, on: bool) {
    let pos = if on { [p[0], y, p[1]] } else { [0., -120., 0.] };
    if g.local_position(key) != Some(pos) {
        g.position(key, pos)
    }
}
fn save(g: &mut Game<'_>) {
    inventory::commit(g);
    g.save()
}
pub fn init(g: &mut Game<'_>) -> Result<(), String> {
    g.position("walker", [0., -120., 0.]);
    Ok(())
}
fn reset(g: &mut Game<'_>) {
    afterimages::clear_path(g);
    for k in [
        "imprint", "snare", "side", "dodge", "paw", "press", "footwork",
        "hover", "cast_hint", "cast_until", "target", "pending", "fiery", "old", "new", "cast", "fail", "bull", "redirect", "delay",
        "gait", "turn", "search", "scent", "trailx", "trailz", "tracking", "lost", "bellows", "ring", "evicted", "change", "dial",
        "path", "tick", "jump", "echo", "wind", "cool", "bolt", "cover", "flash", "ward", "defense",
        "burn", "heal", "offer", "flight", "hit0", "hit1", "vx", "vz", "buffer",
    ] {
        set(g, &format!("city.{k}"), 0)
    }
    for k in [
        "player.invuln",
        "fps.pose",
        "fps.page",
        "audio.distance",
        "hud.release",
        "chapter.end",
        "mountain.attack",
        "lumina.equipped",
    ] {
        set(g, k, 0)
    }
    set(g, "ignis.equipped", g.get("ignis_unlocked"));
    set(g, "specula.equipped", 1);
    write(g, "", HOME);
    write(g, "b", [-10., 0.]);
    write(g, "dir", [0., -1.]);
    if g.get("city.solved") == 1 {
        set(g, "city.old", 4);
        set(g, "city.new", 6);
        set(g, "chapter.end", (!crate::chapters::HEART) as i32)
    }
}
fn arrive(g: &mut Game<'_>) {
    for k in [
        "forest.active",
        "mountain.active",
        "chapel.active",
        "caverns.active",
        "lake.active",
        "atlas.target",
        "stream.active",
        "forest.defend",
    ] {
        set(g, k, 0)
    }
    for k in [
        "city.active",
        "city.visited",
        "lake.visited",
        "lake.solved",
        "specula_unlocked",
        "forest.visited",
        "forest.solved",
        "valley_solved",
        "mountain.visited",
        "mountain.solved",
        "chapel.visited",
        "chapel.solved",
        "caverns.visited",
        "caverns.solved",
        "velora.unlocked",
        "chroma_unlocked",
        "textura_unlocked",
        "terra_unlocked",
        "lumina_unlocked",
    ] {
        set(g, k, 1)
    }
    if g.get("city.solved") == 1 {
        set(g, "ignis_unlocked", 1)
    }
    if g.get("player.hp") <= 0 {
        set(g, "player.hp", 100);
        set(g, "player.mana", 100)
    }
    inventory::clear_feedback(g);
    reset(g);
    save(g)
}
fn interact(g: &mut Game<'_>, p: Point, ready: bool) -> bool {
    let mut offer = 0;
    for (i, (key, q)) in [
        ("city-ignis", [0., 15.33]),
        ("city-book", [-1.02, 15.12]),
        ("city-health", [-6.6, 10.16]),
        ("city-mana", [6.6, 10.16]),
    ]
    .into_iter()
    .enumerate()
    {
        let taken = match i {
            0 => g.get("ignis_unlocked") == 1,
            1 => g.get("city.book") == 1,
            _ => g.get("city.taken") & (1 << (i - 2)) != 0,
        };
        place(g, key, q, 0., !taken);
        if !taken && ready && offer == 0 && dist(p, q) < 2.1 {
            offer = i as i32 + 1
        }
    }
    if offer == 0 && ready && crate::chapters::LAKE && p[1] > 17.35 && p[0].abs() < 2. {
        offer = 5
    }
    if ready && crate::chapters::HEART && g.get("city.solved")==1 && dist(p,SIGN)<5. {
        offer=6;
        if g.pressed("interact") {
            crate::passage::leave_city(g);
            g.travel(crate::HEART);
            return true;
        }
    }
    set(g, "city.offer", offer);
    if offer != 0 && g.pressed("interact") {
        match offer {
            1 => {
                set(g, "ignis_unlocked", 1);
                set(g, "ignis.equipped", 1);
                set(g, "mountain.attack", 0)
            }
            2 => set(g, "city.book", 1),
            5 => {
                crate::passage::leave_city(g);
                g.travel(crate::LAKE);
                return true;
            }
            _ => {
                let k = if offer == 3 {
                    "inventory.health"
                } else {
                    "inventory.mana"
                };
                if g.get(k) >= 3 {
                    return false;
                }
                set(g, k, g.get(k) + 1);
                set(g, "city.taken", g.get("city.taken") | (1 << (offer - 3)));
                set(g, "inventory.notice", offer - 2);
                set(g, "inventory.ticks", 60)
            }
        }
        save(g)
    }
    false
}
fn advance(g: &mut Game<'_>, locked: bool) -> (Point, bool, f32) {
    let start = read(g, "");
    let running = !locked && g.held("sprint");
    let axis = if locked {
        [0, 0]
    } else {
        [
            g.held("page_right") as i32 - g.held("page_left") as i32,
            g.held("city_down") as i32 - g.held("city_up") as i32,
        ]
    };
    let mut motion = Motion {
        velocity: if locked { [0.; 2] } else { read(g, "v") },
        jump: g.get("city.jump"),
        buffered: !locked && g.get("city.buffer") != 0,
    };
    let p = motion.step(
        start,
        axis,
        running,
        !locked && g.pressed("jump"),
        g.get("city.cover"),
        g.step_seconds(),
    );
    let j = motion.jump;
    write(g, "v", motion.velocity);
    set(g, "city.jump", j);
    set(g, "city.buffer", motion.buffered as i32);
    let h = 1.45 * (std::f32::consts::PI * j as f32 / JUMP_TICKS as f32).sin().max(0.);
    let hover = running && j == 0 && p != start;
    set(g, "city.hover", hover as i32);
    movement_audio::update(
        g,
        dist(start, p),
        j == 0 && !hover,
        j == 1,
        running,
        movement_audio::Surface::Pavement,
    );
    write(g, "", p);
    (p, running, h)
}
fn face(g: &mut Game<'_>, a: Point, b: Point) {
    let d = dist(a, b).max(0.001);
    write(g, "dir", [(b[0] - a[0]) / d, (b[1] - a[1]) / d])
}
// A search is non-damaging. Only its last sight or sound is retained.
// A sign diversion gets priority until the bull has reached a clear run-up.
fn follow(g: &mut Game<'_>, b: Point, goal: Point, ring: bool) {
    let cover = g.get("city.cover");
    let path = if charge_lane(b, goal, cover) {
        -1
    } else if let Some(i) = investigate(b, goal, cover) {
        i as i32
    } else {
        return;
    };
    write(g, "goal", goal);
    set(g, "city.path", path);
    set(g, "city.search", if ring { 540 } else { 300 });
    set(g, "city.redirect", ring as i32);
    set(g, "city.bull", 0);
}

fn alert(g: &mut Game<'_>, goal: Point, ring: bool) {
    let state = g.get("city.bull");
    let b = read(g, "b");
    if state == 3 {
        // A new noise during recovery can change the next search, never
        // the length of the recovery or the reward for ringing the sign.
        if g.get("city.bellows") == 0 && g.get("city.delay") <= RECOVERY - 36
            && (ring || dist(b, goal) < 5.)
        {
            write(g, "goal", goal);
            face(g, b, goal);
            if !ring {
                write(g, "trail", goal);
                set(g, "city.scent", RECOVERY + 24);
            }
        }
        return;
    }
    if state == 0 || state == 1 && ring && g.get("city.redirect") == 0 {
        if !ring && g.get("city.redirect") != 0 {
            return;
        }
        if state == 0 {
            set(g, "city.delay", 90);
        }
        if !charge_lane(b, goal, g.get("city.cover")) || (!ring && dist(b, goal) > 8.5) {
            follow(g, b, goal, ring);
            return;
        }
        set(g, "city.search", 0);
        set(g, "city.scent", 0);
        set(g, "city.bull", 1);
        set(g, "city.redirect", ring as i32);
        write(g, "goal", goal);
        face(g, b, goal);
    }
}
fn sense_bull(g: &mut Game<'_>, b: Point, p: Point, cast: bool) -> bool {
    let center = [b[0], 0., b[1]];
    let player = [p[0], 0., p[1]];
    let street = p[1] < 10.;
    let inside = street && (Sphere { center, radius: BULL.chase }).contains(player);
    let heard = cast && street && (Sphere { center, radius: CAST_HEARING }).contains(player);
    let mut awareness = Awareness {
        tracking: g.get("city.tracking") != 0,
        lost: g.get("city.lost").max(0) as u32,
    };
    // Use the body's actual pivot, not the next waypoint. The renderer
    // measures yaw from +X toward -Z and the SDK from +Z toward +X.
    let yaw = if g.get("city.tick") == 1 {
        let [x, z] = read(g, "dir");
        x.atan2(z)
    } else {
        std::f32::consts::FRAC_PI_2 + g.get("city.turn") as f32 * 0.001
    };
    let clear = inside && bull_lane(b, p, 0.1, g.get("city.cover"));
    let seen = BULL.visible(center, yaw, player, awareness.tracking, clear);
    let intent = BULL.decide(&mut awareness, seen, heard, false, inside);
    set(g, "city.tracking", awareness.tracking as i32);
    set(g, "city.lost", awareness.lost as i32);
    if heard {
        // A cast fixes its origin, including during a dodge. Never feed
        // a hidden player's subsequent movement back into the search.
        alert(g, p, false);
    }
    seen && intent == Intent::Pursue
}

fn bull(g: &mut Game<'_>, p: Point, cast: bool) -> bool {
    let mut b = read(g, "b");
    let visible = sense_bull(g, b, p, cast);
    let goal = read(g, "goal");
    let cover = g.get("city.cover");
    set(g, "city.paw", 0);
    // Track a visible sidestep without changing the announced line. After
    // recovery pursue only the last footprint, never the hidden player.
    if visible && g.get("city.bull") != 0 && g.get("city.redirect") == 0
        && g.get("city.bellows") == 0
    {
        write(g, "trail", p);
        set(g, "city.scent", RECOVERY + 24);
    }
    match g.get("city.bull") {
        0 => {
            let searching = g.get("city.search") > 0;
            let ring = searching && g.get("city.redirect") == 1;
            if !searching {
                set(g, "city.redirect", 0);
            }
            if visible && !ring && dist(b, p) <= 8.5 && charge_lane(b, p, cover) {
                let target = intercept(b, p, read(g, "v"), cover, g.get("city.dodge"));
                alert(g, target, false)
            } else if searching && (ring || dist(b, goal) <= 8.5) && charge_lane(b, goal, cover) {
                alert(g, goal, ring)
            } else {
                if visible && !ring && (!searching || dist(p, goal) > 1.4) {
                    follow(g, b, p, false);
                }
                let searching = g.get("city.search") > 0;
                let goal = read(g, "goal");
                let mut path = g.get("city.path");
                if !searching && path < 0 {
                    path = rejoin(b).unwrap_or(0) as i32;
                    set(g, "city.path", path);
                }
                let q = if path < 0 { goal } else { waypoint(path as usize) };
                let d = dist(b, q);
                let pace = if searching { 0.094 } else { 0.035 };
                let next = mix(b, q, (pace / d.max(0.001)).min(1.));
                if d <= 0.045 || !bull_lane(b, next, 0.65, cover) {
                    if searching {
                        let i = if charge_lane(b, goal, cover) {
                            Some(-1)
                        } else {
                            investigate(b, goal, cover).map(|i| i as i32)
                        };
                        if let Some(i) = i {
                            set(g, "city.path", i);
                        } else {
                            set(g, "city.search", 0);
                            set(g, "city.redirect", 0);
                        }
                    } else if d <= 0.045 && (path as usize) < PATROL.len() {
                        set(g, "city.path", (path + 1) % 4);
                    } else if let Some(home) = rejoin(b).or_else(|| investigate(b, PATROL[0], cover)) {
                        set(g, "city.path", home as i32);
                    }
                } else {
                    face(g, b, q);
                    b = next;
                }
            }
        }
        1 => {
            // At close range, take two steps down the announced line.
            // Leave a full brace and never steer toward a dodging player.
            let left = g.get("city.delay");
            let d = dist(b, goal);
            if (48..=78).contains(&left) && g.get("city.redirect") == 0
                && (2.45..6.).contains(&d)
            {
                let next = mix(b, goal, 0.055 / d);
                if bull_lane(b, next, 0.65, cover) {
                    b = next;
                    set(g, "city.paw", 1);
                }
            }
            if left == 0 {
                set(g, "city.bull", 2)
            }
        }
        2 => {
            let d = dist(b, goal);
            let next = mix(b, goal, (0.15 / d.max(0.001)).min(1.));
            let blocked = !bull_lane(b, next, 0.65, cover);
            if !blocked {
                b = next
            }
            if dist(p, b) < 1.18 && p[1] < 10. && bull_lane(b, p, 0., cover) {
                return true;
            }
            if blocked || d <= 0.15 {
                let diverted = g.get("city.redirect") != 0;
                let rest = rest_after_rush(diverted, blocked, b);
                let streak = if diverted || blocked {
                    0
                } else {
                    observed_dodge(b, read(g, "dir"), p, cover, g.get("city.dodge"))
                };
                set(g, "city.dodge", streak);
                if streak != 0 {
                    face(g, b, p);
                }
                set(g, "city.bull", 3);
                set(g, "city.delay", rest);
                if rest == BELLOWS {
                    set(g, "city.bellows", rest);
                }
                set(g, "city.redirect", 0)
            }
        }
        _ => {
            // Catching a bolt on the horns drives the bull back along
            // the lane it just crossed. This recoil cannot gore the mage.
            let snare = g.get("city.snare");
            if snare > 0 {
                let [x, z] = read(g, "dir");
                let speed = 0.0028 * snare as f32;
                let next = [b[0] - x * speed, b[1] - z * speed];
                if bull_lane(b, next, 0.65, cover) {
                    b = next;
                    set(g, "city.paw", -1);
                }
            }
            // Look around the obstacle once the shoulders stop recoiling.
            if g.get("city.delay") == RECOVERY - 36 && g.get("city.bellows") == 0
                && dist(b, goal) > 1. && !bull_lane(b, goal, 0.65, cover)
            {
                if let Some(flank) = investigate(b, goal, cover) {
                    face(g, b, waypoint(flank));
                }
            }
            if g.get("city.delay") == 0 {
                set(g, "city.bull", 0);
                let trail = read(g, "trail");
                if g.get("city.scent") > 0 && dist(b, trail) > 0.45 {
                    follow(g, b, trail, false);
                }
                if g.get("city.search") == 0 {
                    if let Some(home) = rejoin(b).or_else(|| investigate(b, PATROL[0], cover)) {
                        set(g, "city.path", home as i32);
                    }
                }
            }
        }
    }
    // Keep the exact collision heading for the chevrons. The body instead
    // pivots into that heading and plants its feet before the committed rush.
    let dir = read(g, "dir");
    let aim = -dir[1].atan2(dir[0]);
    let yaw = g.get("city.turn") as f32 * 0.001;
    let turn = (aim - yaw).sin().atan2((aim - yaw).cos());
    let pose = if g.get("city.tick") <= 1 || g.get("city.bull") == 2 {
        aim
    } else {
        yaw + turn.clamp(-0.21, 0.21)
    };
    set(g, "city.turn", (pose.sin().atan2(pose.cos()) * 1000.).round() as i32);
    let distance = (dist(read(g, "b"), b) * 1000.).round() as i32;
    set(g, "city.gait", (g.get("city.gait") + distance) % 120000);
    write(g, "b", b);
    false
}

fn damage(g: &mut Game<'_>, amount: i32) {
    if g.get("player.invuln") == 0 {
        set(g, "player.hp", (g.get("player.hp") - amount).max(0));
        set(g, "player.invuln", 48);
        set(g, "city.heal", 0)
    }
}
fn spend(g: &mut Game<'_>, cost: i32) -> bool {
    let n = g.get("player.mana");
    if n < cost {
        return false;
    }
    set(g, "player.mana", n - cost);
    true
}
fn deflect(g: &mut Game<'_>, p: Point, q: Point) -> bool {
    let a = read(g, "aim");
    if g.get("city.ward") != 1 || a[0] * (q[0] - p[0]) + a[1] * (q[1] - p[1]) < 0. {
        return false;
    }
    if spend(g, 10) {
        set(g, "city.flash", 18);
        true
    } else {
        false
    }
}
fn grates(g: &mut Game<'_>, p: Point, h: f32, t: i32) {
    let mut mask = 0;
    for (i, q) in GRATES.into_iter().enumerate() {
        if jet(t, i, g.get("city.bellows")) == 2 {
            mask |= 1 << i;
            if (p[0] - q[0]).abs() < 1.97
                && (p[1] - q[1]).abs() < 0.75
                && h < 0.68
                && g.get("player.invuln") == 0
            {
                if deflect(g, p, q) {
                    set(g, "player.invuln", 38)
                } else {
                    damage(g, 20)
                }
            }
        }
    }
    set(g, "city.burn", mask);
}

fn echoes(g: &mut Game<'_>, p: Point, h: f32, t: i32) {
    let side = g.get("city.side") as usize;
    set(g, "city.footwork", 0);
    let mut src = afterimages::position(g, side);
    // A visible cast can be used as a decoy. Keep the marked line fixed
    // through release, even when the caster steps away behind stone.
    if g.get("city.flight") == 12 && g.get("city.bolt") == 0
        && g.get("city.cool") == 0 && g.get("city.imprint") == 0
        && (g.get("city.wind") == 0 || g.get("city.wind") > AIM_LOCK)
    {
        for i in [side, 1 - side] {
            if afterimages::imprint(g, i, p) {
                return;
            }
        }
    }
    if g.get("city.echo") & (1 << side) != 0 {
        if g.get("city.imprint") != 0 { afterimages::clear_path(g); }
        set(g, "city.wind", 0);
        set(g, "city.imprint", 0);
        set(g, "city.bolt", 0);
        set(g, "city.press", 0);
        set(g, "city.side", 1 - side as i32);
        return;
    }
    if g.get("city.bolt") != 0 {
        let a = read(g, "shot");
        let q = read(g, "end");
        let next = mix(a, q, (0.14 / dist(a, q).max(0.001)).min(1.));
        write(g, "shot", next);
        if !walkable(next, 0.)
            || (g.get("city.cover") & (1 << side) != 0 && dist(next, COVER[side]) < 1.25)
        {
            set(g, "city.bolt", 0)
        } else if g.get("city.bolt") == 1 && g.get("city.bull") == 2
            && g.get("city.redirect") == 0 && dist(next, read(g, "b")) < 1.08
        {
            // The null shell catches incoming fire. Never eat a returned
            // bolt or undo a deliberate diversion to the bellows.
            set(g, "city.bolt", 0);
            set(g, "city.bull", 3);
            set(g, "city.delay", RECOVERY + 60);
            set(g, "city.dodge", 0);
            set(g, "city.snare", 36);
        } else if g.get("city.bolt") == 1 && dist(next, p) < 0.83 && h < 1.1 {
            if deflect(g, p, src) {
                write(g, "end", src);
                set(g, "city.bolt", 2)
            } else {
                damage(g, 15);
                set(g, "city.bolt", 0)
            }
        } else if dist(next, q) < 0.1 {
            if g.get("city.bolt") == 2 {
                set(g, "city.echo", g.get("city.echo") | (1 << side))
            }
            set(g, "city.bolt", 0)
        }
    } else if g.get("city.wind") > 0 {
        let marked = g.get("city.imprint") == 1;
        // Break an ordinary watcher's concentration before the ring
        // closes. An imprinted cast already gave away its exact position.
        if !marked && g.get("city.wind") > AIM_LOCK {
            if !echo_sight_from(src, side, p, g.get("city.cover")) {
                set(g, "city.wind", 0);
                if g.get("city.press") > 0 {
                    set(g, "city.cool", 24);
                }
                return;
            }
            src = afterimages::footwork(g, side, src, p, false);
        }
        tick(g, "city.wind");
        tick(g, "city.trace");
        if !marked && g.get("city.wind") == AIM_LOCK {
            // Aim once. A last sidestep beats the shot even at point blank.
            write(g, "end", echo_line(src, p));
        }
        if g.get("city.wind") == 0 {
            let rush = matches!(g.get("city.bull"), 1 | 2).then(|| (read(g, "b"), read(g, "goal")));
            if marked { afterimages::clear_path(g); }
            set(g, "city.imprint", 0);
            if !marked && !echo_sight_from(src, side, p, g.get("city.cover")) {
                set(g, "city.cool", 24);
                return;
            }
            if !escape_lane(p, src, rush, g.get("city.cover"), t, g.get("city.bellows")) {
                // An opening after a hold needs a visible new aim phase.
                if marked {
                    set(g, "city.cool", 48);
                } else {
                    set(g, "city.wind", AIM_LOCK * 2);
                }
                return;
            }
            write(g, "shot", src);
            set(g, "city.bolt", 1);
            set(g, "city.cool", 140)
        }
    } else if g.get("city.press") > 0 {
        afterimages::footwork(g, side, src, p, true);
        if dist(afterimages::position(g, side), ECHO[side]) < 0.001 || g.get("city.cool") == 0 {
            set(g, "city.press", 0);
        }
    } else if g.get("city.cool") == 0 && !matches!(g.get("city.bull"), 1 | 2) {
        // The piston blast masks footsteps in the east arcade. Existing
        // marks, incoming shots and deliberately mirrored casts still play.
        if side == 1 && g.get("city.bellows") > 0 {
            set(g, "city.side", 0);
        } else if echo_sight(side, p, g.get("city.cover")) {
            set(g, "city.wind", 66)
        } else {
            set(g, "city.side", 1 - side as i32)
        }
    }
}
// True only for a released projectile that makes an ordinary casting sound.
// Ringing the iron sign has its own market-wide signal.
fn cast(g: &mut Game<'_>, p: Point, ready: bool) -> bool {
    let [x, z] = crate::city_aim::aim(g);
    let a = [x as f32 / 1000., z as f32 / 1000.];
    write(g, "aim", a);
    let ignis = g.get("ignis.equipped") == 1;
    let (q, id, blocked) = cast_target(p, a, ignis);
    let hint = if blocked != 0 {
        blocked
    } else if g.held("sprint") {
        RELEASE_SHIFT
    } else if g.held("cast") && !g.pressed("cast") && g.get("city.cast") == 0 {
        CLICK_AGAIN
    } else {
        0
    };
    // Validate the pointer continuously, but describe only a failed click.
    // Let a tap remain readable for 0.6 s unless the obstacle clears sooner.
    let t = g.get("city.tick");
    if hint != 0 && g.held("cast") {
        set(g, "city.cast_until", t + 36);
    }
    let show = g.held("cast") || (t < g.get("city.cast_until") && g.get("city.cast_hint") == hint);
    set(g, "city.cast_hint", if show { hint } else { 0 });
    set(g, "city.target", id);
    place(g, "city-cursor", q, 0., g.get("fps.pose") == 0);
    let defense = Defense::held(
        g.get("city.defense"),
        ready,
        g.held("defend"),
        g.get("specula.equipped") == 1,
        g.get("lumina.equipped") == 1,
    );
    set(g, "city.defense", defense as i32);
    set(g, "city.ward", (defense == Defense::Specula) as i32);
    if defense == Defense::Lumina && g.get("player.hp") < 100 {
        set(g, "city.heal", g.get("city.heal") + 1);
        if g.get("city.heal") >= 60 && spend(g, 25) {
            set(g, "player.hp", (g.get("player.hp") + 35).min(100));
            set(g, "city.heal", 0)
        }
    } else {
        set(g, "city.heal", 0)
    }
    if !ready
        || !defense.allows_attack()
        || !g.pressed("cast")
        || g.get("city.cast") > 0
        || hint != 0
    {
        return false;
    }
    if !ignis && g.get("mountain.attack") == 1 {
        for (i, c) in COVER.into_iter().enumerate() {
            if dist(q, c) < 2.2 && dist(p, c) > 1.2
                && (g.get("city.cover") & (1 << i) != 0 || dist(read(g, "b"), c) > 1.45)
            {
                set(g, "city.cover", g.get("city.cover") ^ (1 << i));
                set(g, "city.cast", 25)
            }
        }
        return false;
    }
    if id == 0 && !spend(g, if ignis { 25 } else { 5 }) {
        return false;
    }
    set(g, "city.cast", if ignis { 60 } else { 16 });
    write(g, "from", p);
    write(g, "to", q);
    set(g, "city.flight", 12);
    set(g, "city.pending", -1);
    if g.get("city.solved") == 1 {
        return false;
    }
    if id == 7 {
        // Reserve the direction immediately, even for a last-tick shot.
        // The sign itself only swings when the projectile arrives.
        set(g, "city.pending", 7);
        alert(g, SIGN, true);
        return false;
    }
    if id > 0 && !ignite(&mut [g.get("city.old"), g.get("city.new")], id) {
        set(g, "city.fail", 120);
        set(g, "city.rejected", id);
        return true;
    }
    set(g, "city.pending", id);
    set(g, "city.fiery", ignis as i32);
    true
}
fn impact(g: &mut Game<'_>) {
    let id = g.get("city.pending");
    if id < 0 || g.get("city.solved") == 1 {
        return;
    }
    if id == 7 {
        set(g, "city.ring", 45);
        return;
    }
    let q = read(g, "to");
    let ignis = g.get("city.fiery") == 1;
    if id > 0 {
        let mut pair = [g.get("city.old"), g.get("city.new")];
        let before = pair;
        if ignite(&mut pair, id) {
            if pair != before {
                set(g, "city.evicted", before[0]);
                set(g, "city.change", 45);
            }
            set(g, "city.old", pair[0]);
            set(g, "city.new", pair[1]);
            set(g, "city.fail", 0);
            if id == 6 {
                afterimages::clear_path(g);
                set(g, "city.solved", 1);
                set(g, "city.dial", 96);
                set(g, "chapter.end", (!crate::chapters::HEART) as i32);
                for k in [
                    "city.bull",
                    "city.dodge",
                    "city.paw",
                    "city.press",
                    "city.footwork",
                    "city.redirect",
                    "city.search",
                    "city.scent",
                    "city.trailx",
                    "city.trailz",
                    "city.tracking",
                    "city.lost",
                    "city.bellows",
                    "city.ring",
                    "city.bolt",
                    "city.wind",
                    "city.snare",
                    "city.imprint",
                    "city.burn",
                    "city.cover",
                ] {
                    set(g, k, 0)
                }
                save(g)
            }
        } else {
            set(g, "city.fail", 120);
            set(g, "city.rejected", id)
        }
    } else {
        for i in 0..ECHO.len() {
            let e = afterimages::position(g, i);
            if dist(q, e) < if ignis { 2.5 } else { 1.1 } && clear(q, e, 0.) {
                let key = if i == 0 { "city.hit0" } else { "city.hit1" };
                set(g, key, g.get(key) + 1);
                if ignis || g.get(key) >= 3 {
                    set(g, "city.echo", g.get("city.echo") | (1 << i))
                } else {
                    afterimages::interrupt(g, i);
                }
            }
        }
    }
}
fn stage(g: &mut Game<'_>, p: Point, h: f32) {
    let done = g.get("city.solved") == 1;
    let t = g.get("city.tick");
    let b = read(g, "b");
    place(g, "walker", p, 0., true);
    place(g, "city-camera", [p[0], p[1] + 6.], 24., true);
    place(
        g,
        "city-mage",
        p,
        h + 0.16 * g.get("city.hover") as f32,
        true,
    );
    place(g, "city-shadow", p, 0., true);
    // A replay targets the original cast. An ordinary shot commits later.
    // The bolt itself can travel beyond this fixed warning.
    let wind = g.get("city.wind");
    let lock = if g.get("city.imprint") != 0 { IMPRINT_TICKS } else { AIM_LOCK };
    let marked = !done && (1..=lock).contains(&wind);
    if !marked || wind == lock {
        place(g, "city-mark", p, 0., marked);
    }
    place(g, "city-bull", b, 0., !done);
    place(g, "city-charge", b, 0., !done && g.get("city.bull") == 1);
    place(g, "city-cow", [-9., 0.], 0., done);
    place(g, "city-restored", [0.; 2], 0., done);
    for (i, q) in WORKS[..6].iter().enumerate() {
        let old = g.get("city.old") == i as i32 + 1;
        place(
            g,
            &format!("city-fire-{i}"),
            *q,
            if old && !done {
                -0.24 + 0.19 * (t as f32 * 0.34).sin()
            } else {
                0.
            },
            done || old || g.get("city.new") == i as i32 + 1,
        );
    }
    let reveal = g.get("city.defense") == Defense::Textura as i32;
    for (i, q) in GRATES.into_iter().enumerate() {
        let (phase, left) = jet_clock(t, i, g.get("city.bellows"));
        // During cooling, only the rising sparks peek through the grate.
        // Leave the full amber warning and active flames unambiguous.
        let warming = reveal && phase == 0 && left <= 168 && dist(p, q) <= REVEAL_RANGE;
        place(
            g,
            &format!("city-warning-{i}"),
            q,
            if warming { -0.29 - 0.005 * (left - 48) as f32 } else { 0. },
            !done && (phase == 1 || warming),
        );
        place(
            g,
            &format!("city-jet-{i}"),
            q,
            0.09 * (t as f32 * 0.57).sin(),
            !done && phase == 2,
        )
    }
    for i in 0..ECHO.len() {
        let q = afterimages::position(g, i);
        place(
            g,
            &format!("city-echo-{i}"),
            q,
            0.,
            !done && g.get("city.echo") & (1 << i) == 0,
        );
        place(
            g,
            &format!("city-cover-{i}"),
            COVER[i],
            0.,
            !done && g.get("city.cover") & (1 << i) != 0,
        )
    }
    place(
        g,
        "city-bolt",
        read(g, "shot"),
        1.,
        !done && g.get("city.bolt") != 0,
    );
    let k = 1. - g.get("city.flight") as f32 / 12.;
    place(
        g,
        "city-shot",
        mix(read(g, "from"), read(g, "to"), k),
        1. + 2. * k * (1. - k),
        k < 1.,
    );
}
pub fn step(g: &mut Game<'_>) -> Result<(), String> {
    if g.local_position("walker").ok_or("Missing city anchor")?[1] < -100. {
        arrive(g)
    }
    for k in ["city.change", "city.ring", "city.bellows", "city.dial"] {
        tick(g, k)
    }
    if g.get("city.flight") == 1 {
        impact(g);
    }
    for k in [
        "city.delay",
        "city.search",
        "city.scent",
        "city.snare",
        "city.cast",
        "city.cool",
        "city.flash",
        "city.fail",
        "city.flight",
        "player.invuln",
    ] {
        tick(g, k)
    }
    let t = g.get("city.tick") + 1;
    set(g, "city.tick", t);
    if g.pressed("journal") {
        set(g, "fps.pose", if g.get("fps.pose") == 8 { 0 } else { 8 });
        if g.get("journey.complete") == 0 {
            set(g, "fps.page", 0)
        }
    }
    let reading = g.get("fps.pose") == 8;
    if reading && !g.pressed("journal") {
        let d = g.pressed("page_right") as i32 - g.pressed("page_left") as i32;
        set(g, "fps.page", (g.get("fps.page") + d).rem_euclid(if g.get("journey.complete")==1 {6} else {4}))
    } else if !reading && !g.held("atlas_confirm") {
        crate::hands::equip(g);
        if g.pressed("equip_ignis") && g.get("ignis_unlocked") == 1 {
            set(g, "ignis.equipped", 1);
            set(g, "mountain.attack", 0)
        }
        if g.pressed("equip_chroma") || g.pressed("equip_terra") {
            set(g, "ignis.equipped", 0)
        }
        if g.pressed("equip_specula") {
            set(g, "specula.equipped", 1);
            set(g, "lumina.equipped", 0)
        }
        if g.pressed("equip_textura") || g.pressed("equip_lumina") {
            set(g, "specula.equipped", 0)
        }
    }
    let (p, run, h) = advance(g, reading);
    let ready = inventory::use_potions(g) && !run && !reading;
    if interact(g, p, ready && h < 0.1) {
        return Ok(());
    }
    let audible_cast = cast(g, p, ready);
    if g.get("city.solved") == 0 {
        let replaying = g.get("city.imprint") != 0;
        echoes(g, p, h, t);
        let caught = bull(g, p, audible_cast);
        // A sign impact changes the active grate mask on this very tick.
        grates(g, p, h, t);
        if caught || g.get("player.hp") <= 0 {
            set(g, "city.deaths", g.get("city.deaths") + 1);
            set(g, "player.hp", 100);
            set(g, "player.mana", 100);
            reset(g);
            stage(g, HOME, 0.);
            return Ok(());
        }
        if !replaying {
            afterimages::record(g, p, t);
        }
    }
    if t % 12 == 0 && g.get("player.mana") < 100 {
        set(g, "player.mana", g.get("player.mana") + 1)
    }
    if t % 180 == 0 && g.get("player.hp") < 100 {
        set(g, "player.hp", g.get("player.hp") + 1)
    }
    stage(g, p, h);
    Ok(())
}
