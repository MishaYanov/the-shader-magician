//! The portal emits one memory of each unlocked shader. Shared by the Heart
//! script and the standalone presentation. Slot order follows ROWS, left first.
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
pub const WAVES: [usize; 7] = [0, 2, 3, 5, 6, 7, 8];

pub fn shader(row: usize) -> usize {
    WAVES
        .iter()
        .position(|&r| r == row)
        .expect("a fragment wave")
}

// Fraction of a lane on either side of the marked centre. This also sizes
// the warning on the step. Adjacent live fragments close their shared seam.
pub fn half_width(spell: usize, lead: bool) -> f32 {
    match spell {
        2 => 0.34,          // Terra raises a spine through the middle of the step.
        3 if !lead => 0.36, // Lumina's second beam is focused.
        4 => 0.30,          // Velora cuts through a narrow column of air.
        5 if !lead => 0.38, // The reflected crescent is shorter.
        _ => 0.50,
    }
}

// Keep the body uphill of the threatened step. Only the spell reaches the
// camera. The wingman and lead take different paths, with no mid-air retarget.
pub fn anchor(row: usize, lane: usize, lead: bool, age: f32) -> [f32; 3] {
    let split = (age * 3.).min(1.);
    let dive = age + (if lead { 0.42 } else { -0.52 }) * age * (1. - age);
    let spell = shader(row);
    let landing = ROWS[row].0 as f32 * 0.064 / 24. + 4.;
    let z = landing + (69. - landing) * (1. - dive).powi(3);
    let crest = (age * std::f32::consts::PI).sin();
    let lift = match spell {
        2 => 0.48 * crest * (age * 9.).sin(),
        3 => {
            if lead {
                0.26 * crest
            } else {
                1.46 * crest
            }
        }
        4 => 2.16 * crest,
        5 => 0.72 * crest,
        _ => 0.16 * (age * 10.).sin(),
    };
    // Approach in a banked arc. In pairs the high caster crosses behind
    // the leader, diverging before either commits to its marked step.
    let wing = if lane == 0 || (lane == 1 && row == 7) { -1. } else { 1. };
    let bank = (age * std::f32::consts::TAU).sin() * crest;
    let lateral = if spell >= 3 {
        wing * if lead { 1.55 * bank } else { -3.1 * bank }
    } else {
        (if spell == 1 { -1. } else { 1. }) * 1.7 * bank
    };
    [
        (lane as f32 - 1.) * 3.25 * split * (2. - split) + lateral,
        z * 0.25 + 1.06 + 3.69 * (1. - dive).powi(2) + lift,
        -z,
    ]
}

// A hit has one fixed target. The brief tail is reserved for the breakup.
// The miss retains its original straight travel up the landing lane.
pub const BURST: i32 = 130;
pub const RETURN: i32 = 55;

// While two spells share a stroke, Ignis can run back along it. The link
// expires before the next row can load, even on the last possible counter.
pub fn linked(remaining: i32) -> bool {
    (320..=920).contains(&remaining)
}
pub fn shattered(row: usize, lane: usize, lead: bool, cast_at: i32) -> [f32; 3] {
    let age = 1. - (ROWS[row].0 - cast_at) as f32 / 2000.;
    anchor(row, lane, lead, age.clamp(0., 1.))
}

pub fn fire(eye: [f32; 3], ms: i32, shot: i32, lane: usize, lead: bool, fracture: i32) -> [f32; 3] {
    let d = 1. + (300 - shot) as f32 * 0.018;
    let mut p = [
        (lane as f32 - 1.) * 3.25,
        eye[1] + d * 0.25 - 0.24,
        eye[2] - d,
    ];
    if fracture > 0 {
        let row = (fracture - 1) as usize / 3;
        let target = shattered(row, lane, lead, ms + shot - 300);
        let u = ((300 - shot) as f32 / (300 - BURST) as f32).min(1.);
        for axis in 0..3 {
            p[axis] += (target[axis] - p[axis]) * u * u * (3. - 2. * u);
        }
    }
    p
}
