//! The last canvas and the Grimoire share the same studies and pigment.
use super::{Color, GOLD, INK, ScreenCanvas, UV, Vec2, WHITE, inventory::text, line};
use std::f32::consts::{PI, TAU};
fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}
const PAPER: Color = [0.91, 0.76, 0.5];
const PINE: Color = [0.024, 0.117, 0.109];

fn color(rgb: i32) -> Color {
    [16, 8, 0].map(|s| ((rgb >> s) & 255) as f32 / 255.)
}
fn shade(rgb: Color, k: f32) -> Color {
    rgb.map(|x| x * k)
}

fn wash(c: &mut ScreenCanvas, x: f32, y: f32, w: f32, h: f32, a: Color, b: Color) {
    // The screen renderer batches a single tint per quad.
    for i in 0..30 {
        let k = i as f32 / 30.;
        c.rect(
            [x, y + h * k, w, h / 30. + 0.1],
            std::array::from_fn(|j| a[j] + (b[j] - a[j]) * k),
        );
    }
}
fn triangle(c: &mut ScreenCanvas, a: Vec2, b: Vec2, d: Vec2, tint: Color) {
    c.push_quad([a, b, d, d].map(|p| p.to_array()), [UV; 4], [tint; 4]);
}
fn oval(c: &mut ScreenCanvas, p: Vec2, r: f32, h: f32, tint: Color) {
    let at = |i: f32| p + Vec2::from_angle(i * TAU / 12.) * v(r, h);
    for i in 0..6 {
        let j = i as f32 * 2.;
        c.push_quad(
            [p, at(j), at(j + 1.), at(j + 2.)].map(|p| p.to_array()),
            [UV; 4],
            [tint; 4],
        );
    }
}
fn path(c: &mut ScreenCanvas, points: &[Vec2], width: f32, tint: Color) {
    for pair in points.windows(2) {
        line(c, pair[0], pair[1], width, tint);
    }
}

// A paper theatre. Each plane tracks the same camera at a different depth.
fn landscape(c: &mut ScreenCanvas, t: f32) {
    let dolly = (t * 0.31).sin() * 0.7 + (t * 0.17).sin() * 0.3;
    let sky = [0.064, 0.066, 0.20];
    let amber = [1., 0.50, 0.16];
    wash(c, 0., 0., 1280., 166., sky, [0.50, 0.17, 0.32]);
    wash(c, 0., 165., 1280., 148., [0.50, 0.17, 0.32], amber);
    let sun = v(740. - dolly * 5., 224.);
    for j in 0..18 {
        let f = j as f32 / 18.;
        let r = 102. - f * 46.;
        oval(
            c,
            sun,
            r,
            r,
            [0.83 + 0.17 * f, 0.28 + 0.36 * f, 0.21 + 0.06 * f],
        );
    }
    oval(c, sun, 54., 54., [1., 0.91, 0.57]);
    for i in 0..68 {
        let x = (i * 317 % 1280) as f32;
        let p = v(x, 46. + (i * 103 % 124) as f32);
        let r = 1.25 + 0.82 * (t * 1.6 + x).sin();
        line(c, p - Vec2::Y * r, p + Vec2::Y * r, 1.5, PAPER);
    }
    // A distant pass opens towards the setting sun.
    for (layer, col) in [[0.47, 0.19, 0.27], [0.24, 0.12, 0.24], [0.077, 0.09, 0.18]]
        .into_iter()
        .enumerate()
    {
        let n = layer as f32;
        let ridge = |i: i32| {
            let x = i as f32 * 54.;
            let y = 263. + n * 15. - ((x - 740.).abs() * 0.32).min(130.) * (1. - 0.26 * n)
                + (i as f32 * 1.62 + n * 2.4).sin() * 23.
                + (i as f32 * 3.4).cos() * 12.;
            v(x - dolly * (8. + 8. * n), y)
        };
        for i in -1..25 {
            let a = ridge(i);
            let b = ridge(i + 1);
            c.push_quad(
                [a, b, v(b.x, 315.), v(a.x, 315.)].map(|p| p.to_array()),
                [UV; 4],
                [col; 4],
            );
            if a.y < b.y && a.x < 740. {
                triangle(c, a, b, v(a.x - 18., a.y + 72.), shade(col, 1.32));
            }
        }
    }
    wash(
        c,
        0.,
        305.,
        1280.,
        138.,
        [0.49, 0.21, 0.32],
        [0.035, 0.15, 0.21],
    );
    for i in 0..102 {
        let y = (i * 67 % 121) as f32;
        let x = sun.x + (i as f32 * 16.1 + t * 1.3).sin() * (22. + y * 0.71);
        let w = 3. + (i as f32 * 2.1 + t).cos().abs() * 23.;
        c.rect(
            [x - w, 305. + y, 2. * w, 1.7],
            if i % 3 == 0 { PAPER } else { amber },
        );
    }
    for layer in 0..3 {
        let n = layer as f32;
        let col = [
            [0.055, 0.15, 0.18],
            [0.024, 0.102, 0.124],
            [0.012, 0.043, 0.074],
        ][layer];
        for i in -2..55 {
            let x = i as f32 * 26. - (24. + n * 22.) * dolly;
            let edge = ((x - 740.).abs() - 90. - n * 78.).max(0.);
            let growth = (edge / 220.).min(1.);
            if growth <= 0. {
                continue;
            }
            let y = 427. - growth * (88. - n * 28. + (x * 0.008 + n * 4.).sin() * 15.);
            c.rect([x - 13., y, 27., 570. - y], col);
            let h =
                growth * (27. + (i as f32 * 7.2).sin() * 23. + n * 30. + (x - 700.).abs() * 0.15);
            for j in 0..4 {
                let w = h * (0.105 + j as f32 * 0.042);
                let p = v(x, y - h + j as f32 * h * 0.21);
                triangle(c, p, p + v(-w, h * 0.48), p + v(w, h * 0.48), col);
            }
        }
    }
    // Meadow and warm rim at the waterline.
    for i in 0..66 {
        let x = i as f32 * 20. - 16.;
        let shore = |u: f32| v(u, 394. + 18. * (u * 0.009 + dolly * 0.2).sin());
        let a = shore(x);
        let b = shore(x + 20.);
        c.push_quad(
            [a, b, v(x + 20., 566.), v(x, 566.)].map(|p| p.to_array()),
            [UV; 4],
            [[0.029, 0.11, 0.115]; 4],
        );
        line(c, a, b, 1.5, [0.53, 0.35, 0.14]);
    }
    for i in 0..84 {
        let x = 80. + (i * 227 % 1120) as f32 + 12. * (t * 0.49 + i as f32).sin() - dolly * 56.;
        let y = 365. + (i * 103 % 145) as f32 + 8. * (x + t).cos();
        let r = 1.4 + (x * 0.3 + t * 1.6).sin();
        line(c, v(x, y - r), v(x, y + r), r, PAPER);
    }
}

