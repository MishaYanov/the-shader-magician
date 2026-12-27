use super::{Color, GOLD, INK, ScreenCanvas, UV, Vec2, WHITE, inventory::text};
use crate::scene_rendering::heart::{BEATS, PAIRS, runner, spell_phase};
use std::f32::consts::{PI, TAU};

fn glint(c: &mut ScreenCanvas, p: Vec2, r: f32, col: [f32; 3]) {
    for axis in [Vec2::X * 0.67, Vec2::Y] {
        super::line(c, p - axis * r, p + axis * r, r * 0.19, col);
        super::line(c, p - axis * r * 0.48, p + axis * r * 0.48, r * 0.11, WHITE);
    }
}

fn release(c: &mut ScreenCanvas, p: Vec2, age: f32, r: f32, col: [f32; 3]) {
    if !(0. ..1.).contains(&age) {
        return;
    }
    for j in 0..28 {
        let ray = Vec2::from_angle(j as f32 * 2.4 + age * 0.24);
        let tip = p + ray * r * age.sqrt() * (0.51 + 0.12 * (j % 5) as f32);
        super::line(
            c,
            tip,
            tip + ray * r * 0.15 * (1. - age),
            3.5 * (1. - age),
            if j % 3 == 0 { WHITE } else { col },
        );
    }
    glint(c, p, 32. * (1. - age), col);
}

// The Atlas still allows a detour at the foot. Only the three animals whose
// fates are recorded at reunion can appear here. The city bull is always safe.
fn waiting(get: &impl Fn(&str) -> i32) -> Option<String> {
    let names = [
        ("deer.dead", "VALLEY DEER"),
        ("horse.dead", "FOREST HORSE"),
        ("goat.dead", "MOUNTAIN GOAT"),
    ];
    let places = names
        .into_iter()
        .filter_map(|(key, name)| (get(key) == 1).then_some(name))
        .collect::<Vec<_>>();
    (!places.is_empty()).then(|| format!("LUMINA CAN STILL REACH    {}", places.join("   ")))
}

#[test]
fn last_chance_names_only_animals_left_behind() {
    assert_eq!(waiting(&|_| 0), None);
    assert_eq!(
        waiting(&|k| i32::from(k == "horse.dead")).unwrap(),
        "LUMINA CAN STILL REACH    FOREST HORSE"
    );
    let all = waiting(&|_| 1).unwrap();
    assert!(all.len() <= 70 && all.contains("VALLEY DEER") && all.contains("MOUNTAIN GOAT"));
}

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
            if let Some(reminder) = waiting(&get) {
                label(508., &reminder, GOLD);
            }
            label(
                564.,
                "ONCE TIME BEGINS AGAIN, LUMINA CAN NO LONGER BRING ANIMALS BACK.",
                WHITE,
            );
            label(632., "F   ASCEND       Q   ATLAS", GOLD);
        }
        1 => {
            if t < 6000 {
                label(640., "A / D   CHANGE LANES      LMB   IGNIS", GOLD);
            }
            if get("heart.stumble") > 0 {
                label(112., "-15", [1., 0.23, 0.14]);
            } else if t < 6000 {
                label(94., "SHOOT THE ECHOES OR SLIP PAST THEM", WHITE)
            }
            ascent(c, &get, vp);
        }
        2 if get("heart.cut") > 150 => label(642., "W   APPROACH THE MIRROR", WHITE),
        3 => duet(c, &get, s, vp),
        4 => {
            label(612., "HE WAS REACHING FOR MY HAND.", GOLD);
            release(
                c,
                Vec2::new(640., 360.),
                get("heart.cut") as f32 / 50.,
                330.,
                GOLD,
            );
        }
        5 if get("heart.cut") > 220 => label(604., "AETERNUM", GOLD),
        _ => (),
    }
}

