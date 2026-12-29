//! Rigid mineral layers from tools/cleave_caverns.py. All placements stay
//! relative to the authored, culled entity, including its scripted return.
use super::course::{DROP, SPANS, WALLS};
use glam::{Mat4, Vec3};
use renderer::vulkan::RenderObject;
use runtime::{EntityKey, scene::Scene};
use std::{
    collections::BTreeMap,
    f32::consts::{PI, TAU},
};

type State = BTreeMap<String, i32>;
fn get(state: &State, key: &str) -> i32 {
    state.get(key).copied().unwrap_or_default()
}
fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn shift(x: f32, y: f32, z: f32) -> Mat4 {
    Mat4::from_translation(Vec3::new(x, y, z))
}
fn turn(x: f32, y: f32, angle: f32) -> Mat4 {
    shift(x, y, 0.) * Mat4::from_rotation_z(angle) * shift(-x, -y, 0.)
}
type Layer = (Mat4, [f32; 4]);

// Avoid scanning the whole scene separately for each vein. Entity scale,
// depth and pose are retained. A stale project model keeps its static pose.
fn pose<'a>(scene: &'a Scene, objects: &mut [RenderObject<'a>], key: &str, matrices: &[Layer]) {
    let Some(item) = scene
        .entity_by_key(&EntityKey::new(key).unwrap())
        .and_then(|id| scene.get(id))
    else {
        return;
    };
    let parts = item.model().parts();
    if parts.len() != matrices.len() {
        return;
    }
    for obj in objects {
        let Some(i) = parts
            .iter()
            .position(|p| std::ptr::eq(p.mesh(), obj.mesh()))
        else {
            continue;
        };
        let (motion, tint) = matrices[i];
        let mut push = *obj.transform();
        push.model = (Mat4::from_cols_array(&push.model) * motion).to_cols_array();
        *obj = RenderObject::new(parts[i].mesh(), parts[i].material(), push).with_tint(tint);
    }
}

// A wall closes in exactly the state that supports its matching floor.
// The upper and lower halves expose a hand-cut seam behind the runner.
fn split(x: f32, open: f32, side: f32) -> Layer {
    let m = shift(0., side * 1.81 * open, -0.38 * open) * turn(x, 1.91, side * open * 0.26);
    (
        m,
        [1. - 0.32 * open, 1. - 0.26 * open, 1. - 0.18 * open, 1.],
    )
}
fn tiles(
    parts: &mut Vec<Layer>,
    a: f32,
    b: f32,
    top: f32,
    z: f32,
    violet: bool,
    lift: f32,
    reduced: bool,
) {
    let n = ((b - a) / 1.72).ceil() as usize;
    let open = if violet { 1. - lift } else { lift };
    for i in 0..n {
        let u = (i as f32 + 0.5) / n as f32;
        let t =
            ease(open * (if reduced { 1. } else { 1.45 }) - if reduced { 0. } else { 0.38 * u });
        // Fold into the back wall with the cut face still towards us.
        // Pitching a 2.7 m deep slab at the side camera exposed its entire
        // flat top and left a bright rectangle right at the missing floor.
        let world = a + (b - a) * u;
        let pivot = if a >= DROP - 2. {
            DROP + 4.
        } else {
            (a / 12.).floor() * 12. + 6.
        };
        let center = world - pivot;
        let variation = if reduced { 0. } else { (world * 1.61).sin() };
        let sink = (1.56 + 0.22 * variation) * t;
        let m = if t <= 0. {
            Mat4::IDENTITY
        } else {
            shift(center, top - sink, z - 2.35 * t)
                * Mat4::from_rotation_z(0.105 * variation * t)
                * Mat4::from_scale(Vec3::new(1. - 0.19 * t, 1. - 0.22 * t, 1. - 0.84 * t))
                * shift(-center, -top, -z)
        };
        parts.extend([(m, [1. - 0.60 * t, 1. - 0.57 * t, 1. - 0.39 * t, 1.]); 5]);
    }
}

