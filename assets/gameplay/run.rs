//! Transient Heart run. Crossing a threshold is evaluated once, independently of rendering.
use engine_script_sdk::Game;

pub const ROWS: [(i32, &str); 9] = [
    (3000, ".E."),
    (7000, ".X."),
    (9000, "E.."),
    (11000, ".EX"),
    (13000, "X.."),
    (16000, "EE."),
    (18000, "E.E"),
    (20000, ".EE"),
    (22000, "E.E"),
];

fn set(g: &mut Game<'_>, key: &str, v: i32) {
    if g.get(key) != v {
        g.set(key, v)
    }
}
fn reset(g: &mut Game<'_>, phase: i32) {
    for k in [
        "heart.ms",
        "heart.sub",
        "heart.shot",
        "heart.cool",
        "heart.hop",
        "heart.queue",
        "heart.from",
        "heart.kills",
        "heart.travel",
        "heart.quarter",
        "heart.beat",
        "heart.done",
        "heart.miss",
        "heart.cast",
        "heart.success",
        "heart.bridge",
        "heart.erased",
        "heart.shader",
        "heart.stumble",
        "heart.land",
        "heart.jump",
        "heart.slide",
    ] {
        set(g, k, 0);
    }
    set(g, "heart.lane", 1);
    set(g, "heart.phase", phase);
}
pub fn begin(g: &mut Game<'_>) {
    reset(g, 1);
}
fn fail(g: &mut Game<'_>) {
    reset(g, 0);
    set(g, "player.hp", 100);
}

// Retain fractional milliseconds. 60 Hz and 30 Hz both divide this clock exactly.
pub fn step(g: &mut Game<'_>) {
    let phase = g.get("heart.phase");
    if phase != 1 && phase != 3 {
        return;
    }
    let units = g.get("heart.sub") + (60000. * g.step_seconds()).round() as i32;
    set(g, "heart.sub", units % 60);
    let dt = units / 60;
    let old = g.get("heart.ms");
    let now = old + dt;
    set(g, "heart.ms", now);
    let jump = g.get("heart.jump");
    for k in [
        "heart.shot",
        "heart.cool",
        "heart.hop",
        "heart.cast",
        "heart.success",
        "heart.bridge",
        "heart.stumble",
        "heart.land",
        "heart.jump",
        "heart.slide",
    ] {
        set(g, k, (g.get(k) - dt).max(0));
    }
    if phase == 1 {
        stairs(g, old, now)
    } else {
        // Only natural expiry counts. A retry can also cancel an airborne jump.
        if jump > 0 && jump <= dt {
            set(g, "heart.land", 210);
        }
        duet(g, old, now)
    }
}

const HOP: i32 = 350;
pub fn lane(g: &Game<'_>) -> f32 {
    let p = g.get("heart.hop") as f32 / HOP as f32;
    let target = g.get("heart.lane");
    target as f32 + (g.get("heart.from") - target) as f32 * p * p * (3. - 2. * p)
}
pub fn lift(g: &Game<'_>) -> f32 {
    let p = g.get("heart.hop") as f32 / HOP as f32;
    1.6 * p * (1. - p)
}
pub fn alive(g: &Game<'_>, row: usize, lane: usize) -> bool {
    ROWS[row].1.as_bytes()[lane] == b'E' && g.get("heart.kills") & (1 << (3 * row + lane)) == 0
}

// One fresh direction or pose can wait for the last 100 ms of a move.
// A later edge wins. The queue never contains an attack or a handoff.
fn movement(g: &mut Game<'_>, remaining: i32, edge: i32) -> i32 {
    if remaining > 0 {
        if remaining <= 100 && edge != 0 {
            set(g, "heart.queue", edge);
        }
        return 0;
    }
    let queued = g.get("heart.queue");
    set(g, "heart.queue", 0);
    if edge != 0 { edge } else { queued }
}

fn stairs(g: &mut Game<'_>, old: i32, now: i32) {
    let side = g.pressed("page_right") as i32 - g.pressed("page_left") as i32;
    let remaining = g.get("heart.hop");
    let side = movement(g, remaining, side);
    let from = g.get("heart.lane");
    let to = (from + side).clamp(0, 2);
    if from != to {
        set(g, "heart.from", from);
        set(g, "heart.lane", to);
        set(g, "heart.hop", HOP);
    }
    let aim = g.get("heart.lane") as usize;
    if g.pressed("cast") && g.get("heart.cool") == 0 {
        set(g, "heart.shot", 300);
        set(g, "heart.cool", 400);
        for (row, &(at, _)) in ROWS.iter().enumerate() {
            if at > old && at <= now + 2000 && alive(g, row, aim) {
                set(
                    g,
                    "heart.kills",
                    g.get("heart.kills") | (1 << (3 * row + aim)),
                );
                break;
            }
        }
    }
    let body = lane(g).round() as usize;
    for (row, &(at, cells)) in ROWS.iter().enumerate() {
        if old < at && at <= now {
            if cells.as_bytes()[body] == b'X' {
                return fail(g);
            }
            if alive(g, row, body) {
                let hp = g.get("player.hp") - 15;
                if hp <= 0 {
                    return fail(g);
                }
                set(g, "player.hp", hp);
                set(g, "heart.stumble", 440);
            }
        }
    }
    if now >= 24000 {
        reset(g, 2)
    }
}
// The lower path jumps at true entries. The upper path reverses after the first two.
pub const PAIRS: [(i32, bool); 11] = [
    (3000, true),
    (6000, false),
    (13000, false),
    (16000, true),
    (23000, true),
    (26000, false),
    (33000, false),
    (36000, true),
    (43000, true),
    (46000, false),
    (54000, true),
];
const MOVE: i32 = 900;
pub fn mirror(g: &mut Game<'_>) {
    reset(g, 3);
    set(g, "heart.shader", 1);
}

