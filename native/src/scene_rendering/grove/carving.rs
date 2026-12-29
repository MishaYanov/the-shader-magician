//! Retrace only the fitted bronze inlays. The sockets share a front plane,
//! while the turn and terminal belong to the piece the player placed.
use super::{Frame, HONEY, JADE, TAU, Vec3};

const SLOTS: [&str; 3] = ["forest.bottom", "forest.middle", "forest.top"];
const AMBER: [f32; 3] = [1., 0.31, 0.095];
// SIGILS sit at -39.43. The fitted bough adds .025 and its pivot another .041.
const BASE: Vec3 = Vec3::new(-7.8, 1.02, -39.351);

fn socket(i: usize) -> Vec3 {
    BASE + Vec3::Y * (0.5 * i as f32)
}

// The glyph contours use the centre of the raised lip on Bough1/2/3.
// Their cutouts must remain open even when the entire tracing lights up.
pub(super) fn contour(piece: i32, t: f32) -> Vec3 {
    // Begin each trace where the second stroke touches the lip.
    let (sides, start) = match piece {
        1 => (3., 1. / 3.),
        2 => (20., 0.642),
        _ => (4., 0.36),
    };
    let vertex = |i: f32| {
        let (s, c) = (TAU * i / sides).sin_cos();
        Vec3::new(s, c, 0.) * 0.121
    };
    let k = sides * (t + start);
    vertex(k.floor()).lerp(vertex(k.floor() + 1.), k.fract())
}

fn branch(f: &mut Frame<'_>, i: usize, piece: i32, t: f32, fade: f32, hue: [f32; 3]) {
    if !(1..=3).contains(&piece) || t <= 0. {
        return;
    }
    let side = if piece == 2 { 1. } else { -1. };
    let pivot = socket(i);
    let bend = pivot + Vec3::new(side * 0.200, 0.055, 0.);
    let tip = pivot + Vec3::new(side * 0.366, 0.214, 0.);
    let glyph = pivot + Vec3::new(side * 0.4554, 0.2864, 0.);
    let n = if f.low { 12 } else { 24 };
    let front = if f.reduced { 1. } else { t.min(1.) };
    f.glow(pivot, 0.18, hue, 0.68 * fade);
    for k in 0..n {
        let u = k as f32 / n as f32;
        let p = if u < 0.5 {
            pivot.lerp(bend, 2. * u)
        } else {
            bend.lerp(tip, 2. * u - 1.)
        };
        if u * 0.52 <= front {
            f.glow(p, 0.085, hue, fade * 0.48);
        }
        if 0.52 + u * 0.48 <= front {
            f.glow(glyph + contour(piece, u), 0.084, hue, fade * 0.69);
        }
    }
    if !f.reduced && front < 1. {
        let head = if front < 0.26 {
            pivot.lerp(bend, front / 0.26)
        } else if front < 0.52 {
            bend.lerp(tip, (front - 0.26) / 0.26)
        } else {
            glyph + contour(piece, (front - 0.52) / 0.48)
        };
        f.glow(head, 0.17, hue, fade * 0.85);
        f.mote(head, 0.024, HONEY, fade);
    }
}

// A single stroke turns at each joint, circles the open glyph and comes
// back along the same twig. Only a completed carving has this path.
fn tracing(low: bool) -> Vec<Vec3> {
    let mut points = Vec::with_capacity(if low { 74 } else { 148 });
    let k = if low { 1 } else { 2 };
    points.push(socket(2) + Vec3::Y * 0.25);
    let line = |points: &mut Vec<Vec3>, end: Vec3, segments: usize| {
        let start = *points.last().unwrap();
        for j in 1..=segments * k {
            points.push(start.lerp(end, j as f32 / (segments * k) as f32));
        }
    };
    for i in (0..3).rev() {
        let piece = i as i32 + 1;
        let side = if piece == 2 { 1. } else { -1. };
        let base = socket(i);
        let turn = base + Vec3::new(0.200 * side, 0.055, 0.);
        let lip = base + Vec3::new(0.4554 * side, 0.2864, 0.);
        line(&mut points, base, if i == 2 { 2 } else { 5 });
        line(&mut points, turn, 2);
        line(&mut points, lip + contour(piece, 0.), 2);
        for j in 1..=8 * k {
            points.push(lip + contour(piece, j as f32 / (8 * k) as f32));
        }
        line(&mut points, turn, 1);
        line(&mut points, base, 1);
    }
    line(&mut points, BASE - Vec3::Y * 0.246, 3);
    for (x, y) in [
        (0.129, -0.378),
        (0., -0.51),
        (-0.129, -0.378),
        (0., -0.246),
        (0.129, -0.378),
        (0., -0.51),
    ] {
        line(&mut points, BASE + Vec3::new(x, y, 0.), 2);
    }
    points
}

