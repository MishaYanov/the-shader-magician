//! Retrace only the fitted bronze inlays. The sockets share a front plane,
//! while the turn and terminal belong to the piece the player placed.
use super::{Frame, HONEY, JADE, Vec3, TAU};

const SLOTS: [&str; 3] = ["forest.bottom", "forest.middle", "forest.top"];
const AMBER: [f32; 3] = [1., 0.31, 0.095];
// SIGILS sit at -39.43. The fitted bough adds .025 and its pivot another .041.
const BASE: Vec3 = Vec3::new(-7.8, 1.02, -39.351);

fn socket(i: usize) -> Vec3 {
    BASE + Vec3::Y * (0.5 * i as f32)
}

// The glyph contours use the centre of the raised lip on Bough1/2/3.
// Their cutouts must remain open even when the entire tracing lights up.
fn contour(piece: i32, t: f32) -> Vec3 {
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

fn grow(f: &mut Frame<'_>, t: f32) {
    let fade = (t * 12.).min(1.) * ((1. - t) * 3.5).min(1.);
    let height = if f.reduced { 2.98 } else { 0.65 + 2.33 * (t / 0.73).min(1.) };
    let n = if f.low { 25 } else { 47 };
    for k in 0..=n {
        let y = 0.65 + 2.33 * k as f32 / n as f32;
        if y > height {
            break;
        }
        let p = BASE + Vec3::Y * (y - BASE.y);
        f.glow(p, if f.low { 0.16 } else { 0.12 }, JADE, fade * 0.6);
    }
    let bud = BASE + Vec3::Y * (height - BASE.y);
    f.glow(bud, 0.32, HONEY, fade * 0.87);
    for (i, slot) in SLOTS.into_iter().enumerate() {
        let u = if f.reduced { 1. } else { (height - socket(i).y) / 0.83 };
        branch(f, i, f.get(slot), u, fade, HONEY);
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
