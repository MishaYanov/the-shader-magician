//! Flat walking surface and the reflected target sightlines in metres, +Y up.
// Reflection pass positions. The camera probe aims at their images below Y=0.
pub const BELLS: [[f32; 3]; 3] = [[10., 1.51, 1.2], [25., 1.51, -13.], [1., 1.51, 1.6]];
pub const ECHOES: [[f32; 3]; 3] = [[8., 2.4, -5.55], [24., 2.4, -8.], [25., 2.4, -0.15]];

// The teacher mirrors a sidestep. Each twin has its own curved run
// along the water, in millimetres. The charge ends with planted feet.
pub const TRACK: [&str; 3] = ["lake.step", "lake.left", "lake.right"];
pub const SPEED: [&str; 3] = ["lake.stride", "lake.runL", "lake.runR"];
pub const EXPOSED: i32 = 78;
pub const CONTACT: f32 = 0.55;
pub const CATCH_COST: i32 = 10;

pub fn footwork(x: f32, z: f32, current: i32, wind: i32) -> i32 {
    let across = (z + 0.69 * x) / 1.215;
    let copy = -across.signum() * (across.abs() - 0.09).clamp(0., 0.76);
    let stride = ((WIND - wind) as f32 * std::f32::consts::PI / 60.).sin();
    let goal = ((copy - 0.92 * stride * stride).clamp(-1., 1.) * 1000.).round() as i32;
    current + (goal - current).clamp(-64, 64)
}

pub fn collapse(ticks: i32) -> f32 {
    ((EXPOSED - ticks) as f32 / 13.).clamp(0., 1.) * (ticks as f32 / 20.).clamp(0., 1.)
}

pub fn caster(slot: usize, step: i32, stagger: i32) -> [f32; 3] {
    let d = step as f32 * 0.001;
    let [x, y, z] = ECHOES[slot];
    if slot == 0 {
        return [x + 0.568 * d, y, z + 0.823 * d];
    }
    let down = collapse(stagger);
    let h = 2.4 - 0.78 * down;
    if slot == 1 {
        [26.4 - d, h, -8.05 - 0.14 * (d - 3.3).powi(2) - 0.52 * down]
    } else {
        [28. - d, h, 0.35 - 0.23 * d + 0.52 * down]
    }
}

pub const INTRO: i32 = 450;
pub const SHARDS: i32 = 66;
pub const WIND: i32 = 72;
pub const RECOVERY: i32 = 138;
pub const STAGGER: i32 = 42;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    Watch,
    Track,
    Commit,
}

pub fn intent(slot: usize, remaining: i32) -> Intent {
    let held = if slot == 0 { 12 } else { 20 };
    if remaining > WIND - 14 {
        Intent::Watch
    } else if remaining > held {
        Intent::Track
    } else {
        Intent::Commit
    }
}

// The inlay on the final stone of the middle crossing is the chime trigger.
// Its leading seam also ends the volley, before the player turns around.
pub fn final_stone() -> ([f32; 2], [f32; 2]) {
    let (ax, az, bx, bz, n) = SPANS[1];
    let (dx, dz) = ((bx - ax) / n as f32, (bz - az) / n as f32);
    ([bx - dx, bz - dz], [dx, dz])
}

pub fn across_seam(x: f32, z: f32) -> bool {
    let ([sx, sz], [dx, dz]) = final_stone();
    (x - sx) * dx + (z - sz) * dz >= 0.
}

pub fn exposed(stage: i32, x: f32, z: f32) -> bool {
    match stage {
        1 => (0.7..8.7).contains(&x),
        2 => x >= 17.75 && !across_seam(x, z),
        _ => false,
    }
}

// The teacher aims at the current footprint. On the far span the two
// attackers read the walker's recent stride. A stop or a reversal can
// bait them. Clamp the lead to the span here. At commitment the caster
// also checks sight from its planted position before accepting the lead.
pub fn commitment(slot: usize, eye: [f32; 3], stride: [f32; 3]) -> [f32; 3] {
    let [vx, _, vz] = stride;
    let speed = vx.hypot(vz);
    if slot == 0 || speed < 0.6 {
        return eye;
    }
    let [x, y, z] = eye;
    let prediction: f32 = if slot == 1 { 0.21 } else { 0.32 };
    let lead = prediction.min(0.87 / speed);
    let (u, v) = (x + vx * lead, z + vz * lead);
    if exposed(2, u, v) && supported(2, u, v) {
        [u, y, v]
    } else {
        eye
    }
}