fn jump(elapsed: i32) -> f32 {
    let p = (elapsed as f32 / MOVE as f32).clamp(0., 1.);
    5.6 * p * (1. - p)
}

pub fn pose(g: &Game<'_>, upper: bool) -> (f32, bool) {
    if !upper {
        return (jump(MOVE - g.get("heart.jump")), g.get("heart.slide") > 0);
    }
    let now = g.get("heart.ms");
    for (i, &(at, lower_jumps)) in PAIRS.iter().enumerate() {
        let elapsed = now - at + MOVE / 2;
        if (0..MOVE).contains(&elapsed) {
            return if lower_jumps ^ (i >= 2) {
                (jump(elapsed), false)
            } else {
                (0., true)
            };
        }
    }
    // Velora carries the original across the repaired bridge.
    if (23500..25500).contains(&now) {
        return (
            0.75 * ((now - 23500).min(25500 - now) as f32 / 500.).min(1.),
            false,
        );
    }
    (0., false)
}

fn duet(g: &mut Game<'_>, old: i32, now: i32) {
    advance_track(g, old, now);
    let remaining = g.get("heart.jump").max(g.get("heart.slide"));
    let edge = if g.pressed("jump") {
        1
    } else if g.pressed("crouch") {
        -1
    } else {
        0
    };
    match movement(g, remaining, edge) {
        1 => set(g, "heart.jump", MOVE),
        -1 => set(g, "heart.slide", MOVE),
        _ => (),
    }
    for (at, gap) in PAIRS {
        if old < at && at <= now {
            if gap && g.get("heart.jump") <= 0 {
                return fail(g);
            }
            if !gap && g.get("heart.slide") <= 0 {
                set(g, "heart.stumble", 550);
                // The 13s and 33s arches leave just 1.5s after the previous slowdown.
                return retry(g, at - 1500);
            }
        }
    }
    cooperate(g, now);
}

// Repeat only the missed approach. Keep the track moving and completed casts intact.
fn retry(g: &mut Game<'_>, from: i32) {
    set(g, "heart.ms", from);
    set(g, "heart.queue", 0);
    set(g, "heart.land", 0);
    set(g, "heart.jump", 0);
    set(g, "heart.slide", 0);
    set(g, "heart.cast", 0);
}

pub const BEATS: [i32; 6] = [10000, 20000, 30000, 40000, 50000, 59000];
const WINDOW: i32 = 1500;

// Time spent within a handoff still counts toward its real-time deadline.
// Keep the remainder so 1.5 seconds always advances both paths by exactly 375 ms.
fn advance_track(g: &mut Game<'_>, old: i32, now: i32) {
    let mut quarters = 4 * (now - old) + g.get("heart.quarter");
    for start in BEATS {
        let overlap = now.min(start + WINDOW) - old.max(start);
        quarters -= 3 * overlap.max(0);
    }
    set(g, "heart.travel", g.get("heart.travel") + quarters / 4);
    set(g, "heart.quarter", quarters % 4);
}

fn cooperate(g: &mut Game<'_>, now: i32) {
    let shader = match now {
        ..8000 => 1,  // Chroma
        ..15000 => 2, // Textura
        ..22000 => 3, // Terra
        ..27000 => 5, // Velora
        ..34000 => 4, // Lumina
        ..43000 => 6, // Specula
        ..53000 => 7, // Ignis
        _ => 0,
    };
    set(g, "heart.shader", shader);
    let click = g.pressed("cast");
    if click {
        set(g, "heart.cast", 350);
    }
    let done = g.get("heart.done");
    let start = BEATS[done as usize];
    if now < start {
        return;
    }
    if now >= start + WINDOW {
        set(g, "heart.beat", 0);
        set(g, "heart.miss", done + 1);
        return retry(g, start - 2000);
    }
    set(g, "heart.miss", 0);
    if click {
        set(g, "heart.done", done + 1);
        set(g, "heart.beat", 0);
        set(g, "heart.success", 1100);
        match done {
            0 => set(g, "heart.erased", 1),
            1 => set(g, "heart.bridge", 2400),
            5 => {
                set(g, "heart.queue", 0);
                set(g, "heart.phase", 4);
            }
            _ => (),
        }
    } else {
        set(g, "heart.beat", done + 1);
    }
}
