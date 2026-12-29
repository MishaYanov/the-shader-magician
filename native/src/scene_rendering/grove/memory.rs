//! Textura remembers the animal's passage through the wood. Everything is
//! expressed in trail coordinates so moving the camera never moves the marks.
use super::{Frame, HONEY, JADE, TAU, Vec3};

const SILVER: [f32; 3] = [0.57, 0.86, 1.0];
const PEARL: [f32; 3] = [1.0, 0.97, 0.84];
const SILL: Vec3 = Vec3::new(-5., 1.11, 34.);
const POST: Vec3 = Vec3::new(-21.58, 1.55, -5.2);

// x, z and the direction the hoof points. The first line enters the little
// clearing beside the sign. The second breaks off at the logging lane.
// Nothing crosses an unread junction or supplies the journal solution.
const TRACKS: [[f32; 3]; 20] = [
    [1.42, 24.1, -0.22],
    [1.28, 23.05, -0.19],
    [1.08, 22.45, -0.14],
    [0.84, 21.20, -0.31],
    [0.53, 20.26, -0.48],
    [0.28, 19.87, -0.74],
    [-0.74, 19.08, -1.02],
    [-23.72, 5.21, -0.07],
    [-23.81, 4.20, 0.01],
    [-23.88, 3.77, 0.06],
    [-23.76, 2.42, 0.08],
    [-23.65, 1.28, 0.13],
    [-23.7, 0.78, -0.19],
    [-24., -1., -0.05],
    [-24., -2.6, -0.07],
    [-24.23, -3.3, -0.16],
    [12.9, -21.57, 1.23],
    [14.44, -22.13, 1.27],
    [15., -22.16, 1.38],
    [16.8, -22.51, 1.49],
];

fn hoof(f: &mut Frame<'_>, index: usize, phase: f32, answered: bool) {
    let [x, z, yaw] = TRACKS[index];
    let forward = Vec3::new(yaw.sin(), 0., -yaw.cos());
    let side = Vec3::new(-forward.z, 0., forward.x);
    let center = Vec3::new(x, 0.085, z) + side * if index % 2 == 0 { 0.15 } else { -0.15 };
    let distance = f.eye.distance(center);
    if distance > 7. {
        return;
    }
    let pulse = if f.reduced {
        0.56
    } else {
        (phase - index as f32 * 1.4).cos().max(0.).powi(3)
    };
    let strength = ((7. - distance) * 0.65).min(1.) * (0.62 + 0.38 * pulse);
    let color = if answered { HONEY } else { JADE };
    f.glow(center, 0.48 + 0.33 * pulse, color, 0.52 * strength);
    shoe(f, center, forward, side, color, strength);
    if pulse > 0.32 && !f.reduced {
        f.glow(
            center + Vec3::Y * (0.41 * pulse),
            0.21,
            color,
            0.45 * pulse * strength,
        );
    }
}

fn shoe(
    f: &mut Frame<'_>,
    center: Vec3,
    forward: Vec3,
    side: Vec3,
    color: [f32; 3],
    strength: f32,
) {
    let count = if f.low { 7 } else { 11 };
    // A split heel and a rounded toe, rather than a row of points.
    for j in 0..count {
        let a = (j as f32 / (count - 1) as f32 - 0.5) * 4.83;
        let p = center + side * (0.134 * a.sin()) + forward * (0.18 * a.cos());
        f.mote(p, if f.low { 0.081 } else { 0.065 }, color, strength);
    }
}

