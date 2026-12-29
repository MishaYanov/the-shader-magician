//! Overhead Grimoire and workshop plaques. Order is always left to right.
use super::{BLUE, Color, GOLD, INK, RED, ScreenCanvas, Vec2, WHITE, inventory::text, line};
use glam::{Mat4, Vec4};
use std::f32::consts::PI;

#[allow(dead_code)]
#[path = "../../../gameplay/areas/eternal-city/city_rules.rs"]
mod rules;
use rules::Defense;

const JADE: Color = [0.16, 1., 0.64];

fn name(id: i32) -> &'static str {
    match id {
        1 => "COAL",
        2 => "FOUNDRY",
        3 => "GLASS",
        4 => "CLOCKMAKER",
        5 => "LAMP",
        6 => "TOWER",
        7 => "IRON SIGN",
        _ => "-",
    }
}
// The queue owns the dependencies. A workshop whose sources are burning
// is ready even if the player still needs to release Shift before casting.
fn workshop(id: i32, pair: [i32; 2]) -> (String, Color) {
    if id == 7 {
        return ("IRON SIGN   DRAW THE BULL".into(), GOLD);
    }
    if pair.contains(&id) {
        return (format!("{}   BURNING", name(id)), GOLD);
    }
    let mut missing = rules::sources(id)
        .unwrap_or_default()
        .iter()
        .filter(|item| !pair.contains(item));
    let Some(&a) = missing.next() else {
        return (format!("{}   READY", name(id)), JADE);
    };
    let detail = if let Some(&b) = missing.next() {
        format!("{} AND {}", name(a), name(b))
    } else {
        name(a).to_owned()
    };
    (format!("{}   NEEDS {}", name(id), detail), GOLD)
}

// The book, fire order, interaction and spells share a bottom margin.
// Only an active hazard can claim the top edge of the screen.
fn plaque(c: &mut ScreenCanvas, p: Vec2, label: &str, color: Color, s: f32) {
    let w = (label.len() as f32 * 12. + 26.) * s;
    c.rect([p.x - w * 0.5, p.y - 15. * s, w, 30. * s], INK);
    c.rect([p.x - w * 0.5, p.y - 15. * s, 2. * s, 30. * s], color);
    text(c, p, label, color, s);
}
fn fires(c: &mut ScreenCanvas, p: Vec2, s: f32, get: impl Fn(&str) -> i32) {
    for (side, label, key, tint) in [
        (-1., "OLDER", "city.old", GOLD),
        (1., "NEWER", "city.new", WHITE),
    ] {
        let mid = p + Vec2::X * side * 72. * s;
        c.rect([mid.x - 71. * s, mid.y - 25. * s, 142. * s, 50. * s], INK);
        text(c, mid - Vec2::Y * 11. * s, label, tint, s * 0.78);
        text(c, mid + Vec2::Y * 10. * s, name(get(key)), WHITE, s);
    }
}
pub(super) fn spread(c: &mut ScreenCanvas, s: f32, get: impl Fn(&str) -> i32) {
    let mid = Vec2::new(640., 360.);
    c.rect([640. - 255. * s, 360. - 194. * s, 510. * s, 388. * s], INK);
    let page = get("fps.page");
    let lines: &[&str] = match page {
        0 if get("ignis_unlocked") == 1 => &[
            "IGNIS",
            "TWO WORKSHOPS CAN BURN AT ONCE.",
            "A THIRD FIRE PUTS OUT THE OLDEST.",
            "WORKSHOPS AND SIGNS ARE FREE.",
            "A FIREBALL COSTS 25 MANA.",
            "RING THE SIGN TO DRAW THE BULL.",
            "A HIT COOLS BOTH EAST GRATES.",
            "TEXTURA REVEALS GRATE TIMING.",
        ],
        0 => &["ETERNAL CITY", "ONE EMBER LEFT IN THE GATE LANTERN."],
        _ if get("city.book") == 1 => &[
            "DUTY BOOK",
            "MY OWN HANDWRITING.",
            "APPARENTLY I HAVE TOMORROW OFF.",
        ],
        _ => &["THE LAMPLIGHTER", "A STOOL BESIDE THE STREET."],
    };
    for (i, label) in lines.iter().enumerate() {
        text(
            c,
            mid + Vec2::Y * (-164. + i as f32 * 30.) * s,
            label,
            if i == 0 || i >= 2 { GOLD } else { WHITE },
            s,
        );
    }
    fires(c, mid + Vec2::Y * 98. * s, s, &get);
    text(
        c,
        mid + Vec2::Y * 164. * s,
        "A / D   TURN PAGE     Q   CLOSE",
        WHITE,
        s,
    );
}

