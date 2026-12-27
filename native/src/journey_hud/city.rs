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
fn needs(id: i32) -> &'static str {
    match id {
        1 => "NO FIRE NEEDED",
        2 | 3 => "NEEDS COAL",
        4 => "NEEDS FOUNDRY",
        5 => "NEEDS FOUNDRY AND GLASS",
        6 => "NEEDS CLOCKMAKER AND LAMP",
        7 => "DRAW THE BULL",
        _ => "",
    }
}
fn plaque(c: &mut ScreenCanvas, p: Vec2, label: &str, color: Color, s: f32) {
    let w = (label.len() as f32 * 12. + 24.) * s;
    c.rect([p.x - w * 0.5, p.y - 15. * s, w, 30. * s], INK);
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
        let (phase, left) = rules::jet_clock(t, i);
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
        cog(c, gear + Vec2::new(6., -5.) * s, 5. * s, -angle + PI / 8., GOLD);

        // Don't round a live jet down to zero or promise extra safe time.
        let tenths = if phase == 2 { (left + 5) / 6 } else { left / 6 };
        let event = if phase == 2 { "ENDS IN" } else { "FIRE IN" };
        let time = format!("{event} {}.{}S", tenths / 10, tenths % 10);
        text(c, label - Vec2::Y * 2. * s, &time, color, 0.79 * s);
        let full = if phase == 2 { 36. } else { 168. };
        let bar = [label.x - 56. * s, label.y + 8. * s, 112. * s, 2.5 * s];
        c.rect(bar, [0.12, 0.13, 0.18]);
        c.rect([bar[0], bar[1], bar[2] * left as f32 / full, bar[3]], color);
    }
}

pub(super) fn draw(c: &mut ScreenCanvas, s: f32, get: impl Fn(&str) -> i32, vp: Mat4) {
    grates(c, vp, s.min(1.24), &get);
    // Floating cover. Two opposed half-rings show current HP and mana.
    let at = Vec2::new(80., 635.);
    let k = s.min(1.24);
    c.rect([at.x - 49. * k, at.y - 56. * k, 98. * k, 112. * k], GOLD);
    c.rect([at.x - 46. * k, at.y - 53. * k, 92. * k, 106. * k], INK);
    for (side, key, ink) in [(-1., "player.hp", RED), (1., "player.mana", BLUE)] {
        let count = get(key).clamp(0, 100);
        for i in 0..25 {
            let pos = |n: f32| {
                at + Vec2::from_angle(PI * 0.5 - side * (0.08 + n * (PI - 0.16) / 25.)) * 37. * k
            };
            line(
                c,
                pos(i as f32),
                pos(i as f32 + 0.95),
                6. * k,
                if i * 4 < count {
                    ink
                } else {
                    [0.1, 0.12, 0.18]
                },
            );
        }
    }
    text(c, at, "Q", GOLD, k);
    let hp = get("inventory.health");
    let mana = get("inventory.mana");
    text(
        c,
        at + Vec2::Y * 45. * k,
        &format!("{} / {}", hp, mana),
        WHITE,
        k * 0.8,
    );
    if get("ignis_unlocked") == 1 && get("city.solved") == 0 {
        fires(c, Vec2::new(80. + 207. * k, 663.), k, &get);
    }
    let held = get("city.defense");
    let locked = held == Defense::Lumina as i32 || held == Defense::Specula as i32;
    let (attack, tint) = if locked {
        ("RELEASE RMB", WHITE)
    } else if get("ignis.equipped") == 1 {
        ("LMB   IGNIS", GOLD)
    } else if get("mountain.attack") == 1 {
        ("LMB   TERRA", GOLD)
    } else {
        ("LMB   CHROMA", WHITE)
    };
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
    let x = 1260. - 98. * k;
    plaque(c, Vec2::new(x, 634.), attack, tint, k);
    plaque(c, Vec2::new(x, 674.), defense, color, k);
    if get("city.cast") > 0 {
        let fraction = (get("city.cast") as f32
            / if get("ignis.equipped") == 1 {
                60.
            } else if get("mountain.attack") == 1 {
                25.
            } else {
                16.
            })
        .clamp(0., 1.);
        c.rect(
            [x - 76. * k, 634. + 13. * k, 152. * k * fraction, 2. * k],
            tint,
        );
    }
    let target = get("city.target");
    let offer = get("city.offer");
    let msg = match offer {
        1 => "[F]   TAKE IGNIS",
        2 => "[F]   READ DUTY BOOK",
        3 => "[F]   HEALTH POTION",
        4 => "[F]   MANA POTION",
        5 => "[F]   MIRROR LAKE",
        6 => "[F]   ENTER THE HEART OF CREATION",
        _ if get("city.solved")==1 && get("chapter.end")==0 => "FOLLOW THE LIGHTS TO THE IRON SIGN   /   HEART OF CREATION",
        _ if get("city.solved") == 1 => "EMISSION RESTORED    Q   ATLAS",
        _ if get("ignis_unlocked") == 0 => "FIND THE LANTERN AT THE GATE",
        _ if get("ignis.equipped") != 1 && get("city.old") == 0 && get("city.new") == 0 => {
            "HOLD E   EQUIP IGNIS"
        }
        _ if get("city.cast") > 0 || locked || held == Defense::Release as i32 => "",
        _ if (1..=7).contains(&target) => "LMB   IGNIS",
        _ => "",
    };
    if !msg.is_empty() {
        plaque(c, Vec2::new(640., 570.), msg, WHITE, s);
    }
    let failure = get("city.fail") > 0;
    let id = if failure {
        get("city.rejected")
    } else {
        target
    };
    if (1..=7).contains(&id) && get("city.solved") == 0 {
        let detail = if !failure && (id == get("city.old") || id == get("city.new")) {
            "BURNING"
        } else {
            needs(id)
        };
        plaque(
            c,
            Vec2::new(640., 46.),
            &format!("{}   {}", name(id), detail),
            if failure { RED } else { GOLD },
            s,
        );
    }
    if matches!(get("city.bull"), 1 | 2) && get("city.solved") == 0 {
        let diverted = get("city.redirect") == 1;
        plaque(
            c,
            Vec2::new(640., 88.),
            if diverted {
                "BULL   TO SIGN"
            } else {
                "BULL   CHARGE"
            },
            if diverted { GOLD } else { RED },
            s,
        );
    }
}

#[test]
fn only_active_textura_reveals_nearby_unsolved_grates() {
    let check = |held, solved, x| {
        let mut c = ScreenCanvas::new([1280., 720.]);
        let vp = Mat4::orthographic_rh(7., 31., 14., -14., -10., 10.)
            * Mat4::from_rotation_x(-PI * 0.5);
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
