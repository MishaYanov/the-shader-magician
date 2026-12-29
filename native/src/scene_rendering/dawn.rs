//! The seal, the crystals and the downhill wave share the baked hill coordinates.
use super::ambience::Frame;
use glam::Vec3;
use std::f32::consts::TAU;

#[allow(dead_code)]
#[path = "../../../assets/gameplay/chapel_map.rs"]
mod hill;

const GOLD: [f32; 3] = [1., 0.63, 0.16];
const SUN: [f32; 3] = [1., 0.87, 0.56];

fn crystal(rod: i32) -> Vec3 {
    hill::RODS[rod.clamp(0, 15) as usize].into()
}

// Small variations keep the motes anchored to the world as the camera turns.
fn seed(i: usize) -> f32 {
    let mut x = (i as u32).wrapping_mul(0x9e3779b9);
    x = (x ^ (x >> 16)).wrapping_mul(0x85ebca6b);
    (x >> 8) as f32 / 16777216.
}

fn arc(from: Vec3, to: Vec3, t: f32) -> Vec3 {
    from.lerp(to, t) + Vec3::Y * (4. * t * (1. - t) * 1.25)
}

// The lamp and its tail share the same 23-tick flight. The last seven ticks
// belong to the ray opening into the new pedestal.
pub(super) fn flying_lamp(from: i32, to: i32, ticks: i32) -> ([f32; 3], f32) {
    let t = (1. - ticks.clamp(0, 30) as f32 / 30.) * 1.32;
    let p = arc(crystal(from), crystal(to), t.min(1.));
    let bloom = ((t - 0.86) / 0.46).clamp(0., 1.);
    (p.into(), bloom * bloom * (3. - 2. * bloom))
}

fn exhausted_offset(target: Vec3) -> Vec3 {
    if target == crystal(15) {
        // The brass face protrudes 19 cm. Stop a hand's width in front
        // of it, so the near miss is distinct from turning the dial.
        Vec3::new(0.13, -0.14, 0.44)
    } else {
        -Vec3::Y * 1.53
    }
}

fn transfer_point(from: Vec3, to: Vec3, t: f32, exhausted: bool) -> Vec3 {
    let p = arc(from, to, t);
    if exhausted { p + exhausted_offset(to) * t.powi(4) } else { p }
}

// The packed destinations come from accepted casts, including detours and
// backtracking. Neither the winning route nor the number of branches is implied.
fn route(path: i32) -> [Vec3; 7] {
    std::array::from_fn(|i| crystal((path >> (4 * (6 - i))) & 15))
}

// Run along the grass, below the aerial flight of the actual lamp. Show
// every neighbor, even when it leads back downhill or costs the last ray.
fn tributaries(f: &mut Frame<'_>, source: Vec3, strength: f32) {
    let links = f.get("chapel.links");
    if links == 0 || strength <= 0. {
        return;
    }
    let cyan = [0.37, 0.92, 1.];
    let phase = if f.reduced { 0.5 } else { f.t * 0.68 };
    for i in 0..16 {
        if links & (1 << i) == 0 {
            continue;
        }
        let to = crystal(i);
        let d = f.eye.distance(to);
        let far = (d * 0.035).clamp(0.25, 1.);
        // Two pinpoints meet above the cut glass when Lumina is in reach.
        let high = 0.46 + 0.21 * far;
        let ready = d <= 9. && f.get("lumina.equipped") == 1;
        let tint = if ready { SUN } else { cyan };
        let pulse = 0.5 + 0.5 * (TAU * phase).cos();
        let spread = if ready { 0.14 } else { 0.22 + 0.1 * pulse };
        let side = (f.eye - to).cross(Vec3::Y).normalize_or_zero();
        let top = to + Vec3::Y * high;
        f.glow(to + Vec3::Z * 0.14, 1.7 + far * 1.25, tint, strength * (0.28 + pulse * 0.12));
        for sign in [-1., 1.] {
            for j in 0..4 {
                let k = j as f32 / 3.;
                let p = top + side * sign * k * spread + Vec3::Y * k * 0.17;
                f.glow(p, 0.18 + far * 0.15, tint, strength * 0.63);
                f.mote(p, 0.046 + far * 0.048, tint, strength * 0.89);
            }
        }
        // The same ember color runs along each baked inlay.
        for j in 0..if f.low { 2 } else { 3 } {
            let head = (phase * 0.5 + j as f32 / 3.).fract();
            for k in 0..if f.low { 3 } else { 5 } {
                let u = head - k as f32 * 0.013;
                if !(0.04..0.96).contains(&u) { continue; }
                let mut p = source.lerp(to, u);
                p.y = hill::ground(p.x, p.z) + 0.13 + 0.08 * (TAU * u * 3.).sin();
                let power = strength * (1. - 0.21 * k as f32);
                f.glow(p, 0.46, GOLD, power * 0.58);
                f.mote(p, 0.065, SUN, power);
            }
        }
    }
}

