//! Surface ripples, staff tells, glass tint and the dispersal of a returned shot.
use super::{Actor, Draw, GOLD, IRIS, Motion, SILVER, Shot, WHITE, ease, ramp};
use glam::{Mat4, Quat, Vec3};
use std::f32::consts::PI;

impl Motion<'_> {
    pub(super) fn wake(&self, d: &mut Draw, shot: &Shot) {
        for (start, duration, center) in [
            (3.56, 1.62, shot.water),
            (4.89, 1.7, shot.risen),
            (5.34, 1.71, shot.risen),
            (5.94, 1.5, shot.risen),
        ] {
            let t = (shot.t - start) / duration;
            if !(0.0..1.0).contains(&t) {
                continue;
            }
            let r = 0.09 + t * 1.84;
            d.ring(
                center.with_y(0.045),
                Vec3::X * r,
                Vec3::Z * r,
                (PI * t).sin() * 0.018,
                SILVER,
            );
        }
        let rise = ramp(shot.t, 5.12, 7.33);
        if rise <= 0. || rise >= 1. {
            return;
        }
        for j in 0..if self.low { 14 } else { 34 } {
            let seed = j as f32 * 2.39996;
            let (s, c) = seed.sin_cos();
            let h = (rise * 1.6 + (seed * 0.91).fract()).fract();
            let r = 0.38 + (seed * 0.72).fract() * 0.74;
            let p = shot.risen.with_y(0.075 + 2.27 * (1. - h) * rise) + Vec3::new(c, 0., s) * r;
            let width = 0.026 * (h * PI).sin() * (rise * PI).sin();
            d.stroke(
                p,
                p + Vec3::Y * width * 5.,
                width,
                if j % 3 == 0 { WHITE } else { SILVER },
            );
        }
    }

    pub(super) fn skimming(&self, d: &mut Draw, a: &Actor) {
        use super::route;
        let Some(i @ 1..=2) = a.slot else { return };
        let speed = self.get(route::SPEED[i]);
        let p = a.foot.with_y(0.06);
        let stun = if self.get("lake.sender") == i as i32 + 1 { self.get("lake.stun") } else { 0 };
        if stun > 0 {
            let down = route::collapse(stun);
            let u = ((route::EXPOSED - stun) as f32 / 36.).min(1.);
            let r = if self.reduced { 0.65 } else { 0.35 + 1.37 * u };
            d.ring(p, Vec3::X * r, Vec3::Z * r, 0.037 * down, SILVER);
            // A split shell stays open for the exact Chroma bonus window.
            let core = self.caster(i);
            let n = (self.eye - core).normalize_or_zero();
            let x = n.cross(Vec3::Y).normalize_or_zero();
            let y = x.cross(n);
            d.split_arc(core + n * 0.51, x, y, 0.51, 0.026, GOLD);
        }
        if self.reduced || speed == 0 { return; }
        let step = self.get(route::TRACK[i]);
        let prev = Vec3::from_array(route::caster(i, step - speed, 0)).with_y(p.y);
        let trail = (prev - p).normalize_or_zero();
        let side = trail.cross(Vec3::Y);
        for sign in [-1., 1.] {
            let boot = p + side * sign * 0.13;
            for j in 0..if self.low { 4 } else { 8 } {
                let t = (j as f32 * 0.125 + step as f32 / 1270.).rem_euclid(1.);
                let spray = boot + trail * (1.53 * t)
                    + side * sign * (0.41 * t)
                    + Vec3::Y * (t * PI).sin() * (0.14 + 0.05 * (j % 3) as f32);
                d.stroke(spray, spray + trail * 0.15, 0.037 * (1. - t),
                    if j % 3 == 0 { WHITE } else { SILVER });
            }
        }
    }

    pub(super) fn channel(&self, d: &mut Draw, a: &Actor) {
        let charge = a.power;
        if charge < 0.01 {
            return;
        }
        let normal = (self.eye - a.tip).normalize_or_zero();
        let side = normal.cross(Vec3::Y).normalize_or_zero();
        let up = side.cross(normal);
        let radius = 0.09 + 0.18 * charge;
        let color = if a.locked { WHITE } else { IRIS };
        d.spark(a.tip, 0.056 + 0.10 * charge, color);
        d.ring(a.tip, side * radius, up * radius, 0.021 * charge, color);
        if a.locked {
            d.stroke(a.tip - side * 0.51, a.tip + side * 0.51, 0.024, WHITE);
            d.stroke(a.tip - up * 0.33, a.tip + up * 0.33, 0.017, WHITE);
        } else if !self.reduced {
            for i in 0..if self.low { 6 } else { 15 } {
                let seed = i as f32 * 2.39996;
                let t = (self.clock * 1.57 + seed).fract();
                let (s, c) = (seed + t * 2.4).sin_cos();
                let delta = side * c + up * s + normal * 0.22 * (seed * 3.).cos();
                let p = a.tip + delta * (radius + 0.47 * t);
                d.stroke(
                    p,
                    p + delta * 0.08,
                    0.026 * charge * (t * PI).sin(),
                    if i % 2 == 0 { WHITE } else { IRIS },
                );
            }
        }
    }

    pub(super) fn shatter(&self, d: &mut Draw, a: &Actor) {
        let t = a.crack;
        let center = a.foot + Vec3::Y * 1.51;
        if !self.reduced {
            for j in 0..if self.low { 20 } else { 46 } {
                let seed = j as f32 * 2.39996;
                let (s, c) = seed.sin_cos();
                let duration = 0.65 + 0.35 * (seed * 3.7).fract();
                let u = (t / duration).min(1.);
                let p = center
                    + Vec3::new(s, 0., c) * (0.13 + u * (0.83 + 1.39 * (seed * 0.57).fract()))
                    + Vec3::Y * ((seed * 2.1).cos() + 3.15 * u - 6. * u * u);
                if p.y < 0.02 || u >= 1. {
                    continue;
                }
                let size = (0.03 + 0.063 * (seed * 0.71).fract()) * (1. - u);
                let tint = match j % 5 {
                    0 => GOLD,
                    1 => IRIS,
                    2 => WHITE,
                    _ => SILVER,
                };
                d.model(
                    "lake-spark",
                    Mat4::from_scale_rotation_translation(
                        Vec3::new(size, size * 0.38, size * 2.75),
                        Quat::from_rotation_y(seed + u * 4.) * Quat::from_rotation_x(seed - u * 5.),
                        p,
                    ),
                    tint,
                    true,
                    true,
                );
            }
        }
        let r = 0.1 + 1.93 * ease(t);
        d.ring(
            a.foot.with_y(0.043),
            Vec3::X * r,
            Vec3::Z * r,
            0.032 * (PI * t).sin(),
            SILVER,
        );
    }
}