// The second stamp locks a six-metre line. Hot hoofprints replace the
// horse's old tracks on that line, visible without a ward and when still.
fn charge(f: &mut Frame<'_>) -> bool {
    let timer = f.get("horse.ai.timer");
    if f.get("horse.dead") != 0 || f.get("horse.ai.mode") != 4 || !(1..=30).contains(&timer) {
        return false;
    }
    let yaw = f.get("horse.ai.yaw") as f32 / 1000.;
    let forward = Vec3::new(yaw.sin(), 0., yaw.cos());
    let side = Vec3::new(forward.z, 0., -forward.x);
    let end = Vec3::new(
        f.get("horse.ai.target_x") as f32 / 1000.,
        0.095,
        f.get("horse.ai.target_z") as f32 / 1000.,
    );
    for i in 0..6 {
        let center =
            end - forward * (5.25 - 0.86 * i as f32) + side * if i % 2 == 0 { 0.21 } else { -0.21 };
        // The same logging track that stops a charge at the wooded edge.
        if (center.x + 23.5).abs() > 1.36 || !(-7.9..=2.2).contains(&center.z) {
            break;
        }
        let glow = if f.reduced {
            0.58
        } else {
            0.38 + 0.02 * (30 - timer) as f32
        };
        f.glow(center, 0.63, [1., 0.16, 0.035], glow);
        shoe(f, center, forward, side, [1., 0.51, 0.14], 1.);
    }
    true
}

// A pair of glints pick out the bark without supplying a missing symbol.
// They join into a gold pair of brackets as soon as the mark is read.
fn glints(f: &mut Frame<'_>) {
    let bit = f.get("forest.reveal") & 7;
    let (center, yaw) = match bit {
        1 => (Vec3::new(-0.5, 1.55, 18.64), 0_f32),
        2 => (POST, 0.22),
        4 => (Vec3::new(19.89, 1.55, -22.85), -0.86),
        _ => return,
    };
    let n = Vec3::new(yaw.sin(), 0., yaw.cos());
    if (f.eye - center).dot(n) <= 0. {
        return;
    }
    let read = f.get("forest.read") & bit != 0;
    let color = if read { HONEY } else { JADE };
    let across = Vec3::Y.cross(n);
    for sign in [-1., 1.] {
        let dir = across * sign;
        let p = center + dir * if bit == 2 { 0.73 } else { 0.54 } + n * 0.05;
        f.glow(p, 0.27, color, 0.61);
        f.mote(p, 0.055, color, 0.98);
        if read {
            for i in 1..=3 {
                for y in [-1., 1.] {
                    f.mote(
                        p + (Vec3::Y * y + dir * 0.53) * (i as f32 * 0.044),
                        0.045,
                        color,
                        0.96,
                    );
                }
            }
        }
    }
}

// Two ascending notes. On the second fork the sound rolls out from the
// carving, then arcs into the glade where the horse has taken shelter.
fn answer(f: &mut Frame<'_>, origin: Vec3, age: f32, lane: bool) {
    if origin.distance(f.eye) > 14. {
        return;
    }
    let span = if lane { 1. } else { 0.45 };
    for note in 0..2 {
        let t = (age - note as f32 * 19.) / 63.;
        if !(0. ..1.).contains(&t) {
            continue;
        }
        let color = if note == 0 { JADE } else { HONEY };
        let a = (t * 8.).min(1.) * (1. - t * t);
        let u = if f.reduced { 0.35 } else { t };
        let center = origin + Vec3::Y * span * (0.23 + u * 1.4);
        let reach = span * (0.24 + 1.97 * u);
        let n = if f.low { 11 } else { 23 };
        for j in 0..n {
            let b = TAU * j as f32 / n as f32;
            let p = center + Vec3::new(b.cos(), 0.36 * b.sin(), b.sin()) * reach;
            f.glow(p, 0.21 + 0.13 * span, color, 0.65 * a);
            f.mote(p, 0.052, PEARL, 0.94 * a);
        }
        f.glow(center, 1.6 * span, color, 0.81 * a);
        if lane && !f.reduced {
            for i in 0..10 {
                let v = (u * 1.4 - i as f32 * 0.041).clamp(0., 1.);
                let point = origin.lerp(Vec3::new(-24.31, 1.18, -5.45), v)
                    + Vec3::Y * (1.82 * v * (1. - v) * 4.);
                f.glow(point, 0.38 - i as f32 * 0.024, color, 0.77 * a);
            }
        }
    }
}