fn mineral(parts: &mut Vec<Layer>, k: usize, x: f32, y: f32, lift: f32, reduced: bool) {
    parts.clear();
    let left = k as f32 * 12.;
    if k == 23 {
        tiles(parts, DROP, DROP + 8., -0.2, -1.05, false, lift, reduced);
        tiles(parts, DROP - 2., DROP + 12., -4., 1.29, true, lift, reduced);
        return;
    }
    for (wall, violet) in WALLS {
        if (wall / 12.).floor() as usize != k {
            continue;
        }
        let mid = wall + if violet { 0.555 } else { 0.60 };
        let edge = ease((4.65 - (x - mid).abs()) / 2.67);
        let open = edge * if violet { 1. - lift } else { lift };
        for side in [-1., 1.] {
            parts.extend([split(mid - left - 6., open, side); 5]);
        }
    }
    for (a, b, violet) in SPANS {
        let start = a.max(left);
        let end = b.min(left + 12.);
        if end > start {
            // Keep the cut face behind the runner until his feet clear
            // the returning surface. Adjacent spans and gates still obey Shift.
            let beneath = if a < x && x < b { ease(-y / 0.42) } else { 0. };
            let open = if violet { lift.min(1. - beneath) } else { lift.max(beneath) };
            tiles(parts, start, end, 0., 1.29, violet, open, reduced)
        }
    }
}

// During stance the foot moves backwards by the exact distance the root
// gained. Roll the heel up to toe-off, swing, then plant before loading.
fn foot(distance: f32, front: bool) -> Mat4 {
    let stride = 3.78;
    let phase = (distance / stride + if front { 0. } else { 0.5 }).rem_euclid(1.);
    let center = if front { 1.7 } else { -1.1 };
    let (x, y, roll) = if phase < 0.55 {
        (
            (0.275 - phase) * stride,
            0.,
            -0.20 * ease((phase - 0.42) / 0.13),
        )
    } else {
        let u = (phase - 0.55) / 0.45;
        (
            (ease(u) - 0.5) * 0.55 * stride,
            0.59 * (u * PI).sin(),
            -0.2 + 0.42 * ease(u * 1.6) - 0.22 * ease((u - 0.72) / 0.28),
        )
    };
    shift(x, y, 0.) * turn(center + 0.42, 0.06, roll)
}

fn beasts<'a>(scene: &'a Scene, objects: &mut [RenderObject<'a>], v: &State, reduced: bool) {
    let phase = get(v, "cav.phase");
    let left = get(v, "cav.restore") as f32 / 90.;
    if phase <= 0 && left <= 0. {
        return;
    }
    let settle = ease(1. - left) * if phase == 0 { 1. } else { 0. };
    let color = [1. - 0.4 * settle, 1. - 0.19 * settle, 1., 1.];
    let gait = if reduced { 0. } else { 1. - settle };
    let distance = get(v, "cav.giant") as f32 / 1000.;
    let u = distance * TAU / 3.78;
    let weight = (0.5 + 0.5 * (u * 2. - 0.57).cos()).powi(3) * gait;
    let torso =
        shift(0., -0.21 * weight, 0.) * turn(0., 2., (u.sin() * 0.052 - 0.034 * weight) * gait);
    let sink = Mat4::from_scale(Vec3::new(1. + 0.36 * settle, 1. - 0.82 * settle, 1.));
    let mut giant = [(sink * torso, color); 12];
    if !reduced {
        for i in 7..11 {
            giant[i].0 = sink * foot(distance, i >= 9);
        }
        // The load arrives after the forward heel. Push the plated shoulder
        // through the amethyst vapour and let the head lag a little.
        giant[11].0 = sink
            * torso
            * shift(0.39 * u.cos() * gait, -0.14 * weight, 0.32 * gait)
            * turn(1., 3., -0.25 * u.sin() * gait);
        giant[6].1 = [1., 1. - settle, 1. - settle, 1.];
    }
    pose(scene, objects, "cavern-giant", &giant);
    if phase < 2 && left <= 0. {
        return;
    }
    let strike = get(v, "cav.strike") as f32 / 1000.;
    let hook = if get(v, "cav.threat") == 2 {
        let delay = get(v, "cav.hook") as f32 * 0.001;
        ease((0.45 - delay) / 0.41) * ease((delay + 0.53) / 0.34)
    } else {
        0.
    };
    let root = Mat4::from_scale(Vec3::new(1. + 0.19 * settle, 1. - 0.65 * settle, 1.));
    let mut legs = [(root, color); 11];
    for (i, p) in legs.iter_mut().enumerate().skip(7) {
        let sign = if i < 9 { -1. } else { 1. };
        let reach = 0.48 * hook - 0.14 * (u * 0.64 + sign).sin() * gait;
        p.0 = root * turn(0., 0.58, -sign * reach);
    }
    pose(scene, objects, "cavern-climber", &legs);
    if phase < 3 && left <= 0. {
        return;
    }
    let breach = if get(v, "cav.threat") == 3 {
        ease((0.28 - strike) / 0.23) * ease((strike + 0.52) / 0.25)
    } else {
        0.
    };
    let mut worm = [(
        turn(0., 0., gait * (0.19 * (u * 0.75).sin() - 0.29 * breach)),
        color,
    ); 8];
    worm[7].0 = Mat4::from_scale(Vec3::new(1. + 0.24 * breach, 1. - 0.46 * breach, 1.));
    pose(scene, objects, "cavern-worm", &worm);
}

