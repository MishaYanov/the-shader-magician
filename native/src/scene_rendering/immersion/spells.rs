use super::*;
#[path = "aura.rs"]
mod aura;
use renderer::vulkan::Light;
pub(super) fn light(
    out: &mut Vec<Light>,
    eye: Vec3,
    p: Vec3,
    color: [f32; 3],
    intensity: f32,
    range: f32,
) {
    if !p.is_finite() || intensity <= 0.001 {
        return;
    }
    let add = Light::Point {
        position: p.to_array(),
        color,
        intensity,
        range,
    };
    if out.len() < 16 {
        out.push(add);
        return;
    }
    // The Valley uses every slot. Reuse only an out-of-range lamp, never the sun.
    if let Some(l)=out.iter_mut().find(|l| matches!(l,Light::Point{position,range,..} if Vec3::from_array(*position).distance(eye)>*range+27.)){*l=add}
}
fn hue(v: &Values) -> [f32; 3] {
    match value(v, "fps.pose") {
        15 | 16 => COLORS[2],
        17 | 18 => COLORS[3],
        19 => COLORS[1],
        20 => COLORS[5],
        21 => COLORS[4],
        _ if value(v, "mountain.attack") == 1 && value(v, "terra_unlocked") == 1 => COLORS[2],
        _ => match if value(v, "fps.pose") == 11 && value(v, "fx.shot") > 0 {
            value(v, "fx.shot") % 4
        } else {
            value(v, "chroma.sample")
        } {
            1 => [1., 0.58, 0.045],
            2 => [0.06, 0.3, 1.],
            3 => [1., 0.04, 0.025],
            _ => [0.14, 0.8, 1.],
        },
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn cast(
    f: &mut Frame,
    tip: Option<Vec3>,
    grip: Option<Vec3>,
    book: Option<Vec3>,
    empty: Option<f32>,
    gift: Option<(f32, Vec3)>,
    hit: Option<Contact>,
    lights: &mut Vec<Light>,
    map: usize,
) {
    let pose = f.get("fps.pose");
    let steady = f.reduced;
    let t = if steady { 0. } else { f.t };
    if f.get("stream.hit") == 0
        && let Some((p, dye, n)) = hit
    {
        let wood = map == 1 || map == 5;
        let rock = map == 2 || map == 3;
        light(
            lights,
            f.eye,
            p + n * 0.32,
            dye,
            2.15 + 0.24 * (t * 13.).sin(),
            2.6,
        );
        f.glow(p + n * 0.045, 0.71, dye, 0.72);
        f.glow(p + n * 0.058, 0.22, [1., 0.98, 0.87], 0.95);
        if !steady {
            let u = (f.get("stream.clock") as f32 / 24.).fract();
            let x = n.any_orthonormal_vector();
            let y = n.cross(x);
            let count = if f.low { 12 } else { 28 };
            let size = (p.distance(f.eye) * 0.12).clamp(0.22, 1.);
            for k in 0..count {
                let a = std::f32::consts::TAU * k as f32 / count as f32 + u * 0.4;
                let d = x * a.cos() + y * a.sin();
                let radius = size * (0.2 + 0.64 * u.sqrt());
                f.glow(
                    p + n * 0.055 + d * radius,
                    size * 0.29,
                    dye,
                    0.95 * (1. - u),
                );
            }
        }
        if !steady {
            let tangent = n.any_orthonormal_vector();
            for i in 0..if f.low { 4 } else { 10 } {
                let a = i as f32 * 2.4;
                let u = (t * (if rock { 2.6 } else { 1.85 }) + i as f32 * 0.37).fract();
                let spread = tangent * a.cos() + n.cross(tangent) * a.sin();
                let offset =
                    spread * (u * 0.49) + n * (u * 0.38) + Vec3::Y * (u * 0.46 - u * u * 0.7);
                if map == 5 && p.y.abs() < 0.12 {
                    f.glow(p + offset, 0.086, [0.42, 0.87, 1.], 1. - u)
                } else if rock || i % 3 == 0 {
                    f.glow(
                        p + offset,
                        0.084,
                        if rock { [1., 0.64, 0.26] } else { dye },
                        1. - u,
                    )
                } else {
                    f.mote(
                        p + offset,
                        0.036,
                        if wood { [0.53, 0.78, 0.28] } else { dye },
                        (1. - u) * 0.84,
                    )
                }
            }
        }
    }
    let Some(p) = tip.filter(|p| p.distance(f.eye) < 2.4) else {
        return;
    };
    if f.get("chroma_unlocked") == 0 && map == 0 {
        return;
    }
    let mana = f.get("player.mana");
    let color = hue(f.state);
    if map == 0 {
        super::super::grove::paint(f, p);
    }
    let low = mana < 20;
    let free =
        matches!(pose, 11 | 16..=18 | 20 | 21) || (pose == 15 && f.get("mountain.moving") > 0);
    let force = if free {
        1.
    } else if mana <= 0 {
        0.04
    } else if low {
        0.5 + 0.23 * (t * 18.).sin() + 0.13 * (t * 33.).sin()
    } else {
        1.
    };
    let hold = matches!(pose, 11 | 14..=20);
    let charge = if pose == 11 && !steady {
        let left = f.get("fps.left") as f32;
        if left > 30. {
            0.32 + 0.68 * ((42. - left) / 12.).clamp(0., 1.)
        } else {
            0.28 + 0.96 * (left / 30.).clamp(0., 1.)
        }
    } else if hold {
        1.
    } else {
        0.26
    };
    let gain = force * charge;
    // Draw the sampled pigment into the staff during windup, then throw
    // it outward with the painted stroke on the twelfth frame.
    if pose == 11 && !steady && f.get("hud.reject") == 0 {
        let age = 42 - f.get("fps.left");
        if (0..24).contains(&age) {
            let u = (age - 12) as f32 / 12.;
            let pulse = 1. - u.abs();
            let view = (f.eye - p).normalize_or_zero();
            let side = view.cross(Vec3::Y).normalize_or_zero();
            let up = side.cross(view);
            let at = p + view * 0.045;
            f.glow(at, 0.58, color, 0.97 * pulse);
            f.glow(at, 0.19, [1., 1., 0.89], pulse);
            light(lights, f.eye, at, color, 1.12 * pulse, 2.4);
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6. + u * 1.7;
                let ray = side * a.cos() + up * a.sin();
                let radius = 0.05 + u.abs() * if u < 0. { 0.12 } else { 0.18 };
                f.glow(at + ray * radius, 0.085, color, 0.9 * pulse);
            }
        }
    }
    light(lights, f.eye, p, color, gain * 0.59, 1.85);
    aura::staff(f, p, grip, color, gain, pose);
    if hold && !steady {
        for i in 0..if f.low { 4 } else { 9 } {
            let a = i as f32 * 2.4 + t * 4.;
            let u = (i as f32 * 0.29 + t * 1.7).fract();
            let r = 0.15 * (1. - u);
            f.glow(
                p + Vec3::new(r * a.cos(), r * a.sin(), 0.07 * (a + u).sin()),
                0.043,
                color,
                force * 0.74 * (u * 3.14).sin(),
            )
        }
    }
    if !steady
        && let Some(u) = empty
            .map(|e| (t - e) * 2.)
            .filter(|u| (0. ..1.).contains(u))
    {
        for i in 0..10 {
            let a = i as f32 * 2.4;
            f.glow(
                p + Vec3::new(a.cos() * 0.14, -0.36 * u + 0.09, a.sin() * 0.14) * u,
                0.06,
                color,
                1. - u,
            )
        }
    }
    if !steady
        && let Some((at, start)) = gift
        && let Some(end) = book
    {
        let progress = (t - at) / 1.4;
        if (0. ..1.3).contains(&progress) {
            for i in 0..16 {
                let u = (progress - i as f32 * 0.016).clamp(0., 1.);
                let path = start.lerp(end, u)
                    + Vec3::new(0.19 * (6.28 * u).sin(), 0.33 * (3.14 * u).sin(), 0.);
                f.glow(
                    path,
                    0.074,
                    COLORS[map],
                    (1. - i as f32 / 16.) * (3.14 * u).sin().max(0.),
                )
            }
        }
    }
}
#[test]
fn no_directional_or_near_lights_evicted() {
    let mut lamps = vec![
        Light::Point {
            position: [0.; 3],
            color: [1.; 3],
            intensity: 1.,
            range: 4.
        };
        16
    ];
    let initial = lamps.clone();
    light(&mut lamps, Vec3::ZERO, Vec3::X, COLORS[0], 2., 3.);
    assert_eq!(lamps, initial);
    lamps[9] = Light::Point {
        position: [99.; 3],
        color: [1.; 3],
        intensity: 1.,
        range: 4.,
    };
    light(&mut lamps, Vec3::ZERO, Vec3::X, COLORS[0], 2., 3.);
    assert_eq!(lamps.len(), 16);
    assert!(matches!(lamps[9], Light::Point { intensity: 2., .. }));
}