// Two meshing wheels turn with each grate's valve. Project only the danger
// corners so the mage, the landing and the current flame remain visible.
fn cog(c: &mut ScreenCanvas, center: Vec2, r: f32, angle: f32, color: Color) {
    for i in 0..24 {
        let spoke = |k: i32| center + Vec2::from_angle(angle + k as f32 * PI / 12.) * r;
        line(c, spoke(i), spoke(i + 1), r * 0.19, color);
        if i % 3 == 0 {
            let v = spoke(i) - center;
            line(c, center + v * 0.90, center + v * 1.28, r * 0.34, color);
            if i % 6 == 0 {
                line(c, center, spoke(i), r * 0.14, color);
            }
        }
    }
}

fn grates(c: &mut ScreenCanvas, vp: Mat4, s: f32, get: &impl Fn(&str) -> i32) {
    if get("city.defense") != Defense::Textura as i32 || get("city.solved") != 0 {
        return;
    }
    let player = [get("city.x") as f32 / 1000., get("city.z") as f32 / 1000.];
    let t = get("city.tick");
    for (i, q) in rules::GRATES.into_iter().enumerate() {
        if rules::dist(player, q) > rules::REVEAL_RANGE {
            continue;
        }
        let project = |x, z| {
            let v = vp * Vec4::new(q[0] + x, 0.09, q[1] + z, 1.);
            Vec2::new(640. * (1. + v.x / v.w), 360. * (1. + v.y / v.w))
        };
        let (phase, left) = rules::jet_clock(t, i, get("city.bellows"));
        let color = match phase {
            2 => [1., 0.19, 0.09],
            1 => GOLD,
            _ => JADE,
        };
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                let tip = project(1.97 * x, 0.75 * z);
                for end in [project(1.48 * x, 0.75 * z), project(1.97 * x, 0.34 * z)] {
                    line(c, tip, end, 5., INK);
                    line(c, tip, end, 2.5, color);
                }
            }
        }

        // Place the readout on the far side of the machinery, away from the mage.
        let side = if q[0] >= player[0] { 1. } else { -1. };
        let edge = project(1.97 * side, 0.);
        let at = edge + Vec2::X * side * 93. * s;
        let gear = at - Vec2::X * side * 63. * s;
        let label = at + Vec2::X * side * 19. * s;
        line(c, edge, gear, 5. * s, INK);
        line(c, edge, gear, 2. * s, color);
        c.rect([at.x - 80. * s, at.y - 16. * s, 160. * s, 32. * s], INK);
        let angle = (t % 204) as f32 * PI / 102.;
        cog(c, gear + Vec2::new(-5., 3.) * s, 7. * s, angle, color);
        cog(
            c,
            gear + Vec2::new(6., -5.) * s,
            5. * s,
            -angle + PI / 8.,
            GOLD,
        );

        // Don't round a live jet down to zero or promise extra safe time.
        let tenths = if phase == 2 { (left + 5) / 6 } else { left / 6 };
        let event = if phase == 2 { "ENDS IN" } else { "FIRE IN" };
        let time = format!("{event} {}.{}S", tenths / 10, tenths % 10);
        text(c, label - Vec2::Y * 2. * s, &time, color, 0.79 * s);
        let full = if phase == 2 { 36. } else { 168. };
        let bar = [label.x - 56. * s, label.y + 8. * s, 112. * s, 2.5 * s];
        c.rect(bar, [0.12, 0.13, 0.18]);
        c.rect(
            [
                bar[0],
                bar[1],
                bar[2] * (left as f32 / full).min(1.),
                bar[3],
            ],
            color,
        );
    }
}