const VIOLET: Color = [0.57, 0.21, 1.];
const SPELLS: [[Color; 2]; 8] = [
    [GOLD, WHITE],
    [[0.04, 0.92, 1.], [1., 0.14, 0.46]],  // Chroma
    [[0.12, 1., 0.46], GOLD],              // Textura
    [[1., 0.39, 0.065], [0.14, 1., 0.74]], // Terra
    [[1., 0.82, 0.1], WHITE],              // Lumina
    [[0.22, 0.86, 1.], VIOLET],            // Velora
    [[0.68, 0.32, 1.], [0.07, 0.75, 1.]],  // Specula
    [[1., 0.105, 0.018], GOLD],            // Ignis
];
const ACTIONS: [(&str, &str); 6] = [
    ("BINDING", "BREAK BINDING"),
    ("PRISM", "FREE PRISM"),
    ("LIGHT", "SHARE LIGHT"),
    ("BOLT", "REFLECT"),
    ("BARRIER", "CLEAR THE WAY"),
    ("HEART", "REACH"),
];

fn duet(c: &mut ScreenCanvas, get: &impl Fn(&str) -> i32, s: f32, vp: glam::Mat4) {
    let t = get("heart.ms") as f32 * 0.001;
    let travel = get("heart.travel") as f32 * 0.001;
    let shader = get("heart.shader") as usize;
    let colors = SPELLS[shader];
    let project = |x, y, z| {
        let p = vp * glam::Vec4::new(x, y, z, 1.);
        Vec2::new((1. + p.x / p.w) * 640., (1. + p.y / p.w) * 360.)
    };
    let u = ((t - 55.) / 4.).clamp(0., 1.);
    let merge = u * u * (3. - 2. * u);
    let core = project(200., 2.75 - merge * 1.4, 0.);
    let mut palms = [Vec2::ZERO; 2];
    for (i, stance) in [get("heart.lower"), get("heart.upper")]
        .into_iter()
        .enumerate()
    {
        let [x, y, z] = runner(t, travel, i == 1);
        let height = stance.max(0) as f32 * 0.001;
        let scale = if i == 1 { 1.22 - 0.22 * merge } else { 1. };
        let col = if i == 1 { colors[0] } else { VIOLET };
        let ground = project(x, y, z);
        let foot = project(x, y + height, z);
        let size = (ground - project(x, y + scale, z)).length();
        palms[i] = project(
            x + 0.65 * scale * (1. - merge) + if i == 0 { 0.35 * merge } else { -0.35 * merge },
            y + height + if stance < 0 { 0.48 } else { 1.4 } * scale,
            z,
        );
        wake(c, ground, foot, stance < 0, travel, col, size);
        if i == 0 {
            let stumble = get("heart.stumble");
            if stumble > 0 {
                release(
                    c,
                    foot - Vec2::Y * size,
                    1. - stumble as f32 / 550.,
                    size * 1.7,
                    [1., 0.18, 0.07],
                );
            }
            release(
                c,
                ground,
                (900 - get("heart.jump")) as f32 / 260.,
                size * 0.85,
                col,
            );
            dodge(c, get, t, ground, s);
        }
    }
    let [lower, upper] = palms;
    let done = get("heart.done") as usize;
    let success = get("heart.success");
    let phase = spell_phase(t, travel);
    let cast = get("heart.cast") as f32 / 350.;
    let until = BEATS.get(done).copied().unwrap_or(f32::INFINITY) - t;
    let ready = get("heart.beat") > 0;
    if success > 0 {
        // Meet at the shared target on the sound of the hit, then pass
        // the released energy to the recipient of this particular spell.
        let age = (1100 - success) as f32;
        let burst = ((age - 350.) / 750.).max(0.);
        if age < 350. {
            stream(c, upper, core, 0.26, 1., travel, colors);
            stream(
                c,
                lower,
                core,
                -0.38,
                age / 350.,
                travel,
                [VIOLET, colors[0]],
            );
        } else {
            let receiver = if done == 2 || done == 4 { upper } else { lower };
            stream(c, core, receiver, 0.35, 2. * burst, travel, colors);
            bloom(c, core, burst, colors);
        }
    } else if until < 1.75 && done < ACTIONS.len() {
        let charge = (1. - until).clamp(0., 1.);
        stream(c, upper, core, 0.26, charge, travel, colors);
        for j in 0..16 {
            let f = (travel * 1.6 + j as f32 * 0.618).fract();
            let d = Vec2::from_angle(j as f32 * 2.4 + f * 1.9);
            let p = lower + d * (1. - f) * (35. + 35. * charge);
            star(c, p, 8. * f, VIOLET);
        }
        star(c, lower, 12. + charge * 14., VIOLET);
        focus(c, core, travel, until + 1.5, ready, colors[0]);
        let cue = core + Vec2::new(170., 145.) * s;
        let (target, action) = ACTIONS[done];
        prompt(c, cue, s, if ready { action } else { target }, "LMB", ready);
    } else if get("heart.miss") > 0 && (1.75..=2.).contains(&until) {
        release(c, core, (2. - until) / 0.25, 96., [1., 0.17, 0.08]);
    } else if shader != 0 {
        let cycle = (phase - 0.27) * 3.1;
        if get("heart.upper") >= 0 {
            let end = if shader == 1 || shader == 4 || shader == 5 {
                lower
            } else {
                core
            };
            stream(c, upper, end, 0.28, cycle, travel, colors);
        }
        star(c, upper, 10. + 13. * (phase * PI).sin(), colors[0]);
    }
    if cast > 0. && success == 0 {
        // An early click only shakes loose a few grains.
        for j in 0..9 {
            let d = Vec2::from_angle(j as f32 * 2.4);
            let p = lower + d * (1. - cast) * 44.;
            super::line(c, p, p + d * 8. * cast, 4. * cast, INK);
        }
    }
    if (54.65..57.2).contains(&t) {
        outlined(
            c,
            Vec2::new(640., 98.),
            "I THOUGHT HE WAS REACHING FOR MY BOOK.",
            WHITE,
            s,
        );
    }
    staff_glyph(c, upper, shader, colors[0]);
}