impl Actor {
    pub(super) fn glass(&self, index: usize, base: [f32; 4]) -> ([f32; 4], bool) {
        let edge = matches!(index, 9..=14 | 30 | 39 | 41 | 49 | 51 | 55 | 56);
        let shade = Vec3::from_array([base[0], base[1], base[2]]);
        let target = match index {
            39 | 41 => Vec3::new(0.78, 1., 1.),
            9..=14 if self.locked => Vec3::ONE,
            9..=14 => Vec3::new(0.39, 0.23, 0.86) + Vec3::splat(self.power * 0.32),
            30 | 49 | 51 | 55 | 56 => match self.slot {
                Some(1) => Vec3::new(0.48, 0.37, 1.),
                Some(2) => Vec3::new(1., 0.29, 0.61),
                _ => Vec3::new(0.14, 0.64, 0.81),
            },
            42 | 44 => Vec3::new(0.22, 0.34, 0.53),
            _ => Vec3::new(0.033, 0.088, 0.205) * (0.32 + shade.max_element()),
        };
        let flash = if self.crack > 0. {
            1. - ramp(self.crack, 0.02, 0.18)
        } else {
            0.
        };
        let tint = shade
            .lerp(target, self.ink)
            .lerp(Vec3::new(0.72, 0.94, 1.), flash)
            / shade.max(Vec3::splat(0.001));
        (
            tint.extend(1.).to_array(),
            (edge && self.ink > 0.5) || flash > 0.25,
        )
    }
    pub(super) fn fracture(&self, index: usize, scale: f32, reduced: bool) -> Mat4 {
        if self.crack == 0. {
            return self.matrix;
        }
        let pivot = self.foot + Vec3::Y * 1.48;
        let t = if reduced { 0. } else { 1. - scale };
        let seed = index as f32 * 2.39996;
        let drift = Vec3::new(seed.cos(), (seed * 2.64).cos() - t, seed.sin()) * t * 1.37;
        Mat4::from_scale_rotation_translation(
            Vec3::splat(scale),
            Quat::from_rotation_z(seed.sin() * t * PI),
            pivot + drift,
        ) * Mat4::from_translation(-pivot)
            * self.matrix
    }
}

// Use the existing depth-tested particle budget. Water spray follows the
// surface contact while the glow stays on the animated staff socket.
pub(super) fn light(actors: &[Actor], f: &mut crate::scene_rendering::ambience::Frame<'_>) {
    let intro = f.get("lake.intro");
    if intro > 0 {
        let shot = Shot::at(intro);
        let t = shot.t;
        let edge = if t < 5.02 { shot.water } else { shot.risen };
        let water = edge.with_y(0.08);
        let intensity = ramp(t, 3.72, 5.05) * (1. - ramp(t, 6.10, 6.77));
        f.glow(water, 2.6, [0.14, 0.77, 1.], 0.59 * intensity);
        if intensity > 0. {
            for j in 0..if f.low { 4 } else { 9 } {
                let n = j as f32 * 2.39996;
                let a = (t * 0.77 + n).fract();
                let offset = Vec3::new(n.cos(), 0., n.sin()) * (0.44 + 0.71 * a);
                f.mist(
                    water + offset + Vec3::Y * a * 0.43,
                    1.45,
                    [0.36, 0.69, 0.91],
                    0.31 * (PI * a).sin() * intensity,
                );
            }
        }
    }
    for a in actors.iter().filter(|a| a.direct && a.ink > 0.5) {
        if a.crack > 0. {
            let front = (f.eye - a.foot).normalize_or_zero();
            let p = a.foot + Vec3::Y * 1.41 + front * 0.52;
            let flash = 1. - ramp(a.crack, 0.03, 0.52);
            f.glow(
                p,
                3.21,
                [0.26, 0.83, 1.],
                flash * if f.reduced { 0.22 } else { 0.81 },
            );
            continue;
        }
        let tip = a.tip + (f.eye - a.tip).normalize_or_zero() * 0.13;
        let hue = if a.locked {
            [0.95, 0.91, 1.]
        } else {
            [0.48, 0.27, 1.]
        };
        f.glow(tip, 0.63 + 1.25 * a.power, hue, 0.34 + 0.36 * a.power);
        if a.locked && !f.reduced {
            f.glow(tip, 1.06, [1., 0.88, 0.71], 0.85)
        }
    }
}
