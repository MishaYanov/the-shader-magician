//! The same four spreads remain available on return trips.
use super::{GOLD, INK, ScreenCanvas, Vec2, WHITE, inventory::text, line};

fn button(x: f32, s: f32) -> [f32; 4] {
    [640. + (x - 47.) * s, 360. + 26. * s, 94. * s, 26. * s]
}

pub(crate) fn travel_hit(pos: [f32; 2], large: bool, forest: bool) -> bool {
    let [x, y, w, h] = button(
        if forest { -100. } else { 100. },
        if large { 1.25 } else { 1. },
    );
    (x..x + w).contains(&pos[0]) && (y..y + h).contains(&pos[1])
}

pub(super) fn spread(c: &mut ScreenCanvas, large: bool, get: impl Fn(&str) -> i32) {
    let s = if large { 1.25 } else { 1. };
    let forest = get("forest.active") == 1;
    let restored = get("forest.solved") == 1;
    let page = get("fps.page");
    let at = |x: f32, y: f32| Vec2::new(640. + x * s, 360. + y * s);
    let (title, footer) = match page {
        0 if get("textura_unlocked") == 1 => ("TEXTURA", "HOLD RMB TO READ THE GRAIN"),
        0 => ("CHROMA", "SAMPLE AND PAINT"),
        1 => ("TRACINGS", "FORGOTTEN FOREST"),
        2 => ("POTIONS", "1 HEALTH     2 MANA"),
        3 if !restored => ("ATLAS", "RESTORE THIS PLACE TO TRAVEL"),
        3 if forest => ("ATLAS", "ENTER   TRAVEL TO COLORLESS VALLEY"),
        3 => ("ATLAS", "ENTER   RESUME IN FORGOTTEN FOREST"),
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
    if page == 0 && get("textura_unlocked") == 1 {
        let center = at(96., 0.);
        c.rect(
            [center.x - 88. * s, center.y - 66. * s, 176. * s, 132. * s],
            INK,
        );
        for (i, words) in [
            "I TRIED TO CARVE",
            "THE SAME TREE",
            "TWICE. EVEN THE",
            "TREES COULD TELL",
            "WHICH ONE I",
            "DID FIRST.",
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
        // The forest uses a camera-attached copy of the actual relief.
        // Keep the original sketch available on the return trip too.
        if !forest {
            let center = at(-96., 0.);
            c.rect(
                [center.x - 60. * s, center.y - 66. * s, 120. * s, 132. * s],
                INK,
            );
            for path in [
                &[
                    (0., -46.),
                    (-17., -29.),
                    (0., -12.),
                    (17., -29.),
                    (0., -46.),
                ][..],
                &[(0., -12.), (0., 47.)],
                &[(0., 14.), (-29., 34.), (-29., 46.)],
                &[(0., 1.), (23., 18.), (23., 31.)],
            ] {
                for pair in path.windows(2) {
                    let point = |(x, y): (f32, f32)| center + Vec2::new(x, -y) * s;
                    line(c, point(pair[0]), point(pair[1]), 3. * s, GOLD);
                }
            }
        }
    } else if page == 1 {
        let seen = get("forest.tracings");
        for (i, dir) in [-1., 1., -1.].into_iter().enumerate() {
            let x = (i as f32 - 1.) * 97.;
            if seen & (1 << i) == 0 {
                continue;
            }
            let p = at(x, 12.);
            c.rect([p.x - 31. * s, p.y - 48. * s, 62. * s, 96. * s], INK);
            for (a, b) in [
                ((0., 32.), (0., -21.)),
                ((0., 6.), (dir * 21., -30.)),
                ((0., 15.), (-dir * 13., -5.)),
            ] {
                line(
                    c,
                    p + Vec2::from(a) * s,
                    p + Vec2::from(b) * s,
                    3. * s,
                    GOLD,
                );
            }
        }
    } else if page == 3 {
        let p = at(0., 0.);
        c.rect([p.x - 205. * s, p.y - 62. * s, 410. * s, 124. * s], INK);
        for (x, label, here) in [(-100., "VALLEY", !forest), (100., "FOREST", forest)] {
            let color = if here { WHITE } else { GOLD };
            text(c, at(x, 12.), label, color, s);
            if !here && restored {
                let [l, t, w, h] = button(x, s);
                c.rect([l, t, w, h], GOLD);
                c.rect([l + 2., t + 2., w - 4., h - 4.], INK);
            }
            text(
                c,
                at(x, 39.),
                if here {
                    "HERE"
                } else if restored {
                    "TRAVEL"
                } else {
                    "LOCKED"
                },
                color,
                s * 0.78,
            );
            let top = at(x, -47.);
            for sign in [-1., 1.] {
                let edge = at(x + sign * 18., -22.);
                line(c, top, edge, 3. * s, color);
                if x < 0. {
                    line(c, edge, at(x + sign * 18., -10.), 3. * s, color);
                } else {
                    line(c, edge, at(x, -22.), 3. * s, color);
                    line(c, at(x, -22.), at(x, -9.), 3. * s, color);
                }
            }
        }
        for j in -4..=4 {
            let x = j as f32 * 10.;
            line(c, at(x, -16.), at(x + 4., -16.), 2. * s, GOLD);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_other_destination_accepts_a_click() {
        for large in [false, true] {
            let s = if large { 1.25 } else { 1. };
            for forest in [false, true] {
                let x = if forest { -100. } else { 100. };
                assert!(travel_hit([640. + x * s, 360. + 39. * s], large, forest));
                assert!(!travel_hit([640. - x * s, 360. + 39. * s], large, forest));
                assert!(!travel_hit([640. + x * s, 360.], large, forest));
            }
        }
    }
}