// A timber-cut constellation hangs over the third bend only for those
// who called the horse. The far pair of legs and mane curve out of plane.
fn memory(f: &mut Frame<'_>, phase: f32) {
    let base = Vec3::new(18.98, 0.17, -25.18);
    let distance = f.eye.distance(base);
    let fade = ((distance - 2.2) * 0.59).clamp(0., 1.) * ((10. - distance) * 0.53).clamp(0., 1.);
    if fade <= 0. {
        return;
    }
    // Each line follows a different contour in the flank, neck and limbs.
    let contours: &[&[(f32, f32)]] = &[
        &[
            (-1.34, 0.68),
            (-1.20, 1.18),
            (-0.96, 1.55),
            (-0.61, 1.64),
            (-0.08, 1.50),
            (0.45, 1.58),
            (0.74, 2.07),
            (1.08, 2.27),
            (1.26, 2.54),
            (1.28, 2.24),
            (1.51, 2.13),
            (1.83, 1.74),
            (1.67, 1.60),
            (1.24, 1.77),
            (0.95, 1.22),
            (0.86, 0.94),
            (0.44, 0.84),
            (-0.22, 0.78),
            (-0.69, 0.93),
        ],
        &[
            (-1.19, 1.28),
            (-1.05, 0.92),
            (-1.19, 0.60),
            (-1.05, 0.04),
            (-0.88, 0.04),
            (-0.93, 0.57),
            (-0.47, 1.05),
        ],
        &[
            (0.53, 1.06),
            (0.52, 0.57),
            (0.65, 0.04),
            (0.84, 0.04),
            (0.75, 0.59),
            (0.87, 1.01),
        ],
        &[
            (0.59, 1.17),
            (1.24, 0.90),
            (1.09, 0.48),
            (1.23, 0.45),
            (1.48, 0.91),
            (0.89, 1.24),
        ],
        &[
            (-0.72, 1.05),
            (-0.37, 0.65),
            (-0.48, 0.12),
            (-0.30, 0.12),
            (-0.17, 0.69),
            (-0.43, 1.1),
        ],
        &[(-0.87, 1.50), (-1.37, 1.32), (-1.63, 0.86), (-1.94, 0.73)],
        &[(1.03, 2.24), (0.61, 2.04), (0.39, 1.80), (-0.14, 1.71)],
    ];
    let pulse = if f.reduced { 0. } else { phase.cos() };
    let point = |x: f32, y: f32, i: usize| {
        let depth = if i == 3 || i == 4 {
            0.24
        } else {
            -0.13 * y.sin()
        };
        base + Vec3::new(depth + 0.14 * x, y + pulse * 0.024 * y, -x)
    };
    let core = point(1.33, 2.055, 0);
    f.glow(core, 0.65, HONEY, fade);
    f.mote(core, 0.093, PEARL, fade);
    for (i, line) in contours.iter().enumerate() {
        let color = if i >= 5 {
            HONEY
        } else if i == 3 || i == 4 {
            SILVER
        } else {
            JADE
        };
        for pair in line.windows(2) {
            let [(x, y), (a, b)] = [pair[0], pair[1]];
            let p = point(x, y, i);
            let q = point(a, b, i);
            let parts = (p.distance(q) * if f.low { 3.6 } else { 7.5 }).ceil() as usize;
            for j in 0..parts {
                let v = p.lerp(q, j as f32 / parts as f32);
                f.mote(v, if j == 0 { 0.086 } else { 0.053 }, color, fade * 0.90);
            }
            if !f.low || i == 0 {
                f.glow(p, 0.44, color, fade * (0.46 + 0.16 * pulse));
            }
        }
    }
}

// The quiet trails show the parts missing from the three carvings. Nothing
// here counts as a tracing. The player still has to read and cross each fork.
const BENCH: Vec3 = Vec3::new(12.51, 0.97, 19.57);
// Centre of the near post, clear of the horse moving behind it.
const RAIL: Vec3 = Vec3::new(-28.94, 1.285, -2.715);
const POOL: Vec3 = Vec3::new(31.52, 0.08, -26.86);

