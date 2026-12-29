//! Each visible cast can leave one replay of the last street corner.
//! The scene's twelve footprint anchors remember the actual resolved path,
//! including wall slides. They are attempt-local and never use save slots.
use super::{place, read, rules::*, set, write};
use engine_script_sdk::Game;

const PRINTS: i32 = 12;
const CADENCE: i32 = 6;
const TRAVEL: i32 = IMPRINT_TICKS - AIM_LOCK;
const SEGMENTS: i32 = TRAVEL / CADENCE;

fn key(i: i32) -> String {
    format!("city-print-{}", i.rem_euclid(PRINTS))
}

fn point(g: &Game<'_>, id: &str) -> Option<Point> {
    let [x, y, z] = g.local_position(id)?;
    (y >= 0.).then_some([x, z])
}

pub(super) fn clear_path(g: &mut Game<'_>) {
    set(g, "city.trace", 0);
    set(g, "city.first", 0);
    for i in 0..PRINTS {
        place(g, &key(i), [0.; 2], 0., false);
    }
}

pub(super) fn record(g: &mut Game<'_>, p: Point, t: i32) {
    if t % CADENCE == 0 && g.get("city.imprint") == 0 {
        place(g, &key(t / CADENCE), p, 0., true);
    }
}

// Only take an unbroken run of prints. Reserve the last few metres for
// the shot itself, so staying in place always gives time to raise Specula.
fn path(g: &Game<'_>, p: Point) -> Option<(i32, Point)> {
    let latest = (g.get("city.tick") - 1) / CADENCE;
    let cover = g.get("city.cover");
    for age in 0..PRINTS - SEGMENTS {
        let last = latest - age;
        let end = point(g, &key(last))?;
        if dist(end, p) < 2.25 || !bull_lane(end, p, 0., cover) {
            continue;
        }
        let first = last - SEGMENTS;
        let mut a = point(g, &key(first))?;
        let mut length = 0.;
        for j in first + 1..=last {
            let b = point(g, &key(j))?;
            let stride = dist(a, b);
            if stride > 0.81 || dist(a, p) < 1.55 || !bull_lane(a, b, 0.20, cover) {
                return None;
            }
            length += stride;
            a = b;
        }
        if length >= 1.25 {
            return Some((first.rem_euclid(PRINTS), end));
        }
    }
    None
}

pub(super) fn position(g: &Game<'_>, i: usize) -> Point {
    if g.get("city.side") == i as i32 {
        let left = g.get("city.trace");
        if left > 0 {
            let elapsed = TRAVEL - left;
            let j = g.get("city.first") + elapsed / CADENCE;
            if let (Some(a), Some(b)) = (point(g, &key(j)), point(g, &key(j + 1))) {
                return mix(a, b, (elapsed % CADENCE) as f32 / CADENCE as f32);
            }
        }
        if g.get("city.imprint") != 0 && g.get("city.first") >= 0 && g.get("city.wind") <= AIM_LOCK
        {
            // The last stride is committed with the aim lock, before the
            // scene applies the corresponding transform at the end of tick.
            if let Some(p) = point(g, &key(g.get("city.first") + SEGMENTS)) {
                return p;
            }
        }
        if g.get("city.press") > 0 {
            return read(g, "step");
        }
        // Hold the actual launch point for Specula's return. A fresh
        // wind-up after recovery must start from its own arcade.
        if g.get("city.bolt") != 0 || g.get("city.cool") > 0 {
            if let Some(p) = point(g, &format!("city-echo-{i}")) {
                return p;
            }
        }
    }
    ECHO[i]
}

// Leave the arcade for close intruders, keeping room for a dodge. Foot
// placement, launch, incoming paint and the reflected return share one root.
pub(super) fn footwork(g: &mut Game<'_>, i: usize, src: Point, p: Point, retreat: bool) -> Point {
    let home = ECHO[i];
    let target = if retreat { home } else { p };
    let d = dist(src, target);
    if d < 0.001 || (!retreat && dist(home, p) > 6.75) {
        return src;
    }
    let stride = if retreat { d.min(0.105) } else { (d - 2.55).clamp(-0.045, 0.06) };
    let q = mix(src, target, stride / d);
    let cover = g.get("city.cover");
    if stride.abs() < 0.001 || dist(home, q) > 2.4
        || !bull_lane(src, q, 0.32, cover) || !bull_lane(home, q, 0.32, cover)
    {
        return src;
    }
    let moved = (stride.abs() * 1000.).round() as i32;
    set(g, "city.footwork", if retreat || stride < 0. { -moved } else { moved });
    set(g, "city.press", g.get("city.press") + moved);
    write(g, "step", q);
    read(g, "step")
}

pub(super) fn interrupt(g: &mut Game<'_>, i: usize) {
    if g.get("city.side") == i as i32 && g.get("city.wind") > 0 {
        if g.get("city.imprint") != 0 {
            clear_path(g);
        }
        set(g, "city.wind", 0);
        set(g, "city.imprint", 0);
        set(g, "city.cool", 96);
    }
}

pub(super) fn imprint(g: &mut Game<'_>, i: usize, p: Point) -> bool {
    if g.get("city.echo") & (1 << i) != 0 {
        return false;
    }
    let watched = echo_sight(i, p, g.get("city.cover"));
    // A newly lit side furnace can cast a silhouette all the way back
    // along the incoming spell. Require a real path for that distant copy.
    let workshop = 2 + i as i32;
    let kindle = g.get("city.pending") == workshop
        && g.get("city.old") != workshop
        && g.get("city.new") != workshop
        && bull_lane(WORKS[workshop as usize - 1], p, 0., g.get("city.cover"));
    if !watched && !kindle {
        return false;
    }
    let current = position(g, i);
    let aimed = g.get("city.pending") == 0
        && dist(read(g, "to"), current) < if g.get("city.fiery") == 1 { 2.5 } else { 1.1 };
    let replay = if aimed { None } else { path(g, p) };
    if !watched && replay.is_none() {
        return false;
    }
    let (first, source) = replay.unwrap_or((-1, current));
    if replay.is_some() || g.get("city.side") != i as i32 {
        set(g, "city.press", 0);
    }
    set(g, "city.first", first);
    set(g, "city.trace", if replay.is_some() { TRAVEL } else { 0 });
    set(g, "city.side", i as i32);
    set(g, "city.imprint", 1);
    set(g, "city.wind", IMPRINT_TICKS);
    write(g, "end", echo_line(source, p));
    true
}
