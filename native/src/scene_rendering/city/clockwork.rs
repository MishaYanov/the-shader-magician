//! Pose the independent shells selected by tools/city_clockwork.py.
//! A render never changes the casting target or collision root.
use super::ease;
use glam::{Mat4, Vec3, Vec4};
use renderer::vulkan::{RenderObject, SurfaceControls};
use runtime::{EntityKey, scene::Scene};
use std::{
    collections::{BTreeMap, HashMap},
    f32::consts::{PI, TAU},
};
#[allow(dead_code)]
#[path = "../../../../gameplay/areas/eternal-city/city_rules.rs"]
mod rules;

type Values = BTreeMap<String, i32>;
fn read(v: &Values, key: &str) -> i32 {
    v.get(key).copied().unwrap_or_default()
}
fn pivot(at: Vec3, rotation: Mat4) -> Mat4 {
    Mat4::from_translation(at) * rotation * Mat4::from_translation(-at)
}

// Step along the same collision lane as the bull. A sign on the other
// side of the dry fountain cannot draw red chevrons through the bowl.
pub(in crate::scene_rendering) fn rush_distance(
    start: [f32; 2],
    goal: [f32; 2],
    cover: i32,
) -> f32 {
    let len = rules::dist(start, goal);
    if len < 0.001 {
        return 0.;
    }
    let mut last = start;
    let mut traveled = 0.;
    for i in 1..=(len / 0.15).ceil() as i32 {
        let step = (0.15 * i as f32).min(len);
        let next = rules::mix(start, goal, step / len);
        if !rules::bull_lane(last, next, 0.65, cover) {
            break;
        }
        last = next;
        traveled = step;
    }
    traveled
}

// During stance the toe travels back exactly as far as the body moves
// forward. Diagonal feet take turns in the walk, paired forefeet lead a rush.
fn foot(distance: f32, leg: usize, rushing: bool) -> Vec3 {
    let (stride, contact, phases, height) = if rushing {
        (4., 0.33, [0., 0.14, 0.54, 0.67], 0.39)
    } else {
        (2., 0.59, [0., 0.5, 0.69, 0.19], 0.26)
    };
    let u = (distance / stride + phases[leg]).rem_euclid(1.);
    let reach = stride * contact;
    if u < contact {
        return Vec3::X * (0.5 * reach - stride * u);
    }
    let swing = (u - contact) / (1. - contact);
    Vec3::new((ease(swing) - 0.5) * reach, height * (PI * swing).sin(), 0.)
}