fn attack_prompt(get: &impl Fn(&str) -> i32, locked: bool) -> (&'static str, Color) {
    match get("city.cast_hint") {
        rules::RELEASE_SHIFT => ("RELEASE SHIFT", WHITE),
        _ if locked => ("RELEASE RMB", WHITE),
        rules::CLICK_AGAIN => ("CLICK LMB AGAIN", WHITE),
        rules::OUT_OF_RANGE => ("OUT OF RANGE", RED),
        rules::OBSTRUCTED => ("PATH BLOCKED", WHITE),
        _ if get("ignis.equipped") == 1 => ("LMB   IGNIS", GOLD),
        _ if get("mountain.attack") == 1 => ("LMB   TERRA", GOLD),
        _ => ("LMB   CHROMA", WHITE),
    }
}

// A silver broken circle belongs only to the player. Keep the staff and
// book clear of it. Green square corners identify the actual snapped target.
fn aim_marks(c: &mut ScreenCanvas, vp: Mat4, get: &impl Fn(&str) -> i32, ready: bool) {
    let screen = |x: f32, y: f32, z: f32| {
        let v = vp * Vec4::new(x, y, z, 1.);
        Vec2::new(640. * (1. + v.x / v.w), 360. * (1. + v.y / v.w))
    };
    let x = get("city.x") as f32 * 0.001;
    let z = get("city.z") as f32 * 0.001;
    let center = screen(x, 0.88, z);
    let silver = [0.67, 0.94, 1.];
    let mut stroke = |a, b, tint| {
        line(c, a, b, 5.5, INK);
        line(c, a, b, 2.6, tint);
    };
    for side in [-1., 1.] {
        let arc = |i: i32| {
            let a = (i as f32 - 6.) * 0.15;
            center + Vec2::new(side * a.cos(), a.sin()) * 31.
        };
        for i in 0..12 {
            stroke(arc(i), arc(i + 1), silver);
        }
    }
    let offset = [
        get("city.aimx") as f32 * 0.001,
        get("city.aimz") as f32 * 0.001,
    ];
    let ([u, v], _, blocked) = rules::cast_target([x, z], offset, get("ignis.equipped") == 1);
    let facing = screen(u, 0.88, v) - center;
    if let Some(dir) = facing.try_normalize() {
        for side in [-1., 1.] {
            stroke(
                center + dir * 39.,
                center + dir * 31. + dir.perp() * side * 6.,
                silver,
            );
        }
    }
    // Project the exact floor hit again over roofs. The cross is visible
    // before a blocked click, without filling the street with a guide line.
    let hit = screen(u, 0., v);
    if hit.distance(center) > 19. {
        let tint = if blocked != 0 { RED } else if ready { GOLD } else { WHITE };
        for sign in [-1., 1.] {
            if blocked != 0 {
                let d = Vec2::new(7., sign * 7.);
                stroke(hit - d, hit + d, tint);
            } else {
                let tip = hit + Vec2::X * sign * 10.;
                stroke(tip, hit + Vec2::Y * 10., tint);
                stroke(tip, hit - Vec2::Y * 10., tint);
            }
        }
    }
    let id = get("city.target");
    if !(1..=7).contains(&id) || get("city.solved") != 0 {
        return;
    }
    let [tx, tz] = rules::WORKS[(id - 1) as usize];
    let target = screen(tx, 1.5, tz);
    let r = (screen(tx + 1.48, 1.5, tz).x - target.x)
        .abs()
        .clamp(32., 55.);
    let tint = if ready { JADE } else { WHITE };
    for dx in [-1., 1.] {
        for dy in [-1., 1.] {
            let tip = target + Vec2::new(dx, dy) * r;
            stroke(tip, tip - Vec2::X * dx * 12., tint);
            stroke(tip, tip - Vec2::Y * dy * 12., tint);
        }
    }
}

