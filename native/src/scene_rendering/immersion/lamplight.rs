//! Ignis travels from each lit hearth into its flue, and from the tower
//! to the city lamps. These samples never change the two-fire queue.
mod circuit;
mod rush;
#[allow(dead_code)]
#[path = "../../../../gameplay/areas/eternal-city/city_rules.rs"]
mod rules;
mod sites;
#[cfg(test)]
mod tests;
use super::{Frame, Values, spells, value};
use glam::Vec3;
use renderer::vulkan::Light;
use std::f32::consts::TAU;

const TOWER: Vec3 = Vec3::new(0., 1.5, -6.19);
const SIGN: Vec3 = Vec3::new(9., 0., -0.12);
const AMBER: [f32; 3] = [1., 0.39, 0.058];
const CREAM: [f32; 3] = [1., 0.83, 0.41];
const POOL: [f32; 3] = [0.09, 0.81, 1.];
use rules::WORKS;

#[derive(Default)]
pub(super) struct Ignition {
    newest: i32,
    older: i32,
    echoes: i32,
    scattered: Option<(i32, usize)>,
    // Simulation tick and the fire evicted by this successful hit.
    transfer: Option<(i32, i32)>,
    struck: Option<f32>,
}
impl Ignition {
    pub fn update(&mut self, v: &Values, t: f32, reset: bool) {
        let next = value(v, "city.new");
        let tick = value(v, "city.tick");
        let echoes = value(v, "city.echo");
        let lost = echoes & !self.echoes;
        if reset || echoes == 0 {
            self.scattered = None;
        } else if lost != 0 {
            self.scattered = Some((tick, lost.trailing_zeros() as usize));
        }
        self.echoes = echoes;
        if reset || next == 0 {
            self.transfer = None;
        } else if next != self.newest {
            self.transfer = Some((tick, self.older));
        }
        self.older = value(v, "city.old");
        if reset || next == 0 || value(v, "city.solved") == 1 {
            self.struck = None;
        } else if next != self.newest {
            self.struck = Some(t);
        }
        self.newest = next;
    }

    pub fn draw(&self, f: &mut Frame, wave: Option<(f32, Vec3)>, lights: &mut Vec<Light>) {
        let done = f.get("city.solved") == 1;
        let age = if f.reduced {
            None
        } else {
            wave.map(|(t, _)| (f.t - t).max(0.))
        };
        // Restored checkpoints arrive settled. Only the solve plays the reveal.
        let front = age.map_or(40., |t| (t * 11.5).min(40.));
        // Spend the particle budget on the active connection before distant
        // flues, inlays or the expanding circle of restored streetlamps.
        if !done {
            rush::draw(f, self.scattered, lights);
        }
        circuit::draw(f, self.transfer, lights);
        if done {
            relight(f, lights, front);
        } else if f.get("ignis_unlocked") == 0 {
            let ember = Vec3::new(0., 1.55, 15.33);
            f.glow(ember, 4.65, AMBER, 0.66);
            f.glow(ember, 1.08, CREAM, 0.55);
        }
        let time = if f.reduced || (done && f.get("journey.complete") == 0) {
            0.
        } else {
            f.t
        };
        if !done {
            inlays(f, time);
        }
        for &(id, xyz) in sites::FLUES {
            let p = Vec3::from_array(xyz);
            let old = !done && f.get("city.old") == id;
            let lit = if done {
                strength(front, p)
            } else if old {
                0.53
            } else if self.newest == id {
                1.
            } else {
                0.
            };
            if lit <= 0. {
                continue;
            }
            if !done
                && !f.reduced
                && self.newest == id
                && let Some(t) = self.struck
            {
                let elapsed = f.t - t;
                if (0. ..1.24).contains(&elapsed) {
                    let [x, z] = WORKS[(id - 1) as usize];
                    kindle(f, Vec3::new(x, 1.64, z), p, elapsed);
                }
            }
            flue(f, p, time, lit, old);
        }
    }
}

fn strength(front: f32, p: Vec3) -> f32 {
    let u = ((front - (p.x - TOWER.x).hypot(p.z - TOWER.z)) / 2.).clamp(0., 1.);
    u * u * (3. - 2. * u)
}