fn frame(c: &mut ScreenCanvas) {
    for y in [67., 555.] {
        c.rect([48., y, 1184., 1.6], GOLD);
        for x in [48., 1232.] {
            let p = v(x, y);
            let d = v(
                if x < 640. { 1. } else { -1. },
                if y < 360. { 1. } else { -1. },
            );
            line(c, p, p + d * v(0., 54.), 2., GOLD);
            line(c, p + d * v(26., 0.), p + d * v(0., 26.), 2., GOLD);
            let m = p + d * 11.;
            triangle(c, m - d * v(5., 0.), m - d * v(0., 5.), m + d * 4., PAPER);
        }
    }
}
fn blossom(c: &mut ScreenCanvas, p: Vec2, r: f32, rgb: i32, bitten: bool) {
    let tint = if rgb == 0 { WHITE } else { color(rgb) };
    for i in 0..8 {
        if bitten && (4..=6).contains(&i) {
            continue;
        }
        let d = Vec2::from_angle(i as f32 * PI / 4.) * r;
        for (k, col) in [(1., INK), (0.91, tint)] {
            let side = d.perp() * 0.28 * k;
            let mid = p + d * 0.63;
            c.push_quad(
                [p, mid + side, p + d * k, mid - side].map(|v| v.to_array()),
                [UV; 4],
                [col; 4],
            );
        }
        triangle(
            c,
            p,
            p + d * 0.81,
            p + d * 0.47 + d.perp() * 0.18,
            shade(tint, 0.63),
        );
    }
    oval(c, p, r * 0.24, r * 0.24, INK);
    oval(c, p, r * 0.17, r * 0.17, GOLD);
}

