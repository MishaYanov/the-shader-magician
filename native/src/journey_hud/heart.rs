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
            if shader > 0 {
                let glyph = project(201., 2.65 + get("heart.upper").max(0) as f32 / 1000., -6.8);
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
                    super::spells::glyph(c, glyph, [0, 0, 3, 1, 4, 0, 2, 5][shader], GOLD);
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
