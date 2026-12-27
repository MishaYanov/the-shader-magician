//! Bridge-local effects use the authored terrain and the simulation's exact cast,
//! independent of where the selection preview has moved since the click.
use super::ambience::Frame;
use glam::Vec3;

#[allow(dead_code)]
#[path = "../../../assets/gameplay/mountain_map.rs"]
mod map;

const SPANS: [(usize, usize); 3] = [(0, 2), (3, 6), (7, 13)];
const ICE: [f32; 3] = [0.51, 0.81, 1.];
const OCHRE: [f32; 3] = [1., 0.71, 0.34];
const STARTS: [&str; 3] = ["terra.start0", "terra.start1", "terra.start2"];
const AMBER: [f32; 3] = [1., 0.48, 0.09];

// WallTuck leaves the Grimoire pivot 0.91 m from the eye. Reserve space
// for its cover, the extended staff and the camera's stride sway. Nearby
// decks can move while the player stands still, so sample the live tops.
pub(super) fn hand_depth(eye: Vec3, column_y: impl Fn(usize) -> Option<f32>) -> f32 {
    const REACH: f32 = 1.22;
    let mut room = REACH;
    let gap = |x: f32, z: f32, w: f32, d: f32| {
        ((eye.x - x).abs() - w).max((eye.z - z).abs() - d).max(0.)
    };
    // Each span begins and ends at a fixed landing.
    for &[x, z, w, d, y, _, _] in &map::FLOORS[..map::RESET.len()] {
        room = room.min(gap(x, z, w, d).max(eye.y - y));
    }
    for (i, &[x, z, w, d, _]) in map::COLUMNS.iter().enumerate() {
        let distance = gap(x, z, w, d);
        if distance < room && let Some(y) = column_y(i) {
            room = room.min(distance.max(eye.y - y));
        }
    }
    // The near plane is at 4.5 cm. Leave space for the reading pose.
    (room / REACH).max(0.20)
}

#[test]
fn hand_room_tracks_stone_faces_on_both_sides() {
    let eye = Vec3::new(-13.50, 4.84, 23.8);
    let low = |_: usize| Some(3.20);
    assert!((0.24..0.29).contains(&hand_depth(eye, low)));
    assert_eq!(hand_depth(eye + Vec3::Y * 1.4, low), 1.);
    let east = Vec3::new(-10.06, 4.84, 23.8);
    assert_eq!(hand_depth(east, low), 1.);
    let raised = hand_depth(east, |i| Some(if i == 1 { 4.6 } else { 3.2 }));
    assert!((0.24..0.28).contains(&raised));
}

