use super::{GOLD, INK, ScreenCanvas, Vec2, WHITE, inventory::text};
pub(super) fn draw(c: &mut ScreenCanvas, large: bool, get: impl Fn(&str) -> i32, vp: glam::Mat4) {
    let s = if large { 1.24 } else { 1. };
    let mut label = |y: f32, msg: &str, color: [f32; 3]| {
        let w = (12. * msg.len() as f32 + 32.) * s;
        c.rect([640. - w * 0.5, y - 18. * s, w, 36. * s], INK);
        text(c, Vec2::new(640., y), msg, color, s)
    };
    let t = get("heart.ms");
    match get("heart.phase") {
        0 if get("journey.complete") == 1 => label(630., "TIME FLOWS AGAIN     Q   ATLAS", GOLD),
        0 => {
            label(88., "HEART OF CREATION", GOLD);
            label(
                564.,
                "ONCE TIME BEGINS AGAIN, LUMINA CAN NO LONGER BRING ANIMALS BACK.",
                WHITE,
            );
            label(632., "F   ASCEND       Q   ATLAS", GOLD);
        }
        1 => {
            label(640., "A / D   CHANGE LANES      LMB   IGNIS", GOLD);
            if get("heart.stumble") > 0 {
                label(112., "-15", [1., 0.23, 0.14]);
            } else if t < 6000 {
                label(94., "SHOOT THE ECHOES OR SLIP PAST THEM", WHITE)
            }
        }
        2 if get("heart.cut") > 150 => label(642., "W   APPROACH THE MIRROR", WHITE),
        3 => {
            let project = |x, y, z| {
                let p = vp * glam::Vec4::new(x, y, z, 1.);
                Vec2::new((1. + p.x / p.w) * 640., (1. + p.y / p.w) * 360.)
            };
            let beat = get("heart.beat");
            let shader = get("heart.shader") as usize;
            if (102000..109000).contains(&t) {
                label(644., "I THOUGHT HE WAS REACHING FOR MY BOOK.", WHITE);
            }
            let u = ((t as f32 * 0.001 - 103.) / 16.).clamp(0., 1.);
            let spread = 6.8 - 6.24 * u * u * (3. - 2. * u);
            let travel = get("heart.travel") as f32 * 0.001;
            let tint = [
                [1., 0.73, 0.23],
                [0.12, 0.94, 1.],
                [0.37, 1., 0.46],
                [1., 0.47, 0.1],
                [1., 0.88, 0.32],
                [0.51, 0.86, 1.],
                [0.68, 0.55, 1.],
                [1., 0.18, 0.035],
            ][shader];
            let mut palms = [Vec2::ZERO; 2];
            for (i, key) in ["heart.lower", "heart.upper"].iter().enumerate() {
                let stance = get(key);
                let y = 0.17 + stance.max(0) as f32 * 0.001;
                let x =
                    200. + crate::scene_rendering::heart::lead(t as f32 * 0.001, travel, i == 1);
                let z = [spread, -spread][i];
                let col = if i == 1 { tint } else { [0.57, 0.23, 1.] };
                let foot = project(x, y, z);
                let height = (foot - project(x, y + 1., z)).length();
                palms[i] = project(
                    x + 0.55 * (1. - u),
                    y + if stance < 0 { 0.48 } else { 1.23 },
                    z,
                );
                // Two tapered wakes peel off the curved tread in world space.
                // Braided streams of starlight trace the arc behind each runner.
                for ribbon in 0..2 {
                    let point = |f: f32| {
                        let dx = f * 4.7;
                        let curl = (f * 9. - travel * 5. + ribbon as f32 * 3.14159).sin();
                        project(
                            x - dx,
                            y * (1. - f)
                                + 0.17 * f
                                + dx * dx / 26.
                                + (0.21 + 0.28 * curl) * f
                                + 0.13,
                            z + 0.22 * curl,
                        )
                    };
                    for j in 0..24 {
                        let f = j as f32 / 24.;
                        super::line(
                            c,
                            point(f),
                            point(f + 1. / 24.),
                            (1. - f) * height * 0.057,
                            if ribbon == 0 { col } else { WHITE },
                        );
                    }
                }
                for j in 0..32 {
                    let f = (travel * 0.93 + j as f32 * 0.618).fract();
                    let dx = f * (3.2 + 0.85 * (j as f32).sin());
                    let h = 0.22
                        + dx * dx / 26.
                        + (y - 0.17) * (1. - f)
                        + f * (0.55 + 0.45 * (j as f32 * 7.).cos())
                        + 0.065 * (f * 11. + travel * 6.).sin();
                    let at = project(x - dx, h, z);
                    super::line(
                        c,
                        at,
                        at + Vec2::new(-height * 0.22, 2.) * (1. - f),
                        (height * 0.046 * (1. - f)).max(0.65),
                        if j % 5 == 0 { WHITE } else { col },
                    );
                }
                if t < 110000 {
                    let palm = palms[i];
                    for j in 0..14 {
                        let a = travel * 3.8 + j as f32 * 2.4;
                        let r = height * (0.26 + 0.20 * (a * 0.53).sin());
                        let d = Vec2::from_angle(a);
                        let p = palm + d * r;
                        super::line(
                            c,
                            p,
                            p + d.perp() * height * 0.08,
                            1.8,
                            if j % 4 == 0 { WHITE } else { col },
                        );
                    }
                }
            }
            // Send the original's spell along a curved arc. Null answers on click.
            let cast = get("heart.cast") as f32 / 350.;
            let gathering = t >= 102000;
            let target_y = match t {
                76000..89000 => 2.3,
                89000..101000 => 1.7,
                _ => 1.3,
            };
            let core = project(200., target_y, 0.);
            for i in 0..2 {
                if i == 0 && cast == 0. && !gathering {
                    continue;
                }
                let col = if i == 0 { [0.62, 0.25, 1.] } else { tint };
                let cycle = if gathering {
                    (travel * 0.85).fract()
                } else if i == 0 {
                    1. - cast
                } else {
                    (travel / 2.8).fract() * 1.35
                };
                if cycle > 1. {
                    continue;
                }
                let end = if t < 38000 || (59000..76000).contains(&t) {
                    project(203.8, 0.8, spread)
                } else {
                    core
                };
                let arc = |q: f32| {
                    palms[i].lerp(end, q)
                        - Vec2::Y
                            * (q * std::f32::consts::PI).sin()
                            * ((end - palms[i]).length() * 0.36)
                };
                for j in 0..22 {
                    let q = cycle * 1.45 - j as f32 * 0.021;
                    if !(0.021..=1.).contains(&q) {
                        continue;
                    }
                    let width = (22 - j) as f32 * 0.52;
                    super::line(c, arc(q), arc(q - 0.021), width, col);
                    super::line(c, arc(q), arc(q - 0.021), width * 0.36, WHITE);
                }
                let burst = (cycle * 1.45 - 1.) / 0.45;
                if burst > 0. {
                    for j in 0..22 {
                        let ray = Vec2::from_angle(j as f32 * 2.4 + travel * 0.2);
                        let point = end + ray * burst.sqrt() * (34. + (j % 5) as f32 * 9.);
                        super::line(
                            c,
                            point,
                            point + ray * 19. * (1. - burst),
                            3. * (1. - burst),
                            if j % 3 == 0 { WHITE } else { col },
                        );
                    }
                }
            }
            if shader > 0 {
                let glyph = project(
                    200.8,
                    2.65 + get("heart.upper").max(0) as f32 / 1000.,
                    -spread,
                );
                if shader == 5 {
                    for j in 0..3 {
                        let d = Vec2::Y * j as f32 * 6.;
                        super::line(
                            c,
                            glyph + d - Vec2::X * 10.,
                            glyph + d - Vec2::Y * 5.,
                            2.,
                            WHITE,
                        );
                        super::line(
                            c,
                            glyph + d + Vec2::X * 10.,
                            glyph + d - Vec2::Y * 5.,
                            2.,
                            WHITE,
                        );
                    }
                } else {
                    super::spells::glyph(c, glyph, [0, 0, 3, 1, 4, 0, 2, 5][shader], tint);
                }
            }
            let target = match t {
                43000..48000 if get("heart.erased") == 0 => Some((43000, 5000, 1.3)),
                79000..85500 if get("heart.done") == 0 => Some((84000, 1500, 2.3)),
                90000..95500 if get("heart.done") == 1 => Some((94000, 1500, 1.7)),
                114000..120000 => Some((118500, 1500, 1.3)),
                _ => None,
            };
            if let Some((start, span, y)) = target {
                let at = project(200., y, 0.);
                let left = ((start + span - t) as f32 / span as f32).clamp(0., 1.);
                let hot = beat > 0 || t >= start;
                let tint = if hot { GOLD } else { [0.55, 0.31, 1.] };
                for i in 0..24 {
                    let ray =
                        Vec2::from_angle(i as f32 * std::f32::consts::TAU / 24. + t as f32 * 0.001);
                    let p = at + ray * (18. + left * 53.);
                    super::line(
                        c,
                        p,
                        p + ray * if i % 3 == 0 { 9. } else { 3. },
                        if hot { 4. } else { 2. },
                        tint,
                    );
                }
                if hot {
                    c.rect([at.x - 23., at.y - 11., 46., 22.], INK);
                    text(c, at, "LMB", WHITE, 0.84);
                } else {
                    for (a, b) in [
                        ((-6., -25.), (4., -5.)),
                        ((4., -5.), (-5., 1.)),
                        ((-5., 1.), (8., 24.)),
                    ] {
                        super::line(
                            c,
                            at + Vec2::new(a.0, a.1),
                            at + Vec2::new(b.0, b.1),
                            3.,
                            tint,
                        );
                    }
                }
            }
        }
        4 => label(612., "HE WAS REACHING FOR MY HAND.", GOLD),
        5 if get("heart.cut") > 220 => label(604., "AETERNUM", GOLD),
        _ => (),
    }
}
