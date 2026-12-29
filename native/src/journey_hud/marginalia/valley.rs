//! The frontispiece and pigment leaf precede the Forest's first tracing.
use super::{GOLD, INK, ScreenCanvas, Vec2, line, text};

const INK_WASH: [f32; 3] = [0.26, 0.19, 0.12];
const PAINT: [[f32; 3]; 3] = [[1., 0.61, 0.04], [0.04, 0.25, 1.], [1., 0.045, 0.04]];

fn sketch(c: &mut ScreenCanvas, p: Vec2, s: f32, paths: &[&[(i8, i8)]]) {
    let at = |(x, y): (i8, i8)| p + Vec2::new(x as f32, y as f32) * s;
    for path in paths {
        for points in path.windows(2) {
            line(c, at(points[0]), at(points[1]), 2.6 * s, INK);
        }
    }
}

// Echo the actual bench. The owl's two eyes, pointed trees, and hanging
// paint pail identify the easel without revealing any seal assignments.
fn easel(c: &mut ScreenCanvas, p: Vec2, s: f32) {
    sketch(
        c,
        p,
        s,
        &[
            &[(-73, 41), (77, 41), (77, 47), (-73, 47), (-73, 41)],
            &[(-65, 47), (-65, 68)],
            &[(68, 47), (68, 68)],
            &[(-61, 22), (-56, -44), (29, -44), (34, 22), (-61, 22)],
            &[(-48, 41), (-43, 23)],
            &[(20, 41), (16, 23)],
            &[(-19, -44), (-16, -57), (-9, -57), (-6, -44)],
            &[(-57, 19), (-45, -13), (-34, 19)],
            &[(5, 19), (17, -10), (29, 19)],
            &[
                (-32, -15),
                (-25, -26),
                (-14, -23),
                (-3, -26),
                (4, -15),
                (-1, -1),
                (-14, 5),
                (-27, -1),
                (-32, -15),
            ],
            &[(-24, -12), (-20, -16), (-17, -12), (-20, -8), (-24, -12)],
            &[(-11, -12), (-7, -16), (-4, -12), (-7, -8), (-11, -12)],
            &[(-17, -5), (-14, 0), (-11, -5)],
            &[(-47, -31), (-42, -28), (-37, -31)],
            &[(7, -34), (12, -31), (17, -34)],
            &[(41, 15), (69, 15), (65, 40), (45, 40), (41, 15)],
            &[(44, 15), (49, 4), (60, 4), (66, 15)],
            &[(54, 14), (69, -22)],
        ],
    );
}

fn swatches(c: &mut ScreenCanvas, p: Vec2, s: f32, known: i32, held: i32) {
    for (i, paint) in PAINT.into_iter().enumerate() {
        let center = p + Vec2::X * (i as f32 - 1.) * 58. * s;
        let at = |x, y| center + Vec2::new(x, y) * s;
        let discovered = known & (1 << i) != 0;
        let tint = if discovered {
            paint
        } else {
            [0.58, 0.52, 0.43]
        };
        for j in 0..16 {
            let point = |k: i32| {
                center + Vec2::from_angle(k as f32 * std::f32::consts::TAU / 16.) * s * 22.
            };
            line(c, point(j), point(j + 1), 3. * s, INK_WASH);
            line(c, center, point(j), 9. * s, tint);
        }
        if !discovered {
            text(c, center, "?", INK, s);
            continue;
        }
        match i {
            0 => sketch(
                c,
                center,
                s,
                &[
                    &[(-14, 4), (-4, -10)],
                    &[(-9, 11), (8, -12)],
                    &[(3, 12), (13, -2)],
                ],
            ),
            1 => {
                for y in [-4., 5.] {
                    sketch(
                        c,
                        at(0., y),
                        s,
                        &[&[(-14, 2), (-7, -2), (0, 2), (7, -2), (14, 2)]],
                    );
                }
            }
            _ => {
                for (x, y) in [(-8., -4.), (8., -4.), (0., 7.)] {
                    line(c, at(x - 2.5, y), at(x + 2.5, y), 5. * s, INK);
                }
            }
        }
        if held == i as i32 + 1 {
            sketch(c, center, s, &[&[(-8, 33), (0, 27), (8, 33)]]);
        }
    }
}