fn afterglow(f: &mut Frame<'_>) {
    let ticks = f.get("chapel.trace");
    if ticks <= 0 {
        return;
    }
    let weight = (ticks as f32 / 40.).min(1.);
    let n = if f.low { 10 } else { 18 };
    let copper = [1., 0.44, 0.17];
    for (i, segment) in route(f.get("chapel.path")).windows(2).enumerate() {
        let (from, to) = (segment[0], segment[1]);
        let end = transfer_point(from, to, 1., i == 5);
        f.glow(end, 0.85, copper, 0.34 * weight);
        for j in 0..n {
            let t = (j as f32 + 0.5) / n as f32;
            let p = transfer_point(from, to, t, i == 5);
            let size = (p.distance(f.eye) * 0.009).clamp(0.042, 0.27);
            f.mote(p, size, copper, weight * 0.54);
            if j % 3 == 0 {
                f.glow(p, size * 5., GOLD, weight * 0.22);
            }
        }
    }
}

fn flow(f: &mut Frame<'_>, target: Vec3, charge: f32, spent: bool) {
    let from = crystal(f.get(if spent { "chapel.return" } else { "chapel.from" }));
    let t = 1. - f.get("chapel.pulse").clamp(0, 30) as f32 / 30.;
    let n = if f.low { 12 } else { 24 };
    for i in 0..n {
        let u = i as f32 / n as f32;
        let phase = t * 1.32 - 0.32 * u;
        if !(0.0..=1.).contains(&phase) {
            continue;
        }
        let point = transfer_point(from, target, phase, spent);
        let size = 0.62 + 0.38 * charge;
        f.glow(point, (0.46 - u * 0.27) * size, GOLD, 0.33 * (1. - u));
        f.mote(point, (0.082 - u * 0.058) * size, SUN, 0.93 * (1. - u));
    }
}

// The six baked rays fan out from the core. The ray just spent is the
// first one no longer drawn. Follow its tip into a little shower of embers.
fn spent_ray(f: &mut Frame<'_>, target: Vec3, spent: i32, t: f32) {
    let angle = (spent as f32 - 2.5) * std::f32::consts::PI / 5.6;
    let (x, y) = angle.sin_cos();
    let radial = Vec3::new(x, y, 0.);
    let side = Vec3::new(y, -x, 0.);
    let ash = spent == 0;
    let tip = if ash { target } else { target + radial * 0.61 };
    let tint = if ash { [1., 0.34, 0.08] } else { GOLD };
    let fade = (1. - t).powi(2);
    f.glow(tip, 1.35 + 0.8 * t, tint, 0.75 * fade);
    for i in 0..if f.low { 10 } else { 20 } {
        let age = (t - seed(i + 30) * 0.12) * 1.15;
        if !(0. ..1.).contains(&age) {
            continue;
        }
        let velocity = radial * (0.46 + seed(i + 4) * 0.88)
            + side * ((seed(i + 93) - 0.5) * 1.9)
            + Vec3::Z * (seed(i + 17) - 0.32);
        let p = tip + velocity * age - Vec3::Y * age * age * if ash { 2.1 } else { 1.25 };
        let light = (1. - age) * (1. - age);
        f.mote(p, 0.037 + seed(i) * 0.037, SUN, light);
        f.glow(p, 0.25, tint, 0.63 * light);
    }
}

