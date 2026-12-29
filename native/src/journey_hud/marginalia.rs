//! Marginal sketches accompany the current spell, never the puzzle controls.
use super::{GOLD, INK, ScreenCanvas, UV, Vec2, WHITE, inventory::text, line};
pub(super) mod valley;
struct Entry {
    area: &'static str,
    unlock: &'static str,
    title: &'static str,
    memory: &'static [&'static str],
    strokes: &'static [&'static [(i8, i8)]],
}
const ENTRIES: &[Entry] = &[
    Entry {
        area: "valley.active",
        unlock: "chroma_unlocked",
        title: "CHROMA",
        memory: &[
            "I PAINTED THE DEER A",
            "HUNDRED TIMES. IT",
            "NEVER STOOD STILL. I",
            "COULD HAVE MADE IT",
            "STAND STILL. I'M GLAD",
            "I DIDN'T.",
        ],
        strokes: &[
            &[
                (-30, -23),
                (-25, -6),
                (-9, 3),
                (0, 23),
                (9, 3),
                (25, -6),
                (30, -23),
            ],
            &[(-15, -23), (-15, -1)],
            &[(15, -23), (15, -1)],
            &[(-9, 3), (9, 3)],
        ],
    },
    Entry {
        area: "forest.active",
        unlock: "textura_unlocked",
        title: "TEXTURA",
        memory: &[
            "I TRIED TO CARVE THE",
            "SAME TREE TWICE. EVEN",
            "THE TREES COULD TELL",
            "WHICH ONE I DID FIRST.",
        ],
        strokes: &[
            &[(0, 23), (0, -24)],
            &[(-23, 10), (0, -24), (23, 10), (-23, 10)],
            &[(-11, -3), (0, 6), (11, -3)],
        ],
    },
    Entry {
        area: "mountain.active",
        unlock: "terra_unlocked",
        title: "TERRA",
        memory: &[
            "I ORIGINALLY MADE",
            "THESE MOUNTAINS",
            "CONSIDERABLY TALLER.",
            "THE VIEW WAS",
            "EXCELLENT. GETTING",
            "THERE WAS RATHER",
            "INCONVENIENT.",
        ],
        strokes: &[
            &[
                (-35, 15),
                (-15, -17),
                (-4, -3),
                (10, -23),
                (35, 15),
                (-35, 15),
            ],
            &[(-12, 15), (0, -9)],
            &[(-9, 15), (0, 7), (9, 15)],
        ],
    },
    Entry {
        area: "chapel.active",
        unlock: "lumina_unlocked",
        title: "LUMINA",
        memory: &[
            "I CARVED THE HANDS",
            "FIRST. IT TOOK ME ALL",
            "AFTERNOON TO MAKE THE",
            "LIGHT SIT STILL IN",
            "THEM.",
        ],
        strokes: &[
            &[
                (-16, 20),
                (-16, -6),
                (0, -23),
                (16, -6),
                (16, 20),
                (-16, 20),
            ],
            &[(0, -23), (0, 20)],
            &[(-16, -6), (16, -6)],
        ],
    },
    Entry {
        area: "caverns.active",
        unlock: "velora.unlocked",
        title: "VELORA",
        memory: &[
            "MY BOOTS FINALLY",
            "STOPPED SQUEAKING.",
            "ADMITTEDLY, THEY",
            "HAVEN'T TOUCHED THE",
            "FLOOR IN SOME TIME.",
        ],
        strokes: &[
            &[(-8, 20), (-13, -11), (0, -24), (13, -11), (8, 20), (-8, 20)],
            &[(0, -24), (0, 20)],
            &[(10, 7), (26, -9), (23, 13), (8, 20)],
        ],
    },
    Entry {
        area: "lake.active",
        unlock: "specula_unlocked",
        title: "SPECULA",
        memory: &[
            "I REMEMBER REACHING",
            "DOWN INTO THE WATER",
            "FOR THIS PAGE. WHY DO",
            "I REMEMBER HANDING IT",
            "UP?",
        ],
        strokes: &[
            &[(-32, 0), (32, 0)],
            &[(0, -24), (-14, -6), (14, -6), (0, -24)],
            &[(-14, 6), (0, 24), (14, 6), (-14, 6)],
        ],
    },
    Entry {
        area: "city.active",
        unlock: "ignis_unlocked",
        title: "IGNIS",
        memory: &[
            "SIX WORKSHOPS, TWO",
            "FIRES. IF I BUILD",
            "ANOTHER TOWN, I'M",
            "STARTING WITH A BIGGER",
            "STOVE.",
        ],
        strokes: &[
            &[
                (-1, 22),
                (-17, 10),
                (-14, -9),
                (-6, -2),
                (2, -24),
                (17, 2),
                (13, 15),
                (-1, 22),
            ],
            &[(-6, 18), (2, 3), (7, 17)],
        ],
    },
];
pub(super) fn draw(c: &mut ScreenCanvas, large: bool, get: impl Fn(&str) -> i32) {
    let entry = ENTRIES[1..]
        .iter()
        .find(|e| get(e.area) == 1)
        .unwrap_or(&ENTRIES[0]);
    if get(entry.unlock) != 1 {
        return;
    }
    let s = if large { 1.04 } else { 0.9 };
    let x = if large { 160. } else { 169. };
    let h = 60. + entry.memory.len() as f32 * 10.;
    let at = |dx: f32, dy: f32| Vec2::new(x + dx * s, 360. + dy * s);
    c.quad(
        [x - 145. * s, 360. - h * s, 290. * s, 2. * h * s],
        [UV[0], UV[1], 0., 0.],
        INK,
    );
    for y in [-h + 5., h - 5.] {
        line(c, at(-138., y), at(138., y), 1.5, GOLD);
    }
    for stroke in entry.strokes {
        for pair in stroke.windows(2) {
            let p = |(a, b): (i8, i8)| at(a as f32, -h + 38. + b as f32);
            line(c, p(pair[0]), p(pair[1]), 2. * s, GOLD);
        }
    }
    text(c, at(0., -h + 78.), entry.title, GOLD, s);
    for (i, row) in entry.memory.iter().enumerate() {
        text(c, at(0., -h + 101. + 20. * i as f32), row, WHITE, s);
    }
}