fn sap(f: &mut Frame<'_>, path: &[Vec3], front: f32, fade: f32, size: f32) {
    let progress = front.clamp(0., 1.) * (path.len() - 1) as f32;
    let index = progress.floor() as usize;
    for (i, &p) in path.iter().take(index + 1).enumerate() {
        let warmth = (1. - (progress - i as f32) * 0.095).max(0.);
        f.glow(
            p,
            size,
            if warmth > 0. { HONEY } else { JADE },
            fade * (0.48 + 0.36 * warmth),
        );
    }
    if !f.reduced && index + 1 < path.len() {
        let head = path[index].lerp(path[index + 1], progress.fract());
        f.glow(head, size * 1.89, HONEY, fade);
        f.mote(head, 0.028, HONEY, fade);
    }
}

// The north pass lies behind the oak. Its approach splits around the trunk
// at the actual clear walking radius. The shorter south fork touches the
// retreating shortcut roots, which stand behind the player at the puzzle.
fn root(side: f32, low: bool) -> Vec<Vec3> {
    let steps = if low { 2 } else { 4 };
    let mut points = vec![BASE - Vec3::Y * 0.51];
    for [x, y, z] in [
        [0.29, 0.32, -0.024],
        [0.68, 0.22, -0.094],
        [1.21, 0.14, -0.29],
        [1.89, 0.128, -0.44],
        [2.54, 0.116, -0.85],
        [2.87, 0.088, -1.63],
        [2.92, 0.098, -3.22],
        [2.52, 0.09, -4.02],
        [1.50, 0.082, -5.49],
        [1.34, 0.076, -6.89],
        [1.28, 0.079, -8.65],
    ] {
        let start = *points.last().unwrap();
        let end = Vec3::new(BASE.x + x * side, y, BASE.z + z);
        for j in 1..=steps {
            points.push(start.lerp(end, j as f32 / steps as f32));
        }
    }
    points
}

fn grow(f: &mut Frame<'_>, t: f32) {
    let fade = (t * 8.).min(1.) * ((1. - t) * 6.).min(1.);
    let progress = if f.reduced { 1. } else { t };
    let shape = tracing(f.low);
    let width = if f.low { 0.145 } else { 0.113 };
    sap(f, &shape, progress / 0.64, fade, width);
    if progress < 0.64 {
        return;
    }
    let u = (progress - 0.64) / 0.36;
    for side in [-1., 1.] {
        let trail = root(side, f.low);
        sap(f, &trail, u, fade, if f.low { 0.32 } else { 0.234 });
        let back = trail[if f.low { 2 } else { 4 }].lerp(
            Vec3::new(BASE.x + side * 1.04, 0.13, -35.1),
            (u * 2.).min(1.),
        );
        f.glow(back, 0.34, HONEY, fade);
    }
}

#[test]
fn carving_reaches_the_open_diamond_then_both_pass_approaches() {
    for low in [false, true] {
        let shape = tracing(low);
        let seed = *shape.last().unwrap();
        for side in [-1., 1.] {
            let trail = root(side, low);
            assert_eq!(trail[0], seed);
            assert!(trail.last().unwrap().z < -47.9);
            assert!(
                trail
                    .iter()
                    .all(|p| (p.x - BASE.x).hypot(p.z + 41.5) > 1.96)
            );
            assert!(shape.len() + 2 * trail.len() + 6 <= if low { 124 } else { 236 });
        }
    }
}

pub(super) fn draw(f: &mut Frame<'_>) {
    if f.eye.distance(BASE) > 10. || f.get("forest.reveal") & 56 != 56 {
        return;
    }
    if f.get("forest.solved") == 1 {
        let left = f.get("forest.root");
        if (1..=100).contains(&left) {
            grow(f, 1. - left as f32 / 100.);
        }
    } else if f.get("forest.reject") > 0 {
        // One shared response, including every piece in the wrong set.
        let t = (96 - f.get("forest.reject")) as f32 / 46.;
        if t < 1. {
            let fade = (t * 8.).min(1.) * (1. - t).powi(2);
            for (i, slot) in SLOTS.into_iter().enumerate() {
                branch(f, i, f.get(slot), 1., fade, AMBER);
            }
        }
    } else {
        let fit = f.get("forest.fit");
        let i = (fit >> 5) as usize;
        let left = fit & 31;
        if let Some(&slot) = SLOTS.get(i) {
            if (1..=24).contains(&left) {
                let t = (25 - left) as f32 / 24.;
                let fade = (t * 6.).min(1.) * ((1. - t) * 3.).min(1.);
                branch(f, i, f.get(slot), t / 0.67, fade, JADE);
            }
        }
    }
}