fn bull(v: &Values, reduced: bool) -> [Mat4; 11] {
    let get = |k| read(v, k) as f32;
    let mode = read(v, "city.bull");
    let distance = get("city.gait") * 0.001;
    let delay = get("city.delay");
    let yaw = get("city.turn") * 0.001;
    let aim = -get("city.dirz").atan2(get("city.dirx"));
    let lead = (aim - yaw)
        .sin()
        .atan2((aim - yaw).cos())
        .clamp(-0.57, 0.57);
    let wind = (90. - delay).clamp(0., 90.);
    let recovery = if read(v, "city.bellows") > 0 {
        rules::BELLOWS
    } else {
        rules::RECOVERY
    } as f32;
    let skid = if read(v, "city.snare") > 0 {
        36. - get("city.snare")
    } else {
        (recovery - delay).max(0.)
    };
    let charge = mode == 2;
    let chasing = mode == 0 && read(v, "city.search") > 0;
    let stride = TAU * distance / if charge || chasing { 4. } else { 2. };
    let cycle = if reduced { 0. } else { 1. };
    let (load, rock, lift, toss, surge) = match mode {
        1 => {
            let stamp = (wind * PI / 15.).sin() * (1. - ease((wind - 48.) / 12.)) * cycle;
            let brace = ease(wind / 48.);
            let lunge = ease((wind - 79.) / 11.);
            (
                brace,
                0.105 * stamp,
                -0.18 * brace,
                0.17 * stamp,
                -0.33 * brace + 0.49 * lunge,
            )
        }
        3 => {
            let brake = 1. - ease(skid / 32.);
            let recoil = (skid * 0.22).sin() * brake * cycle;
            let breathe = 1. - ease((skid - 0.38 * recovery) / (0.62 * recovery));
            (
                0.4 * breathe,
                0.17 * recoil,
                -0.12 * breathe,
                0.39 * recoil + 0.11 * (0.09 * skid).sin() * breathe * cycle,
                0.34 * recoil,
            )
        }
        2 => (
            0.53,
            0.13 * stride.sin() * cycle,
            (0.09 + 0.14 * stride.sin()) * cycle,
            0.11 * stride.cos() * cycle,
            0.13,
        ),
        _ if chasing => (
            0.31,
            0.11 * stride.sin() * cycle,
            (0.04 + 0.094 * (2. * stride).cos()) * cycle,
            0.09 * stride.sin() * cycle,
            0.09,
        ),
        _ => (
            0.,
            0.105 * stride.sin() * cycle,
            0.052 * (2. * stride).cos() * cycle,
            0.071 * stride.sin() * cycle,
            0.,
        ),
    };
    let mut pose = [Mat4::IDENTITY; 11];
    let hips = Vec3::new(-0.67, 1.22, 0.);
    pose[0] = Mat4::from_translation(Vec3::new(surge * 0.6, lift * 0.6, rock * 0.37))
        * pivot(
            hips,
            Mat4::from_rotation_x(rock * 0.42)
                * Mat4::from_rotation_z(if charge { -0.083 } else { 0. }),
        );
    pose[1] = Mat4::from_translation(Vec3::new(surge, lift, rock))
        * pivot(
            Vec3::new(0.36, 1.38, 0.),
            Mat4::from_rotation_y(lead * 0.41)
                * Mat4::from_rotation_x(rock)
                * Mat4::from_rotation_z(-0.14 * load),
        );
    // The skull, brass roots and porcelain tips share a neck hinge. Look
    // toward a new iron sign before the shoulders finish their turn.
    pose[2] = Mat4::from_translation(Vec3::new(surge, lift, rock * 1.37))
        * pivot(
            Vec3::new(1.16, 1.35, 0.),
            Mat4::from_rotation_y(lead + 0.73 * toss) * Mat4::from_rotation_z(-0.34 * load + toss),
        );
    for leg in 0..4 {
        let step = match mode {
            1 if read(v, "city.paw") > 0 => foot(distance, leg, false),
            3 if read(v, "city.paw") < 0 => foot(-distance, leg, false),
            1 => {
                let u = ((wind - if leg == 0 { 8. } else { 35. }) / 23.).clamp(0., 1.);
                let paw = if leg < 2 { (PI * u).sin() * cycle } else { 0. };
                foot(distance, leg, false) * (1. - ease(wind / 10.))
                    + Vec3::new(paw * 0.49 * (TAU * u).sin(), 0.37 * paw, 0.)
            }
            3 => {
                let dig = if leg < 2 { 0.38 } else { -0.26 };
                Vec3::X * dig * (1. - ease((skid - 17.) / 26.))
            }
            _ => foot(distance, leg, charge || chasing),
        };
        // Keep the elbow inside its shoulder shell while the pastern
        // follows the hoof, including the two warning stamps.
        let shift = Vec3::new(surge, lift, rock) * if leg < 2 { 1. } else { 0.46 };
        let offset = (shift - step) / 1.12;
        pose[3 + leg] = Mat4::from_cols(
            Vec4::X,
            Vec4::Y + offset.extend(0.),
            Vec4::Z,
            (step - offset * 0.28).extend(1.),
        );
        pose[7 + leg] = Mat4::from_translation(step);
    }
    pose
}

fn lid(v: &Values, id: i32, reduced: bool) -> f32 {
    let old = read(v, "city.old");
    let new = read(v, "city.new");
    let done = read(v, "city.solved") != 0;
    let change = if reduced {
        1.
    } else {
        ease((45 - read(v, "city.change")) as f32 / 26.)
    };
    if done {
        let before = if old == id {
            1.61
        } else if read(v, "city.evicted") == id {
            0.92
        } else {
            0.
        };
        return before + (1.61 - before) * change;
    }
    if new == id {
        return 1.61 * change;
    }
    if old == id {
        return 1.61 - 0.69 * change;
    }
    if read(v, "city.evicted") == id && change < 1. {
        return 0.92 * (1. - change);
    }
    let fail = read(v, "city.fail");
    if (53..=108).contains(&fail)
        && rules::sources(read(v, "city.rejected")).is_some_and(|deps| deps.contains(&id))
    {
        let t = (108 - fail) as f32 / 56.;
        return if reduced {
            0.22
        } else {
            (t * PI * 4.).sin().abs() * (1. - t) * 0.58
        };
    }
    0.
}

