use super::{Color, GOLD, INK, ScreenCanvas, UV, Vec2, WHITE, inventory::text};
use crate::scene_rendering::heart::{BEATS, PAIRS, ascent_score, runner, score, spell_phase};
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
            if get("heart.stumble") > 0 {
                label(112., "-15", [1., 0.23, 0.14]);
            } else if t < 5000 {
                label(94., "SHOOT THE FRAGMENTS OR SLIP PAST THEM", WHITE)
            }
            if t < 5000 {
                label(640., "A / D   CHANGE LANES      TAP LMB   IGNIS", GOLD);
            } else if let Some((msg, ink)) = link_cue(&get) {
                label(642., msg, ink);
            }
            stair_gap(c, t, get("heart.lane"), s);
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

fn aim(
    c: &mut ScreenCanvas,
    index: usize,
    offer: i32,
    ready: bool,
    repair: i32,
    s: f32,
) {
    let pos = Vec2::new(640., 108.);
    if repair > 0 {
        if repair <= score::REPAIR {
            outlined(c, pos, ["I ERASED HIS PRISM", "I PUT OUT HIS FLAME"][index], WHITE, s);
        }
        return;
    }
    let spell = ["LIFT THE PRISM", "SEND THE FLAME"][index];
    if offer != 1 {
        prompt(c, pos, s, spell, ["W","S"][index], true);
        if offer < 0 {
            outlined(c, Vec2::new(640., 145.), "TRY THE OTHER SPELL", GOLD, s);
        }
        return;
    }
    // The first lift passes the cue directly to the clamp in duet().
    if index == 0 { return; }
    outlined(c, pos, "FLAME SENT", GOLD, s);
    let labels = ["FILM", "FLAME"];
    for (col, label) in labels.into_iter().enumerate() {
        let side = 2 * col as i32 - 1;
        let ink = if side == score::BLOCK_SIDE[index] { LILAC } else { GOLD };
        let at = choice(side, s);
        for (pad, color) in [(0., ink), (2., INK)] {
            let w = (79. - pad) * s;
            let h = (22. - pad) * s;
            for sign in [-1., 1.] {
                let dx = Vec2::X * w;
                let dy = Vec2::Y * h * sign;
                let edge = dx + Vec2::X * 9. * s;
                c.push_quad(
                    [-edge, edge, dx + dy, -dx + dy].map(|v| (at + v).to_array()),
                    [UV; 4], [color; 4],
                );
            }
        }
        if ready {
            text(c, at - Vec2::X * 44. * s, ["LMB", "RMB"][col], WHITE, 1.24 * s);
            super::line(c, at + Vec2::new(-11., -10.) * s, at + Vec2::new(-11., 10.) * s, 2., ink);
        }
        let offset = if ready { 31. } else { 0. };
        text(c, at + Vec2::X * offset * s, label, WHITE, 1.15 * s);
    }
    if ready {
        outlined(c, Vec2::new(640., 650.), "ERASE", WHITE, s * 1.2);
    }
}

const LILAC: Color = [0.83, 0.59, 1.];

fn choice(side: i32, s: f32) -> Vec2 {
    Vec2::new(640. + side as f32 * 155. * s, 650.)
}