fn echo(
    f: &mut Frame<'_>,
    center: Vec3,
    right: Vec3,
    piece: i32,
    size: f32,
    strength: f32,
    phase: f32,
) {
    // Match the real bronze lips, including the orientation of the triangle.
    let n = if f.low { 24 } else { 48 };
    for j in 0..n {
        let u = j as f32 / n as f32;
        let q = super::carving::contour(piece, u);
        let p = center + (right * q.x + Vec3::Y * q.y) * size;
        let head = (u * TAU - phase).cos().max(0.).powi(6);
        f.mote(p, if f.low { 0.074 } else { 0.054 }, HONEY, 0.94 * strength);
        if j % 2 == 0 {
            f.glow(
                p,
                0.16 + 0.13 * head,
                HONEY,
                (0.32 + 0.50 * head) * strength,
            );
        }
    }
}

// The approach is visible without the spell. Hold Textura and a pattern
// rises from the object that made it. The birds stay frozen above the pond.
fn detours(f: &mut Frame<'_>) {
    let ward = f.get("forest.defend") != 0;
    let phase = if f.reduced { 0. } else { f.t * 2.7 };
    for (index, base) in [BENCH, RAIL, POOL].into_iter().enumerate() {
        let d = f.eye.distance(base);
        let k = if index == 2 { 7.5 } else { 6. };
        let fade = ((k - d) * 0.52).clamp(0., 1.);
        if fade <= 0. || (index == 1 && (f.get("horse.dead") != 0 || f.get("forest.call") > 0)) {
            continue;
        }
        let height = [0.62, 0.18, 1.82][index];
        let radius = [0.5, 0.15, 0.84][index];
        let strands = if f.low { 10 } else { 20 };
        for j in 0..strands {
            let v = (j as f32 / strands as f32 + phase * 0.084).fract();
            let twist = TAU * v + (j % 2) as f32 * TAU * 0.5;
            let reach = radius * (1. - 0.69 * v);
            let h = if ward { height } else { 0.32 };
            let p = base + Vec3::new(reach * twist.sin(), v * h, reach * twist.cos());
            let a = fade * (4. * v * (1. - v));
            f.glow(p, 0.16, JADE, 0.52 * a);
            f.mote(p, 0.037, PEARL, 0.91 * a);
        }
        if !ward {
            continue;
        }
        let center = base + Vec3::Y * (height + 0.044 * phase.sin());
        match index {
            0 => echo(f, center, Vec3::Z, 2, 2.16, fade, phase),
            1 => echo(f, RAIL + Vec3::Y * 0.186, Vec3::Z, 3, 1.48, fade, phase),
            _ => {
                let right = Vec3::new(0.64, 0., 0.768);
                echo(f, center - Vec3::Y * 0.96, right, 1, 3.1, fade, phase);
                echo(f, center, right, 3, 3.1, fade, phase);
            }
        }
    }
}