// Eight fans of sparks echo the eight points of the seal. All motion is derived
// from the two-second door opening, so loading a solved hill never replays it.
fn sunburst(f: &mut Frame<'_>, t: f32) {
    let center = crystal(15) + Vec3::Z * 0.22;
    if t < 0.19 { return; }
    let age = ((t - 0.19) * 1.65).min(1.);
    let fade = (1. - age).powi(2);
    if fade <= 0. {
        return;
    }
    f.glow(center, 1.8 + 4. * age, SUN, 0.68 * fade);
    let spokes = if f.low { 16 } else { 32 };
    for i in 0..spokes {
        let angle = (i % 8) as f32 * TAU / 8. + (seed(i + 2) - 0.5) * 0.4;
        let (x, y) = angle.sin_cos();
        let distance = 0.38 + (1. - fade) * (1.6 + 2.2 * seed(i + 5));
        let p = center + Vec3::new(x, y, 0.12 + seed(i) * 0.35) * distance;
        f.mote(p, 0.055, SUN, 0.95 * fade);
        f.glow(p, 0.46, GOLD, 0.38 * fade);
    }
}

fn shaft(f: &mut Frame<'_>, base: Vec3, radius: f32, strength: f32) {
    let n = if f.low { 10 } else { 20 };
    let step = 12. / n as f32;
    for i in 0..n {
        let h = i as f32 * step;
        let p = base + Vec3::new(-0.43, 1., -0.19) * h;
        let taper = (1. - h / 12.).sqrt();
        f.glow(p, radius * (1. - h * 0.035), SUN, strength * taper * step);
    }
}

// The pool occupies a physical ring around the cap of the plinth.
fn pool(f: &mut Frame<'_>, base: Vec3, charge: f32, weight: f32) {
    if weight < 0.01 || base.distance(f.eye) > 24. { return; }
    let n = if f.low { 16 } else { 32 };
    let radius = 0.29 + 0.36 * charge;
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        let (s, c) = a.sin_cos();
        let p = base + Vec3::new(s * radius, -1.565, c * radius);
        f.glow(p, 0.4 + 0.26 * charge, GOLD, weight * (0.17 + charge * 0.15));
        if i % 2 == 0 {
            f.mote(p, 0.042 + 0.036 * charge, SUN, weight * 0.92);
        }
    }
}

fn unlock(f: &mut Frame<'_>, center: Vec3, t: f32) {
    if !(0.175..0.93).contains(&t) { return; }
    let n = if f.low { 12 } else { 24 };
    let contact = ((t - 0.175) * 6.).min(1.);
    let open = ((t - 0.34) / 0.66).clamp(0., 1.);
    let width = 0.95 * open * open * (3. - 2. * open);
    let fade = ((0.93 - t) * 2.4).min(1.);
    for i in 0..n {
        let u = (i as f32 + 0.5) / n as f32;
        let y = (u - 0.5) * 3.1;
        if y.abs() > 1.6 * contact { continue; }
        for side in [-1., 1.] {
            let p = center + Vec3::new(side * width, y, 0.13);
            f.glow(p, 0.49 + width, GOLD, 0.31 * fade);
            f.mote(p, 0.066, SUN, 0.81 * fade);
        }
        let theta = u * TAU + contact * 1.06;
        let radius = 0.92 + 0.36 * contact + 2. * open;
        let p = center + Vec3::new(theta.cos(), theta.sin(), 0.18) * radius;
        f.glow(p, 0.49, SUN, contact * fade * 0.46);
    }
}

