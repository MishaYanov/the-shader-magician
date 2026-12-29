//! Readable side-view warnings and a short velocity-dependent Velora wake.
mod cleavage;
mod pursuit;
pub(super) use cleavage::articulate;
use super::ambience::Frame;
use glam::Vec3;
use std::f32::consts::TAU;

pub(super) fn append(f: &mut Frame<'_>) {
    let x = f.get("cav.x") as f32 * 0.001;
    let y = f.get("cav.y") as f32 * 0.001;
    let speed = f.get("cav.vx") as f32 * 0.001;
    let t = if f.reduced {
        0.
    } else {
        f.get("cav.tick") as f32 / 60.
    };
    let cyan = [0.08, 0.86, 1.];
    let danger = [1., 0.085, 0.23];
    if f.get("velora.unlocked") == 0 {
        f.glow(
            Vec3::new(3.8, 1.85 + 0.13 * (t * 2.).sin(), 0.48),
            2.55,
            cyan,
            0.46,
        );
    }
    if f.get("caverns.solved") == 0 && f.get("cav.phase") == 0 {
        practice(f, x, danger);
    }
    let threat = f.get("cav.threat");
    if f.get("cav.phase") > 0 {
        pursuit::append(f, x);
    }
    // Heavy contacts are locked to the same planted foot as the hunter.
    // Free a little grit on each impact and keep it behind every warning.
    if !f.reduced && threat==0 && f.get("cav.phase")>0 && x<course::DROP {
        let d=f.get("cav.giant") as f32*0.001;
        let step=(d/1.89).floor();
        let u=(d-step*1.89)/1.24;
        if u<1. {
            let sole=step*1.89+1.04+if step as i32%2==0{1.7}else{-1.1};
            for j in 0..if f.low{3}else{8} {
                let seed=j as f32*2.39;
                let p=Vec3::new(sole+seed.cos()*(0.23+u),0.13+u*(1.-u)*(1.37+seed.sin()),0.52);
                f.mote(p,0.063,[0.67,0.46,0.91],0.64*(1.-u));
            }
            f.glow(Vec3::new(sole,0.16,0.48),1.7,IRIS,0.42*(1.-u));
        }
    }
    // Resolve puzzle feedback before the cosmetic wake and distant glints.
    if f.get("caverns.solved") == 0 {
        contact(f);
        passage(f, x, y);
    }
    let lift = f.get("cav.lift") as f32 / 1000.;
    if lift > 0. {
        f.glow(Vec3::new(x, y + 0.12, 0.42), 1.48, cyan, 0.65 * lift);
        if !f.reduced {
            // Two continuous curls hug the wake without obscuring the next landing.
            let count = if f.low { 7 } else { 15 };
            for side in [-1., 1.] {
                for i in 0..count {
                    let q = i as f32 / count as f32;
                    let phase = t * 7. - q * 6.;
                    let p = Vec3::new(
                        x - speed * q * 0.29,
                        y + 0.24 + q * 0.32 + side * phase.sin() * 0.18,
                        0.46,
                    );
                    f.glow(
                        p,
                        0.36 * (1. - q * 0.63),
                        if side > 0. { cyan } else { [0.61, 0.33, 1.] },
                        0.78 * (1. - q) * lift,
                    );
                }
            }
        }
        if !f.reduced {
            for i in 0..if f.low { 12 } else { 26 } {
                let q = (t * 2.4 + i as f32 * 0.618).fract();
                let wave = (t * 7. + 10. * q + i as f32).sin();
                let p = Vec3::new(
                    x - speed * (0.035 + q * 0.23),
                    y + 0.13 + wave * (0.08 + q * 0.12),
                    0.29,
                );
                f.mote(p, 0.055 * (1. - q * 0.72), cyan, (1. - q) * lift);
            }
        }
    }
    let restore = f.get("cav.restore") as f32 / 90.;
    if restore > 0. && !f.reduced {
        for i in 0..64 {
            let a = i as f32 * 2.4;
            let q = (i as f32 * 0.618).fract();
            let p = Vec3::new(
                277. + q * 24.,
                -3.9 + (1. - restore) * 6. + a.sin(),
                0.7 + a.cos(),
            );
            f.glow(p, 0.48, cyan, restore * 0.65);
        }
    }
    prism_light(f, x, t);
}