fn cover(c: &mut ScreenCanvas, k: f32, get: &impl Fn(&str) -> i32) {
    let at = Vec2::new(18. + 40. * k, 704. - 45. * k);
    c.rect([at.x - 40. * k, at.y - 45. * k, 80. * k, 90. * k], GOLD);
    c.rect([at.x - 37. * k, at.y - 43. * k, 75. * k, 86. * k], INK);
    if get("city.new") != 0 && get("city.solved") == 0 {
        // The left fire is the one the next ignition will displace. Keep
        // this in the same order as the open Grimoire, including one fire.
        let s = 0.91 * k;
        fires(
            c,
            Vec2::new(at.x + 40. * k + 144. * s, 704. - 25. * s),
            s,
            get,
        );
    }
    let dial = at - Vec2::Y * 8. * k;
    for (side, key, ink) in [(-1., "player.hp", RED), (1., "player.mana", BLUE)] {
        let count = get(key).clamp(0, 100);
        for i in 0..25 {
            let pos = |n: f32| {
                dial + Vec2::from_angle(PI * 0.5 - side * (0.08 + n * (PI - 0.16) / 25.)) * 27. * k
            };
            line(
                c,
                pos(i as f32),
                pos(i as f32 + 1.),
                5. * k,
                if i * 4 < count {
                    ink
                } else {
                    [0.1, 0.12, 0.18]
                },
            );
        }
    }
    text(c, dial, "Q", GOLD, k);
    for (side, key, ink) in [
        (-1., "inventory.health", [1., 0.32, 0.28]),
        (1., "inventory.mana", BLUE),
    ] {
        text(
            c,
            at + Vec2::new(16. * side, 33.) * k,
            &get(key).to_string(),
            ink,
            k * 0.9,
        );
    }
}

// A rejected cast has priority until its return stroke dies away. Never
// repeat the equipped spell here. It always has its own line on the right.
fn focus(get: &impl Fn(&str) -> i32) -> Option<(String, Color)> {
    let failure = get("city.fail") > 0;
    let target = if failure {
        get("city.rejected")
    } else {
        get("city.target")
    };
    let solved = get("city.solved") == 1;
    if !solved
        && (failure || get("city.offer") == 0)
        && (1..=7).contains(&target)
        && (failure || target != 7 || (get("city.redirect") == 0 && get("city.bellows") == 0))
    {
        let (msg, color) = workshop(target, [get("city.old"), get("city.new")]);
        return Some((msg, if failure { [1., 0.25, 0.22] } else { color }));
    }
    let msg = match get("city.offer") {
        1 => "[F]  TAKE IGNIS",
        2 => "[F]  READ DUTY BOOK",
        3 => "[F]  HEALTH POTION",
        4 => "[F]  MANA POTION",
        5 => "[F]  MIRROR LAKE",
        6 => "[F]  ENTER THE HEART OF CREATION",
        _ if solved && get("chapter.end") == 0 => "FOLLOW THE LIGHTS TO THE SIGN",
        _ if solved => "EMISSION RESTORED    Q   ATLAS",
        _ if get("ignis_unlocked") == 0 => "FIND THE LANTERN AT THE GATE",
        _ if get("ignis.equipped") != 1 && get("city.new") == 0 => "HOLD E   EQUIP IGNIS",
        _ => return None,
    };
    Some((msg.to_owned(), WHITE))
}

