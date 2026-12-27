//! Overhead market. Runtime positions are millimetres in checkpoint-free visit state.
#[path = "city_rules.rs"]
mod rules;
use crate::{inventory, movement_audio};
use engine_script_sdk::Game;
use rules::*;
const HOME: Point = [0., 17.];
const SIGN: Point = WORKS[6];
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
    for k in [
        "hover", "pending", "fiery", "old", "new", "cast", "fail", "bull", "redirect", "delay",
        "gait", "turn",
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
    set(g, "city.stride", (p != start) as i32);
    write(g, "", p);
    (p, running, h)
}
fn face(g: &mut Game<'_>, a: Point, b: Point) {
    let d = dist(a, b).max(0.001);
    write(g, "dir", [(b[0] - a[0]) / d, (b[1] - a[1]) / d])
}
fn alert(g: &mut Game<'_>, goal: Point, ring: bool) {
    let state = g.get("city.bull");
    if state == 0 || state == 1 && ring && g.get("city.redirect") == 0 {
        if state == 0 {
            set(g, "city.bull", 1);
            set(g, "city.delay", 90)
        }
        set(g, "city.redirect", ring as i32);
        write(g, "goal", goal);
        face(g, read(g, "b"), goal)
    }
}
fn bull(g: &mut Game<'_>, p: Point) -> bool {
    let mut b = read(g, "b");
    let goal = read(g, "goal");
    match g.get("city.bull") {
        0 => {
            if p[1] < 10. && dist(p, b) < 7. && clear(b, p, 0.1) {
                alert(g, p, false)
            } else {
                let i = g.get("city.path") as usize;
                let q = PATROL[i];
                if dist(q, b) < 0.05 {
                    set(g, "city.path", ((i + 1) % 4) as i32)
                } else {
                    face(g, b, q);
                    let next = mix(b, q, 0.035 / dist(q, b));
                    if walkable(next, 0.55) {
                        b = next
                    } else if let Some(home) = rejoin(b) {
                        set(g, "city.path", home as i32)
                    }
                }
            }
        }
        1 => {
            if g.get("city.delay") == 0 {
                set(g, "city.bull", 2)
            }
        }
        2 => {
            let d = dist(b, goal);
            let next = mix(b, goal, (0.15 / d.max(0.001)).min(1.));
            let blocked = !walkable(next, 0.65)
                || COVER
                    .iter()
                    .enumerate()
                    .any(|(i, c)| g.get("city.cover") & (1 << i) != 0 && dist(next, *c) < 1.45);
            if !blocked {
                b = next
            }
            if dist(p, b) < 1.18 && p[1] < 10. {
                return true;
            }
            if blocked || d <= 0.15 {
                set(g, "city.bull", 3);
                set(g, "city.delay", 150);
                set(g, "city.redirect", 0)
            }
        }
        _ => {
            if g.get("city.delay") == 0 {
                if let Some(home) = rejoin(b) {
                    set(g, "city.path", home as i32);
                }
                set(g, "city.bull", 0)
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
fn hazards(g: &mut Game<'_>, p: Point, h: f32, t: i32) {
    let mut mask = 0;
    for (i, q) in GRATES.into_iter().enumerate() {
        if jet(t, i) == 2 {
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
    let side = g.get("city.side") as usize;
    let src = ECHO[side];
    if g.get("city.echo") & (1 << side) != 0 {
        set(g, "city.wind", 0);
        set(g, "city.bolt", 0);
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
        tick(g, "city.wind");
        if g.get("city.wind") == 0 {
            let rush = matches!(g.get("city.bull"), 1 | 2).then(|| (read(g, "b"), read(g, "goal")));
            if dist(p, src) > 9. || !clear(src, p, 0.) {
                return;
            }
            if !escape_lane(p, src, rush, g.get("city.cover"), t) {
                set(g, "city.wind", 1);
                return;
            }
            write(g, "shot", src);
            let d = dist(p, src);
            write(g, "end", mix(src, p, 12. / d.max(0.1)));
            set(g, "city.bolt", 1);
            set(g, "city.cool", 140)
        }
    } else if g.get("city.cool") == 0 && !matches!(g.get("city.bull"), 1 | 2) {
        if dist(p, src) < 9. && clear(src, p, 0.) {
            set(g, "city.wind", 66)
        } else {
            set(g, "city.side", 1 - side as i32)
        }
    }
}
fn cast(g: &mut Game<'_>, p: Point, ready: bool) {
    let [x, z] = crate::city_aim::aim(g);
    let a = [x as f32 / 1000., z as f32 / 1000.];
    write(g, "aim", a);
    let mut q = [p[0] + a[0], p[1] + a[1]];
    let mut id = 0;
    let ignis = g.get("ignis.equipped") == 1;
    if ignis {
        for (i, w) in WORKS.into_iter().enumerate() {
            if dist(w, q) < 1.9 && dist(p, w) <= 15. && clear(p, w, 0.) {
                id = i as i32 + 1;
                q = w;
                break;
            }
        }
    }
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
        || dist(p, q) > 15.
        || !clear(p, q, 0.)
    {
        return;
    }
    if !ignis && g.get("mountain.attack") == 1 {
        for (i, c) in COVER.into_iter().enumerate() {
            if dist(q, c) < 2.2 && dist(p, c) > 1.2 {
                set(g, "city.cover", g.get("city.cover") ^ (1 << i));
                set(g, "city.cast", 25)
            }
        }
        return;
    }
    if id == 0 && !spend(g, if ignis { 25 } else { 5 }) {
        return;
    }
    set(g, "city.cast", if ignis { 60 } else { 16 });
    write(g, "from", p);
    write(g, "to", q);
    set(g, "city.flight", 12);
    set(g, "city.pending", -1);
    if g.get("city.solved") == 1 {
        return;
    }
    if id == 7 {
        alert(g, SIGN, true);
        return;
    }
    if p[1] < 10. {
        alert(g, p, false)
    }
    if id > 0 && !ignite(&mut [g.get("city.old"), g.get("city.new")], id) {
        set(g, "city.fail", 120);
        set(g, "city.rejected", id);
        return;
    }
    set(g, "city.pending", id);
    set(g, "city.fiery", ignis as i32);
}
fn impact(g: &mut Game<'_>) {
    let id = g.get("city.pending");
    if id < 0 || g.get("city.solved") == 1 {
        return;
    }
    let q = read(g, "to");
    let ignis = g.get("city.fiery") == 1;
    if id > 0 {
        let mut pair = [g.get("city.old"), g.get("city.new")];
        if ignite(&mut pair, id) {
            set(g, "city.old", pair[0]);
            set(g, "city.new", pair[1]);
            set(g, "city.fail", 0);
            if id == 6 {
                set(g, "city.solved", 1);
                set(g, "chapter.end", (!crate::chapters::HEART) as i32);
                for k in [
                    "city.bull",
                    "city.redirect",
                    "city.bolt",
                    "city.wind",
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
        for (i, e) in ECHO.into_iter().enumerate() {
            if dist(q, e) < if ignis { 2.5 } else { 1.1 } && clear(q, e, 0.) {
                let key = if i == 0 { "city.hit0" } else { "city.hit1" };
                set(g, key, g.get(key) + 1);
                if ignis || g.get(key) >= 3 {
                    set(g, "city.echo", g.get("city.echo") | (1 << i))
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
        let (phase, left) = jet_clock(t, i);
        // During cooling, only the rising sparks peek through the grate.
        // Leave the full amber warning and active flames unambiguous.
        let warming = reveal && phase == 0 && dist(p, q) <= REVEAL_RANGE;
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
    for (i, q) in ECHO.into_iter().enumerate() {
        let wind = g.get("city.wind") > 0 && g.get("city.side") == i as i32;
        place(
            g,
            &format!("city-echo-{i}"),
            q,
            if wind { 0.5 } else { 0. },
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
    if g.get("city.flight") == 1 {
        impact(g);
    }
    for k in [
        "city.delay",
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
        set(g, "fps.page", 0)
    }
    let reading = g.get("fps.pose") == 8;
    if reading {
        let d = g.pressed("page_right") as i32 - g.pressed("page_left") as i32;
        set(g, "fps.page", (g.get("fps.page") + d).rem_euclid(if g.get("journey.complete")==1 {6} else {4}))
    } else if !g.held("atlas_confirm") {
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
    cast(g, p, ready);
    if g.get("city.solved") == 0 {
        hazards(g, p, h, t);
        if bull(g, p) || g.get("player.hp") <= 0 {
            set(g, "city.deaths", g.get("city.deaths") + 1);
            set(g, "player.hp", 100);
            set(g, "player.mana", 100);
            reset(g);
            stage(g, HOME, 0.);
            return Ok(());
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