// Local coordinates use the middle of the body as origin. All four feet
// stay planted until that animal's turn to move.
fn animal(c: &mut ScreenCanvas, species: usize, p: Vec2, k: f32, walk: f32, stamp: f32, bite: f32) {
    let body = [
        [0.47, 0.141, 0.043],
        [0.134, 0.052, 0.043],
        [0.83, 0.71, 0.49],
    ][species];
    let a = |x, y| p + v(x, y) * k;
    let dark = shade(body, 0.51);
    let hip = if species == 2 { 34. } else { 41. };
    for i in 0..4 {
        let x = if i % 2 == 0 { -hip } else { hip };
        let beat = walk + if i == 0 || i == 3 { PI } else { 0. };
        let step = if walk > 0. { beat.sin() * 14. } else { 0. };
        let lift = if walk > 0. {
            beat.cos().max(0.) * 14.
        } else if i == 3 {
            stamp * 19.
        } else {
            0.
        };
        let knee = a(
            x - step * 0.26 + if x < 0. { -9. } else { 3. },
            37. - lift * 0.83,
        );
        let hoof = a(x + step + (i / 2) as f32 * 9. - 7., 67. - lift);
        let col = if i < 2 { dark } else { body };
        line(c, a(x, 1.), knee, 11. * k, col);
        line(c, knee, hoof, 6. * k, col);
        line(c, hoof - v(3. * k, 0.), hoof + v(6. * k, 0.), 5. * k, INK);
    }
    if species == 1 {
        path(c, &[a(-39., -12.), a(-66., 1.), a(-76., 36.)], 16. * k, INK);
        triangle(c, a(27., -15.), a(54., -64.), a(72., -59.), INK);
    } else {
        triangle(c, a(-43., -4.), a(-72., -30.), a(-38., -17.), WHITE);
    }
    oval(c, p, 54. * k, 23. * k, body);
    oval(c, a(-33., -2.), 24. * k, 24. * k, body);
    if species == 0 {
        for i in 0..6 {
            oval(
                c,
                a(-42. + 11. * i as f32, -11. + (i % 2) as f32 * 7.),
                2.5 * k,
                2.5 * k,
                PAPER,
            );
        }
    }
    let neck = if species == 2 {
        v(55., -34.)
    } else {
        v(64., -55.)
    };
    let head = p + neck.lerp(v(78., 9.), bite) * k;
    let h = |x, y| head + v(x, y) * k;
    line(c, a(36., 0.), head, 25. * k, body);
    triangle(c, a(1., -16.), head - v(7. * k, 5. * k), a(47., 2.), body);
    triangle(c, h(-10., -4.), h(-25., -22.), h(6., -10.), body);
    if species == 0 {
        for x in [-12., 1.] {
            let horn = shade(PAPER, 0.37);
            path(
                c,
                &[
                    h(x, -8.),
                    h(x - 10., -32.),
                    h(x - 29., -41.),
                    h(x - 35., -54.),
                ],
                4. * k,
                horn,
            );
            line(c, h(x - 10., -32.), h(x - 12., -49.), 3. * k, horn);
        }
    } else if species == 2 {
        path(
            c,
            &[h(0., -8.), h(-10., -30.), h(-33., -33.), h(-42., -25.)],
            6. * k,
            INK,
        );
        triangle(c, h(13., 12.), h(18., 39.), h(24., 14.), PAPER);
    }
    oval(c, head, 17. * k, 16. * k, body);
    let muzzle = h(22., if species == 1 { 18. } else { 11. });
    line(c, head, muzzle, 20. * k, body);
    oval(c, muzzle, 9. * k, 7. * k, dark);
    oval(c, h(6., -4.), 4. * k, 4. * k, INK);
    oval(c, h(7., -5.), 1.4 * k, 1.4 * k, WHITE);
}

