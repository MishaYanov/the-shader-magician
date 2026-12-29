//! Textura's curved ward and Lumina's two channel destinations.
use super::*;
use renderer::vulkan::Light;
use std::f32::consts::{PI, TAU};

const GOLD: [f32; 3] = [1., 0.63, 0.12];
const SUN: [f32; 3] = [1., 0.96, 0.59];
const JADE: [f32; 3] = [0.08, 1., 0.67];

fn ward(f: &mut Frame, lights: &mut Vec<Light>) {
    let hit = if f.get("ward.absorbed") > 0 {
        f.get("player.invuln") as f32 / 48.
    } else {
        0.
    };
    if hit <= 0. && (f.get("forest.defend") != 1 || f.get("player.mana") < 15) {
        return;
    }
    let inv = f.vp.inverse();
    let eye = f.eye;
    let ray = |x: f32, y: f32| (inv.project_point3(Vec3::new(x, y, 0.5)) - eye).normalize_or_zero();
    let pulse = if f.reduced { 0. } else { hit.powi(4) };
    let open = if f.reduced {
        1.
    } else {
        (f.get("ward.age") as f32 / 16.).clamp(0., 1.).max(hit)
    };
    // Keep only a quiet fringe after the ward opens. A block restores
    // the bright facets even when motion is reduced.
    let fringe = if hit > 0. { 1. } else { 0.26 + 0.4 * (1. - open) };
    let radius = 0.98 - 0.21 * pulse + 0.06 * (1. - open);
    let t = if f.reduced { 0. } else { f.t };
    spells::light(
        lights,
        f.eye,
        f.eye + ray(0., 0.) * 0.9,
        JADE,
        0.32 * fringe + pulse * 1.65,
        2.5,
    );
    // Keep both edges visible while countercasting. Never let the first
    // edge consume all of the Low quality particle allowance.
    let count = if f.low { 7 } else { 14 };
    for side in [-1., 1.] {
        for k in 0..count {
            let y = k as f32 / (count - 1) as f32 * 2. - 1.;
            let weave = 0.045 * (y * 8. - t * 2.7).cos();
            let x = side * (radius - 0.11 * y * y + weave);
            let p = f.eye + ray(x, y) * 1.08;
            f.glow(
                p,
                if f.low { 0.34 } else { 0.27 },
                JADE,
                (0.32 + 0.095 * (5. * y - t * 3.).cos() + pulse * 0.24) * open * fringe,
            );
            if k % 3 == 1 {
                let q = f.eye + ray(x - side * (0.10 + 2. * weave), y) * 1.08;
                f.glow(q, 0.084, [0.59, 1., 0.9], 0.88 * open * fringe);
            }
        }
    }
    if hit > 0.42 {
        // A gold seam splits at the blocked strike. Its two halves
        // travel out to the ward rim, leaving the aim point clear.
        let u = if f.reduced { 0.38 } else { 1. - pulse };
        let count = if f.low { 5 } else { 10 };
        for side in [-1., 1.] {
            for k in 0..count {
                let h = k as f32 / (count - 1) as f32 * 2. - 1.;
                let x = 0.10 + 0.60 * u + 0.10 * (h * PI).cos();
                let p = f.eye + ray(x * side, h * (0.31 + 0.45 * u)) * 1.04;
                f.glow(p, 0.19, if k % 2 == 0 { SUN } else { JADE }, hit * 0.94);
            }
        }
    }
}

// A successful Terra shove moves the target over twelve ticks. Pin the
// pressure front to the advancing hooves even if they meet an obstruction.
fn shove(scene: &Scene, f: &mut Frame, lights: &mut Vec<Light>) {
    let age = 120 - f.get("terra.cooldown");
    if !(0..24).contains(&age) || f.get("goat.ai.mode") != 9 {
        return;
    }
    let Some(base) = point(scene, "mountain-goat") else {
        return;
    };
    let front = ((f.eye - base) * Vec3::new(1., 0., 1.)).normalize_or_zero();
    let side = front.cross(Vec3::Y);
    let u = if f.reduced { 0.36 } else { age as f32 / 24. };
    let fade = 1. - u * u;
    let center = base + front * 0.46 + Vec3::Y * 0.14;
    spells::light(
        lights,
        f.eye,
        center + Vec3::Y * 0.44,
        GOLD,
        3.4 * fade,
        3.6,
    );
    let count = if f.low { 11 } else { 21 };
    for i in 0..count {
        let angle = (i as f32 / (count - 1) as f32 - 0.5) * PI;
        let outward = side * angle.sin() + front * angle.cos();
        let q = center + outward * (0.26 + 1.17 * u.sqrt());
        f.glow(q, 0.31, GOLD, fade);
        if i % 2 == 0 {
            let lift = (0.48 + 0.54 * (angle * 3.).cos().abs()) * (PI * u).sin();
            f.glow(q + Vec3::Y * lift, 0.14, SUN, fade);
            f.mote(q + Vec3::Y * (lift * 0.83), 0.085, [0.57, 0.25, 0.08], fade);
        }
    }
}

