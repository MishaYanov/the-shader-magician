//! Transient Heart run. Crossing a threshold is evaluated once, independently of rendering.
use crate::duet_score::{
    self, AIM_FROM, BEATS, BLOCK_SIDE, CLAMP, END, FILM, FLIGHT, PAIRS, REPAIR, WINDOW,
};
use engine_script_sdk::Game;

pub use crate::fragment_score::ROWS;

fn set(g: &mut Game<'_>, key: &str, v: i32) {
    if g.get(key) != v {
        g.set(key, v)
    }
}
fn reset(g: &mut Game<'_>, phase: i32) {
    for k in [
        "heart.invoke",
        "heart.offer",
        "heart.depart",
        "heart.prepared",
        "heart.ms",
        "heart.sub",
        "heart.shot",
        "heart.firelane",
        "heart.link",
        "heart.fracture",
        "heart.lead",
        "heart.cool",
        "heart.hop",
        "heart.queue",
        "heart.from",
        "heart.kills",
        "heart.travel",
        "heart.quarter",
        "heart.beat",
        "heart.aim",
        "heart.repair",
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
        "heart.invoke",
        "heart.hop",
        "heart.cast",
        "heart.success",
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

// On release the nearest member of a pair takes the lead. Its partner
// hangs back high to cover the other marked lane. Neither follows a dodge.
fn release(g: &mut Game<'_>, row: usize) {
    let aim = g.get("heart.lane") as usize;
    let nearest = (0..3).filter(|&i| alive(g, row, i)).min_by_key(|&i| aim.abs_diff(i));
    set(g, "heart.lead", nearest.map_or(0, |i| i as i32 + 1));
}

fn contact(g: &Game<'_>, row: usize, body: usize) -> bool {
    if !alive(g, row, body) {
        return false;
    }
    let x = lane(g);
    let other = if x < body as f32 { x.floor() } else { x.ceil() } as usize;
    let lead = g.get("heart.lead") == body as i32 + 1;
    let half = crate::fragment_score::half_width(crate::fragment_score::shader(row), lead);
    alive(g, row, other) || (x - body as f32).abs() <= half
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
    if g.get("heart.shot") == 0 {
        set(g, "heart.fracture", 0);
        set(g, "heart.link", 0);
    }
    if g.pressed("cast") && g.get("heart.cool") == 0 {
        set(g, "heart.firelane", aim as i32);
        set(g, "heart.shot", 300);
        set(g, "heart.cool", 400);
        for (row, &(at, _)) in ROWS.iter().enumerate() {
            if at > old && at <= now + 2000 && alive(g, row, aim) {
                // Earlier shots remove only the chosen threat. Wait until
                // the link glows to interrupt both sides with one stroke.
                if crate::fragment_score::linked(at - now) {
                    if let Some(other) = (0..3).find(|&i| i != aim && alive(g, row, i)) {
                        set(g, "heart.link", (3 * row + other + 1) as i32);
                        set(g, "heart.kills", g.get("heart.kills") | (1 << (3 * row + other)));
                    }
                }
                set(g, "heart.fracture", (3 * row + aim + 1) as i32);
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
            // The absent tread is fatal under planted boots. A real lane
            // leap can skim its trailing edge even after the camera centre
            // has crossed the seam. A last-frame tap still has no height.
            if cells.as_bytes()[body] == b'X' && lift(g) < 0.26 {
                return fail(g);
            }
            if contact(g, row, body) {
                let hp = g.get("player.hp") - 15;
                if hp <= 0 {
                    return fail(g);
                }
                set(g, "player.hp", hp);
                set(g, "heart.stumble", 440);
            }
        }
        // The previous row resolves first when contact and release coincide.
        if old < at - 2000 && at - 2000 <= now {
            release(g, row);
        }
    }
    if now >= 24000 {
        reset(g, 2)
    }
}

const MOVE: i32 = 900;
pub fn mirror(g: &mut Game<'_>) {
    reset(g, 3);
    set(g, "heart.shader", duet_score::shader(0));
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
    // Velora carries the original across the repaired bridge.
    if (23000..24450).contains(&now) {
        return (
            0.75 * ((now - 23000).min(24450 - now) as f32 / 500.).min(1.),
            false,
        );
    }
    (0., false)
}

fn duet(g: &mut Game<'_>, old: i32, now: i32) {
    advance_track(g, old, now);
    // The upper path carries magic only. Neither magician's spell buttons
    // can move a runner, even when clicked on the approach to an obstacle.
    let upper = g.pressed("city_up") as i32 - g.pressed("city_down") as i32;
    let lower = g.pressed("cast") as i32 - g.pressed("defend") as i32;
    let edge = g.pressed("jump") as i32 - g.pressed("crouch") as i32;
    if (7000..9470).contains(&now) {
        // Accept a timely Space press while feet wait for the slab.
        if now >= 9180 && edge != 0 { set(g, "heart.queue", edge); }
    } else if (6150..7000).contains(&now) || (13150..21000).contains(&now) || now + MOVE >= BEATS[2] {
        set(g, "heart.queue", 0);
    } else {
        let left = g.get("heart.jump").max(g.get("heart.slide"));
        match movement(g, left, edge) {
            1 => set(g, "heart.jump", MOVE),
            -1 => set(g, "heart.slide", MOVE),
            _ => (),
        }
    }
    for (at, gap) in PAIRS {
        if old < at && at <= now {
            let clear = if gap { jump(MOVE - g.get("heart.jump")) >= 0.42 }
                        else { (65..=MOVE - 65).contains(&g.get("heart.slide")) };
            if !clear {
                set(g, "heart.stumble", 550);
                return retry(g, at - 1500);
            }
        }
    }
    cooperate(g, now, now - old, upper, lower);
}

// Repeat only the missed approach. Keep the track moving and completed casts intact.
fn retry(g: &mut Game<'_>, from: i32) {
    set(g, "heart.ms", from);
    for k in ["heart.offer", "heart.prepared", "heart.invoke", "heart.aim"] {
        set(g, k, 0);
    }
    set(g, "heart.queue", 0);
    set(g, "heart.land", 0);
    set(g, "heart.jump", 0);
    set(g, "heart.slide", 0);
    set(g, "heart.cast", 0);
}

// Time spent within a handoff still counts toward its real-time deadline.
// Keep the remainder so 1.5 seconds always advances both paths by exactly 375 ms.
fn advance_track(g: &mut Game<'_>, old: i32, now: i32) {
    let mut quarters = 4 * (now - old) + g.get("heart.quarter");
    for start in BEATS {
        let waiting = start == BEATS[2] && g.get("heart.done") == 2;
        let end = if waiting { now } else { now.min(start + WINDOW) };
        let overlap = end - old.max(start);
        quarters -= 3 * overlap.max(0);
    }
    set(g, "heart.travel", g.get("heart.travel") + quarters / 4);
    set(g, "heart.quarter", quarters % 4);
}

// The release is an input edge, but the object stays in place until the
// stroke arrives. Repeated clicks cannot restart its flight or skip work.
fn cooperate(g: &mut Game<'_>, now: i32, dt: i32, upper: i32, lower: i32) {
    set(g, "heart.shader", duet_score::shader(now));
    let done = g.get("heart.done");
    let repair = g.get("heart.repair");
    if repair > 0 {
        let left = (repair - dt).max(0);
        set(g, "heart.repair", left);
        if repair > REPAIR {
            // Keep the spell visible through the flight, even for a stroke
            // on the very last tick. Only its impact starts the next approach.
            if left <= REPAIR {
                set(g, "heart.miss", done + 1);
                retry(g, BEATS[done as usize] - WINDOW - REPAIR);
            }
            return;
        }
    }
    if g.get("heart.success") <= 750 {
        match done {
            1 => set(g, "heart.erased", CLAMP),
            2 => set(g, "heart.erased", CLAMP | FILM),
            _ => (),
        }
    }

    // The seated prism first carries light. Only the reflected stroke
    // returns solid ground to the player. This survives retries downstream.
    if g.get("heart.erased") & CLAMP != 0 && now >= 19000 {
        if now >= 21000 && g.get("heart.bridge") != 2 {
            set(g, "heart.depart", g.get("heart.travel") - (now - 21000));
        }
        set(g, "heart.bridge", if now < 21000 { 1 } else { 2 });
    }
    if done == 3 {
        if now >= END {
            set(g, "heart.queue", 0);
            set(g, "heart.phase", 4);
        }
        return;
    }

    let index = done as usize;
    let start = BEATS[index];
    let opening = if done < 2 { AIM_FROM[index] } else { start - 1750 };
    if now < opening { return; }
    // W lifts the prism, S sends fire down, W opens a palm. The first
    // hand may lead by several seconds, so the pair needn't be frame-perfect.
    // Once lifted, a second key cannot yank the same spell back into the hand.
    if upper != 0 && g.get("heart.offer") != 1 {
        let wanted = if index == 1 { -1 } else { 1 };
        if upper == wanted {
            set(g, "heart.invoke", duet_score::INVOKE);
        }
        set(g, "heart.offer", if upper == wanted { 1 } else { -1 });
    }
    if now < start {
        // Buffer a near-beat click only after a deliberate spell. The final
        // gesture always waits for a fresh acceptance.
        if done < 2 && lower != 0 && start - now <= duet_score::ERASE_BUFFER && g.get("heart.offer") == 1 {
            set(g, "heart.prepared", lower);
        }
        return;
    }
    if now >= start + WINDOW {
        if done < 2 {
            set(g, "heart.beat", 0);
            set(g, "heart.miss", done + 1);
            return retry(g, start - WINDOW);
        }
        // No deadline on the offered hand. Keep advancing the tracks and
        // both gaits at quarter speed while the gesture waits for the player.
        set(g, "heart.ms", start + WINDOW);
    }
    set(g, "heart.miss", 0);
    let mouse = if lower != 0 { lower } else { g.get("heart.prepared") };
    set(g, "heart.prepared", 0);
    if g.get("heart.offer") != 1 || mouse == 0 || (done == 2 && mouse != 1) {
        set(g, "heart.beat", done + 1);
        return;
    }
    set(g, "heart.beat", 0);
    set(g, "heart.aim", -mouse);
    set(g, "heart.cast", FLIGHT);
    if done < 2 && g.get("heart.aim") != BLOCK_SIDE[index] {
        set(g, "heart.repair", FLIGHT + REPAIR);
        return;
    }
    set(g, "heart.offer", 0);
    set(g, "heart.aim", 0);
    set(g, "heart.done", done + 1);
    set(g, "heart.success", FLIGHT + 750);
}