pub(super) fn append(f: &mut Frame<'_>) {
    // Preserve the impact over secondary particles when a busy scene hits the cap.
    if f.get("mountain.moving") > 0 {
        travel(f);
    } else {
        reject(f);
        if f.get("terra.settle") > 0 {
            latch(f);
            if !f.reduced {
                settle(f);
            }
        }
    }
    if f.get("terra_unlocked") == 0 {
        let tick = if f.reduced {
            0
        } else {
            f.get("mountain.tick") % 180
        };
        let phase = std::f32::consts::TAU * tick as f32 / 180.;
        let heart = Vec3::new(5.6, 5.77 + 0.105 * phase.sin(), 40.73);
        if heart.distance_squared(f.eye) < 24. * 24. {
            let pulse = (2. * phase).cos();
            f.glow(
                heart + Vec3::Z * 0.85,
                2.2 + 0.24 * pulse,
                OCHRE,
                0.28 + 0.09 * pulse,
            );
            for i in 0..8 {
                let angle = phase + i as f32 * std::f32::consts::FRAC_PI_4;
                let offset = Vec3::new(0.86 * angle.cos(), 1.14 * angle.sin(), 0.48);
                f.mote(
                    heart + offset,
                    0.028,
                    OCHRE,
                    0.58 + 0.3 * (angle * 3.).cos(),
                );
            }
        }
    }
    let stride = if f.low { 2 } else { 1 };
    for (left, right) in SPANS {
        let [a, z, w, _, height] = map::COLUMNS[left];
        let b = map::COLUMNS[right][0];
        if (z - f.eye.z).abs() > 59. {
            continue;
        }
        // Offset the banks below even a fully lowered deck. Motion is periodic
        // about fixed anchors so there are no cloud respawns at the gorge rim.
        for n in (0..36).step_by(stride) {
            let seed = (n + left * 36) as f32;
            let depth = (n % 3) as f32 - 1.;
            let phase = seed * 2.39996;
            let swell = phase + f.t * (0.085 + depth * 0.022);
            let x = a - w - 4. + (b - a + 2. * w + 8.) * (n / 3) as f32 / 11.;
            let p = Vec3::new(
                x + 2. * swell.sin(),
                height - 6.8 + 0.5 * swell.cos() - 1.6 * depth.abs(),
                z + 6.5 * depth + 1.7 * (phase + 0.053 * f.t).cos(),
            );
            let opacity = (0.14 + 0.04 * phase.sin()) * if f.low { 1.45 } else { 1. };
            let tint = if depth == 0. {
                [0.48, 0.66, 0.86]
            } else {
                [0.19, 0.33, 0.56]
            };
            f.mist(p, 10. + 1.6 * phase.cos(), tint, opacity);
        }
    }

    // Fine suspended mineral glints move within an eye-local volume. The edge
    // fades to zero before wrapping, including during the summit introduction.
    let mut seed = 0x18491234u32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    for i in 0..if f.low { 84 } else { 168 } {
        let phase = random() * 6.2831855;
        let drift = f.t * 0.43 + phase;
        let point = Vec3::new(random(), random(), random()) * 16.
            + Vec3::new(0.09 * f.t, 0.17 * drift.sin(), 0.24 * drift.cos());
        let d = (point - f.eye + Vec3::splat(8.)).rem_euclid(Vec3::splat(16.)) - Vec3::splat(8.);
        let fade = ((8. - d.length()) * 0.5).clamp(0., 1.);
        if fade > 0. && d.length_squared() > 1. {
            f.mote(
                f.eye + d,
                0.009,
                if i % 6 == 0 { OCHRE } else { ICE },
                fade * (0.48 + 0.22 * drift.cos()),
            );
        }
    }
}

// Use the same 18-tick smoothstep as step_span. A/D can move the preview
// while these three columns are still in transit.
fn lift(remaining: i32) -> f32 {
    let t = 1. - remaining.clamp(0, 18) as f32 / 18.;
    t * t * (3. - 2. * t)
}

fn travel(f: &mut Frame<'_>) {
    let center = f.get("mountain.center") as usize;
    if center == 0 || center >= map::COLUMNS.len() - 1 {
        return;
    }
    let direction = f.get("mountain.delta") as f32;
    let remaining = f.get("mountain.moving");
    let u = lift(remaining);
    let tint = if direction > 0. { OCHRE } else { ICE };
    for (slot, key) in STARTS.into_iter().enumerate() {
        let [x, z, w, depth, h] = map::COLUMNS[center + slot - 1];
        let top = h + (f.get(key) as f32 + direction * u) * 1.4;
        for side in [-1., 1.] {
            // Flecks shear off the long outer lips and lag behind the stone.
            let count = if f.low { 3 } else { 6 };
            for i in 0..count {
                let s = (i as f32 + 0.5) / count as f32;
                let rim = Vec3::new(x + (2. * s - 1.) * w, top + 0.065, z + side * depth);
                f.glow(rim, 0.66, tint, 0.5);
                f.mote(rim, 0.069, tint, 0.94);
                if !f.reduced {
                    let lag = 1.4 * (u - lift(remaining + 3 + i % 4));
                    let d = Vec3::new(0., -direction * lag, side * 0.14);
                    f.mote(rim + d, 0.042, tint, 0.81);
                    f.glow(rim + d * 0.5, 0.36, tint, 0.34);
                }
            }
        }
    }
}

// Only answer a rejected click. In particular, no stone is singled out
// before the player tries the move.
fn reject(f: &mut Frame<'_>) {
    let ticks = f.get("hud.reject");
    let group = f.get("mountain.near");
    if ticks <= 0 || f.get("mountain.invalid") == 0 || !(1..=3).contains(&group) {
        return;
    }
    let (first, last) = SPANS[group as usize - 1];
    let life = (ticks as f32 / 16.).min(1.);
    let t = if f.reduced { 0. } else { 1. - life };
    let coral = [1., 0.13, 0.055];
    for j in first..=last {
        if f.get("mountain.ghost") & (1 << j) == 0 {
            continue;
        }
        let [x, z, w, depth, h] = map::COLUMNS[j];
        let offset = ((f.get("mountain.heights") >> (2 * (j - first))) & 3) - 1;
        let y = h + 1.4 * offset as f32 + 0.08;
        for dx in [-1., 1.] {
            for i in 0..if f.low { 5 } else { 9 } {
                let angle = i as f32 * 2.4;
                let p = Vec3::new(
                    x + dx * (w - 0.18 - t * (0.42 + 0.2 * angle.sin())),
                    y + 4. * t * (1. - t) * (0.21 + 0.17 * angle.cos()),
                    z + angle.sin() * depth * 0.91,
                );
                f.glow(p, 0.57, coral, life * 0.68);
                f.mote(p, 0.069, coral, life);
            }
        }
    }
}