#[allow(dead_code)]
#[path = "../../../gameplay/areas/crystal-caverns/cavern_course.rs"]
mod course;

fn practice(f: &mut Frame<'_>, x: f32, danger: [f32; 3]) {
    if f.get("caverns.hourglass") == 0 {
        // The gold light stays on the glass, even while the hero moves past.
        let p = Vec3::new(course::HOURGLASS, 1.18, -0.62);
        f.glow(p, 1.56, [1., 0.62, 0.12], 0.55);
        f.glow(p, 0.37, [1., 0.88, 0.43], 0.79);
    }
    if x < course::WAKE - 14. {
        return;
    }
    // The threshold stays still. A narrow eye opens as the giant rises
    // behind the player. The iris is visible even with motion reduced.
    let line = Vec3::new(course::WAKE, 0.11, -0.12);
    let near = ((x - (course::WAKE - 5.)) / 5.).clamp(0., 1.);
    let eye = line + Vec3::Y * 2.73;
    let aperture = if f.reduced { 0.36 } else { 0.09 + near * 0.32 };
    f.glow(line, 1.9, danger, 0.58);
    f.glow(eye, 1.98, danger, 0.34 + 0.45 * near);
    for i in 0..=16 {
        let u = i as f32 / 16.;
        let p = line + Vec3::Y * (u * 2.12);
        f.glow(p, 0.43, danger, 0.87);
        f.mote(p, 0.064, [1., 0.38, 0.19], 0.98);
        let dx = 2. * u - 1.;
        for side in [-1., 1.] {
            let edge = eye + Vec3::new(dx * 0.78, side * aperture * (1. - dx * dx), 0.);
            f.mote(edge, 0.099, danger, 1.);
        }
    }
    f.mote(eye, 0.12 + aperture * 0.47, [1., 0.78, 0.33], 1.);
}

// A detached shine would read like a solid floor. Only show the glint
// on the supporting channel or on a wall whose halves are still together.
fn prism_light(f: &mut Frame<'_>, x: f32, t: f32) {
    let hover = f.get("cav.hover") != 0;
    let mut facet = |p: Vec3, violet: bool, phase: f32| {
        let color = if violet {
            [0.68, 0.29, 1.]
        } else {
            [0.09, 0.64, 1.]
        };
        let wave = (t * 2.3 + phase).sin();
        let strength = if hover == violet { 0.52 } else { 0.26 };
        f.glow(
            p,
            1.45 + 0.28 * wave,
            color,
            strength * (0.82 + 0.18 * wave),
        );
        let center = p + Vec3::Y * (0.15 * (t * 1.65 + phase).sin());
        f.glow(center, 0.38, color, 0.84);
        f.mote(center, 0.082, [0.85, 0.96, 1.], 0.9);
        if !f.low {
            for side in [-1., 1.] {
                f.mote(center + Vec3::Y * side * 0.095, 0.048, color, 0.86);
            }
        }
    };
    for (start, end, violet) in course::SPANS {
        if x < start - 24. || x > end + 24. {
            continue;
        }
        if violet != hover { continue; }
        let count = ((end - start) / 1.45).round() as usize;
        for i in 0..count {
            let u = (i as f32 + 0.5) / count as f32;
            let px = start + (end - start) * u;
            facet(Vec3::new(px, -0.55, 1.43), violet, -px * 0.91);
        }
    }
    for (start, violet) in course::WALLS {
        if (x - start).abs() < 24. && (violet == hover || (x-start-0.6).abs()>4.7) {
            for i in 0..3 {
                let h = 0.66 + i as f32 * 1.2;
                facet(Vec3::new(start + 0.74, h, -1.), violet, start - h);
            }
        }
    }
}

const ICE: [f32; 3] = [0.08, 0.74, 1.];
const IRIS: [f32; 3] = [0.82, 0.31, 1.];
const PEARL: [f32; 3] = [0.9, 0.99, 1.];