fn sign(v: &Values, reduced: bool) -> (Mat4, Mat4) {
    let ring = read(v, "city.ring") as f32;
    let vibration = if reduced {
        0.
    } else {
        (0.34 * (45. - ring)).sin() * ring / 45.
    };
    let rest = read(v, "city.bellows") as f32;
    let impact = rules::BELLOWS as f32 - rest;
    let d = ((read(v, "city.bx") - 9000) as f32).hypot((read(v, "city.bz") + 120) as f32) * 0.001;
    let fold = if rest > 0. {
        ease(rest / 48.)
    } else if read(v, "city.redirect") != 0 && read(v, "city.bull") == 2 {
        ease((5.4 - d) / 3.1)
    } else {
        0.
    };
    let plate = pivot(
        Vec3::new(0., 1.36, -0.76),
        Mat4::from_rotation_x(fold * 1.48 + vibration * 0.54)
            * Mat4::from_rotation_z(0.36 * vibration),
    );
    let squeeze = if reduced {
        0.48 * fold
    } else {
        (ease(impact / 7.) * (1. - ease((impact - 18.) / 62.)) * 0.69).clamp(0., 0.85)
    };
    let bags = pivot(
        Vec3::new(2.75, 0.1, 0.),
        Mat4::from_scale(Vec3::new(1. - squeeze, 1. + squeeze * 0.43, 1.)),
    );
    (plate, bags)
}

// Keep the existing modeled streets and their textures. Only actual heat
// has a gold halo before the tower lights. A cool, brighter stone floor
// separates the walking lanes from the darker roofs and stalls.
#[derive(Clone, Copy)]
struct Finish {
    tint: [f32; 3],
    saturation: f32,
    light: f32,
}

const COPPER: Finish = Finish {
    tint: [0.64, 0.78, 0.93],
    saturation: 0.61,
    light: 0.036,
};
const ROOFS: Finish = Finish {
    tint: [0.48, 0.59, 0.77],
    saturation: 0.62,
    light: 0.06,
};
const STONE: Finish = Finish {
    tint: [1.13, 1.28, 1.42],
    saturation: 0.82,
    light: 0.04,
};

fn finish(name: &str, i: usize, v: &Values) -> Option<Finish> {
    match name {
        // The first primitive holds paving. The rest include the bright
        // studs by the curb and the rails used by the ignition pulse.
        "district-0.glb" if i == 0 => Some(STONE),
        "district-10.glb" => Some(Finish {
            light: 0.11,
            ..COPPER
        }),
        "drains.glb" => Some(Finish {
            light: 0.065,
            ..COPPER
        }),
        "outer-streets.glb" | "market.glb" => Some(ROOFS),
        s if s.starts_with("shop-") || s.starts_with("roof-") => Some(ROOFS),
        s if s.starts_with("district-") || s.starts_with("cover-base-") => Some(COPPER),
        // One batch holds the six furnace bodies, then four movable leaves
        // per workshop. Their pose and age are read from the actual queue.
        "hearths.glb" if (12..36).contains(&i) => {
            let id = ((i - 12) / 4 + 1) as i32;
            if id == read(v, "city.new") || id == read(v, "city.target") {
                None
            } else if id == read(v, "city.old") {
                Some(Finish {
                    tint: [1., 0.75, 0.51],
                    saturation: 1.,
                    light: 0.55,
                })
            } else {
                Some(Finish {
                    tint: [0.7, 0.91, 1.08],
                    saturation: 0.83,
                    light: 0.16,
                })
            }
        }
        "hearths.glb" => Some(Finish {
            light: 0.064,
            ..COPPER
        }),
        "sign.glb"
            if read(v, "city.target") != 7
                && read(v, "city.redirect") == 0
                && read(v, "city.ring") == 0 =>
        {
            Some(Finish {
                light: if i == 6 { 0.52 } else { 0.085 },
                ..COPPER
            })
        }
        _ => None,
    }
}