fn wake(
    c: &mut ScreenCanvas,
    ground: Vec2,
    foot: Vec2,
    sliding: bool,
    travel: f32,
    col: Color,
    scale: f32,
) {
    let lift = (ground.y - foot.y).max(0.);
    let width = if sliding { 1.5 } else { 3.25 };
    let at = |u: f32, offset: f32| {
        let curl = (u * 9. - travel * 5.).sin() * offset;
        let h = if sliding {
            0.035 + (0.7 + curl * 0.4) * u * (1. - u)
        } else {
            0.12 + (0.27 + 0.26 * curl) * u
        };
        foot + Vec2::new(-width * scale * u, lift * u - h * scale)
    };
    for sign in [-1., 1.] {
        ribbon(c, |u| at(u, sign), 4. + lift * 0.032, col);
    }
    for j in 0..18 {
        let u = (travel * if sliding { 3.2 } else { 1.35 } + j as f32 * 0.618).fract();
        let p = at(u, (j as f32 * 2.4).sin() * 1.8);
        if sliding {
            super::line(
                c,
                p,
                p - Vec2::new(20., 4.) * (1. - u),
                2.5 * (1. - u),
                if j % 2 == 0 { GOLD } else { WHITE },
            );
        } else {
            star(c, p, (1. - u) * (4. + (j % 5) as f32), col);
        }
    }
}

fn staff_glyph(c: &mut ScreenCanvas, palm: Vec2, shader: usize, tint: Color) {
    let glyph = palm + Vec2::new(32., -18.);
    if shader == 5 {
        for j in 0..3 {
            let p = glyph + Vec2::Y * j as f32 * 6.;
            for sign in [-1., 1.] {
                super::line(c, p + Vec2::X * sign * 10., p - Vec2::Y * 5., 2., WHITE);
            }
        }
    } else if shader > 0 {
        super::spells::glyph(c, glyph, [0, 0, 3, 1, 4, 0, 2, 5][shader], tint);
    }
}

fn outlined(c: &mut ScreenCanvas, at: Vec2, msg: &str, color: Color, s: f32) {
    for dir in [-Vec2::X, Vec2::X, -Vec2::Y, Vec2::Y] {
        text(c, at + dir * 2. * s, msg, INK, s);
    }
    text(c, at, msg, color, s);
}

// Show the action in advance. Only reveal its key when it can succeed.
fn prompt(c: &mut ScreenCanvas, at: Vec2, s: f32, action: &str, key: &str, ready: bool) {
    outlined(
        c,
        at,
        action,
        if ready { WHITE } else { [0.73, 0.83, 1.] },
        s,
    );
    if !ready {
        return;
    }
    let center = at - Vec2::Y * 32. * s;
    let w = (6. * key.len() as f32 + 11.) * s;
    for (inset, color) in [(0., GOLD), (2., INK)] {
        let h = (16. - inset) * s;
        for sign in [-1., 1.] {
            let dx = Vec2::X * (w - inset * s);
            let dy = Vec2::Y * h * sign;
            let bevel = dx + Vec2::X * 8. * s;
            c.push_quad(
                [-bevel, bevel, dx + dy, -dx + dy].map(|v| (center + v).to_array()),
                [UV; 4],
                [color; 4],
            );
        }
    }
    text(c, center, key, WHITE, s);
}