fn hazard(c: &mut ScreenCanvas, k: f32, get: &impl Fn(&str) -> i32) {
    if get("city.solved") != 0 {
        return;
    }
    let cool = get("city.bellows");
    let bull = get("city.bull");
    let (label, color, progress) = if cool > 0 {
        let tenths = cool / 6;
        (
            format!("EAST GRATES COOL   {}.{}S", tenths / 10, tenths % 10),
            JADE,
            cool as f32 / rules::BELLOWS as f32,
        )
    } else if bull == 0 && get("city.search") > 0 && get("city.redirect") != 0 {
        ("BULL CIRCLING TO SIGN".to_owned(), GOLD, 0.)
    } else if matches!(bull, 1 | 2) {
        let (label, color) = match (get("city.redirect"), bull) {
            (1, _) => ("BULL TO SIGN", GOLD),
            (_, 1) => ("BULL READYING", [1., 0.25, 0.22]),
            _ => ("BULL CHARGING", [1., 0.25, 0.22]),
        };
        (
            label.to_owned(),
            color,
            if bull == 1 {
                1. - get("city.delay") as f32 / 90.
            } else {
                1.
            },
        )
    } else {
        return;
    };
    let width = (label.len() as f32 * 12. + 26.) * k;
    let at = Vec2::new(1262. - 0.5 * width, 16. + 15. * k);
    plaque(c, at, &label, color, k);
    c.rect(
        [
            1262. - width,
            at.y + 13. * k,
            width * progress.clamp(0., 1.),
            2. * k,
        ],
        color,
    );
}

pub(super) fn draw(c: &mut ScreenCanvas, s: f32, get: impl Fn(&str) -> i32, vp: Mat4) {
    let k = s.min(1.24);
    grates(c, vp, k, &get);
    cover(c, k, &get);
    let held = get("city.defense");
    let locked = held == Defense::Lumina as i32 || held == Defense::Specula as i32;
    let (attack, tint) = attack_prompt(&get, locked);
    let ready =
        !locked && get("city.cast") == 0 && get("city.cast_hint") == 0 && get("city.hover") == 0;
    aim_marks(c, vp, &get, ready);
    let (defense, color) = if get("city.flash") > 0 {
        ("DEFLECTED", WHITE)
    } else if held == Defense::Release as i32 {
        ("RELEASE RMB", GOLD)
    } else if held == Defense::Textura as i32 {
        ("TEXTURA ON", JADE)
    } else if get("city.ward") == 1 {
        if get("player.mana") < 10 {
            ("LOW MANA", RED)
        } else {
            ("REFLECTING", BLUE)
        }
    } else if get("city.heal") > 0 {
        if get("player.mana") < 25 {
            ("LOW MANA", RED)
        } else {
            ("HEALING", GOLD)
        }
    } else if held == Defense::Lumina as i32 {
        ("LUMINA ON", WHITE)
    } else if get("specula.equipped") == 1 {
        ("RMB   SPECULA", BLUE)
    } else if get("lumina.equipped") == 1 {
        ("RMB   LUMINA", WHITE)
    } else {
        ("RMB   TEXTURA", WHITE)
    };
    let right = Vec2::new(1262. - 103. * k, 704. - 31. * k);
    c.rect(
        [right.x - 103. * k, right.y - 31. * k, 206. * k, 62. * k],
        INK,
    );
    text(c, right - Vec2::Y * 13. * k, attack, tint, k);
    text(c, right + Vec2::Y * 13. * k, defense, color, k);
    if get("city.cast") > 0 {
        let full = if get("ignis.equipped") == 1 {
            60.
        } else if get("mountain.attack") == 1 {
            25.
        } else {
            16.
        };
        let fraction = (get("city.cast") as f32 / full).clamp(0., 1.);
        c.rect(
            [right.x - 90. * k, right.y - k, 180. * k * fraction, 2. * k],
            tint,
        );
    }
    if let Some((msg, color)) = focus(&get) {
        // Even the widest large-text target fits between the book and spells.
        plaque(c, Vec2::new(640. + 68. * k, right.y), &msg, color, k);
    }
    hazard(c, k, &get);
}