// Match the surviving crystal animated by the area script. Light each
// pair of pew ends as it passes, then frame the altar with the eight spokes.
fn aisle(f: &mut Frame<'_>) -> Vec3 {
    let t = if f.reduced { 1. } else { 1. - f.get("chapel.aisle") as f32 / 90. };
    let altar = Vec3::new(0., 17.36, -67.05);
    let front = crystal(15).lerp(altar, t * t * (3. - 2. * t));
    f.glow(front + 0.3 * Vec3::Z, 1.64, SUN, 0.44);
    for side in [-1., 1.] {
        for z in [-59.32, -61.86, -64.37] {
            let light = (z - front.z + 0.4).clamp(0., 1.);
            let p = Vec3::new(side * 1.8, 16.43, z);
            f.mote(p, 0.106, SUN, light);
            f.glow(p, 0.84, GOLD, light * 0.53);
            f.glow(p - Vec3::Y * 0.17, 1.23, GOLD, light * 0.19);
        }
    }
    let light = ((t - 0.71) / 0.29).clamp(0., 1.);
    for spoke in 0..8 {
        let (x, y) = (spoke as f32 * TAU / 8.).sin_cos();
        let radial = Vec3::new(x, y, 0.);
        for i in 0..if f.low { 4 } else { 8 } {
            let d = i as f32 / if f.low { 4. } else { 8. };
            let point = altar + radial * (0.87 + d * 0.86) - Vec3::Z * 0.19;
            f.glow(point, 0.42 - d * 0.26, GOLD, light * (1. - d) * 0.57);
            f.mote(point, 0.104 - d * 0.074, SUN, light * (1. - d));
        }
    }
    // Reflected candle pools lead the last ray past the pews. Keep the
    // aisle clear while the moving lamp is crossing overhead.
    for i in 0..8 {
        let z = -57.75 - 1.14 * i as f32;
        let illumination = (z - front.z).clamp(0., 1.);
        for side in [-1., 1.] {
            let p = Vec3::new(0.64 * side, hill::ground(0., z) + 0.05, z);
            f.glow(p, 1.53, GOLD, 0.31 * illumination);
            f.mote(p, 0.055, SUN, 0.74 * illumination);
        }
    }
    front
}

fn dawn(f: &mut Frame<'_>) {
    let t = if f.reduced {
        1.
    } else {
        1. - f.get("chapel.dawn").clamp(0, 120) as f32 / 120.
    };
    let open = ((t - 0.34) / 0.66).clamp(0., 1.);
    let s = open * open * (3. - 2. * open);
    let seal = crystal(15);
    // Light comes through the high windows. The narrow shafts separate as
    // the doors part, then settle into the warm light at the threshold.
    let n = if f.low { 8 } else { 16 };
    let wash = 4. * s * (1. - s);
    if s > 0. {
        for side in [-1., 1.] {
            let window = seal + Vec3::new(side * 0.35, 2.51, 0.22);
            let step = seal + Vec3::new(side * (0.38 + 1.57 * s), -1.43, 2.54);
            let gain = 0.57 * wash + 0.14 * s;
            f.glow(window, 1.18, SUN, gain);
            f.glow(step, 2.2, GOLD, gain);
            for j in 0..n {
                let w = j as f32 / n as f32;
                let size = 0.44 + 1.03 * w;
                let p = window.lerp(step, w);
                f.glow(p, size, SUN, (2.4 / n as f32) * gain / size);
            }
        }
    }
    if t < 1. {
        sunburst(f, t);
        unlock(f, seal, t);
        let front = seal.lerp(hill::PRIEST.into(), s);
        for dx in [-4., 0., 4.] {
            let x = front.x + dx;
            let z = front.z - dx * dx * 0.06;
            let point = Vec3::new(x, hill::ground(x, z) + 0.45, z);
            let intensity = 4. * s * (1. - s);
            f.glow(point, 6., GOLD, intensity * 0.26);
            shaft(f, point, 3.8, intensity * 0.08);
        }
    }
    shaft(f, seal + Vec3::new(2.8, -1., 3.8), 3.8, s * 0.057);
    shaft(f, hill::PRIEST.into(), 2.2, s * s * 0.05);
}