fn dodge(c: &mut ScreenCanvas, get: &impl Fn(&str) -> i32, t: f32, at: Vec2, s: f32) {
    let Some(&(when, jump)) = PAIRS
        .iter()
        .find(|(when, _)| (0. ..1.65).contains(&(when - t)))
    else {
        return;
    };
    let (action, key, timer) = if jump {
        ("JUMP", "SPACE", "heart.jump")
    } else {
        ("SLIDE", "C", "heart.slide")
    };
    let remaining = when - t;
    if get(timer) as f32 > remaining * 1000. {
        return;
    }
    let ready = remaining <= 0.85 && get("heart.jump") == 0 && get("heart.slide") == 0;
    let p = Vec2::new((at.x - 115. * s).max(110. * s), (at.y + 85. * s).min(681.));
    let obstacle = if jump { "SPIKES" } else { "LOW ARCH" };
    prompt(c, p, s, if ready { action } else { obstacle }, key, ready);
    let y = if jump { -1. } else { 1. };
    for sign in [-1., 1.] {
        let tip = p + Vec2::new(sign * (59. + 18. * remaining), y * 2.) * s;
        for x in [-8., 8.] {
            let a = tip + Vec2::new(x, -y * 7.) * s;
            super::line(c, a, tip, s * 6., INK);
            super::line(c, a, tip, s * 3., if ready { GOLD } else { WHITE });
        }
    }
}

fn focus(c: &mut ScreenCanvas, at: Vec2, travel: f32, time_left: f32, ready: bool, tint: Color) {
    let radius = 36. + 42. * (time_left / 1.5).clamp(0., 1.);
    for j in 0..24 {
        let ray = Vec2::from_angle(TAU * j as f32 / 24. + travel * 0.9);
        let p = at + ray * radius;
        if j % 4 == 0 {
            star(c, p, if ready { 12. } else { 7. }, tint);
        } else {
            super::line(
                c,
                p,
                p + ray.perp() * radius * 0.1,
                if ready { 3. } else { 1.5 },
                if ready { GOLD } else { tint },
            );
        }
    }
}

// Screen-space brush strokes with a continuous taper and a bright ridge.
// The UI atlas is opaque, so leave space between the strands for the scenery.
fn ribbon(c: &mut ScreenCanvas, point: impl Fn(f32) -> Vec2, width: f32, col: Color) {
    let mut mid = point(0.);
    let mut side = Vec2::ZERO;
    for i in 1..=24 {
        let u = i as f32 / 24.;
        let end = point(u);
        let next = (end - mid).normalize_or_zero().perp() * (PI * u).sin().max(0.) * width * 0.5;
        for sign in [-1., 1.] {
            let corners = [mid, end, end + next * sign, mid + side * sign];
            c.push_quad(
                corners.map(|v| v.to_array()),
                [UV; 4],
                [WHITE, WHITE, col, col],
            );
        }
        mid = end;
        side = next;
    }
}

fn star(c: &mut ScreenCanvas, p: Vec2, radius: f32, col: Color) {
    for d in [Vec2::Y, Vec2::X * 0.72] {
        let a = d * radius;
        let b = a.perp() * 0.18;
        c.push_quad(
            [p + a, p + b, p - a, p - b].map(|v| v.to_array()),
            [UV; 4],
            [col, WHITE, col, WHITE],
        );
    }
}