#[test]
fn city_cast_prompt_describes_the_next_input_on_a_valid_workshop() {
    let cue = |hint, locked| {
        attack_prompt(
            &|k| match k {
                "city.cast_hint" => hint,
                "ignis.equipped" => 1,
                _ => 0,
            },
            locked,
        )
        .0
    };
    assert_eq!(cue(rules::RELEASE_SHIFT, false), "RELEASE SHIFT");
    assert_eq!(cue(rules::CLICK_AGAIN, false), "CLICK LMB AGAIN");
    assert_eq!(cue(0, false), "LMB   IGNIS");
    assert_eq!(cue(rules::OUT_OF_RANGE, false), "OUT OF RANGE");
    assert_eq!(cue(rules::OBSTRUCTED, false), "PATH BLOCKED");
    assert_eq!(cue(0, true), "RELEASE RMB");
}

#[test]
fn only_active_textura_reveals_nearby_unsolved_grates() {
    let check = |held, solved, x| {
        let mut c = ScreenCanvas::new([1280., 720.]);
        let vp =
            Mat4::orthographic_rh(7., 31., 14., -14., -10., 10.) * Mat4::from_rotation_x(-PI * 0.5);
        grates(&mut c, vp, 1., &|key| match key {
            "city.defense" => held as i32,
            "city.solved" => solved,
            "city.x" => x,
            _ => 0,
        });
        !c.vertices().is_empty()
    };
    assert!(check(Defense::Textura, 0, 19000));
    assert!(!check(Defense::Textura, 0, 0));
    assert!(!check(Defense::Textura, 1, 19000));
    assert!(!check(Defense::Release, 0, 19000));
    assert!(!check(Defense::Specula, 0, 19000));
}

#[test]
fn grimoire_shows_distinct_ordered_fires() {
    let render = |old, new| {
        let mut c = ScreenCanvas::new([1280., 720.]);
        spread(&mut c, 1.25, |key| match key {
            "city.old" => old,
            "city.new" => new,
            "ignis_unlocked" => 1,
            _ => 0,
        });
        c.vertices().iter().map(|v| v.uv).collect::<Vec<_>>()
    };
    assert_ne!(render(2, 3), render(3, 2));
}

#[test]
fn the_fire_queue_and_context_prompt_leave_the_street_clear() {
    for scale in [1.0, 1.24] {
        for (id, offer) in [
            (1, 0),
            (2, 0),
            (3, 0),
            (4, 0),
            (5, 0),
            (6, 0),
            (7, 0),
            (0, 6),
        ] {
            let (label, _) = focus(&|key| match key {
                "city.target" => id,
                "city.offer" => offer,
                _ => 0,
            })
            .unwrap();
            let center = 640. + 68. * scale;
            let half = (6. * label.len() as f32 + 13.) * scale;
            assert!(center - half > 18. + (80. + 288. * 0.91) * scale);
            assert!(center + half < 1262. - 206. * scale);
        }
    }
    let read = |key: &str| match key {
        "city.target" => 7,
        "city.redirect" | "ignis.equipped" | "ignis_unlocked" => 1,
        _ => 0,
    };
    assert!(focus(&read).is_none());
}

#[test]
fn tower_shows_only_missing_fires_and_the_exit_follows_the_build() {
    assert_eq!(workshop(6, [4, 5]).0, "TOWER   READY");
    assert_eq!(workshop(6, [2, 5]).0, "TOWER   NEEDS CLOCKMAKER");
    assert_eq!(workshop(5, [3, 5]).0, "LAMP   BURNING");
    let message = |end, offer| {
        focus(&|key| match key {
            "city.solved" => 1,
            "city.target" => 6,
            "city.offer" => offer,
            "chapter.end" => end,
            _ => 0,
        })
        .unwrap()
        .0
    };
    assert_eq!(message(0, 0), "FOLLOW THE LIGHTS TO THE SIGN");
    assert_eq!(message(0, 6), "[F]  ENTER THE HEART OF CREATION");
    assert_eq!(message(1, 0), "EMISSION RESTORED    Q   ATLAS");
}
