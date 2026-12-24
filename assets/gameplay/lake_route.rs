//! Flat walking surface and the reflected target sightlines in metres, +Y up.
pub const ECHOES: [[f32; 3]; 3] = [[8., 2.4, -5.55], [24., 2.4, -8.], [25., 2.4, -0.15]];

fn segment(x: f32, z: f32, ax: f32, az: f32, bx: f32, bz: f32) -> f32 {
    let (dx, dz) = (bx - ax, bz - az);
    let t = (((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz).max(0.0001)).clamp(0., 1.);
    (x - ax - t * dx).hypot(z - az - t * dz)
}

pub fn supported(stage: i32, x: f32, z: f32) -> bool {
    ((-13. ..=-4.8).contains(&x) && z.abs() <= 8.)
        || ((-7.5..=0.14).contains(&x) && z.abs() <= 1.15)
        || ((x - 13.6) / 5.4).hypot((z + 9.) / 4.3) <= 1.
        || ((33. ..=39.).contains(&x) && (z + 3.5).abs() <= 6.)
        || (stage >= 1 && segment(x, z, 0., 0., 10., -6.9) <= 1.42)
        || (stage >= 2 && segment(x, z, 16., -7., 27., -3.5) <= 1.42)
        || (stage >= 3 && segment(x, z, 27., -3.5, 35., -3.5) <= 1.42)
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

pub fn obstructed(x: f32, z: f32, u: f32, v: f32) -> bool {
    segment(17.5, -9.7, x, z, u, v) < 1.22
}
// 1 in reach, 2 blocked, 3 wrong vantage.
pub fn aim(stage: i32, x: f32, z: f32) -> i32 {
    match stage {
        0 if x >= -2.9 && z.abs() <= 1.2 => 1,
        1 if obstructed(x, z, 25., -13.) => 2,
        1 if x >= 9. && z <= -10.85 => 1,
        2 if x >= 25.5 => 1,
        _ => 3,
    }
}

pub fn reflection(mirror: bool, mana: i32, aligned: bool) -> i32 {
    if !mirror || mana < 10 {
        0
    } else if aligned {
        2
    } else {
        3
    }
}

pub fn shooter(mask: i32, turn: i32, x: f32, z: f32) -> Option<usize> {
    let order = if turn == 1 { [0, 2, 1] } else { [0, 1, 2] };
    order.into_iter().find(|&slot| {
        let [sx, _, sz] = ECHOES[slot];
        mask & (1 << slot) != 0 && (x - sx).hypot(z - sz) <= 9. && !obstructed(sx, sz, x, z)
    })
}
