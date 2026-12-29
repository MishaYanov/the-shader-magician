//! Match the vertical reach and release of each hunter on the gameplay clock.
use super::{Frame, IRIS, PEARL, Vec3, course};
use std::f32::consts::PI;

const EMBER: [f32; 3] = [1., 0.19, 0.035];
const SCARLET: [f32; 3] = [1., 0.028, 0.093];
const GOLD: [f32; 3] = [1., 0.68, 0.12];

pub(super) fn append(f: &mut Frame<'_>, x: f32) {
    let metres = |key| f.get(key) as f32 * 0.001;
    let target = metres("cav.climb");
    let hole = metres("cav.breach");
    let strike = metres("cav.strike");
    // A breach and its follow-up may share the same ground. Draw only
    // the live attack, even while the first hunter is retreating.
    match f.get("cav.threat") {
        3 => strike_zone(f, hole, strike, false),
        2 => strike_zone(f, target, strike, true),
        _ => {}
    }
    if f.get("cav.ground") == 0 || f.get("cav.y") < -100 {
        return;
    }
    let speed = (f.get("cav.vx") as f32 * 0.001).max(3.2);
    for lip in course::HURDLES {
        let time = (lip - x) / speed;
        if !(0.15..1.2).contains(&time) {
            continue;
        }
        // The seam rises before the first possible take-off. Leave the
        // silhouette of a jumping magician completely clear.
        let cue = ((1.2 - time) * 2.7).min(1.);
        let top = Vec3::new(lip, 0.48, 1.41);
        f.glow(top, 1.93, GOLD, 0.85 * cue);
        let drift = if f.reduced { 0. } else { cue * 0.16 };
        for i in -6..=6 {
            let a = i as f32 / 6.;
            let p = top + Vec3::new(a * 0.67, 0.09 + (1. - a * a) * (0.38 + drift), 0.);
            if i % 2 == 0 {
                f.glow(p, 0.53, GOLD, 0.83 * cue);
            }
            f.mote(p, 0.071, PEARL, 0.96 * cue);
        }
    }
    if x > course::DROP - 4. && x < course::DROP + 8. && f.get("cav.hover") == 0 {
        // Rehearse the last fall in the space beneath the blue floor.
        // A thread of blue light descends and wakes the violet shelf.
        let dx = (x + 1.6).clamp(course::DROP + 2., course::DROP + 7.7);
        let phase = if f.reduced {
            0.85
        } else {
            (f.get("cav.tick") % 58) as f32 / 58.
        };
        for i in 0..10 {
            let k = phase - 0.032 * i as f32;
            if k < 0. {
                continue;
            }
            let p = Vec3::new(dx, -1.26 - 2.72 * k * k, 1.44);
            let c = if k < 0.55 { super::ICE } else { IRIS };
            f.glow(p, 0.78, c, 0.82 - 0.07 * i as f32);
            if i == 0 {
                f.mote(p, 0.097, PEARL, 1.);
            }
        }
        f.glow(Vec3::new(dx, -4.08, 1.46), 2.85, IRIS, 0.48 + phase * 0.38);
    }
}

fn strike_zone(f: &mut Frame<'_>, x: f32, delay: f32, hook: bool) {
    let origin = Vec3::new(x, 0.085, 1.31);
    let heat = 1. - (delay / 1.05).clamp(0., 1.);
    let color = if hook { SCARLET } else { EMBER };
    if delay >= -0.14 {
        // The contact limits stay fixed while the light runs down the
        // claws or up from the fracture. No rotating marker on empty air.
        let alpha = 0.45 + 0.55 * heat;
        let extent = if hook { 2.96 } else { 0.55 };
        for side in [-1., 1.] {
            let heel = origin + Vec3::X * side * 1.3;
            f.glow(heel, 1.13, color, 0.94 * alpha);
            for i in 0..=6 {
                let s = i as f32 / 6.;
                let p = if hook {
                    heel + Vec3::Y * s * extent
                } else {
                    origin + Vec3::new(side * s * 1.3, extent, 0.)
                };
                f.mote(p, 0.078, color, alpha);
                if !f.low {
                    f.glow(p, 0.66, color, 0.47 * alpha);
                }
            }
            let head = if hook {
                heel + Vec3::Y * extent * (1. - heat * heat)
            } else {
                heel + Vec3::Y * extent * heat * heat
            };
            f.glow(head, 1.08, color, 0.87);
            f.mote(head, 0.119, PEARL, 0.97);
        }
        if !hook {
            for j in 0..=4 {
                let p = origin + Vec3::X * (j as f32 - 2.) * 0.49;
                f.glow(p, 0.93, color, 0.39 + 0.5 * heat);
            }
        }
    }
    if f.reduced || !(-0.49..=0.).contains(&delay) {
        return;
    }
    // Chips fly only after the hit. Cool down immediately when the jaws
    // release so a retreat across the old mark visibly becomes safe.
    let t = -delay / 0.49;
    let flash = (1. - t * 3.5).max(0.);
    f.glow(origin, 3.8, color, flash * 0.86);
    f.glow(origin, 1.47, PEARL, flash);
    let count = if f.low { 6 } else { 15 };
    for i in 0..count {
        let a = i as f32 * 2.4;
        let side = if i % 2 == 0 { 1. } else { -1. };
        let height = if hook { 0.61 } else { 1.36 };
        let p = origin
            + Vec3::new(
                side * (0.37 + (1.52 + 0.6 * a.cos()) * t),
                height * (0.82 + 0.32 * a.sin()) * (t * PI).sin(),
                0.09,
            );
        f.mote(
            p,
            0.085 * (1. - 0.65 * t),
            if t < 0.3 { GOLD } else { [0.6, 0.37, 0.52] },
            1. - t,
        );
        if i % 3 == 0 {
            f.mist(p, 1.04 + t, [0.74, 0.46, 0.48], 0.48 * (1. - t));
        }
    }
}