fn bridge(x: f32, y: f32) -> Option<(f32, f32, bool)> {
    use course::DROP;
    if x > DROP && y < -3.8 {
        Some((DROP - 2., DROP + 8., true))
    } else if y < -0.08 {
        None // The recovery ledge under a missed bridge is basalt.
    } else if x > DROP {
        Some((DROP, DROP + 8., false))
    } else {
        course::SPANS.into_iter().find(|&(a, b, _)| x >= a && x <= b)
    }
}

fn contact(f: &mut Frame<'_>) {
    let tick = f.get("cav.chime");
    let age = (f.get("cav.tick") - tick) as f32 / 43.;
    if tick == 0 || !(0. ..1.).contains(&age) {
        return;
    }
    let x = f.get("cav.chimex") as f32 * 0.001;
    let y = f.get("cav.chimey") as f32 * 0.001;
    let surface = bridge(x, y);
    let hover = f.get("cav.hover") != 0;
    let color = match surface {
        Some((_, _, purple)) if purple != hover => return,
        Some((_, _, true)) => IRIS,
        Some(_) => ICE,
        None => [1., 0.70, 0.22],
    };
    let top = if y < -3.8 { -4. } else { 0. };
    let center = Vec3::new(x, top + 0.14, 0.49);
    let strength = 1. - age * age;
    f.glow(center, 2.18, color, 0.78 * strength);
    if f.reduced {
        f.glow(center, 0.76, PEARL, 0.76 * strength);
        return;
    }
    // A short fan of chips rises from the contact, never from a key press.
    let n = if f.low { 8 } else { 16 };
    for i in 0..n {
        let a = i as f32 * 2.4;
        let launch = 0.66 + 0.33 * a.sin();
        let dir = if i % 2 == 0 { -1. } else { 1. };
        let rise = 4. * age * (launch - age);
        if rise <= 0. {
            continue;
        }
        let p = center + Vec3::new(dir * (0.98 + 1.58 * launch) * age, rise, a.cos() * age);
        f.glow(p, 0.57, color, strength * 0.74);
        f.mote(p, 0.09, PEARL, strength);
    }
    let Some((a, b, purple)) = surface else { return };
    // Two straight lanes on walking ice. Interlocking diamonds on Velora
    // crystal. Both stop exactly at the ends of the supported platform.
    let z = if x > course::DROP && !purple { -1. } else { 1.43 };
    let n = if f.low { 9 } else { 20 };
    for edge in [a, b] {
        if (edge - x).abs() < 0.24 {
            continue;
        }
        for i in 0..n {
            let lag = i as f32 / n as f32;
            let u = (age - lag * 0.41) / 0.64;
            if !(0. ..=1.).contains(&u) {
                continue;
            }
            let px = x + (edge - x) * u;
            let gap = if purple {
                0.33 * (2. * ((px - a) / 1.43).fract() - 1.).abs()
            } else {
                0.19
            };
            let p = Vec3::new(px, top - 0.49, z);
            let power = (1. - lag * 0.88) * strength;
            for dir in [-1., 1.] {
                let point = p + Vec3::Y * (gap * dir);
                f.glow(point, if f.low { 0.93 } else { 0.66 }, color, 0.96 * power);
                if !f.low && i % 3 == 0 {
                    f.mote(point, 0.076, PEARL, power);
                }
            }
            if i == 0 {
                f.glow(p, 2.39, color, 0.79 * strength);
                f.glow(p, 0.72, PEARL, strength);
            }
        }
    }
}