// Phase 0..1 grows a spell to its target. At 1 it stays connected until
// the caster releases it, then the tail follows the leading edge at 1..2.
fn stream(
    c: &mut ScreenCanvas,
    from: Vec2,
    to: Vec2,
    bend: f32,
    phase: f32,
    travel: f32,
    colors: [Color; 2],
) {
    let head = phase.min(1.);
    let tail = (phase - 1.).max(0.);
    if head <= tail {
        return;
    }
    let d = to - from;
    let across = d.normalize_or_zero().perp();
    let size = d.length().min(410.);
    let arc = |u: f32, strand: f32| {
        let envelope = (PI * u).sin();
        let braid = (u * TAU * 1.5 - travel * 5.).sin();
        from.lerp(to, u) + across * envelope * size * (bend + strand * braid * 0.087)
    };
    let power = (head - tail).sqrt();
    for (s, w, col) in [
        (-1., 4.5, colors[1]),
        (1., 5., colors[0]),
        (0., 11., colors[0]),
    ] {
        ribbon(c, |u| arc(tail + (head - tail) * u, s), w * power, col);
    }
    for j in 0..17 {
        let u = (travel * 0.75 + j as f32 * 0.618).fract();
        if !(tail..head).contains(&u) {
            continue;
        }
        let p = arc(u, (j as f32 * 4.).sin() * 1.6);
        star(c, p, (3. + (j % 5) as f32) * power, colors[j % 2]);
    }
    star(
        c,
        arc(head, 0.),
        power * (22. + 4. * (travel * 11.).sin()),
        colors[1],
    );
}

fn bloom(c: &mut ScreenCanvas, center: Vec2, age: f32, colors: [Color; 2]) {
    let life = 1. - age;
    // Sweep the petals outwards. Fine sparks outlive the central flare.
    for j in 0..32 {
        let d = Vec2::from_angle(j as f32 * 2.4 + age * 0.35);
        let r = (85. + (j % 7) as f32 * 18.) * age.sqrt();
        let tip = center + d * r + Vec2::Y * age * age * 32.;
        if j < 10 {
            let root = center + d * r * age;
            ribbon(
                c,
                |f| root.lerp(tip, f) + d.perp() * r * f * (1. - f) * life,
                10. * life,
                colors[j % 2],
            );
        }
        star(c, tip, life * (6. + (j % 4) as f32 * 4.), colors[j % 2]);
    }
    star(c, center, life * life * 82., GOLD);
}

