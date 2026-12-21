//! Screen-space gauges projected from the held object's animated cover.
mod atlas;
mod defense;
pub(crate) use atlas::travel_hit;
mod crossing;
mod inventory;
pub(crate) mod spells;
mod tutorial;
use engine_gameplay_catalog::project_gameplay::Progress;
use glam::{Mat4, Vec2, Vec4};
use renderer::{
    ui::ScreenCanvas,
    vulkan::{CameraUniform, RenderObject},
};
use runtime::SceneEditor;

type Color = [f32; 3];
const INK: Color = [0.009, 0.012, 0.027];
const WHITE: Color = [1., 0.95, 0.8];
const GOLD: Color = [1., 0.56, 0.12];
const RED: Color = [1., 0.045, 0.08];
const BLUE: Color = [0.035, 0.65, 1.];
const UV: [f32; 2] = [0.5 / 128., 0.5 / 64.];

fn line(c: &mut ScreenCanvas, a: Vec2, b: Vec2, width: f32, color: Color) {
    let d = (b - a).normalize_or_zero().perp() * width * 0.5;
    c.push_quad(
        [
            (a + d).to_array(),
            (b + d).to_array(),
            (b - d).to_array(),
            (a - d).to_array(),
        ],
        [UV; 4],
        [color; 4],
    );
}
fn cue(c: &mut ScreenCanvas, kind: i32, scale: f32, reject: bool) {
    let center = Vec2::new(640., 360.);
    let mut stroke = |a: Vec2, b: Vec2| {
        let (a, b) = (center + a * scale, center + b * scale);
        line(c, a, b, 4. * scale, INK);
        line(c, a, b, 2. * scale, if reject { RED } else { WHITE });
    };
    let v = Vec2::new;
    if reject {
        for i in 0..24 {
            if i % 6 < 4 {
                stroke(
                    Vec2::from_angle(i as f32 * 0.262) * 9.,
                    Vec2::from_angle((i + 1) as f32 * 0.262) * 9.,
                );
            }
        }
        return;
    }
    match kind {
        1 => {
            let p = [
                v(0., -9.),
                v(5., 0.),
                v(4., 5.),
                v(0., 7.),
                v(-4., 5.),
                v(-5., 0.),
                v(0., -9.),
            ];
            for pair in p.windows(2) {
                stroke(pair[0], pair[1])
            }
        }
        2 => {
            stroke(v(0., 1.), v(8., -8.));
            stroke(v(-2., 0.), v(-7., 7.));
            stroke(v(-7., 7.), v(0., 3.));
            stroke(v(-2., 0.), v(0., 3.));
        }
        3 => {
            for d in [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
                stroke(d * 4., d * 10.);
            }
        }
        4 => {
            for i in -2..=1 {
                let x = i as f32 * 3.;
                stroke(v(x, 2.), v(x, -7. + x.abs() * 0.6));
            }
            stroke(v(-8., 1.), v(-3., 7.));
            stroke(v(-3., 7.), v(2., 7.));
            stroke(v(2., 7.), v(4., 1.));
        }
        _ => {
            c.rect(
                [
                    640. - 2.5 * scale,
                    360. - 2.5 * scale,
                    5. * scale,
                    5. * scale,
                ],
                INK,
            );
            c.rect(
                [
                    640. - 1.5 * scale,
                    360. - 1.5 * scale,
                    3. * scale,
                    3. * scale,
                ],
                WHITE,
            );
        }
    }
}
pub(super) fn draw(
    editor: &SceneEditor,
    c: &mut ScreenCanvas,
    large: bool,
    sprint_toggle: bool,
    objects: &[RenderObject<'_>],
    camera: &CameraUniform,
    _aspect: f32,
) {
    let Some(progress) = editor.play_progress::<Progress>() else {
        return;
    };
    let get = |k: &str| progress.values().get(k).copied().unwrap_or(0);
    if get("mountain.intro") > 0 && get("mountain.active") == 1
        || get("forest.intro") > 0 && get("forest.active") == 1
    {
        tutorial::draw(c, 9, if large { 1.4 } else { 1. });
        return;
    }
    let bag = inventory::Bag::read(get);
    if get("fps.pose") == 8 && get("fps.page") == 2 {
        bag.spread(c, large);
    }
    if get("fps.pose") == 8 && get("forest.visited") == 1 {
        atlas::spread(c, large, get);
    }
    if matches!(get("fps.pose"), 7..=10 | 13) {
        return;
    }
    let scale = if large { 1.4 } else { 1. };
    defense::draw(c, large, get);
    let mountain = get("mountain.active") == 1;
    if mountain && get("mountain.solved") == 0 {
        crossing::draw(c, large, sprint_toggle, get);
    }
    let forest = get("forest.active") == 1;
    let guide = if forest { get("forest.guide") } else { 0 };
    let label = if get("chapter.end") == 1 || get("mountain.exit") == 1 {
        "CHAPTER COMPLETE   ESC MENU"
    } else if forest && get("forest.reject") > 0 {
        "THE BRANCHES DO NOT MATCH"
    } else if forest && get("forest.marked") > 0 {
        "TRAIL MARKED"
    } else if guide == 3 {
        if get("forest.root") > 0 {
            "FOREST RESTORED"
        } else {
            "FOLLOW THE LIGHTS AROUND THE TREE"
        }
    } else if guide == 2 && get("forest.tracings") != 7 {
        match get("forest.tracings") {
            0 => "MISSING TRACING   FIRST FORK",
            1 => "MISSING TRACING   SECOND FORK",
            _ => "MISSING TRACING   THIRD FORK",
        }
    } else if guide == 2 {
        match get("forest.held") {
            1 => "CARRYING TRIANGLE",
            2 => "CARRYING CIRCLE",
            3 => "CARRYING DIAMOND",
            _ => "RESTORE THE CARVING",
        }
    } else if forest && get("forest.lesson") > 0 {
        "Q   WOODCARVER'S ORIGINAL"
    } else if mountain && get("mountain.wheel_hint") > 0 && get("mountain.near") == 0 {
        "TERRA   MOVE THREE STONES TOGETHER"
    } else {
        ""
    };
    if !label.is_empty() {
        let y = if guide >= 2 { 672. } else if forest { 512. } else { 440. };
        if guide == 3 && get("forest.root") == 0 && get("chapter.end") == 0 {
            let top = y - 34. * scale;
            c.rect(
                [
                    640. - 110. * scale,
                    top - 16. * scale,
                    220. * scale,
                    32. * scale,
                ],
                INK,
            );
            inventory::text(c, Vec2::new(640., top), "HOLLOW MOUNTAINS", WHITE, scale);
        }
        let w = (label.len() as f32 * 12. + 24.) * scale;
        c.rect([640. - w * 0.5, y - 16. * scale, w, 32. * scale], INK);
        inventory::text(c, Vec2::new(640., y), label, GOLD, scale);
    }
    let prompt = if mountain {
        match get("hud.interact") {
            v @ 4..=6 => v + 6,
            _ if get("mountain.wheel_hint") > 0 && get("mountain.near") == 0 => 16,
            _ => 0,
        }
    } else if forest {
        match get("hud.interact") {
            1 => 6,
            2 => 7,
            3 => 8,
            action @ 4..=7 => action + 15,
            _ if guide == 2 && get("forest.defend") == 0 => 17,
            _ if guide == 2 && get("forest.compare") > 0 => 18,
            _ if guide == 1 && get("forest.defend") == 0 => 14,
            _ if get("forest.lesson") > 0 => 13,
            _ => 0,
        }
    } else {
        get("hud.movement")
    };
    tutorial::draw(c, prompt, scale);
    bag.prompt(c, scale);
    cue(
        c,
        if get("hud.interact") != 0 {
            4
        } else {
            get("hud.aim")
        },
        scale,
        get("hud.reject") > 0 || get("forest.reject") > 0,
    );
    let Some((transform, skin)) = objects.iter().find_map(|obj| {
        let skin = obj.skin_palette()?;
        (skin.len() == 35).then(|| {
            (
                Mat4::from_cols_array(&camera.view_projection)
                    * Mat4::from_cols_array(&obj.transform().model),
                skin,
            )
        })
    }) else {
        return;
    };
    let matrix = transform * Mat4::from_cols_array(&skin[31]);
    let project = |x: f32, y: f32| {
        let p = matrix * Vec4::new(0.6284 + x, 0.72985 + y, 0.116, 1.);
        Vec2::new((1. + p.x / p.w) * 640., (1. + p.y / p.w) * 360.)
    };
    let center = project(0., 0.);
    if !center.is_finite() || center.x < 0. || center.x > 640. || center.y < 300. || center.y > 720.
    {
        return;
    }
    let hp = get("player.hp").clamp(0, 100);
    let mana = get("player.mana").clamp(0, 100);
    bag.bottles(c, transform, skin, scale);
    if mana < 10 {
        let crystal =
            transform * Mat4::from_cols_array(&skin[26]) * Vec4::new(-0.626, 1.015, 0.060, 1.);
        if crystal.w > 0. {
            let at = Vec2::new(
                (1. + crystal.x / crystal.w) * 640.,
                (1. + crystal.y / crystal.w) * 360.,
            );
            let r = (0.009 / crystal.w * 640.).clamp(6., 18.);
            c.push_quad(
                [
                    at - Vec2::Y * r,
                    at + Vec2::X * r * 0.55,
                    at + Vec2::Y * r,
                    at - Vec2::X * r * 0.55,
                ]
                .map(|p| p.to_array()),
                [UV; 4],
                [[0.012, 0.05, 0.093]; 4],
            );
            let flash = get("hud.reject");
            if flash > 0 {
                for angle in [0.4, 2.3, 4.1, 5.6] {
                    let dir = Vec2::from_angle(angle);
                    let start = at + dir * (r + (14 - flash) as f32);
                    line(c, start, start + dir * 4., 1.5, BLUE);
                }
            }
        }
    }
    for (side, amount, color) in [(-1., hp, RED), (1., mana, BLUE)] {
        let pos = |i: i32, r: f32| {
            let theta = 0.12 + 2.90 * i as f32 / 100.;
            project(side * r * theta.sin(), r * theta.cos())
        };
        // Drain from the top. Cover the permanently colored bevel of the mesh too.
        for i in 0..100 {
            let tint = if i >= 100 - amount { color } else { INK };
            c.push_quad(
                [
                    pos(i, 0.049).to_array(),
                    pos(i + 1, 0.049).to_array(),
                    pos(i + 1, 0.032).to_array(),
                    pos(i, 0.032).to_array(),
                ],
                [UV; 4],
                [tint; 4],
            );
        }
        if amount < 100 {
            let anchor = center + Vec2::new(side * 31., -project(0., 0.051).distance(center) - 12.);
            c.rect([anchor.x - 19., anchor.y - 10., 38., 20.], INK);
            inventory::text(c, anchor, &amount.to_string(), color, 1.);
        }
    }
    let pulse = if hp < 25 && get("garden.tick") % 36 < 9 {
        1.26
    } else {
        1.
    };
    let h = project(-0.020, 0.);
    let m = project(0.020, 0.);
    let v = Vec2::new;
    for (x, y, w) in [
        (-4., -3., 3.),
        (1., -3., 3.),
        (-5., -1., 10.),
        (-4., 1., 8.),
        (-2., 3., 4.),
    ] {
        let p = h + v(x, y) * pulse * scale;
        c.rect([p.x, p.y, w * pulse * scale, 2. * scale * pulse], RED);
    }
    let mut prev = v(0., -6.);
    for next in [v(4., 0.), v(0., 6.), v(-4., 0.), v(0., -6.)] {
        line(c, m + prev * scale, m + next * scale, 2. * scale, BLUE);
        prev = next;
    }
    if get("player.invuln") > 30 {
        let mut prev = project(-0.036, 0.035);
        for next in [
            project(-0.029, 0.02),
            project(-0.039, 0.022),
            project(-0.032, 0.006),
        ] {
            line(c, prev, next, 2., GOLD);
            prev = next;
        }
    }
}
