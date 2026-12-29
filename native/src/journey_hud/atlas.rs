//! The unlocked spreads remain available on return trips.
use super::{GOLD, INK, ScreenCanvas, Vec2, WHITE, inventory::text, line};

fn button(x: f32, s: f32) -> [f32; 4] {
    [640. + (x - 47.) * s, 360. + 26. * s, 94. * s, 26. * s]
}

pub(crate) fn travel_hit(pos: [f32; 2], large: bool) -> bool {
    let [x, y, w, h] = button(0., if large { 1.25 } else { 1. });
    (x..x + w).contains(&pos[0]) && (y..y + h).contains(&pos[1])
}

pub(super) fn spread(c: &mut ScreenCanvas, large: bool, get: impl Fn(&str) -> i32) {
    let s = if large { 1.25 } else { 1. };
    let target = get("atlas.target");
    let page = get("fps.page");
    let at = |x: f32, y: f32| Vec2::new(640. + x * s, 360. + y * s);
    if get("city.active") == 1 && matches!(page, 0 | 1) {
        super::city::spread(c, s, get);
        return;
    }
    let chapel = get("chapel.active") == 1 && page == 0;
    let lake = get("lake.active") == 1;
    let specula = get("specula_unlocked") == 1;
    let float = get("lake.float") == 1;
    let cave = get("caverns.active") == 1;
    let velora = get("velora.unlocked") == 1;
    let glass = get("caverns.hourglass") == 1;
    let (title, footer) = match page {
        3 if get("time_restored")==0 && matches!(target,1..=3) && get(["","deer.dead","horse.dead","goat.dead"][target as usize])==1 => ("ATLAS","A LIFE STILL WAITS HERE"),
        4 if get("time_restored")==1 => ("LUMINA","HOLD RMB TO HEAL"),
        0 if chapel && get("lumina_unlocked") == 1 => ("LUMINA", "RMB LINK RODS   HOLD TO HEAL"),
        0 if chapel => ("CHAPEL OF LIGHT", "THE KNEELING FIGURE"),
        0 if lake && specula => ("SPECULA", "HOLD RMB AND AIM WITH THE MOUSE"),
        0 if lake => ("MIRROR LAKE", "THE MISSING PAGE"),
        1 if lake && float => ("FISHING FLOAT", "MIRROR LAKE"),
        1 if lake => ("THE FISHERMAN", "BY THE HUT"),
        0 if cave && velora => ("VELORA", "HOLD SHIFT TO HOVER   RELEASE TO WALK"),
        0 if cave => ("CRYSTAL CAVERNS", "THE GEMCUTTER LEFT ONE STONE UNFINISHED"),
        1 if cave && glass => ("SANDGLASS", "ONE GRAIN TO GO."),
        1 if cave => ("THE SAFE LEDGE", "BEFORE THE CHASE"),
        0 if get("terra_unlocked") == 1 && get("mountain.active") == 1 => {
            ("TERRA", "LMB RAISE   RMB LOWER")
        }
        0 if get("textura_unlocked") == 1 => ("TEXTURA", "HOLD RMB TO REVEAL   F TO MOVE BRANCHES"),
        0 => ("CHROMA", "SAMPLE AND PAINT"),
        1 if get("textura_unlocked") == 1 => ("TRACINGS", "READ FROM THE ROOT TO THE CROWN"),
        1 => ("TRACINGS", "FORGOTTEN FOREST"),
        2 => ("POTIONS", "1 HEALTH     2 MANA"),
        3 if target == 0 => ("ATLAS", "NO ROUTE AVAILABLE"),
        3 => ("ATLAS", "UP / DOWN   SELECT     ENTER   TRAVEL"),
        4 if get("lumina_unlocked") == 1 => ("LUMINA", "HOLD RMB TO HEAL OR REVIVE"),
        _ => return,
    };
    for (y, label, color) in [
        (-185., title, GOLD),
        (180., footer, WHITE),
        (212., "A / D   TURN PAGE     Q   CLOSE", GOLD),
    ] {
        let w = (12. * label.len() as f32 + 28.) * s;
        c.rect([640. - w / 2., at(0., y).y - 15. * s, w, 30. * s], INK);
        text(c, at(0., y), label, color, s);
    }
    if chapel {
        let lines: &[&str] = if get("lumina_unlocked") == 1 {
            &["SIX RAYS IN MY HANDS.", "ONE FADES WITH EACH LINK.", "THE DOOR NEEDS ONE."]
        } else {
            &["I LEFT A LITTLE SUN IN STONE."]
        };
        c.rect([640. - 184. * s, 360. - 65. * s, 368. * s, 130. * s], INK);
        for (i, label) in lines.iter().enumerate() {
            text(c, at(0., (i as f32 - (lines.len()-1) as f32 * 0.5) * 30.), label, WHITE, s);
        }
    } else if lake && (page == 0 || page == 1) {
        let lines: &[&str] = match page {
            0 if specula => &[
                "REFLECT MOONLIGHT INTO THE BELLS.",
                "RETURN BOLTS THROUGH THE RINGS.",
                "LIGHT IS FREE. BOLTS COST 10 MANA.",
            ],
            0 => &["I LEFT THE PIER EMPTY.", "WHO IS HOLDING MY PAGE?"],
            _ if float => &["I MADE THIS ONE MUCH TOO", "ATTRACTIVE TO THE DUCKS."],
            _ => &["A RIPPLE BESIDE THE HUT."],
        };
        let half = (lines.len() as f32 - 1.) * 15.;
        c.rect([640. - 230. * s, 360. - (half + 22.) * s, 460. * s, (half + 22.) * 2. * s], INK);
        for (i, line) in lines.iter().enumerate() {
            text(c, at(0., i as f32 * 30. - half), line, if specula && page == 0 { GOLD } else { WHITE }, s);
        }
    } else if cave && page == 0 {
        c.rect([640. - 250. * s, 360. - 64. * s, 500. * s, 128. * s], INK);
        if velora {
            for (i, label) in [
                "BLUE     WALK ON IT. HOVER THROUGH.",
                "PURPLE   HOVER ON IT. WALK THROUGH.",
                "BASALT HOLDS IN BOTH STATES.",
            ].iter().enumerate() {
                text(c, at(0., (i as f32 - 1.) * 32.), label, GOLD, s);
            }
        } else {
            text(c, at(0., 0.), "F   TAKE THE GLOWING STONE", GOLD, s);
        }
    } else if cave && page == 1 {
        c.rect([640. - 150. * s, 360. - 110. * s, 300. * s, 220. * s], INK);
        let ink = if glass { GOLD } else { [0.4, 0.44, 0.52] };
        for side in [-1., 1.] {
            line(c, at(-56., 80. * side), at(56., 80. * side), 5. * s, ink);
            for x in [-46., 46.] {
                line(c, at(x, 77. * side), at(0., 0.), 3. * s, ink);
            }
        }
        if glass {
            for row in 0..12 {
                let w = (row + 1) as f32 * 3.;
                let y = 43. + row as f32 * 2.8;
                line(c, at(-w, y), at(w, y), 3. * s, GOLD);
            }
            line(c, at(0., 15.), at(0., 20.), 5. * s, WHITE);
        }
    } else if page == 0 && get("terra_unlocked") == 1 && get("mountain.active") == 1 {
        c.rect([640. - 180. * s, 360. - 42. * s, 360. * s, 84. * s], INK);
        text(c, at(0., -14.), "I LIFTED ONE STONE.", WHITE, s);
        text(c, at(0., 14.), "ITS NEIGHBOURS FOLLOWED.", GOLD, s);
        for (y, label) in [
            (78., "AIM AT THE MIDDLE OF THREE STONES"),
            (110., "A / D SHIFT THE GROUP AT THE BANK"),
            (142., "LEVEL THE STONES WITH BOTH BANKS"),
        ] {
            c.rect(
                [640. - 230. * s, at(0., y).y - 14. * s, 460. * s, 28. * s],
                INK,
            );
            text(c, at(0., y), label, WHITE, s);
        }
    } else if page == 0 && get("textura_unlocked") == 1 {
        let instruction = "THE WOODCARVER   ORIGINAL";
        let w = (instruction.len() as f32 * 12. + 28.) * s;
        c.rect([640. - w / 2., at(0., 145.).y - 15. * s, w, 30. * s], INK);
        text(c, at(0., 145.), instruction, WHITE, s);
        let center = at(96., 21.);
        c.rect(
            [640. - 184. * s, center.y - 100. * s, 368. * s, 200. * s],
            INK,
        );
        for (i, words) in [
            "I CUT AWAY",
            "A BRANCH.",
            "FIND ITS SHAPE",
            "ON THE STONE.",
            "ROOT TO CROWN.",
        ]
        .iter()
        .enumerate()
        {
            text(
                c,
                center + Vec2::Y * (i as f32 - 2.5) * 18. * s,
                words,
                WHITE,
                0.82 * s,
            );
        }
        carving(c, at(-85., 21.), 120. * s, 0, 0.);
    } else if page == 1 {
        let seen = get("forest.tracings");
        for i in 0..3 {
            let p = at((i as f32 - 1.) * 141., 8.);
            c.rect([p.x - 68. * s, p.y - 83. * s, 136. * s, 166. * s], INK);
            if seen & (1 << i) != 0 {
                tracing(c, p, 105. * s, i);
            }
        }
    } else if page == 4 {
        c.rect([640. - 245. * s, 360. - 133. * s, 490. * s, 266. * s], INK);
        for (i, label) in [
            "I LEFT A LITTLE SUN IN STONE.",
            "SIX RAYS. ONE LOST AT EVERY LINK.",
            "SAVE ONE FOR THE DOOR.",
            "",
            "HEAL   30 MANA",
            "IN RESTORED LANDS AIM AT A FALLEN",
            "ANIMAL TO BRING IT BACK FOR FREE.",
        ]
        .iter()
        .enumerate()
        {
            text(
                c,
                at(0., (i as f32 - 3.) * 32.),
                label,
                if i == 0 || i == 4 { GOLD } else { WHITE },
                s,
            );
        }
    } else if page == 3 {
        let p = at(0., 0.);
        c.rect([p.x - 205. * s, p.y - 62. * s, 410. * s, 124. * s], INK);
        let label = match target {
            1 => "COLORLESS VALLEY",
            2 => "FORGOTTEN FOREST",
            3 => "HOLLOW MOUNTAINS",
            4 => "CHAPEL OF LIGHT",
            5 => "CRYSTAL CAVERNS",
            6 => "MIRROR LAKE",
            7 => "ETERNAL CITY",
            8 => "HEART OF CREATION",
            _ => "LOCKED",
        };
        text(c, at(0., -12.), label, GOLD, s);
        if target != 0 {
            let [l, t, w, h] = button(0., s);
            c.rect([l, t, w, h], GOLD);
            c.rect([l + 2., t + 2., w - 4., h - 4.], INK);
            text(c, at(0., 39.), "TRAVEL", WHITE, s * 0.78);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn travel_hit_matches_button() {
        for large in [false, true] {
            let s = if large { 1.25 } else { 1. };
            assert!(travel_hit([640., 360. + 39. * s], large));
            assert!(!travel_hit([640. + 100. * s, 360. + 39. * s], large));
            assert!(!travel_hit([640., 360.], large));
        }
    }
}

// Use the identical cuts and rotation for the crossing and its journal slot.
pub(super) fn tracing(c: &mut ScreenCanvas, center: Vec2, scale: f32, fork: usize) {
    let rotation = if fork == 1 { std::f32::consts::FRAC_PI_2 } else { 0. };
    carving(c, center, scale, [2, 4, 5][fork], rotation);
}

// The stroke layout mirrors the original, rotated and cut reliefs in missing_branch.py.
fn carving(c: &mut ScreenCanvas, center: Vec2, scale: f32, cut: i32, rotation: f32) {
    let (sin, cos) = rotation.sin_cos();
    let point = |x: f32, y: f32| center + Vec2::new(x * cos - y * sin, -x * sin - y * cos) * scale;
    let width = scale * 0.024;
    let mut stroke = |a: (f32, f32), b: (f32, f32), wood: bool| {
        line(
            c,
            point(a.0, a.1),
            point(b.0, b.1),
            width,
            if wood { GOLD } else { WHITE },
        );
    };
    stroke((0., -0.395), (0., 0.602), false);
    for (i, (x, y, sides)) in [
        (0., -0.503, 4),
        (-0.323, -0.11, 3),
        (0.323, 0.203, 18),
        (-0.323, 0.516, 4),
    ]
    .into_iter()
    .enumerate()
    {
        if i > 0 {
            if cut & (1 << (i - 1)) != 0 {
                continue;
            }
            let stem = (i as f32 - 2.) * 0.313;
            stroke((0., stem), (x * 0.44, stem + 0.04), true);
            stroke((x * 0.44, stem + 0.04), (x * 0.81, stem + 0.152), true);
        }
        let r = if i == 0 { 0.108 } else { 0.086 };
        let vertex = |j: i32| {
            let (s, t) = (std::f32::consts::TAU * j as f32 / sides as f32).sin_cos();
            (x + r * s, y + r * t)
        };
        for j in 0..sides {
            stroke(vertex(j), vertex(j + 1), i != 0);
        }
    }
}
