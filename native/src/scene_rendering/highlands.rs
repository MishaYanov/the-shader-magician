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

pub(super) fn append(f: &mut Frame<'_>) {
    // Preserve the impact over secondary particles when a busy scene hits the cap.
    if !f.reduced && f.get("mountain.moving") == 0 {
        settle(f);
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

fn settle(f: &mut Frame<'_>) {
    let ticks = f.get("terra.settle");
    let center = f.get("mountain.center") as usize;
    if !(1..=24).contains(&ticks) || center == 0 || center >= map::COLUMNS.len() - 1 {
        return;
    }
    let t = (24 - ticks) as f32 / 24.;
    let fade = (1. - t).powi(2);
    let delta = f.get("mountain.delta");
    for (slot, key) in ["terra.start0", "terra.start1", "terra.start2"]
        .iter()
        .enumerate()
    {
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