// Teach the first exchange with one action at a time. Let the player follow
// the gold prism up, then mark just the fractured clamp above it. The mouse
// key lights at the beginning of the real input buffer, even on a retry.
fn clamp_cue(c: &mut ScreenCanvas, lock: Vec2, s: f32, ms: i32, queued: bool) {
    let remaining = score::BEATS[0] - ms;
    let ready = remaining <= score::ERASE_BUFFER;
    let at = Vec2::new(lock.x, 633.);
    let tip = lock + Vec2::Y * 54.;
    let end = at - Vec2::Y * 58. * s;
    let tint = if ready { GOLD } else { LILAC };
    if end.y > tip.y {
        for (w, ink) in [(5., INK), (2., tint)] {
            super::line(c, tip, end, w, ink);
            for sign in [-1., 1.] {
                super::line(c, tip, tip + Vec2::new(10. * sign, 12.), w, ink);
            }
        }
        let lead = score::BEATS[0] - score::AIM_FROM[0] - score::ERASE_BUFFER;
        let progress = 1. - ((remaining - score::ERASE_BUFFER) as f32 / lead as f32).clamp(0., 1.);
        star(c, end.lerp(tip, progress), 8., tint);
    }
    if queued {
        outlined(c, at, "SPELL READY", GOLD, s);
    } else if ready {
        prompt(c, at, s, "ERASE THE CLAMP", "RMB", true);
    } else {
        // Preview the correct mouse button without offering a live
        // keycap before its press can be buffered.
        outlined(c, at, "RMB WHEN GOLD", LILAC, s);
        let start = score::BEATS[0] - score::AIM_FROM[0] - score::ERASE_BUFFER;
        let progress = 1. - ((remaining - score::ERASE_BUFFER) as f32 / start as f32).clamp(0., 1.);
        let edge = Vec2::X * 90. * s;
        let y = at + Vec2::Y * 20. * s;
        super::line(c, y - edge, y + edge, 6., INK);
        if progress > 0. {
            super::line(c, y - edge, y - edge + 2. * progress * edge, 4., LILAC);
        }
    }
    if ready && !queued {
        let span = (1. + remaining as f32 / score::WINDOW as f32).clamp(0., 1.);
        let width = 90. * s * span;
        let y = at + Vec2::Y * 20. * s;
        super::line(c, y - Vec2::X * width, y + Vec2::X * width, 4., GOLD);
    }
}

// Both choices remain on the second exchange. The spell arrives from the right.
fn flame_cues(c: &mut ScreenCanvas, spell: Vec2, lock: Vec2, s: f32, left: f32) {
    for side in [-1, 1] {
        let (target, color) = if side == score::BLOCK_SIDE[1] {
            (lock + Vec2::new(side as f32 * 43., 42.), LILAC)
        } else {
            (spell + Vec2::Y * 24., GOLD)
        };
        let end = choice(side, s) - Vec2::Y * 21. * s;
        if end.y > target.y {
            let knee = Vec2::new(end.x, (target.y + end.y) * 0.5);
            for (width, ink) in [(4., INK), (2., color)] {
                super::line(c, target, knee, width, ink);
                super::line(c, knee, end, width, ink);
            }
            star(c, target, 9., color);
        }
    }
    // A single contracting line measures only the timed erase, never the hand.
    let width = 48. * s * (left / 1.5).clamp(0., 1.);
    if width > 0. {
        let center = Vec2::new(640., 669.);
        super::line(c, center - Vec2::X * width, center + Vec2::X * width, 4., GOLD);
    }
}