pub(super) fn append(f: &mut Frame<'_>) {
    let solved = f.get("chapel.solved") == 1;
    let rays = f.get("chapel.rays").clamp(0, 6);
    let charge = if rays == 0 { 1. } else { rays as f32 / 6. };
    let mut source = if rays == 0 {
        hill::PRIEST.into()
    } else {
        crystal(f.get("chapel.rod"))
    };
    let pulse = if f.reduced { 0 } else { f.get("chapel.pulse").clamp(0, 30) };
    let spent = f.get("chapel.fade") > 0;
    let progress = 1. - pulse as f32 / 30.;
    if pulse > 0 {
        let last = crystal(f.get(if spent { "chapel.return" } else { "chapel.from" }));
        let burn = (1. - progress * 1.72).max(0.);
        let left = if spent { 1. / 6. } else { (charge + 1. / 6.).min(1.) };
        pool(f, last, left * burn, burn);
    }
    if rays > 0 && !solved {
        let filling = ((progress - 0.67) * 3.1).clamp(0., 1.);
        pool(f, source, charge * filling, filling);
        if !spent {
            tributaries(f, source, filling);
        }
    }
    if pulse > 0 {
        let t = progress;
        if spent {
            // The final spark falls at the attempted transfer even though the
            // six rays have already reset at the foot of the hill.
            flow(f, crystal(f.get("chapel.from")), 0., true);
        } else {
            flow(f, source, charge, false);
            if t > 0.7 {
                spent_ray(f, source, rays, (t - 0.7) / 0.6);
            }
            let arrival = 1. - (f.get("chapel.pulse") as f32 - 6.).abs() / 6.;
            if arrival > 0. {
                f.glow(source, 1.1 + 0.7 * arrival, SUN, arrival * 0.55);
            }
        }
    }
    if !solved {
        afterglow(f);
    }
    if !f.reduced && (44..=84).contains(&f.get("chapel.fade")) {
        let fall = (84 - f.get("chapel.fade")) as f32 / 40.;
        let target = crystal(f.get("chapel.from"));
        let ember = target + exhausted_offset(target);
        spent_ray(f, ember, 0, fall);
        f.glow(ember, 1.36, [1., 0.28, 0.055], 0.86 * (1. - fall));
        for i in 0..if f.low { 8 } else { 18 } {
            let h = seed(i + 87) * 0.67;
            let p = ember + Vec3::new((seed(i) - 0.5) * 1.3 * fall,
                1.6 * fall * (1. - fall) * h - 0.56 * fall * fall, 0.24 * fall);
            f.mote(p, 0.064, GOLD, 1. - fall);
        }
    }
    if solved {
        if f.reduced || f.get("chapel.dawn") == 0 {
            source = aisle(f);
        }
        dawn(f);
    } else {
        f.glow(
            source,
            0.85 + 1.3 * charge,
            GOLD,
            (0.14 + 0.17 * charge) * (1. + 0.14 * (f.t * 2.1).sin()),
        );
        f.glow(source, 0.38 + 0.43 * charge, SUN, 0.28 + 0.15 * charge);
    }
    // Separate the banks above the roof as the light reaches the hillside.
    let remaining = if !solved {
        1.
    } else if f.reduced {
        0.
    } else {
        f.get("chapel.dawn").clamp(0, 120) as f32 / 120.
    };
    let opening = 1. - remaining * remaining * (3. - 2. * remaining);
    // Stagger the edges and altitudes to leave a break over the bell tower.
    let banks = [
        (-13., 32., -54., 39.),
        (21., 29., -52., 36.),
        (-33., 26., -45., 34.),
        (4., 36., -47., 41.),
        (-27., 34., -43., 31.),
        (36., 33., -46., 42.),
        (11., 30., -55., 23.),
        (-17., 29., -53., 27.),
    ];
    for (i, &(x, y, z, width)) in banks.iter().enumerate() {
        let shadow = Vec3::new(0.12, 0.11, 0.21);
        let rim = Vec3::new(0.45, 0.28, 0.29);
        let tint = shadow
            .lerp(rim, (36. - y) / 12.)
            .lerp(Vec3::new(0.92, 0.69, 0.46), opening);
        let side = if x < 0. { -1. } else { 1. };
        let p = Vec3::new(x + side * opening * (16. + seed(i) * 8.), y, z);
        f.mist(p, width, tint.into(), 0.46 - opening * 0.29);
        if !f.low {
            f.mist(
                p + Vec3::new(side * 5., 1.8, 1.),
                width * 0.62,
                tint.into(),
                0.27 - opening * 0.19,
            );
        }
    }
    let count = if f.low { 40 } else { 80 };
    for i in 0..count {
        let drift = f.t * (0.26 + 0.18 * seed(i * 3)) + seed(i + 37) * TAU;
        let (x, z) = drift.sin_cos();
        let point = if i < count / 4 {
            let r = 0.38 + seed(i + 81) * 0.84;
            source + Vec3::new(x * r, (drift * 1.4).cos() * 0.83, z * r)
        } else {
            let wrap = |v: f32, eye: f32| eye + (v - eye + 8.).rem_euclid(16.) - 8.;
            let px = wrap(seed(i + 224) * 16. + x * 0.23, f.eye.x);
            let pz = wrap(seed(i + 67) * 16. + z * 0.23, f.eye.z);
            Vec3::new(
                px,
                hill::ground(px, pz) + 0.54 + seed(i + 1) * 3.2 + x * 0.22,
                pz,
            )
        };
        let d = point.distance(f.eye);
        let fade = if i < count / 4 {
            1.
        } else {
            ((8. - d) / 2.).clamp(0., 1.)
        };
        let strength = if i < count / 4 {
            0.35 + 0.65 * charge
        } else {
            1.
        };
        let power = fade * strength * (0.63 + (drift * 2.7).sin() * 0.27);
        f.mote(point, 0.014 + seed(i) * 0.013, SUN, power);
        if i < count / 4 {
            f.glow(point, 0.14, GOLD, power * 0.3);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_transfer_stops_just_in_front_of_the_seal() {
        let seal = crystal(15);
        for source in [13, 14] {
            let dark = transfer_point(crystal(source), seal, 1., true);
            assert!(dark.z > seal.z + 0.19);
            assert!(dark.distance(seal) < 0.5);
        }
        assert_eq!(transfer_point(crystal(12), seal, 1., false), seal);
    }

    #[test]
    fn afterglow_retraces_the_actual_six_hops_in_order() {
        assert_eq!(route(0x269ADF), [0, 2, 6, 9, 10, 13, 15].map(crystal));
        assert_eq!(route(0x347BEF), [0, 3, 4, 7, 11, 14, 15].map(crystal));
        assert_eq!(route(0x101015), [0, 1, 0, 1, 0, 1, 5].map(crystal));
    }

    #[test]
    fn lamp_reaches_the_seal_before_the_lock_can_turn() {
        let (start, rays) = flying_lamp(12, 15, 30);
        assert_eq!(start, hill::RODS[12]);
        assert_eq!(rays, 0.);
        let (hit, _) = flying_lamp(12, 15, 7);
        assert_eq!(hit, hill::RODS[15]);
        let (_, rays) = flying_lamp(12, 15, 0);
        assert!((rays - 1.).abs() < 0.001);
    }

    #[test]
    fn golden_arc_reaches_the_authored_crystals() {
        for route in [0, 1, 5, 8, 12, 15].windows(2) {
            let (a, b) = (crystal(route[0]), crystal(route[1]));
            assert_eq!(arc(a, b, 0.), a);
            assert_eq!(arc(a, b, 1.), b);
            assert!(arc(a, b, 0.5).y > a.lerp(b, 0.5).y);
        }
    }
}