// A single curved trail carries an accepted ignition above the roofline.
fn kindle(f: &mut Frame, start: Vec3, end: Vec3, age: f32) {
    let n = if f.low { 10 } else { 20 };
    for i in 0..n {
        let lag = i as f32 / n as f32;
        let t = (age - 0.39 * lag) / 0.85;
        if !(0. ..1.).contains(&t) {
            continue;
        }
        let lift = 4. * t * (1. - t);
        let p = start.lerp(end, t) + Vec3::new(0.72 * (t * TAU).sin(), 4.6, -1.55) * lift;
        let power = 1. - lag;
        f.glow(p, 0.34 + 0.66 * power, AMBER, 0.84 * power);
        if i % 2 == 0 {
            f.glow(p, 0.34, CREAM, power);
        }
        if i == 0 {
            f.glow(p, 2.5, AMBER, 0.48);
        }
    }
}

fn flue(f: &mut Frame, p: Vec3, t: f32, lit: f32, old: bool) {
    let seed = p.x * 1.71;
    let heat = if old {
        0.74 + 0.26 * (t * 13. + seed).sin()
    } else {
        1.
    };
    f.glow(p + Vec3::Y * 0.14, 3.65, AMBER, 0.72 * lit * heat);
    f.glow(p + Vec3::Y * 0.14, 0.97, CREAM, 0.92 * lit * heat);
    // A curved plume of furnace haze and sparks. The older flame sheds
    // sparks down the slope, distinct from the steady upward draft.
    let n = if f.low { 4 } else { 9 };
    for i in 0..n {
        let a = seed + i as f32 * 2.4;
        let u = (t * 0.43 + i as f32 / n as f32 + seed).rem_euclid(1.);
        let offset = Vec3::new(
            u * (1.35 + u) + u * 0.42 * (6. * u + seed).cos(),
            u * 2.95,
            -1.25 * u,
        );
        let fade = (1. - u).powi(2) * lit;
        f.mist(p + offset, 1.35 + u * 3.1, [0.63, 0.47, 0.5], 0.27 * fade);
        let particle = if old {
            Vec3::new(a.sin() * (u + 0.5), 0.8 - u * 1.72, u * 1.5)
        } else {
            offset + Vec3::new(a.sin(), 0.32, a.cos()) * (0.38 + u)
        };
        f.glow(p + particle, 0.25, CREAM, 0.92 * (1. - u) * lit);
    }
}

fn lantern(f: &mut Frame, p: Vec3, front: f32) {
    let s = strength(front, p);
    if s <= 0. {
        return;
    }
    let flash = 4. * s * (1. - s);
    let pane = p.y > 2.6;
    let bulb = p + Vec3::Y * if pane { 0.14 } else { 0.26 };
    f.glow(bulb, 0.86 + flash, CREAM, s);
    f.glow(bulb, 2.72 + 2.9 * flash, AMBER, 0.79 * s);
    if !f.low {
        f.glow(bulb, 0.49, [1., 0.93, 0.68], s);
        f.mist(bulb, 3.7, AMBER, 0.19 * s);
        if !pane {
            f.glow(Vec3::new(p.x, 0.21, p.z), 3.96, AMBER, 0.34 * s);
        }
    }
}

