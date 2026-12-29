//! A successful ignition draws heat along the actual brass inlays. A cold
//! forge sends a broken silver trace back to each missing source.
use super::{AMBER, CREAM, Frame, Light, WORKS, rules, spells};
use glam::Vec3;
use std::f32::consts::TAU;

const ASH: [f32; 3] = [0.55, 0.69, 1.];
const REFUSED: [f32; 3] = [1., 0.09, 0.24];

pub(super) fn draw(f: &mut Frame, transfer: Option<(i32, i32)>, lights: &mut Vec<Light>) {
    let tick = f.get("city.tick");
    let pair = [f.get("city.old"), f.get("city.new")];
    // Rejection is recorded on cast. Delay the visible response until the
    // projectile has had its full twelve ticks to reach the furnace.
    let fail = f.get("city.fail");
    let (target, retired, age, rejected) = if (53..=108).contains(&fail) {
        (f.get("city.rejected"), 0, 108 - fail, true)
    } else if let Some((at, retired)) = transfer {
        (pair[1], retired, tick - at, false)
    } else {
        return;
    };
    if !(0..56).contains(&age) {
        return;
    }
    let Some(sources) = rules::sources(target) else {
        return;
    };
    let u = age as f32 / 56.;
    let power = 1. - u * u;
    let color = if rejected { REFUSED } else { AMBER };
    let p = hearth(target);
    f.glow(p, 3.65, color, 0.66 * power);
    spells::light(lights, f.eye, p, color, 7. * power, 4.);
    mark(f, p, rejected, u);
    if (1..=5).contains(&retired) && target != 6 {
        // The fire displaced from the older slot goes out in a puff of ash.
        let cold = hearth(retired);
        f.mist(cold, 3.25, ASH, 0.71 * power);
        if !f.reduced {
            for i in 0..if f.low { 5 } else { 12 } {
                let a = 2.4 * i as f32;
                let drift = Vec3::new(a.sin() + u, 1.95 * u, a.cos());
                f.glow(cold + drift * u.sqrt(), 0.48, ASH, power);
            }
        }
    }
    for &source in sources {
        if rejected && pair.contains(&source) {
            continue;
        }
        let start = hearth(source);
        let hue = if rejected { ASH } else { CREAM };
        f.glow(start, 2.92, hue, 0.71 * power);
        if rejected {
            // Keep the absent source visible after the return spark reaches
            // it. Paired glints trace the two rattling leaves of its shutter.
            let urge = if f.reduced {
                1.
            } else {
                (u * TAU * 2.).sin().abs()
            };
            for side in [-1., 1.] {
                let latch = start + Vec3::new(side * 0.65, 0.23 + urge * 0.19, 0.);
                f.glow(latch, 1.1, ASH, 0.39 + 0.53 * urge);
                f.mote(latch, 0.17, ASH, 1.);
            }
        }
        if f.reduced {
            continue;
        }
        let path = inlay(source, target);
        let count = if f.low { 12 } else { 27 };
        for i in 0..count {
            let lag = i as f32 / count as f32;
            let t = (u - lag * 0.47) / 0.66;
            if !(0. ..=1.).contains(&t) {
                continue;
            }
            let p = sample(&path, if rejected { 1. - t } else { t });
            let gain = (1. - lag) * (1. - u.powi(4));
            if i == 0 {
                f.glow(p, 2.06, if rejected { ASH } else { AMBER }, 0.88 * gain);
                spells::light(lights, f.eye, p + Vec3::Y * 0.61, hue, 3.9 * gain, 2.95);
            }
            if rejected {
                if i % 3 == 0 {
                    f.glow(p, 0.71, ASH, gain);
                    f.mote(p, 0.12, ASH, gain);
                }
            } else {
                f.glow(p, if f.low { 1.42 } else { 1.1 }, AMBER, gain);
                if !f.low || i % 2 == 0 {
                    f.glow(p, 0.55, CREAM, gain);
                }
            }
        }
    }
}

