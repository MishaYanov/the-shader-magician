//! Screen-space gauges projected from the held object's animated cover.
mod atlas;
mod chapel;
mod city;
mod lake;
mod epilogue;
mod heart;
mod defense;
mod forest;
pub(crate) use atlas::travel_hit;
mod crossing;
mod inventory;
mod marginalia;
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
    if (6..=9).contains(&get("heart.phase")) || (get("journey.complete")==1 && get("fps.pose")==8 && get("fps.page")==5) {
        epilogue::draw(c,large,get);
        return;
    }
    if get("heart.active")==1 && get("fps.pose")!=8 {
        heart::draw(c,large,get,Mat4::from_cols_array(&camera.view_projection));
        return;
    }
    if get("lake.intro") > 0 && get("lake.active") == 1
        || get("chapel.intro") > 0 && get("chapel.active") == 1
        || get("mountain.intro") > 0 && get("mountain.active") == 1
        || get("forest.intro") > 0 && get("forest.active") == 1
    {
        tutorial::draw(c, 9, if large { 1.4 } else { 1. });
        return;
    }
    if get("fps.pose") == 8 && get("fps.page") == 0 {
        marginalia::draw(c,large,get);
    }
    let bag = inventory::Bag::read(get);
    if get("fps.pose") == 8 && get("fps.page") == 2 {
        bag.spread(c, large);
    }
    if get("fps.pose") == 8 && (get("forest.visited") == 1 || get("journey.complete") == 1 || get("heart.active") == 1) {
        atlas::spread(c, large, get);
    } else if get("fps.pose") == 8 {
        marginalia::valley::spread(c, large, get);
    }
    if matches!(get("fps.pose"), 7..=10 | 13) {
        return;
    }
    let scale = if large { 1.4 } else { 1. };
    if get("city.active") == 1 {
        city::draw(c, scale, get, Mat4::from_cols_array(&camera.view_projection));
        return;
    }
    if get("caverns.active") == 1 {
        let msg = match get("cav.offer") {
            1 => "[F]  TAKE VELORA",
            2 => "[F]  LAST GRAIN",
            _ if get("cav.restore") > 0 => "TRANSLUCENCY RESTORED",
            _ if get("caverns.solved") == 1 && get("cav.x") > 295000
                && get("chapter.end") == 0 => "D   TO MIRROR LAKE",
            _ if get("caverns.solved") == 1 && get("cav.x") > 295000 => "Q   GRIMOIRE     A   ATLAS",
            _ if get("velora.unlocked") == 0 => "A  D   MOVE",
            _ if get("cav.x") < 8500 => "HOLD SHIFT THROUGH THE BLUE WALL",
            _ if get("cav.x") < 14000 => "RELEASE SHIFT   WALK ON BLUE",
            _ if get("cav.x") < 17500 => "WALK THROUGH THE PURPLE WALL",
            _ if get("cav.x") < 20500 => "HOLD SHIFT ON PURPLE     Q   GRIMOIRE",
            _ if get("cav.x") < 26000 && get("cav.phase") == 0 && get("caverns.solved") == 0 => "CROSS THE RED LINE TO WAKE THE GIANT",
            _ if (56000..62500).contains(&get("cav.x")) => "SPACE   JUMP OVER GOLD",
            _ if get("cav.y") < -2200 && get("cav.x") < 278000 => "SPACE   JUMP",
            _ => return,
        };
        let w = (msg.len() as f32 * 12. + 40.) * scale;
        c.rect([640. - w * 0.5, 638. - 22. * scale, w, 44. * scale], INK);
        inventory::text(c, Vec2::new(640., 638.), msg, WHITE, scale);
        return;
    }
    let lake = get("lake.active") == 1;
    let chime = if lake {
        lake::draw(c, scale, get, Mat4::from_cols_array(&camera.view_projection))
    } else {
        ""
    };
    let mirror = lake && get("specula.equipped") == 1;
    if get("lumina_unlocked") == 1 && get("lumina.equipped") == 1 {
        chapel::draw(c, scale, get);
    } else if !mirror {
        defense::draw(c, large, get);
    }
    let mountain = get("mountain.active") == 1;
    if mountain && get("mountain.solved") == 0 {
        crossing::draw(c, large, sprint_toggle, get);
    }
    let forest = get("forest.active") == 1;
    let guide = if forest { get("forest.guide") } else { 0 };
    if forest {
        forest::imprint(c, scale, get);
    }
    let label = if get("chapter.end") == 1 || get("mountain.exit") == 1 {
        "CHAPTER COMPLETE   ESC MENU"
    } else if lake && get("lake.flash") > 0 && get("lake.bells") > 0 {
        match get("lake.bells") {
            1 => "FIRST BELL",
            2 => "SECOND BELL",
            _ => "REFLECTIONS RESTORED",
        }
    } else if mirror && get("lake.mirror") == 1 && get("lake.aim") >= 2 {
        match get("lake.aim") {
            2 => "STONE BLOCKS THE LIGHT",
            3 => "CHANGE YOUR POSITION",
            _ => "",
        }
    } else if !chime.is_empty() {
        chime
    } else if forest && get("forest.memory") > 0 {
        if get("horse.dead") == 1 { "TWO NOTES. ONLY THE WOOD ANSWERS." } else { "TWO NOTES. FAR OFF, A HORSE ANSWERS." }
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
    } else if forest && guide != 0 {
        forest::guidance(guide, get)
    } else if forest && get("forest.lesson") > 0 {
        "Q   WOODCARVER'S ORIGINAL"
    } else if mountain && get("mountain.wheel_hint") > 0 && get("mountain.near") == 0 {
        "TERRA   MOVE THREE STONES TOGETHER"
    } else {
        ""
    };
    if !label.is_empty() {
        let y = if lake {
            647.
        } else if matches!(guide, 2..=4) {
            672.
        } else if forest {
            512.
        } else {
            440.
        };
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
        // Keep the lower socket and the fork below the root in sight.
        let carving = matches!(guide, 2 | 4) || (guide == 3 && get("forest.root") > 0);
        let x = if carving { 302_f32.max(24. + w * 0.5) } else { 640. };
        c.rect([x - w * 0.5, y - 16. * scale, w, 32. * scale], INK);
        inventory::text(c, Vec2::new(x, y), label, GOLD, scale);
    }
    let prompt = if lake {
        match get("lake.offer") {
            1 if crate::scene_rendering::lake::page_visible(Mat4::from_cols_array(&camera.view_projection)) => 28,
            2 => 29,
            _ if get("lake.solved") == 1 || get("specula_unlocked") != 1 => 0,
            _ if !mirror => 30,
            _ if get("lake.bells") == 0 && get("lake.mirror") == 0 => 31,
            _ => 0,
        }
    } else if get("chapel.active") == 1 {
        match get("chapel.offer") {
            1 => 23,
            2 => 24,
            _ if get("chapel.solved") == 1 && get("chapel.atlas_hint") > 0 => 27,
            _ if get("lumina_unlocked") == 1 && get("lumina.equipped") == 0 => 26,
            _ if get("chapel.aim") == 1 => 25,
            _ => 0,
        }
    } else if mountain {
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
            8 => 32,
            _ if guide == 2 && get("forest.tracings") != 7 => 0,
            _ if guide == 2 && get("forest.defend") == 0 => 17,
            _ if guide == 2 && get("forest.compare") > 0 => 18,
            _ if guide == 1 && get("forest.defend") == 0 => 14,
            _ if get("forest.lesson") > 0 => 13,
            _ => 0,
        }
    } else {
        get("hud.movement")
    };
    // Keep the tutorial available after a fight. Never cover the charge
    // with a reading prompt or hide an actionable pickup or armor control.
    let threat = match prompt {
        5 => get("deer.ai.mode"),
        14 => get("horse.ai.mode"),
        _ => 0,
    };
    if !matches!(threat, 3..=6 | 9) {
        tutorial::draw(c, prompt, scale);
    }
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