fn canvas(c: &mut ScreenCanvas, mask: i32, rgb: i32, t: f32) {
    landscape(c, t);
    let live_deer = mask & 1 == 0;
    let poses = [
        (532., 422., 1., 2.9, 218.),
        (305., 357., 0.91, 4.1, 239.),
        (897., 458., 0.79, 6.3, 201.),
    ];
    for i in [1, 0, 2] {
        let (x, y, k, start, speed) = poses[i];
        let alive = mask & (1 << i) == 0;
        let distance = if alive {
            (t - start).max(0.) * speed
        } else {
            0.
        };
        if x + distance > 1360. {
            continue;
        }
        let walk = distance / 16.;
        let p = v(
            x + distance
                - if alive {
                    (t * 0.31).sin() * (1. - k) * 74.
                } else {
                    0.
                },
            y - walk.sin().abs() * 4.,
        );
        let stamp = if alive && i == 0 && (0.4..1.6).contains(&t) {
            ((t - 0.4) * TAU / 1.2).sin().abs()
        } else {
            0.
        };
        let bite = if alive && i == 0 {
            ((t - 1.6) * PI / 1.2).clamp(0., PI).sin()
        } else {
            0.
        };
        oval(c, v(p.x, y + 69. * k), 57. * k, 5. * k, PINE);
        animal(c, i, p, k, walk, stamp, bite);
    }
    for i in 0..145 {
        let x = 24. + (i * 251 % 1230) as f32 - 26. * (t * 0.31).sin();
        let y = 493. + (i * 67 % 68) as f32;
        let tip = v(x + 6. * (t * 2. + x).sin(), y - 8. - (i % 13) as f32);
        triangle(
            c,
            v(x - 3., y),
            tip,
            v(x + 4., y),
            if i % 2 == 0 { PINE } else { [0.4, 0.53, 0.105] },
        );
        if i % 8 == 0 {
            oval(c, tip, 3., 3., GOLD);
        }
    }
    let flower = v(640. + 7. * (t * 2.7).sin(), 440.);
    path(c, &[v(639., 534.), v(629., 489.), flower], 6., PINE);
    triangle(c, v(630., 497.), v(580., 472.), v(592., 497.), PINE);
    triangle(c, v(630., 511.), v(686., 475.), v(667., 505.), PINE);
    blossom(c, flower, 39., rgb, t > 2.14 && live_deer);
    if t > 0. && t < 1. {
        for i in 0..22 {
            let ray = Vec2::from_angle(i as f32 * TAU / 22.);
            let p = flower + ray * (36. + t.sqrt() * (55. + (i % 3) as f32 * 21.));
            line(
                c,
                p,
                p + ray * (1. - t) * 18.,
                3.,
                if i % 2 == 0 { color(rgb) } else { WHITE },
            );
        }
    }
    for (x, y, w, h) in [
        (0., 0., 1280., 67.),
        (0., 556., 1280., 164.),
        (0., 0., 48., 720.),
        (1232., 0., 48., 720.),
    ] {
        c.rect([x, y, w, h], INK);
    }
    frame(c);
}

fn controls(c: &mut ScreenCanvas, s: f32, get: impl Fn(&str) -> i32) {
    let pigment = get("painting.rgb");
    let pigment = if pigment == 0 { 0xff9e09 } else { pigment };
    let rgb = color(pigment);
    let aim = get("painting.aim");
    let center = v(640., 440. - aim as f32 * 6.);
    for i in 0..4 {
        let d = Vec2::from_angle(i as f32 * PI / 2.);
        line(c, center + d * 43., center + d * 56., 8., INK);
        line(c, center + d * 43., center + d * 55., 4., WHITE);
    }
    oval(c, center, 8., 8., INK);
    oval(c, center, 6., 6., rgb);
    let miss = get("painting.miss");
    if miss > 0 {
        for i in 0..12 {
            let p = center + Vec2::from_angle(i as f32 * TAU / 12.) * (26. - miss as f32);
            oval(c, p, 3., 3., rgb);
        }
    }
    text(c, v(640., 36.), "ONE LAST FLOWER", PAPER, 1.55 * s);
    let index = get("painting.index") as usize;
    let mixing = get("painting.mix") == 1;
    for (i, col) in [GOLD, [0.04, 0.25, 1.], [1., 0.045, 0.04]]
        .into_iter()
        .enumerate()
    {
        let p = v(529. + i as f32 * 62., 598.);
        if i == index || mixing && i == (index + 1) % 3 {
            oval(c, p, 26., 26., PAPER);
        }
        oval(c, p, 22., 22., INK);
        oval(c, p, 18., 18., col);
    }
    for y in [594., 602.] {
        c.rect([689., y, 16., 2.], PAPER);
    }
    blossom(c, v(752., 598.), 37., pigment, false);
    text(
        c,
        v(640., 664.),
        "A / D   PIGMENT     RMB   MIX     W / S   AIM     LMB   PAINT",
        WHITE,
        s,
    );
}