fn passage(f: &mut Frame<'_>, x: f32, y: f32) {
    let hover = f.get("cav.hover") != 0;
    if x > course::DROP && hover && f.get("cav.ground") == 0 && y < 0. {
        // During the deliberate fall, answer the passing blue floor with
        // violet light directly under the projected landing on the shelf.
        let intensity = (-y / 3.75).clamp(0., 1.);
        let p = Vec3::new(x, -4.14, 1.44);
        f.glow(p, 3.42, IRIS, 0.89 * intensity);
        f.glow(p, 0.91, PEARL, 0.92 * intensity);
        if !f.reduced {
            for i in 0..if f.low { 6 } else { 13 } {
                let u = (i as f32 * 0.618).fract();
                let p = Vec3::new(x - u * 0.96, y * (1. - u) + 0.22, -0.35);
                f.glow(p, 0.87, if u > 0.5 { ICE } else { IRIS }, (1. - u) * 0.72);
            }
        }
        return;
    }
    let gate = f.get("cav.gate");
    if gate == 0 {
        return;
    }
    let i = (gate.unsigned_abs() - 1) as usize;
    let dir = gate.signum() as f32;
    let Some(&(wall, purple)) = course::WALLS.get(i) else {
        if let Some(&lip) = course::HURDLES.get(i - course::WALLS.len()) {
            // Only a grounded or low contact lights the lip. Passing above
            // it in a jump never draws a second, misleading obstacle.
            let top = Vec3::new(lip, 0.59, 1.43);
            f.glow(top, 1.88, [1., 0.61, 0.09], 0.93);
            for i in -3..=3 {
                let u = i as f32 / 3.;
                f.mote(top + Vec3::new(u * 0.32, 0.37 - u.abs() * 0.28, 0.), 0.077, PEARL, 1.);
            }
        }
        return;
    };
    let color = if purple { IRIS } else { ICE };
    let width = if purple { 1.11 } else { 1.2 };
    let mid = wall + width * 0.5;
    let center = Vec3::new(mid, 1.9, -0.92);
    if hover == purple {
        // A single, steady latch against the actual face. Cross its two
        // beams above the hat, distinct from the red attack telegraphs.
        let edge = center - Vec3::X * (dir * width * 0.5);
        let n = if f.low { 11 } else { 22 };
        for j in 0..=n {
            let u = j as f32 / n as f32;
            let p = edge + Vec3::Y * (3.87 * u - 1.76);
            f.glow(p, 0.79, color, 0.84);
            if !f.low {
                f.glow(p, 0.33, PEARL, 0.83);
            }
        }
        let lock = center + Vec3::Y * 0.84;
        f.glow(lock, 2.38, [1., 0.42, 0.12], 0.94);
        for j in -4..=4 {
            let d = 0.132 * j as f32;
            for side in [-1., 1.] {
                let p = lock + Vec3::new(d, side * d, 0.1);
                f.glow(p, 0.47, [1., 0.55, 0.08], 0.91);
                f.mote(p, 0.103, PEARL, 0.99);
            }
        }
    } else {
        // The gate opens into two arcs behind the mage. Anchor their phase
        // to the crossing, including when the player turns around or pauses.
        let u = (0.5 + (x - mid) * dir / (width + 0.64)).clamp(0., 1.);
        let phase = if f.reduced { 1. } else { (u * TAU * 0.5).sin() };
        f.glow(center, 4.25, color, 0.66 * phase);
        let n = if f.low { 10 } else { 24 };
        for side in [-1., 1.] {
            for j in 0..n {
                let v = j as f32 / (n - 1) as f32;
                let dx = dir * (v - 0.5) * (1.13 + 1.52 * phase);
                let dy = 0.12 + phase * (1.19 + 0.58 * (TAU * 0.5 * v).sin());
                let p = center + Vec3::new(dx, dy * side, 0.);
                f.glow(p, 0.81, color, phase * 0.85);
                if j % 3 == 0 {
                    f.mote(p, 0.091, PEARL, phase);
                }
            }
        }
    }
}

#[test]
fn shelf_and_upper_span_have_opposite_support() {
    let x = course::DROP + 4.;
    assert!(!bridge(x, 0.).unwrap().2);
    assert!(bridge(x, -3.92).unwrap().2);
    for (a, b, purple) in course::SPANS {
        let mid = (a + b) * 0.5;
        assert_eq!(bridge(mid, 0.), Some((a, b, purple)));
        assert_eq!(bridge(mid, -3.9), None);
    }
}