pub(in crate::scene_rendering) fn articulate<'a>(
    scene: &'a Scene,
    state: &State,
    objects: &mut [RenderObject<'a>],
    reduced: bool,
) {
    if get(state, "caverns.active") == 0 {
        return;
    }
    let x = get(state, "cav.x") as f32 * 0.001;
    let y = get(state, "cav.y") as f32 * 0.001;
    let lift = if reduced {
        get(state, "cav.hover") as f32
    } else {
        get(state, "cav.polarity") as f32 / 1000.
    };
    let mut parts = Vec::with_capacity(70);
    for k in 0..=23 {
        if (k as f32 * 12. + 6. - x).abs() > 34. {
            continue;
        }
        mineral(&mut parts, k, x, y, lift, reduced);
        if k == 23 {
            pose(scene, objects, "cavern-drop", &parts);
        } else {
            pose(scene, objects, &format!("cavern-prism{k}"), &parts);
        }
    }
    beasts(scene, objects, state, reduced);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn walls_split_only_on_the_passable_channel() {
        let mut parts = vec![];
        for (a, v) in WALLS {
            let k = (a / 12.).floor() as usize;
            for lift in [0., 1.] {
                mineral(&mut parts, k, a, 0., lift, false);
                let opens = v != (lift == 1.);
                let p = Vec3::new(a - 12. * k as f32 - 5.4, 1.91, 0.);
                assert_eq!(parts[0].0.transform_point3(p).y < 0.3, opens);
                assert_eq!(parts[5].0.transform_point3(p).y > 3.5, opens);
            }
        }
    }
    #[test]
    fn closing_bridge_reforms_below_the_runner() {
        for reduced in [true, false] {
            for (k, x, lift) in [(1, 13., 0.), (1, 21., 1.)] {
                let mut parts = vec![];
                mineral(&mut parts, k, x, 0., lift, reduced);
                let closed = parts.clone();
                mineral(&mut parts, k, x, -1., lift, reduced);
                // The wall in this chunk is independent. Only the five
                // submeshes of each tile on the occupied span pull away.
                assert!(parts[..10].iter().zip(&closed).all(|(a, b)| a.0 == b.0));
                assert!(parts[10..].iter().zip(&closed[10..]).any(|(a, b)| a.0 != b.0));
            }
        }
    }
    #[test]
    fn support_swaps_the_top_and_bottom_shelf_in_both_graphics_modes() {
        for reduced in [false, true] {
            for lift in [0., 1.] {
                let mut parts = vec![];
                mineral(&mut parts, 23, DROP, 0., lift, reduced);
                assert_eq!(parts.len(), 70);
                assert_eq!(parts[0].0 == Mat4::IDENTITY, lift == 0.);
                assert_eq!(parts[25].0 == Mat4::IDENTITY, lift == 1.);
            }
        }
    }
    #[test]
    fn sunk_tiles_expose_neither_a_solid_top_nor_a_false_landing() {
        for reduced in [false, true] {
            for (start, end, top, front) in [
                (10., 12., 0., 1.29),
                (19., 24., 0., 1.29),
                (DROP, DROP + 8., -0.2, -1.05),
            ] {
                let mut parts = vec![];
                tiles(&mut parts, start, end, top, front, false, 1., reduced);
                for (i, part) in parts.chunks_exact(5).enumerate() {
                    let u = (i as f32 + 0.5) / (parts.len() / 5) as f32;
                    let x = start + (end - start) * u
                        - if start == DROP {
                            DROP + 4.
                        } else {
                            (start / 12.).floor() * 12. + 6.
                        };
                    let m = part[0].0;
                    let lip = m.transform_point3(Vec3::new(x, top, front));
                    let rear = m.transform_point3(Vec3::new(x, top, front - 2.7));
                    assert!(lip.y < top - 1.2 && rear.y < top - 1.2);
                    assert!((rear - lip).length() < 0.47);
                    assert!((lip.x - x).abs() < 0.01);
                }
            }
        }
    }
    #[test]
    fn planted_foot_does_not_skate() {
        let p = Vec3::new(1.7, 0., 0.);
        let a = foot(0.1, true).transform_point3(p);
        let b = foot(0.95, true).transform_point3(p);
        assert!((a.x - b.x - 0.85).abs() < 0.0001);
    }
}