fn level(heights: i32, count: usize) -> bool {
    (0..count).all(|i| (heights >> (2 * i)) & 3 == 1)
}

fn latch(f: &mut Frame<'_>) {
    let group = f.get("mountain.near");
    if !(1..=3).contains(&group) {
        return;
    }
    let (first, last) = SPANS[group as usize - 1];
    let count = last + 1 - first;
    if !(first..=last).contains(&(f.get("mountain.center") as usize))
        || !level(f.get("mountain.heights"), count)
    {
        return;
    }
    let life = (f.get("terra.settle") as f32 / 24.).min(1.);
    let front = if f.get("mountain.reverse") != 0 {
        life
    } else {
        1. - life
    };
    let [x, z, w, depth, h] = map::COLUMNS[first];
    let n = count * if f.low { 4 } else { 8 };
    // A single line of gold seats along each continuous, level edge.
    for i in 0..n {
        let s = (i as f32 + 0.5) / n as f32;
        let strength = if f.reduced {
            life * 0.6
        } else {
            (life * 0.55 + (1. - 4. * (s - front).abs()).max(0.) * 0.8).min(1.)
                * (life * 4.).min(1.)
        };
        for side in [-1., 1.] {
            let p = Vec3::new(
                x - w + s * 2. * w * count as f32,
                h + 0.08,
                z + side * (depth - 0.1),
            );
            f.glow(p, 0.94, AMBER, strength * 0.77);
            if !f.low && i % 2 == 0 {
                f.mote(p, 0.095, OCHRE, strength);
            }
        }
    }
}

fn settle(f: &mut Frame<'_>) {
    let ticks = f.get("terra.settle");
    let center = f.get("mountain.center") as usize;
    if !(1..=24).contains(&ticks) || center == 0 || center >= map::COLUMNS.len() - 1 {
        return;
    }
    let t = (24 - ticks) as f32 / 24.;
    let fade = (1. - t).powi(2);
    let delta = f.get("mountain.delta");
    for (slot, key) in STARTS.into_iter().enumerate() {
        let [x, z, w, depth, h] = map::COLUMNS[center + slot - 1];
        let y = h + (delta + f.get(key)) as f32 * 1.4;
        for n in (0..24).step_by(if f.low { 2 } else { 1 }) {
            let phase = (n + slot * 24) as f32 * 2.39996;
            let sign = if n % 4 < 2 { 1. } else { -1. };
            let offset = sign * (w - 0.06 + 0.23 * t);
            let p = Vec3::new(x + offset, y + 0.04, z + depth * 0.91 * phase.sin());
            let lift = 0.45 + 0.22 * phase.cos();
            if n % 4 == 0 {
                f.mist(
                    p + Vec3::Y * (0.11 + lift * t),
                    0.52 + t,
                    [0.73, 0.65, 0.53],
                    0.46 * fade,
                );
            }
            f.mote(
                p + Vec3::new(phase.sin() * t, (2. * lift - 1.1 * t) * t, phase.cos() * t),
                0.036,
                OCHRE,
                0.91 * fade,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lock_requires_every_stone_in_the_crossing() {
        for (first, last) in SPANS {
            let count = last + 1 - first;
            let flat = (0..count).fold(0, |a, i| a | (1 << (2 * i)));
            assert!(level(flat, count));
            for i in 0..count {
                assert!(!level(flat - (1 << (2 * i)), count));
                assert!(!level(flat + (1 << (2 * i)), count));
            }
        }
    }

    #[test]
    fn moving_rim_matches_the_simulated_deck() {
        assert_eq!(lift(18), 0.);
        assert_eq!(lift(9), 0.5);
        assert_eq!(lift(0), 1.);
        for i in 1..=18 {
            assert!(lift(i) < lift(i - 1));
        }
    }
}