fn segment(x: f32, z: f32, ax: f32, az: f32, bx: f32, bz: f32) -> f32 {
    let (dx, dz) = (bx - ax, bz - az);
    let t = (((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz).max(0.0001)).clamp(0., 1.);
    (x - ax - t * dx).hypot(z - az - t * dz)
}

pub const SPANS: [(f32, f32, f32, f32, i32); 3] = [
    (0., 0., 10., -6.9, 5),
    (16., -7., 27., -3.5, 5),
    (27., -3.5, 35., -3.5, 3),
];
pub const CHIME: i32 = 45;
pub fn seat_tick(index: i32) -> i32 {
    14 + 7 * index
}

pub fn supported_now(stage: i32, flash: i32, x: f32, z: f32) -> bool {
    ((-13. ..=-4.8).contains(&x) && z.abs() <= 8.)
        || ((-7.5..=0.14).contains(&x) && z.abs() <= 1.15)
        || ((x - 13.6) / 5.4).hypot((z + 9.) / 4.3) <= 1.
        || ((33. ..=39.).contains(&x) && (z + 3.5).abs() <= 6.)
        || SPANS
            .iter()
            .take(stage.max(0) as usize)
            .enumerate()
            .any(|(i, &(a, b, c, d, n))| {
                if segment(x, z, a, b, c, d) > 1.42 {
                    return false;
                }
                if stage > i as i32 + 1 || flash <= 0 {
                    return true;
                }
                let (u, v) = (c - a, d - b);
                let along = ((x - a) * u + (z - b) * v) / (u * u + v * v);
                let slab = ((along * n as f32) as i32).clamp(0, n - 1);
                CHIME - flash >= seat_tick(slab)
            })
}
pub fn supported(stage: i32, x: f32, z: f32) -> bool {
    supported_now(stage, 0, x, z)
}
pub fn surface(stage: i32, flash: i32, x: f32, z: f32) -> f32 {
    if !supported_now(stage, flash, x, z) {
        return -80.;
    }
    // The two bowed pier boards and the first stone share the same lip.
    0.53 - 0.26 * (1. - x.abs() / 1.15).max(0.)
}
pub fn clear(x: f32, z: f32) -> bool {
    !((-11.3..=-5.96).contains(&x) && (-6.8..=-1.42).contains(&z))
        && (x - 17.5).hypot(z + 9.7) > 1.45
        && (x - 16.4).hypot(z + 9.) > 0.81
        && (x - 17.).hypot(z + 11.) > 0.82
        && (x - 10.4).hypot(z + 10.) > 0.76
        && (x < 34. || (z + 3.5).abs() < 1.7)
        && x <= 36.7
}

// Elliptical footprints measured on island.glb at the waterline and at
// shoulder height. The lower buttresses can intercept light before the shaft.
// X, Z, radii, and top Y. The shore is wider below the walking surface.
const STONE: [[f32; 5]; 7] = [
    [17.53, -9.73, 0.91, 0.87, 4.37],
    [16.4, -9., 0.62, 0.47, 2.36],
    [17., -11., 0.59, 0.44, 3.99],
    [16., -11., 0.58, 0.46, 1.56],
    [10.4, -10., 0.56, 0.44, 1.28],
    [13.6, -9., 4.75, 3.95, 0.39],
    [13.6, -9., 6.18, 5., 0.19],
];

pub fn stone_hit(from: [f32; 3], to: [f32; 3]) -> Option<[f32; 3]> {
    let [x, y, z] = from;
    let dy = to[1] - y;
    let mut first = f32::INFINITY;
    for [cx, cz, rx, rz, top] in STONE {
        if y.min(to[1]) > top {
            continue;
        }
        let (px, pz) = ((x - cx) / rx, (z - cz) / rz);
        let (dx, dz) = ((to[0] - x) / rx, (to[2] - z) / rz);
        let a = dx * dx + dz * dz;
        let b = px * dx + pz * dz;
        let c = px * px + pz * pz - 1.;
        let det = b * b - a * c;
        if det < 0. || (a < 1e-8 && c > 0.) {
            continue;
        }
        let entry = if c <= 0. { 0. } else { (-b - det.sqrt()) / a };
        let t = if y > top {
            entry.max((top - y) / dy)
        } else {
            entry
        };
        if (0. ..=1.).contains(&t)
            && t < first
            && y + t * dy <= top + 1e-5
            && (px + t * dx).hypot(pz + t * dz) <= 1.0001
        {
            first = t;
        }
    }
    first
        .is_finite()
        .then(|| std::array::from_fn(|i| from[i] + first * (to[i] - from[i])))
}

pub fn obstructed(x: f32, z: f32, u: f32, v: f32) -> bool {
    stone_hit([x, 2.17, z], [u, 2.17, v]).is_some()
}

pub fn water_contact([x, y, z]: [f32; 3], [u, h, v]: [f32; 3]) -> [f32; 3] {
    let t = y / (y + h);
    [x + t * (u - x), 0., z + t * (v - z)]
}

// The last reflection appears with the chime. All visible bells use the same
// sightline, including the southern gap beside the broken column.
pub fn aim(stage: i32, eye: [f32; 3]) -> i32 {
    let Some(&bell) = BELLS.get(stage as usize) else {
        return 0;
    };
    if stage == 2 && !across_seam(eye[0], eye[2]) {
        return 0;
    }
    let water = water_contact(eye, bell);
    if stone_hit(eye, water).is_some() || stone_hit(water, bell).is_some() {
        2
    } else {
        1
    }
}

pub fn reflection(mirror: bool, mana: i32, aligned: bool) -> i32 {
    if !mirror || mana < CATCH_COST {
        0
    } else if aligned {
        2
    } else {
        3
    }
}