fn relight(f: &mut Frame, lights: &mut Vec<Light>, front: f32) {
    // Only the transformation is animated until Aeternum restarts time.
    let sign = strength(front, SIGN);
    let water = strength(front, Vec3::ZERO);
    if (0.01..28.).contains(&front) {
        let n = if f.low { 30 } else { 72 };
        let fade = (1. - front / 28.).sqrt();
        spells::light(lights, f.eye, TOWER, CREAM, 11. * fade, 9.);
        for i in 0..n {
            let a = TAU * i as f32 / n as f32;
            let dir = Vec3::new(a.cos(), 0., a.sin());
            let p = TOWER + dir * front + Vec3::Y * (0.58 * (5. * a + 0.62 * front).cos());
            f.glow(p, 0.45 + front * 0.16, AMBER, 0.77 * fade);
            if !f.low {
                f.glow(p, 0.32, CREAM, 0.95 * fade);
            }
        }
    }
    // The heart passage actually responds at the iron sign, east of the
    // fountain. Follow the northern curb; never mark a route through stone.
    if sign > 0. {
        let p = SIGN + Vec3::Y * 2.25;
        f.glow(p, 4.2, CREAM, 0.57 * sign);
        f.glow(p, 1.35, CREAM, 0.92 * sign);
        spells::light(lights, f.eye, p, AMBER, 8. * sign, 5.6);
    }
    for i in 0..=13 {
        let u = i as f32 / 13.;
        let p = Vec3::new(9. * u, 0.19, -5.42 + 4.69 * u * u * u);
        let s = strength(front, p);
        f.glow(p, 0.73, AMBER, 0.63 * s);
        f.glow(p, 0.24, CREAM, s);
    }
    if water > 0. {
        let p = Vec3::Y * 1.38;
        spells::light(lights, f.eye, p, POOL, 5.3 * water, 4.8);
        f.glow(p, 5.9, POOL, 0.46 * water);
        for i in 0..if f.low { 9 } else { 21 } {
            let a = i as f32 * 2.4;
            let r = 0.64 + 1.15 * (a * 0.55).sin().abs();
            let t = if f.get("journey.complete") != 0 && !f.reduced {
                f.t
            } else {
                0.
            };
            let u = (0.21 * i as f32 + t * 0.37).fract();
            let q = Vec3::new(r * a.sin(), 1.08 + u * 1.78, r * a.cos());
            f.glow(q, 0.65, POOL, 0.53 * water);
            if !f.low {
                f.glow(q, 0.19, [0.63, 1., 1.], 0.92 * water);
            }
        }
    }
    for side in [-1., 1.] {
        for (x, z) in [
            (7.016, -6.3),
            (13.416, 4.25),
            (13.616, -3.02),
            (6.456, 6.35),
        ] {
            lantern(f, Vec3::new(side * x, 1.883, z), front);
        }
    }
    for &center in sites::LAMPS {
        lantern(f, center.into(), front);
    }
}

// The four bronze rails are part of district-0. Keep the light low and
// soft, below the grates' red telegraphs and clear of the bull's chevrons.
fn inlays(f: &mut Frame, time: f32) {
    let old = f.get("city.old");
    let new = f.get("city.new");
    if new == 0 {
        return;
    }
    let count = if f.low { 14 } else { 32 };
    let center = Vec3::new(0., 1.13, 0.);
    f.glow(center, 4.45, POOL, if old > 0 { 0.33 } else { 0.18 });
    for (id, weak) in [(new, false), (old, true)] {
        if !(1..=5).contains(&id) {
            continue;
        }
        let [x, z] = WORKS[(id - 1) as usize];
        let s = x.signum();
        let k = z.signum();
        let phase = (time * 0.49 + id as f32 * 0.37).fract();
        let heat = if weak {
            0.46 + 0.14 * (time * 12.).sin()
        } else {
            1.
        };
        let color = if weak {
            [1., 0.28, 0.058]
        } else {
            [1., 0.66, 0.195]
        };
        // The coal oven already faces the fountain, so use the southern
        // half of the brass dial rather than drawing across a walking lane.
        let delta = if id == 1 { 0. } else { -s * 0.97 };
        let start = if id == 1 { 0 } else { count / 2 };
        if id != 1 {
            for i in 0..start {
                let t = i as f32 / start as f32;
                let p = Vec3::new(s * (15.81 - 11.57 * t), 0.15, k * 2.52);
                let power = (1. - (t - phase).abs() * 4.).max(0.);
                f.glow(
                    p,
                    if f.low { 1.85 } else { 1.12 },
                    color,
                    (0.25 + 0.58 * power) * heat,
                );
            }
        }
        for i in 0..count - start {
            let u = i as f32 / (count - start) as f32;
            let a = delta + (u - 0.5) * if id == 1 { 2.48 } else { 1.21 };
            let p = Vec3::new(-a.sin() * 3.52, 0.16, k * a.cos() * 3.52);
            let pulse = (1. - (u - phase).abs() * 3.9).max(0.);
            f.glow(
                p,
                if f.low { 1.08 } else { 0.79 },
                color,
                (0.35 + 0.52 * pulse) * heat,
            );
        }
        // Suspended sparks over the broken bowl react only to Ignis.
        if weak {
            continue;
        }
        for i in 0..if f.low { 4 } else { 9 } {
            let a = i as f32 * 2.4;
            let t = (i as f32 * 0.53 + time * 0.27).fract();
            let p = Vec3::new(1.73 * a.sin(), 1.1 + 1.36 * t, 1.73 * a.cos());
            f.glow(p, 0.29, POOL, 4. * t * (1. - t) * 0.84);
        }
    }
}