pub(super) fn draw(f: &mut Frame<'_>) {
    let note = f.get("forest.memory");
    if note > 0 {
        answer(f, SILL, (165 - note) as f32, false);
    }
    if f.get("forest.solved") == 1 || charge(f) || f.get("textura_unlocked") == 0 {
        return;
    }
    detours(f);
    let call = f.get("forest.call");
    if call > 0 {
        let age = (300 - call) as f32;
        if f.eye.distance(RAIL) < 5. {
            answer(f, RAIL, age, true);
        } else {
            answer(f, POST, age, true);
        }
    }
    if f.get("forest.defend") == 0 {
        return;
    }
    glints(f);
    let phase = f.get("forest.tick") as f32 * 0.065;
    let answered = call != 0 && f.get("horse.dead") == 0;
    if answered && f.get("forest.tracings") & 3 == 3 {
        memory(f, phase * 0.6);
    }
    for i in 0..TRACKS.len() {
        hoof(f, i, phase, answered);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Mat4;

    fn response(call: i32, dead: i32, guard: i32, low: bool, tick: i32) -> Vec<[f32; 3]> {
        let eye = Vec3::new(13.8, 1.64, -22.);
        let stance = [
            ("forest.defend", guard),
            ("forest.call", call),
            ("horse.dead", dead),
            ("forest.tick", tick),
            ("forest.tracings", 3),
            ("textura_unlocked", 1),
        ];
        let state = stance
            .map(|(key, n)| (key.to_owned(), n))
            .into_iter()
            .collect();
        let mut out = Vec::new();
        let mut f = Frame {
            out: &mut out,
            eye,
            vp: Mat4::perspective_rh(1.35, 16. / 9., 0.05, 80.)
                * Mat4::look_at_rh(eye, Vec3::new(19., 1.4, -25.), Vec3::Y),
            state: &state,
            t: 0.,
            wave: 0.,
            reduced: true,
            low,
            limit: 380,
        };
        draw(&mut f);
        out.into_iter()
            .filter(|m| m.position[1] > 0.17)
            .map(|m| m.position)
            .collect()
    }

    #[test]
    fn side_trails_reveal_the_missing_shapes_only_with_textura() {
        let samples = |eye: Vec3, base: Vec3, ward: i32, low, time| {
            let state = [("forest.defend".into(), ward)].into_iter().collect();
            let mut out = Vec::new();
            detours(&mut Frame {
                out: &mut out,
                eye,
                vp: Mat4::perspective_rh(1.35, 16. / 9., 0.05, 80.)
                    * Mat4::look_at_rh(eye, base + Vec3::Y * 0.52, Vec3::Y),
                state: &state,
                t: time,
                wave: 0.,
                reduced: true,
                low,
                limit: 380,
            });
            assert!(out.len() <= if low { 124 } else { 236 });
            out.into_iter()
                .filter(|s| s.color == HONEY)
                .map(|s| s.position)
                .collect::<Vec<_>>()
        };
        for low in [true, false] {
            for (eye, base) in [
                (Vec3::new(9.82, 1.64, 19.96), BENCH),
                (Vec3::new(-31.26, 1.64, -2.23), RAIL),
                (Vec3::new(28.71, 1.64, -24.47), POOL),
            ] {
                assert!(samples(eye, base, 0, low, 0.).is_empty());
                let lit = samples(eye, base, 1, low, 0.);
                assert!(lit.len() >= 24);
                assert_eq!(lit, samples(eye, base, 1, low, 2.));
                if base == POOL {
                    assert!(lit.iter().any(|p| p[1] < 1.));
                    assert!(lit.iter().any(|p| p[1] > 1.9));
                }
            }
        }
    }

    #[test]
    fn locked_charge_leaves_hot_shoes_even_without_the_ward() {
        let eye = Vec3::new(-23.5, 1.64, 0.65);
        for low in [true, false] {
            for timer in [31, 30, 1, 0] {
                let state = [
                    ("horse.ai.mode", 4),
                    ("horse.ai.timer", timer),
                    ("horse.ai.target_x", -23500),
                    ("horse.ai.target_z", 1800),
                ]
                .map(|(key, value)| (key.to_owned(), value))
                .into_iter()
                .collect();
                let mut out = Vec::new();
                draw(&mut Frame {
                    out: &mut out,
                    eye,
                    vp: Mat4::perspective_rh(1.35, 16. / 9., 0.05, 80.)
                        * Mat4::look_at_rh(eye, Vec3::new(-23.5, 0.1, -3.), Vec3::Y),
                    state: &state,
                    t: 0.,
                    wave: 0.,
                    reduced: true,
                    low,
                    limit: 124,
                });
                assert_eq!(!out.is_empty(), (1..=30).contains(&timer));
                assert!(
                    out.iter()
                        .all(|p| p.color[0] == 1. && (p.position[0] + 23.5).abs() < 0.4)
                );
            }
        }
    }

    #[test]
    fn third_fork_remembers_only_a_living_horse_and_the_answered_call() {
        for low in [true, false] {
            assert!(response(0, 0, 1, low, 1).is_empty());
            assert!(response(-1, 1, 1, low, 1).is_empty());
            assert!(response(-1, 0, 0, low, 1).is_empty());
            let calm = response(-1, 0, 1, low, 1);
            assert!(calm.len() > 80);
            assert!(calm.len() <= if low { 124 } else { 236 });
            assert_eq!(calm, response(-1, 0, 1, low, 150));
        }
    }
}