fn final_page(
    c: &mut ScreenCanvas,
    s: f32,
    mask: i32,
    rgb: i32,
    seconds: i32,
    journal: bool,
    time: f32,
) {
    c.rect([58., 40., 1164., 640.], INK);
    c.rect([69., 51., 1142., 618.], GOLD);
    c.rect([71., 53., 1138., 614.], INK);
    if !journal {
        landscape(c, time);
        c.rect([0., 0., 1280., 182.], INK);
        c.rect([0., 506., 1280., 214.], INK);
        for y in [180., 506.] {
            c.rect([0., y, 1280., 2.], GOLD);
        }
    }
    let title = if mask == 0 {
        "OUT OF THE FRAME"
    } else {
        "STILL LIFE"
    };
    text(c, v(640., 111.), title, PAPER, 1.8 * s);
    let duration = format!(
        "{} H   {:02} M   {:02} S",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    );
    text(c, v(640., 162.), &duration, GOLD, s);
    let route = [
        v(206., 276.),
        v(320., 236.),
        v(464., 287.),
        v(576., 247.),
        v(700., 295.),
        v(830., 230.),
        v(960., 284.),
        v(1074., 240.),
    ];
    path(c, &route, 2., GOLD);
    // Eight medallions, each cut with its own restored sigil.
    for (i, p) in route.into_iter().enumerate() {
        oval(c, p, 33., 33., PAPER);
        oval(c, p, 31., 31., PINE);
        let d = |x, y| p + v(x, y);
        match i {
            0 => blossom(c, p, 22., rgb, false),
            1 => {
                for y in [4., -5., -14.] {
                    path(c, &[d(-13., y + 9.), d(0., y), d(13., y + 9.)], 3., PAPER);
                }
            }
            2 => {
                for (x, h) in [(-12., 12.), (0., 30.), (12., 21.)] {
                    line(c, d(x, 14.), d(x, 14. - h), 7., PAPER);
                }
            }
            3 => {
                oval(c, p, 8., 8., GOLD);
                for j in 0..8 {
                    let r = Vec2::from_angle(j as f32 * PI / 4.);
                    line(c, p + r * 12., p + r * 20., 2., GOLD);
                }
            }
            4 => {
                path(
                    c,
                    &[
                        d(0., -19.),
                        d(13., 0.),
                        d(0., 19.),
                        d(-13., 0.),
                        d(0., -19.),
                    ],
                    3.,
                    PAPER,
                );
                line(c, d(0., -19.), d(0., 19.), 2., WHITE);
            }
            5 => {
                for x in [-9., 9.] {
                    oval(c, d(x, 0.), 7., 16., PAPER);
                    oval(c, d(x, 0.), 5., 13., PINE);
                }
            }
            6 => {
                triangle(c, d(-14., 13.), d(4., -19.), d(14., 13.), GOLD);
                triangle(c, d(-6., 13.), d(1., -1.), d(6., 13.), WHITE);
            }
            _ => path(
                c,
                &[
                    d(-14., -15.),
                    d(14., -15.),
                    d(-14., 15.),
                    d(14., 15.),
                    d(-14., -15.),
                ],
                3.,
                GOLD,
            ),
        }
    }
    let mut x = 640. - 94. * (3 - mask.count_ones()) as f32;
    for i in 0..3 {
        if mask & (1 << i) == 0 {
            animal(c, i, v(x, 427.), [0.78, 0.9, 0.66][i], 0., 0., 0.);
            x += 188.;
        }
    }
    blossom(c, v(x, 422.), 49., rgb, false);
    let caption = if mask == 0 {
        "I WATCHED UNTIL THE LAST ONE WANDERED OUT OF SIGHT."
    } else {
        "I STAYED UNTIL THE PAINT DRIED."
    };
    text(c, v(640., 542.), caption, PAPER, s);
    text(
        c,
        v(640., 623.),
        if journal {
            "A / D   TURN PAGE     Q   CLOSE"
        } else {
            "F   RETURN TO MENU"
        },
        GOLD,
        s,
    );
}

pub(super) fn draw(c: &mut ScreenCanvas, large: bool, get: impl Fn(&str) -> i32) {
    let s = if large { 1.25 } else { 1. };
    let phase = get("heart.phase");
    let mask = get("ending.mask") & 7;
    let rgb = get("flower.rgb");
    if phase == 6 || phase == 7 {
        let t = if phase == 7 {
            get("painting.tick") as f32 / 60.
        } else {
            0.
        };
        canvas(c, mask, if phase == 6 { 0 } else { rgb }, t);
        if phase == 6 {
            controls(c, s, get);
        } else {
            text(c, v(640., 636.), "E   SKIP", PAPER, s);
        }
    } else {
        final_page(
            c,
            s,
            mask,
            rgb,
            get("journey.ticks").max(0) / 60,
            phase != 8,
            get("painting.tick") as f32 / 60.,
        );
    }
}