fn hearth(id: i32) -> Vec3 {
    let [x, z] = WORKS[(id - 1) as usize];
    Vec3::new(x, 1.88, z)
}

// Trace the bronze rim on ignition. A closed X above cold coals is
// deliberately unlike the moving red chevrons that warn of a charge.
fn mark(f: &mut Frame, p: Vec3, rejected: bool, age: f32) {
    let n = if f.low { 14 } else { 32 };
    let power = 1. - age * age;
    for i in 0..n {
        let u = i as f32 / n as f32;
        if rejected {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let x = (i / 2) as f32 / (n / 2 - 1) as f32 * 1.54 - 0.77;
            let pos = p + Vec3::new(x, 0.21, x * side);
            f.glow(pos, 0.58, REFUSED, power);
            f.mote(pos, 0.12, REFUSED, power);
        } else {
            let a = TAU * u;
            let dir = Vec3::new(a.cos(), 0., a.sin());
            let radius = if f.reduced { 1.32 } else { 1.1 + age * 0.97 };
            f.glow(p + dir * radius, 0.72, CREAM, power);
        }
    }
}

// The north/south curbs turn at x=15.81 before the grate openings. A
// cross-town feed runs around the fountain rather than through the bowl.
fn inlay(source: i32, target: i32) -> [Vec3; 8] {
    let start = hearth(source);
    let end = hearth(target);
    let rail = |x, z| Vec3::new(x, 0.088, z);
    let side = if start.x == 0. {
        end.x.signum()
    } else {
        start.x.signum()
    };
    if source == 1 || target == 6 {
        let z = if source == 1 { 1. } else { -1. };
        let mut path = [
            start,
            rail(0., 3.52 * z),
            rail(side * 1.38, 3.24 * z),
            rail(side * 2.5, 2.52 * z),
            rail(side * 4.24, 2.52 * z),
            rail(side * 15.81, 2.52 * z),
            rail(side * 16.01, 2.52 * z),
            end,
        ];
        if target == 6 {
            path[1..7].reverse();
        }
        path
    } else if start.x == end.x {
        [
            start,
            rail(side * 16.01, 2.52),
            rail(side * 15.81, 2.52),
            rail(side * 15.81, 1.26),
            rail(side * 15.81, -1.26),
            rail(side * 15.81, -2.52),
            rail(side * 16.01, -2.52),
            end,
        ]
    } else {
        [
            start,
            rail(-15.81, 2.52),
            rail(-2.51, 2.52),
            rail(0., 3.52),
            rail(2.51, 2.52),
            rail(15.81, 2.52),
            rail(15.81, -2.52),
            end,
        ]
    }
}

// Constant speed around each bend. Two feeds of unequal lengths arrive
// together even when one crosses the entire district.
fn sample(path: &[Vec3; 8], fraction: f32) -> Vec3 {
    let length: f32 = path.windows(2).map(|w| w[0].distance(w[1])).sum();
    let mut remaining = fraction * length;
    for pair in path.windows(2) {
        let step = pair[0].distance(pair[1]);
        if remaining <= step {
            return pair[0].lerp(pair[1], remaining / step);
        }
        remaining -= step;
    }
    path[7]
}

#[test]
fn every_dependency_avoids_the_fountain_and_grates() {
    for target in 1..=6 {
        for &source in rules::sources(target).unwrap() {
            let path = inlay(source, target);
            assert_eq!(sample(&path, 0.), hearth(source));
            assert!(sample(&path, 1.).distance(hearth(target)) < 0.0001);
            for tick in 0..=100 {
                let p = sample(&path, tick as f32 / 100.);
                assert!(p.x.hypot(p.z) > 3.1);
                assert!(
                    rules::GRATES
                        .iter()
                        .all(|&[x, z]| (p.x - x).abs() > 2.2 || (p.z - z).abs() > 0.8)
                );
            }
        }
    }
}