fn street<'a>(scene: &'a Scene, state: &Values, objects: &mut [RenderObject<'a>], reduced: bool) {
    // Restoration lifts the unlit grade with the tower dial. Returning to
    // an already-lit city never replays the transition.
    let amount = if read(state, "city.solved") == 0 {
        1.
    } else if reduced {
        0.
    } else {
        ease(read(state, "city.dial") as f32 / 96.)
    };
    if amount <= 0. {
        return;
    }
    let mut finishes = HashMap::with_capacity(256);
    for id in scene.entity_ids() {
        let Some(path) = scene.model_path(id) else {
            continue;
        };
        let Some(name) = path.strip_prefix("models/city/") else {
            continue;
        };
        let Some(item) = scene.get(id) else { continue };
        for (i, part) in item.model().parts().iter().enumerate() {
            if let Some(f) = finish(name, i, state) {
                finishes.insert(std::ptr::from_ref(part.mesh()), (part, f));
            }
        }
    }
    for draw in objects {
        let Some((part, f)) = finishes.get(&std::ptr::from_ref(draw.mesh())) else {
            continue;
        };
        // Retain the shutter and sign transforms, culling and shadow masks.
        let temp = RenderObject::new(part.mesh(), part.material(), *draw.transform());
        let fade = |t: f32| 1. + amount * (t - 1.);
        let [r, g, b] = f.tint.map(fade);
        *draw = std::mem::replace(draw, temp)
            .with_tint([r, g, b, 1.])
            .with_saturation(fade(f.saturation))
            .with_surface_controls(SurfaceControls {
                emission_intensity: fade(f.light),
                ..SurfaceControls::default()
            });
    }
}

fn jets<'a>(scene: &'a Scene, state: &Values, objects: &mut [RenderObject<'a>]) {
    // Refract the three layers of each hot jet in opposite directions.
    // The base remains on iron and the top stays inside its 1.97m half-width.
    for (i, key) in ["city-jet-0", "city-jet-1", "city-jet-2"]
        .into_iter()
        .enumerate()
    {
        if read(state, "city.burn") & (1 << i) == 0 {
            continue;
        }
        let Some(item) = scene
            .entity_by_key(&EntityKey::new(key).unwrap())
            .and_then(|id| scene.get(id))
        else {
            continue;
        };
        for (j, part) in item.model().parts().iter().enumerate() {
            let phase = read(state, "city.tick") as f32 * 0.4 + j as f32 * 2.1;
            let tilt = Mat4::from_cols(
                Vec4::X,
                Vec4::new(0.073 * phase.sin(), 1., 0.044 * phase.cos(), 0.),
                Vec4::Z,
                Vec4::W,
            );
            for obj in objects
                .iter_mut()
                .filter(|o| std::ptr::eq(o.mesh(), part.mesh()))
            {
                let mut constants = *obj.transform();
                constants.model = (Mat4::from_cols_array(&constants.model) * tilt).to_cols_array();
                *obj = RenderObject::new(part.mesh(), part.material(), constants);
            }
        }
    }
}

// Keep the grayscale hat brim and hem readable in the market's amber
// pools. Preserve the skinned draw and let the folds take real lighting.
// Choir copies are drawn separately with their own burning material.
fn silver_trim<'a>(scene: &'a Scene, objects: &mut [RenderObject<'a>]) {
    let Some(actor) = scene
        .entity_by_key(&EntityKey::new("city-mage").unwrap())
        .and_then(|id| scene.get(id))
    else {
        return;
    };
    let parts = actor.model().parts();
    for draw in objects.iter_mut().filter(|o| o.skin_palette().is_some()) {
        for i in [49, 50, 51] {
            let Some(part) = parts.get(i) else { continue };
            if !std::ptr::eq(draw.mesh(), part.mesh()) {
                continue;
            }
            let source = part.material().base_color_factor()[0].max(0.01);
            let boost = if i == 49 { 0.69 } else { 0.97 } / source;
            let placeholder = RenderObject::new(part.mesh(), part.material(), *draw.transform());
            *draw = std::mem::replace(draw, placeholder)
                .with_tint([boost, boost, boost, 1.])
                .unlit();
            break;
        }
    }
}