pub(crate) fn spread(c: &mut ScreenCanvas, large: bool, get: impl Fn(&str) -> i32) {
    let s = if large { 1.24 } else { 1. };
    let page = get("fps.page");
    let known = get("chroma_unlocked") == 1;
    let at = |x: f32, y: f32| Vec2::new(640. + x * s, 380. + y * s);
    let rect = |c: &mut ScreenCanvas, x, y, w: f32, h: f32, tint| {
        let p = at(x, y);
        c.rect([p.x - w * s * 0.5, p.y - h * s * 0.5, w * s, h * s], tint);
    };
    rect(c, 0., 146., 382., 32., INK);
    text(c, at(0., 146.), "A / D   TURN PAGE     Q   CLOSE", GOLD, s);
    // Page two keeps the existing animated potion inventory.
    if page != 0 && page != 1 {
        return;
    }
    let paper = if known {
        [0.85, 0.73, 0.51]
    } else {
        [0.77, 0.75, 0.69]
    };
    rect(c, 0., 0., 444., 234., INK);
    for x in [-109., 109.] {
        rect(c, x, 0., 214., 222., paper);
        rect(c, x, 0., 202., 210., INK_WASH);
        rect(c, x, 0., 199., 207., paper);
        rect(c, x, -57., 154., 1.5, INK_WASH);
    }
    let left = at(-109., 19.);
    let (title, heading, notes): (_, _, &[&str]) = match (page, known) {
        (0, false) => {
            easel(c, left, s);
            (
                "THE EASEL",
                "TORN SPELLS",
                &[
                    "I REMEMBER",
                    "THE HAND THAT",
                    "STRUCK ME.",
                    "",
                    "MY SPELLS ARE",
                    "SCRAMBLED. ONLY",
                    "A SKETCH REMAINS.",
                ],
            )
        }
        (0, true) => {
            sketch(
                c,
                left,
                s,
                &[
                    &[(-72, 1), (-26, 1), (-32, 44), (-66, 44), (-72, 1)],
                    &[(-68, 0), (-62, -16), (-41, -16), (-30, 0)],
                    &[(-66, 9), (-33, 9)],
                    &[(-52, 10), (-52, 25), (-45, 21), (-45, 9)],
                    &[(-23, -14), (26, -59), (31, -54), (-13, -4), (-23, -14)],
                    &[(-23, -14), (-34, -11), (-42, 4), (-24, 0), (-13, -4)],
                    &[(4, -8), (-4, 6), (3, 14), (11, 7), (4, -8)],
                    &[
                        (26, 6),
                        (46, -12),
                        (69, 6),
                        (69, 30),
                        (46, 48),
                        (26, 30),
                        (26, 6),
                    ],
                    &[(32, 19), (60, 19)],
                    &[(53, 12), (60, 19), (53, 26)],
                ],
            );
            (
                "CHROMA",
                "TWO STROKES",
                &[
                    "LMB AT A PAIL",
                    "TO SAMPLE.",
                    "",
                    "LMB AT A SEAL",
                    "TO PAINT.",
                    "",
                    "COSTS NO MANA.",
                ],
            )
        }
        (_, false) => {
            swatches(c, left, s, 0, 0);
            (
                "PALETTE",
                "NO SPELL YET",
                &[
                    "THESE PAGES",
                    "STAY BLANK",
                    "UNTIL I FIND",
                    "MY FIRST SPELL.",
                    "",
                    "I LEFT IT BY",
                    "THE CANVAS.",
                ],
            )
        }
        _ => {
            swatches(c, left, s, get("chroma.swatches"), get("chroma.sample"));
            (
                "PALETTE",
                "PIGMENTS",
                &[
                    "EACH COLOR",
                    "I SAMPLE STAYS",
                    "ON THIS PAGE.",
                    "",
                    "THE DROP IN",
                    "MY STAFF HOLDS",
                    "THE NEXT STROKE.",
                ],
            )
        }
    };
    text(c, at(-109., -78.), title, INK, s);
    text(c, at(109., -78.), heading, INK, s);
    for (index, row) in notes.iter().enumerate() {
        text(c, at(109., -33. + 19. * index as f32), row, INK, 0.9 * s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page_has(page: i32, chroma: i32, label: &str, large: bool) -> bool {
        let mut book = ScreenCanvas::new([1280., 720.]);
        spread(&mut book, large, |key| match key {
            "fps.page" => page,
            "chroma_unlocked" => chroma,
            _ => 0,
        });
        let mut expected = ScreenCanvas::new([1280., 720.]);
        text(&mut expected, Vec2::ZERO, label, INK, 1.);
        book.vertices()
            .windows(expected.vertices().len())
            .any(|run| {
                run.iter()
                    .zip(expected.vertices())
                    .all(|(a, b)| a.uv == b.uv)
            })
    }

    #[test]
    fn a_saved_swatch_returns_when_chroma_is_recovered() {
        for known in [0, 1] {
            let mut c = ScreenCanvas::new([1280., 720.]);
            spread(&mut c, false, |key| match key {
                "fps.page" => 1,
                "chroma_unlocked" => known,
                "chroma.swatches" => 5,
                _ => 0,
            });
            let painted = PAINT.map(|tint| c.vertices().iter().any(|v| v.normal == tint));
            assert_eq!(painted, [known == 1, false, known == 1]);
        }
    }

    #[test]
    fn page_turn_changes_the_first_spread_before_the_easel() {
        for large in [true, false] {
            assert!(page_has(0, 0, "THE HAND", large));
            assert!(page_has(1, 0, "NO SPELL", large));
            assert!(!page_has(0, 0, "LMB", large));
            assert!(page_has(0, 1, "LMB", large));
            assert!(page_has(1, 1, "PALETTE", large));
            for page in 0..3 {
                assert!(page_has(page, 0, "A / D", large));
            }
        }
    }
}