fn duet(c: &mut ScreenCanvas, get: &impl Fn(&str) -> i32, s: f32, vp: glam::Mat4) {
    let t = get("heart.ms") as f32 * 0.001;
    let travel = get("heart.travel") as f32 * 0.001;
    let shader = get("heart.shader") as usize;
    let colors = SPELLS[shader];
    let project = |x, y, z| {
        let p = vp * glam::Vec4::new(x, y, z, 1.);
        Vec2::new((1. + p.x / p.w) * 640., (1. + p.y / p.w) * 360.)
    };
    let u = ((t - 42.) / 4.).clamp(0., 1.);
    let merge = u * u * (3. - 2. * u);
    let core = project(200., 2.75 - merge * 1.4, 0.);
    let mut palms = [Vec2::ZERO; 2];
    for (i, stance) in [get("heart.lower"), get("heart.upper")]
        .into_iter()
        .enumerate()
    {
        let [x, y, z] = runner(t, travel, i == 1);
        let x = x + crate::scene_rendering::heart::join_offset(
            t,
            get("heart.done"),
            get("heart.success"),
            i == 1,
        );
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
    if t < 1.35 {
        outlined(c, Vec2::new(640., 642.), "SPACE   JUMP     C   SLIDE", WHITE, s);
    }
    let [lower, upper] = palms;
    let done = get("heart.done") as usize;
    let success = get("heart.success");
    let phase = spell_phase(t, travel);
    let cast = get("heart.cast") as f32 / 350.;
    let until = BEATS.get(done).copied().unwrap_or(f32::INFINITY) - t;
    let ready = get("heart.beat") > 0;
    let repair = get("heart.repair");
    if done == 3 {
        // Only contact lights the joined hands. There is no final projectile.
        if success > 0 && success <= 750 {
            bloom(c, core, 1. - success as f32 / 750., colors);
        }
    } else if success > 0 {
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
            // The dark binding breaks outward on impact. Pull the prism
            // into its seat along the released stroke.
            if done == 1 {
                let [x, y, z] = score::prism(get("heart.ms"), 1., 0.);
                stream(c, project(x, y, z), core, 0.15, 2. * burst, travel, colors);
            }
            release(c, core, burst * 1.8, 144., LILAC);
            bloom(c, core, burst, colors);
        }
    } else if done == 2 && until <= 1.75 {
        // The invitation has no countdown. Leave the empty hands in view.
        if get("heart.offer") != 1 {
            prompt(c, Vec2::new(640., 100.), s, "OFFER YOUR HAND", "W", true);
        } else if ready {
            prompt(c, Vec2::new(640., 647.), s, "TAKE HIS HAND", "LMB", true);
        }
    } else if done < 2 && get("heart.ms") >= score::AIM_FROM[done] {
        let offer = get("heart.offer");
        let side = get("heart.aim");
        let [x, y, z] = runner(t, travel, true);
        let charged = score::charge(offer == 1 || cast > 0., get("heart.invoke"));
        let [x, y, z] = if done == 0 {
            score::prism(get("heart.ms"), charged, 0.)
        } else {
            score::flame(get("heart.ms"), charged, false, [x + 0.65, y + 1.44, z])
        };
        let spell = project(x, y, z);
        let target = if side == -score::BLOCK_SIDE[done] { spell } else { core };
        let charge = (1. - until).clamp(0., 1.);
        if repair > score::REPAIR {
            stream(c, lower, spell, -0.22, 1. - cast, travel, [VIOLET, INK]);
        } else if repair > 0 {
            // Ink strikes the wrong shape. The upper magician rewrites it
            // with his own color while the two paths keep moving.
            let age = (score::REPAIR - repair) as f32 * 0.001;
            release(c, spell, age / 0.48, 94., VIOLET);
            stream(c, upper, spell, 0.26, age * 2., travel, colors);
            release(c, spell, (age - 0.52) / 0.48, 68., colors[0]);
        } else {
            if offer == 1 {
                stream(c, upper, spell, 0.26, charged, travel, colors);
                star(c, spell, 19. + 3. * (travel * 7.).cos(), GOLD);
            }
            star(c, lower, 12. + charge * 14., VIOLET);
            if offer == 1 {
                if done == 0 {
                    clamp_cue(c, core, s, get("heart.ms"), get("heart.prepared") != 0);
                } else if charged > 0.94 {
                    flame_cues(c, spell, core, s, if ready { until + 1.5 } else { 0. });
                }
            }
            if ready && offer == 1 {
                focus(c, target, travel, until + 1.5, true, LILAC);
            }
        }
        aim(c, done, offer, ready, repair, s);
    } else if shader != 0 {
        let [x, _, z] = runner(t, travel, false);
        let deck = project(x + 3.4, 0.2, z);
        if (7.4..9.7).contains(&t) {
            stream(
                c,
                upper,
                deck,
                0.15,
                ((t - 7.4) / 1.2).min(1.),
                travel,
                colors,
            );
            release(c, deck, (t - 9.) / 0.7, 80., colors[0]);
        } else if (14.3..15.25).contains(&t) {
            stream(c, upper, core, 0.26, t - 14.3, travel, colors);
        } else if (19. ..21.6).contains(&t) && get("heart.bridge") > 0 {
            stream(
                c,
                core,
                deck,
                0.21,
                ((t - 19.) / 1.2).min(1.),
                travel,
                colors,
            );
            release(c, deck, (t - 20.8) / 0.8, 96., colors[0]);
        } else if (35.78..37.2).contains(&t) && done == 2 {
            stream(c, core, lower, 0.16, (t - 35.78) / 1.42, travel, colors);
        }
        star(c, upper, 10. + 13. * (phase * PI).sin(), colors[0]);
    }
    if cast > 0. && success == 0 && repair == 0 {
        // An early click only shakes loose a few grains.
        for j in 0..9 {
            let d = Vec2::from_angle(j as f32 * 2.4);
            let p = lower + d * (1. - cast) * 44.;
            super::line(c, p, p + d * 8. * cast, 4. * cast, INK);
        }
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
    if key == "W" {
        // At smaller scales the atlas W looked like a U.
        let points = [(-11., -9.), (-6., 9.), (0., -3.), (6., 9.), (11., -9.)]
            .map(|(x, y)| center + Vec2::new(x, y) * s);
        for pair in points.windows(2) {
            super::line(c, pair[0], pair[1], 3.8 * s, WHITE);
        }
    } else {
        text(c, center, key, WHITE, 1.17 * s);
    }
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
    let ready = remaining <= 0.81 && get("heart.jump") == 0 && get("heart.slide") == 0;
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
    let radius = 30. + 21. * (time_left / 1.5).clamp(0., 1.);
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

// The camera loses the hole below its bottom edge before contact. Keep a
// three-lane echo of the steps until the trailing lip passes the runner.
// The gap spans two half-second treads on either side of the contact point.
fn gap_at(ms: i32) -> Option<(usize, i32)> {
    ascent_score::ROWS.iter().find_map(|&(at, lanes)| {
        let left = at - ms;
        if !(-850..=2000).contains(&left) {
            return None;
        }
        lanes.find('X').map(|lane| (lane, left))
    })
}

fn stair_gap(c: &mut ScreenCanvas, ms: i32, lane: i32, s: f32) {
    let Some((hole, left)) = gap_at(ms) else { return };
    let clear = left <= -500;
    let danger = hole == lane as usize && left > 0;
    let warning = [1., 0.26, 0.24];
    let mint = [0.32, 1., 0.76];
    let pos = Vec2::new(640., 641.);
    let msg = if clear { "CLEAR" }
        else if danger { "A / D   DODGE" }
        else { ["LEFT GAP", "CENTER GAP", "RIGHT GAP"][hole] };
    outlined(c, pos + Vec2::Y * 29. * s, msg,
        if clear { mint } else if danger { warning } else { WHITE }, s);
    for i in 0..3 {
        let mid = pos + Vec2::X * (i as f32 - 1.) * 62. * s;
        let missing = i == hole && !clear;
        let dx = Vec2::X * 25. * s;
        super::line(c, mid - dx, mid + dx, 15. * s, INK);
        super::line(c, mid - dx, mid + dx, 6. * s,
            if clear { mint } else if missing { warning } else { WHITE });
        if missing {
            for sign in [-1., 1.] {
                let d = Vec2::new(9. * sign, 11.) * s;
                super::line(c, mid - d, mid + d, 7. * s, INK);
                super::line(c, mid - d, mid + d, 3. * s, warning);
            }
        }
        if lane == i as i32 {
            glint(c, mid - Vec2::Y * 19. * s, 12. * s, GOLD);
        }
    }
}

// Use the same row, aim and kill bits as the shot. Never advertise a
// double hit after one side has fallen or when aiming down an empty lane.
fn link_cue(get: &impl Fn(&str) -> i32) -> Option<(&'static str, Color)> {
    if get("heart.link") != 0 {
        return Some(("LINK BROKEN", GOLD));
    }
    let ms = get("heart.ms");
    let (row, _, lanes, _) = crate::scene_rendering::ASCENT_ECHOES.into_iter()
        .find(|(row, _, lanes, _)| lanes.count_ones() == 2
            && (1..=2000).contains(&(ascent_score::ROWS[*row].0 - ms)))?;
    let live = lanes & !(get("heart.kills") >> (3 * row));
    if live == 0 { return None; }
    let aimed = live & (1 << get("heart.lane")) != 0;
    let remaining = ascent_score::ROWS[row].0 - ms;
    if live.count_ones() == 2 && ascent_score::linked(remaining) {
        if !aimed { return Some(("LINKED   LANE CLEAR", WHITE)); }
        if get("heart.cool") == 0 { return Some(("TAP LMB   BREAK BOTH", GOLD)); }
    }
    if aimed && live.count_ones() == 1 && get("heart.cool") == 0 {
        return Some(("TAP LMB   ONE LEFT", WHITE));
    }
    (row == 5 && live == lanes && remaining > 920)
        .then_some(("TAP LMB WHEN THE SPELLS LINK", WHITE))
}

// Convey the pull at the glass only. Depth-tested spells and lane marks
// belong to the stair renderer, leaving the caster silhouettes unobstructed.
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
    for (_, at, _, color) in crate::scene_rendering::ASCENT_ECHOES {
        let until = at - t - 2.;
        if !(0.0..0.72).contains(&until) {
            continue;
        }
        let u = until / 0.72;
        let orbit = radius * (0.19 + 0.71 * u);
        for j in 0..7 {
            let axis = Vec2::from_angle(j as f32*TAU/7. - t*0.095);
            let area = (PI*u).sin() * (0.031*radius).clamp(1.,7.);
            glint(c, center + axis*orbit, area, color);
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
    fn first_exchange_teaches_one_action_at_a_time_and_accepts_the_buffer() {
        let vp = glam::Mat4::orthographic_rh(191., 209., 7., -3., -4., 4.);
        let open = score::BEATS[0] - score::ERASE_BUFFER;
        for (ms, offer, prepared, repair, lift, mouse) in [
            (14000, 0, 0, 0, true, false),
            (15700, -1, 0, 0, true, false),
            (open - 1, 1, 0, 0, false, false),
            (open, 1, 0, 0, false, true),
            (open + 90, 1, -1, 0, false, false),
            (17010, 0, 0, 0, true, false),
            (14560, 0, 0, 940, false, false),
            (16600, 0, 0, 0, true, false),
        ] {
            let mut c = ScreenCanvas::new([1280., 720.]);
            draw(&mut c, false, |k| match k {
                "heart.phase" | "heart.shader" => 3,
                "heart.ms" | "heart.travel" => ms,
                "heart.offer" => offer,
                "heart.prepared" => prepared,
                "heart.repair" => repair,
                _ => 0,
            }, vp);
            assert_eq!(has_text(&c, "LIFT THE PRISM"), lift);
            assert_eq!(has_text(&c, "RMB"), mouse);
            assert_eq!(has_text(&c, "ERASE THE CLAMP"), mouse);
            assert_eq!(has_text(&c, "I ERASED HIS PRISM"), repair > 0);
            assert!(!has_text(&c, "LMB"));
        }
    }

    #[test]
    fn the_flame_still_offers_two_choices_and_explains_a_loss() {
        let mut c = ScreenCanvas::new([1280., 720.]);
        aim(&mut c, 1, 1, false, 0, 1.);
        assert!(has_text(&c, "FLAME"));
        assert!(has_text(&c, "FILM"));
        assert!(!has_text(&c, "LMB"));
        let mut c = ScreenCanvas::new([1280., 720.]);
        aim(&mut c, 1, 1, true, 0, 1.);
        assert!(has_text(&c, "ERASE"));
        assert!(has_text(&c, "LMB"));
        assert!(has_text(&c, "RMB"));
        let mut c = ScreenCanvas::new([1280., 720.]);
        aim(&mut c, 1, 1, false, 700, 1.);
        assert!(has_text(&c, "I PUT OUT HIS FLAME"));
        assert!(!has_text(&c, "LMB"));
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
                let ms = (start * 1000.) as i32 + offset;
                let mut c = ScreenCanvas::new([1280., 720.]);
                draw(
                    &mut c,
                    true,
                    |k| match k {
                        "heart.phase" => 3,
                        "heart.ms" | "heart.travel" => ms,
                        "heart.shader" => [3, 7, 0][i],
                        "heart.done" => i as i32 + i32::from(success > 0),
                        "heart.offer" => 1,
                        "heart.beat" if ready => i as i32 + 1,
                        "heart.success" => success,
                        _ => 0,
                    },
                    vp,
                );
                assert_eq!(has_text(&c, "LMB"), ready && i != 0, "handoff {i} at {ms}");
                assert_eq!(has_text(&c, "RMB"), ready && i != 2, "handoff {i} at {ms}");
                if i == 0 {
                    assert_eq!(has_text(&c, "ERASE THE CLAMP"), ready);
                }
                if i == 2 {
                    assert_eq!(has_text(&c, "TAKE HIS HAND"), ready);
                }
                assert!(
                    c.vertices()
                        .iter()
                        .all(|v| v.position.iter().all(|x| x.is_finite()))
                );
            }
        }
    }
}