// Project the portal wake from world coordinates. Near-plane clipping keeps
// particles from reflecting across the screen as a missed Echo passes the eye.
fn ascent(c: &mut ScreenCanvas, get: &impl Fn(&str) -> i32, vp: glam::Mat4) {
    let t = get("heart.ms") as f32 / 1000.;
    let project = |x, y, z| {
        let v = vp * glam::Vec4::new(x, y, z, 1.);
        (v.w > 0.7).then(|| Vec2::new(640. * (1. + v.x / v.w), 360. * (1. + v.y / v.w)))
    };
    let Some(center) = project(0., 22., -69.) else {
        return;
    };
    let radius = (project(6., 22., -69.).unwrap() - center).length();
    let frost = [0.06, 0.84, 1.];
    // The gems are baked into the balustrades. Stagger the light up the stairs.
    for i in 0..9 {
        let depth = i as f32 * 8.;
        for side in [-1., 1.] {
            let Some(p) = project(side * 5.26, depth * 0.25 + 2.08, -depth) else {
                continue;
            };
            if !(0. ..1280.).contains(&p.x) || !(0. ..720.).contains(&p.y) {
                continue;
            }
            let pulse = 0.5 + 0.5 * (4. * t - i as f32 * 0.7).sin();
            glint(c, p, 3. + pulse * 9., if i % 2 == 0 { GOLD } else { frost });
        }
    }
    // Row, arrival time and lane mask correspond to run::ROWS.
    for (row, at, lanes, col) in crate::scene_rendering::ASCENT_ECHOES {
        let age = (t - at + 2.) * 0.5;
        if !(-0.45..=1.).contains(&age) {
            continue;
        }
        if age < 0.25 {
            let f = (age + 0.45) / 0.7;
            for j in 0..42 {
                let a = j as f32 * TAU / 42. + t * 2.;
                let d = Vec2::from_angle(a);
                let k = if age < 0. {
                    (-age / 0.45).powi(2)
                } else {
                    age * 3.8
                };
                let p = center + d * radius * (0.08 + k * 0.84);
                super::line(
                    c,
                    p,
                    p + (d.perp() * 0.09 - d * 0.18) * radius,
                    1. + (1. - f) * 2.,
                    if j % 3 == 0 { WHITE } else { col },
                );
            }
        }
        if age < 0. {
            continue;
        }
        for lane in 0..3 {
            if lanes & (1 << lane) == 0 || get("heart.kills") & (1 << (row * 3 + lane)) != 0 {
                continue;
            }
            let point = |u: f32| {
                let f = 1. - u;
                let split = (u * 3.).min(1.);
                let z = at * 8. / 3. + (69. - at * 8. / 3.) * f.powi(3);
                project(
                    (lane as f32 - 1.) * 3.25 * split * (2. - split),
                    z * 0.25 + 1.06 + 3.69 * f * f + 0.16 * (10. * u).sin(),
                    -z,
                )
            };
            let Some(head) = point(age) else { continue };
            if head.x < -100. || head.x > 1380. || head.y > 760. {
                continue;
            }
            let r = (radius * 0.14 + age.powi(4) * 80.).min(96.);
            for strand in 0..3 {
                let strand_at = |u: f32| {
                    let q = (age - u * 0.22).max(0.);
                    let a = q * 13. + strand as f32 * TAU / 3.;
                    point(q).map(|p| p + Vec2::from_angle(a) * r * 0.68 * (1. - u))
                };
                for k in 0..14 {
                    let f = k as f32 / 14.;
                    if let (Some(a), Some(b)) = (strand_at(f), strand_at(f + 1. / 14.)) {
                        super::line(
                            c,
                            a,
                            b,
                            (1. - f) * (r * 0.077 + 1.3),
                            if strand == 0 { WHITE } else { col },
                        );
                    }
                }
            }
            for j in 0..16 {
                let d = Vec2::from_angle(t * 3. + j as f32 * 2.4);
                let p = head + d * r * (0.84 + 0.15 * (t * 7. + j as f32).sin());
                super::line(c, p, p + d.perp() * r * 0.16, 2., col);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Match the atlas and key color so the C in LOW ARCH is not a key press.
    fn has_text(c: &ScreenCanvas, label: &str) -> bool {
        let mut expected = ScreenCanvas::new([1280., 720.]);
        text(&mut expected, Vec2::ZERO, label, WHITE, 1.);
        c.vertices()
            .windows(expected.vertices().len())
            .any(|window| {
                window
                    .iter()
                    .zip(expected.vertices())
                    .all(|(a, b)| a.uv == b.uv && a.normal == b.normal)
            })
    }

    #[test]
    fn movement_key_only_appears_when_the_move_will_cover_the_crossing() {
        for (when, jump) in PAIRS {
            let (key, timer) = if jump {
                ("SPACE", "heart.jump")
            } else {
                ("C", "heart.slide")
            };
            for (lead, held, visible) in [(1.1, 0, false), (0.75, 0, true), (0.3, 500, false)] {
                let mut c = ScreenCanvas::new([1280., 720.]);
                dodge(
                    &mut c,
                    &|k| if k == timer { held } else { 0 },
                    when - lead,
                    Vec2::ZERO,
                    1.,
                );
                assert_eq!(has_text(&c, key), visible, "crossing {when}, lead {lead}");
            }
        }
    }

    #[test]
    fn every_handoff_follows_the_gameplay_window_and_consumes_the_click() {
        let vp = glam::Mat4::orthographic_rh(191., 209., 7., -3., -4., 4.);
        for (i, start) in BEATS.into_iter().enumerate() {
            for (offset, ready, success) in [
                (-500, false, 0),
                (100, true, 0),
                (290, false, 980),
                (650, false, 620),
            ] {
                // The last click immediately switches to the reunion shot.
                if success > 0 && i == BEATS.len() - 1 {
                    continue;
                }
                let ms = (start * 1000.) as i32 + offset;
                let mut c = ScreenCanvas::new([1280., 720.]);
                draw(
                    &mut c,
                    true,
                    |k| match k {
                        "heart.phase" => 3,
                        "heart.ms" | "heart.travel" => ms,
                        "heart.shader" => [2, 3, 4, 6, 7, 0][i],
                        "heart.done" => i as i32 + i32::from(success > 0),
                        "heart.beat" if ready => i as i32 + 1,
                        "heart.success" => success,
                        _ => 0,
                    },
                    vp,
                );
                assert_eq!(has_text(&c, "LMB"), ready, "handoff {i} at {ms}");
                assert!(
                    c.vertices()
                        .iter()
                        .all(|v| v.position.iter().all(|x| x.is_finite()))
                );
            }
        }
    }
}