pub(in crate::scene_rendering) fn articulate<'a>(
    scene: &'a Scene,
    state: &Values,
    objects: &mut [RenderObject<'a>],
    reduced: bool,
) {
    if read(state, "city.active") == 0 {
        return;
    }
    silver_trim(scene, objects);
    if read(state, "city.solved") == 0 && !reduced {
        jets(scene, state, objects);
    }
    let body = bull(state, reduced);
    let (plate, bags) = sign(state, reduced);
    for (key, count) in [("city-bull", 28), ("city-sign", 13), ("city-hearths", 37)] {
        let Some(item) = scene
            .entity_by_key(&EntityKey::new(key).unwrap())
            .and_then(|id| scene.get(id))
        else {
            continue;
        };
        let parts = item.model().parts();
        if parts.len() != count {
            continue;
        }
        for obj in objects.iter_mut() {
            let Some(i) = parts
                .iter()
                .position(|p| std::ptr::eq(p.mesh(), obj.mesh()))
            else {
                continue;
            };
            let local = match key {
                "city-bull" => {
                    body[match i {
                        0..=5 => 0,
                        6..=7 | 26..=27 => 1,
                        8..=13 => 2,
                        14..=17 => 3 + i - 14,
                        _ => 7 + (i - 18) / 2,
                    }]
                }
                "city-sign" => match i {
                    4..=8 => plate,
                    9..=12 => bags,
                    _ => continue,
                },
                _ if (12..36).contains(&i) => {
                    let id = (i - 12) / 4;
                    let side = if (i - 12) % 4 < 2 { -1. } else { 1. };
                    let [x, z] = rules::WORKS[id];
                    let lift = lid(state, id as i32 + 1, reduced);
                    pivot(
                        Vec3::new(x + side * 0.92, 1.615, z),
                        Mat4::from_rotation_z(-side * lift),
                    )
                }
                _ => continue,
            };
            let mut constants = *obj.transform();
            constants.model = (Mat4::from_cols_array(&constants.model) * local).to_cols_array();
            let part = &parts[i];
            *obj = RenderObject::new(part.mesh(), part.material(), constants);
        }
    }
    street(scene, state, objects, reduced);
}

#[test]
fn stance_cancels_real_body_displacement() {
    for rushing in [false, true] {
        let a = foot(0.15, 0, rushing);
        let b = foot(0.41, 0, rushing);
        assert!((a.x - b.x - 0.26).abs() < 0.001);
        assert_eq!((a.y, b.y), (0., 0.));
    }
}

#[test]
fn cold_prerequisite_rattles_and_the_remaining_old_fire_stays_half_open() {
    let v = Values::from([
        ("city.old".into(), 3),
        ("city.new".into(), 5),
        ("city.fail".into(), 101),
        ("city.rejected".into(), 4),
    ]);
    assert!(lid(&v, 5, false) > lid(&v, 3, false));
    assert!(lid(&v, 3, false) > lid(&v, 2, false));
    assert!(lid(&v, 2, false) > 0.);
    assert_eq!(lid(&v, 4, false), 0.);
}

#[test]
fn idle_brass_yields_to_the_fire_queue_and_live_warnings() {
    let v = Values::from([("city.new".into(), 3), ("city.old".into(), 1)]);
    let cold = finish("hearths.glb", 17, &v).unwrap();
    let old = finish("hearths.glb", 13, &v).unwrap();
    assert!(cold.light < old.light && old.light < 1.);
    assert!(finish("hearths.glb", 21, &v).is_none());
    assert!(finish("district-0.glb", 3, &v).unwrap().light < cold.light);
    for name in [
        "charge.glb",
        "bull.glb",
        "jet.glb",
        "warning.glb",
        "fire.glb",
        "shot.glb",
        "bolt.glb",
    ] {
        assert!(finish(name, 0, &v).is_none());
    }
}

#[test]
fn warning_lane_ends_at_the_fountain_terra_or_actual_destination() {
    let wall = rush_distance([-9., 0.], [9., 0.], 0);
    assert!((5.0..5.2).contains(&wall));
    let clear = rush_distance([-9., 4.], [9., 4.], 0);
    assert!((clear - 18.).abs() < 0.01);
    let cover = rush_distance([21., -1.08], [26., -1.08], 2);
    assert!((3.0..3.2).contains(&cover));
}