pub(super) fn draw(
    scene: &Scene,
    f: &mut Frame,
    map: usize,
    tip: Option<Vec3>,
    book: Option<Vec3>,
    lights: &mut Vec<Light>,
) {
    let mode = f.get("lumina.mode");
    let life = f.get("lumina.bloom");
    let heal = f.get("lumina.cooldown");
    if mode == 0 {
        ward(f, lights);
    }
    if map == 2 {
        shove(scene, f, lights);
    }
    if mode == 0 && life <= 0 && heal <= 144 {
        return;
    }
    let t = if f.reduced { 0. } else { f.t };
    let progress = f.get("lumina.channel") as f32 / if mode == 3 { 90. } else { 45. };
    let flash = ((heal - 144) as f32 / 36.).clamp(0., 1.);
    if let Some(p) = tip.filter(|_| mode > 0) {
        let view = (f.eye - p).normalize_or_zero();
        let x = view.cross(Vec3::Y).normalize_or_zero();
        let y = x.cross(view);
        let gain = if f.reduced {
            1.
        } else {
            1. + progress * 0.42 + flash * 0.35
        };
        let scale = f.eye.distance(p).clamp(0.45, 1.2);
        let p = p + view * 0.046;
        f.glow(p, 0.86 * scale * gain, GOLD, 0.63);
        f.glow(p, 0.32 * scale * gain, SUN, 0.91);
        spells::light(lights, f.eye, p, GOLD, 0.85 * gain, 2.6);
        for k in 0..8 {
            let a = k as f32 * TAU / 8. + t * 0.46;
            let dir = x * a.cos() + y * a.sin();
            let length = if k % 2 == 0 { 0.18 } else { 0.12 };
            for j in 0..if f.low { 2 } else { 4 } {
                let u = j as f32 / 4.;
                f.glow(
                    p + dir * (0.065 + length * u) * scale * gain,
                    (0.092 - 0.067 * u) * scale,
                    SUN,
                    0.89 - u * 0.53,
                );
            }
        }
        if !f.reduced
            && mode == 2
            && let Some(b) = book
        {
            for k in 0..24 {
                let u = (t * 1.5 + k as f32 / 24.).fract();
                let q = p.lerp(b, u)
                    + y * ((PI * u).sin() * 0.095)
                    + view * (u * TAU + t * 5.).sin() * 0.028;
                f.glow(q, 0.053, GOLD, (PI * u).sin() * 0.86);
            }
        }
    }
    if flash > 0.
        && let Some(b) = book
    {
        f.glow(b, 0.48, SUN, flash * 0.84);
        spells::light(lights, f.eye, b, GOLD, flash * 0.63, 1.5);
    }
    if life <= 0 && mode != 3 {
        return;
    }
    let key = match map {
        0 => "1157fcff-355f-5dc2-98d9-b43c23e7b758",
        1 => "forest-fallen",
        2 => "mountain-fallen",
        _ => return,
    };
    let Some(mut center) = point(scene, key) else {
        return;
    };
    if map == 1 {
        center.x -= 0.68;
    }
    if map == 0 {
        center.y += 0.34;
    }
    let u = if life > 0 { 1. - life as f32 / 90. } else { 0. };
    let fade = if life > 0 {
        (1. - u * u).max(0.)
    } else {
        progress.min(1.)
    };
    let size = if f.reduced {
        0.62
    } else {
        0.24 + 0.55 * fade + u * 0.58
    };
    spells::light(lights, f.eye, center + Vec3::Y * 0.6, GOLD, 3.1 * fade, 3.6);
    f.glow(center, 1.7 * size, SUN, 0.82 * fade);
    for j in 0..if f.low { 5 } else { 8 } {
        let a = j as f32 * TAU / if f.low { 5. } else { 8. } + t * 0.21;
        for k in 0..if f.low { 5 } else { 10 } {
            let b = TAU * k as f32 / if f.low { 5. } else { 10. };
            let r = (1. - b.cos()) * 0.51;
            let side = 0.17 * b.sin();
            let q = center
                + size
                    * Vec3::new(
                        r * a.cos() - side * a.sin(),
                        0.14 + r * (0.3 + u),
                        r * a.sin() + side * a.cos(),
                    );
            f.glow(
                q,
                0.16 * size,
                if k % 3 == 0 { SUN } else { GOLD },
                0.94 * fade,
            );
        }
    }
}
