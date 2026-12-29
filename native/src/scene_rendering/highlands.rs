//! Bridge-local effects use the authored terrain and the simulation's exact cast,
//! independent of where the selection preview has moved since the click.
use super::ambience::Frame;
use glam::{Mat4, Vec3};
use renderer::vulkan::RenderObject;
use runtime::{EntityKey, scene::Scene};
use std::collections::BTreeMap;

#[allow(dead_code)]
#[path = "../../../assets/gameplay/mountain_map.rs"]
mod map;

const SPANS: [(usize, usize); 3] = [(0, 2), (3, 6), (7, 13)];
const ICE: [f32; 3] = [0.51, 0.81, 1.];
const OCHRE: [f32; 3] = [1., 0.71, 0.34];
const STARTS: [&str; 3] = ["terra.start0", "terra.start1", "terra.start2"];
const AMBER: [f32; 3] = [1., 0.48, 0.09];

/// The survey is a render-only change of viewpoint, never a new player
/// position. Rotate around the original aim point on the landing plane,
/// so aiming and clicking continue to address the identical physical slab.
pub(super) fn focus(
    eye: Vec3,
    forward: Vec3,
    state: &BTreeMap<String, i32>,
    reduced: bool,
) -> Mat4 {
    let read = |name: &str| state.get(name).copied().unwrap_or_default();
    let phase = read("terra.focus");
    if phase <= 0 || read("mountain.active") == 0 || matches!(read("fps.pose"), 7..=10 | 13) {
        return Mat4::IDENTITY;
    }
    let Some(&(first, last)) = SPANS.get((phase / 32) as usize) else {
        return Mat4::IDENTITY;
    };
    let [start, _, width, _, bank] = map::COLUMNS[first];
    let end = map::COLUMNS[last][0];
    let axis = ((start + end) * 0.5 - eye.x).signum();
    let horizontal = Vec3::new(forward.x, 0., forward.z).normalize_or_zero();
    // A/D is also available when looking away from the bridge. Keep the
    // normal view when observing a cliff, looking at the sky or at the feet.
    let smooth = |u: f32| {
        let u = u.clamp(0., 1.);
        u * u * (3. - 2. * u)
    };
    let facing = smooth((axis * horizontal.x - 0.70) / 0.23);
    let pitch = smooth((0.22 - forward.y) / 0.22) * smooth((forward.y + 0.85) / 0.43);
    let blend = if reduced {
        1.
    } else {
        smooth((phase % 32) as f32 / 24.)
    };
    let amount = blend * facing * pitch;
    if amount < 0.0001 || eye.y <= bank {
        return Mat4::IDENTITY;
    }
    let distance =
        |height: f32| (eye.y - height) * forward.x.hypot(forward.z) / (-forward.y).max(0.0001);
    let mut reference = bank;
    // A direct hit on a recessed surface can miss the reference probe.
    // Maintain that physical aim when lowering the reticle onto the stone.
    let mask = ((1 << (last + 1)) - 1) ^ ((1 << first) - 1);
    let decks = read("mountain.deck") & mask;
    if read("mountain.plane") & mask == 0 && decks != 0 {
        let i = if axis > 0. {
            decks.trailing_zeros()
        } else {
            31 - decks.leading_zeros()
        } as usize;
        let step = ((read("mountain.heights") >> (2 * (i - first))) & 3) - 1;
        if step < 0 && read("mountain.moving") == 0 {
            reference += step as f32 * 1.4;
        }
    }
    let far = if axis > 0. {
        end + width
    } else {
        start - width
    };
    let length = end - start + width * 2.;
    let aim = distance(reference).clamp(1., (far - eye.x).abs().max(1.) / horizontal.x.abs());
    // Open up the sightline across the span. A small orbit to the caster's
    // right reveals the far low stone behind a raised trio. The same camera
    // frame keeps near-left -> far-right ordering from the opposite bank.
    let back = if last - first == 6 { 11.5 } else { 2.2 } * amount;
    let side = if last - first == 6 { 11. } else { 6.7 } * amount;
    let up = (length * 0.28 + 4.8) * amount;
    let right = horizontal.cross(Vec3::Y);
    let raised = eye + Vec3::Y * up - horizontal * back + right * side;
    let old_pitch = forward.y.clamp(-1., 1.).asin();
    let yaw = side.atan2(aim + back);
    let target = (reference - raised.y).atan2((aim + back).hypot(side));
    let angle = target + (old_pitch - (reference - eye.y).atan2(aim)) * (1. - amount);
    let turn = Mat4::from_rotation_y(yaw) * Mat4::from_axis_angle(right, angle - old_pitch);
    Mat4::from_translation(raised) * turn * Mat4::from_translation(-eye)
}

// WallTuck leaves the Grimoire pivot 0.91 m from the eye. Reserve space
// for its cover, the extended staff and the camera's stride sway. Nearby
// decks can move while the player stands still, so sample the live tops.
pub(super) fn hand_depth(eye: Vec3, column_y: impl Fn(usize) -> Option<f32>) -> f32 {
    const REACH: f32 = 1.22;
    let mut room = REACH;
    let gap =
        |x: f32, z: f32, w: f32, d: f32| ((eye.x - x).abs() - w).max((eye.z - z).abs() - d).max(0.);
    // Each span begins and ends at a fixed landing.
    for &[x, z, w, d, y, _, _] in &map::FLOORS[..map::RESET.len()] {
        room = room.min(gap(x, z, w, d).max(eye.y - y));
    }
    for (i, &[x, z, w, d, _]) in map::COLUMNS.iter().enumerate() {
        let distance = gap(x, z, w, d);
        if distance < room
            && let Some(y) = column_y(i)
        {
            room = room.min(distance.max(eye.y - y));
        }
    }
    // The near plane is at 4.5 cm. Leave space for the reading pose.
    (room / REACH).max(0.20)
}

#[test]
fn hand_room_tracks_stone_faces_on_both_sides() {
    let eye = Vec3::new(-13.50, 4.84, 23.8);
    let low = |_: usize| Some(3.20);
    assert!((0.24..0.29).contains(&hand_depth(eye, low)));
    assert_eq!(hand_depth(eye + Vec3::Y * 1.4, low), 1.);
    let east = Vec3::new(-10.06, 4.84, 23.8);
    assert_eq!(hand_depth(east, low), 1.);
    let raised = hand_depth(east, |i| Some(if i == 1 { 4.6 } else { 3.2 }));
    assert!((0.24..0.28).contains(&raised));
}

// The two lid joints and their mineral inserts sit on the static ridge.
fn aperture(solved: bool, ticks: i32, reduced: bool) -> f32 {
    if !solved {
        return 0.;
    }
    if reduced {
        return 1.;
    }
    let t = ((68 - ticks) as f32 / 39.).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub(super) fn articulate<'a>(
    scene: &'a Scene,
    state: &BTreeMap<String, i32>,
    objects: &mut [RenderObject<'a>],
    reduced: bool,
) {
    let read = |key: &str| state.get(key).copied().unwrap_or_default();
    let Some(ridge) = scene
        .entity_by_key(&EntityKey::new("ridge04_11_8").unwrap())
        .and_then(|id| scene.get(id))
    else {
        return;
    };
    let solved = read("mountain.solved") == 1;
    let open = aperture(solved, read("mountain.wake"), reduced);
    let parts = ridge.model().parts();
    if parts.len() == 18 {
        // The outer edges of the stone lids travel into the solid brow and cheek.
        for (index, dy) in [(14, 0.), (15, -0.32), (16, 0.72), (17, 0.)] {
            let part = &parts[index];
            for obj in objects
                .iter_mut()
                .filter(|o| std::ptr::eq(o.mesh(), part.mesh()))
            {
                let mut constants = *obj.transform();
                let dx = if dy == 0. { (1. - open) * 0.54 } else { 0. };
                let local = Mat4::from_translation(Vec3::new(dx, dy * open, 0.));
                constants.model = (Mat4::from_cols_array(&constants.model) * local).to_cols_array();
                *obj = RenderObject::new(part.mesh(), part.material(), constants);
            }
        }
    }
    let moving = read("mountain.moving") > 0;
    let center = read("mountain.center");
    let mask = read("mountain.ghost");
    for i in 0..map::COLUMNS.len() {
        let Some(item) = scene
            .entity_by_key(&EntityKey::new(format!("mountain-column-{i}")).unwrap())
            .and_then(|id| scene.get(id))
        else {
            continue;
        };
        let parts = item.model().parts();
        if parts.len() != 10 {
            continue;
        }
        let in_motion = moving && (i as i32 - center).abs() <= 1;
        let selected = mask & (1 << i) != 0;
        // A downward preview sits below its own deck. Tint the flagstone
        // faces as well as the inlay so the trio is readable from either
        // bank. Keep the original stone texture and carved edge intact.
        if !solved && (in_motion || selected) {
            let top = &parts[5];
            let wash = if in_motion {
                if read("mountain.delta") > 0 {
                    [1.47, 1.14, 0.70, 1.]
                } else {
                    [0.68, 1.27, 1.82, 1.]
                }
            } else if read("mountain.invalid") == 0 {
                [0.44, 1.51, 1.77, 1.]
            } else {
                [1.39, 0.56, 0.47, 1.]
            };
            for obj in objects
                .iter_mut()
                .filter(|o| std::ptr::eq(o.mesh(), top.mesh()))
            {
                *obj =
                    RenderObject::new(top.mesh(), top.material(), *obj.transform()).with_tint(wash);
            }
        }
        let part = &parts[9];
        let tint = if solved {
            [0.87, 0.61, 0.25, 1.]
        } else if in_motion {
            if read("mountain.delta") > 0 {
                [1., 0.62, 0.16, 1.]
            } else {
                [0.47, 0.85, 1., 1.]
            }
        } else if selected {
            if read("mountain.invalid") == 0 {
                [0.19, 1., 0.86, 1.]
            } else {
                [1., 0.13, 0.05, 1.]
            }
        } else {
            [0.057, 0.23, 0.21, 1.]
        };
        for obj in objects
            .iter_mut()
            .filter(|o| std::ptr::eq(o.mesh(), part.mesh()))
        {
            *obj =
                RenderObject::new(part.mesh(), part.material(), *obj.transform()).with_tint(tint);
        }
    }
}

fn awakening(f: &mut Frame<'_>) {
    let ticks = f.get("mountain.wake");
    if f.get("mountain.solved") == 0
        || f.eye.distance_squared(Vec3::new(40., 21.5, -20.6)) > 79. * 79.
    {
        return;
    }
    let opening = aperture(true, ticks, f.reduced);
    let pulse = if f.reduced {
        0.
    } else {
        4. * opening * (1. - opening)
    };
    for s in [-1., 1.] {
        let eye = Vec3::new(39.89, 21.5, -20.6 + s * 2.64);
        f.glow(eye, 3. + pulse, OCHRE, opening * (0.27 + pulse * 0.47));
        if ticks > 0 && !f.reduced {
            let t = 1. - ticks as f32 / 72.;
            let life = 4. * t * (1. - t);
            for i in 0..if f.low { 2 } else { 4 } {
                let u = i as f32;
                let drift = Vec3::new(-1.3 - t, -2.6 - u * 0.57 + 1.18 * t, s * (t * 4. + 0.6 * u));
                f.mist(eye + drift, 4.6 + 2. * t, ICE, life * 0.23);
            }
        }
    }
}

pub(super) fn append(f: &mut Frame<'_>) {
    awakening(f);
    // Two marks per edge stay at the bank datum, even when a raised deck
    // obscures the rest of the puzzle. They disappear when the seam is flush.
    let group = f.get("mountain.near");
    if (1..=3).contains(&group) && f.get("mountain.attack") == 1 {
        let (first, last) = SPANS[group as usize - 1];
        let heights = f.get("mountain.heights");
        if !level(heights, last - first + 1) {
            for i in first..=last {
                let [x, z, w, depth, bank] = map::COLUMNS[i];
                let selected = f.get("mountain.ghost") & (1 << i) != 0;
                let tint = if selected { [0.24, 1., 0.87] } else { OCHRE };
                for side in [-1., 1.] {
                    let p = Vec3::new(x, bank + 0.05, z + side * (depth + 0.09));
                    f.glow(p, 0.41, tint, if selected { 0.56 } else { 0.28 });
                    for t in [-0.65, 0., 0.65] {
                        f.mote(
                            p + Vec3::X * (w * t),
                            if selected { 0.061 } else { 0.039 },
                            tint,
                            0.91,
                        );
                    }
                }
            }
        }
    }
    // Preserve the impact over secondary particles when a busy scene hits the cap.
    if f.get("mountain.moving") > 0 {
        travel(f);
    } else {
        reject(f);
        if f.get("terra.settle") > 0 {
            latch(f);
            if !f.reduced {
                settle(f);
            }
        }
    }
    if f.get("terra_unlocked") == 0 {
        let tick = if f.reduced {
            0
        } else {
            f.get("mountain.tick") % 180
        };
        let phase = std::f32::consts::TAU * tick as f32 / 180.;
        let heart = Vec3::new(5.6, 5.77 + 0.105 * phase.sin(), 40.73);
        if heart.distance_squared(f.eye) < 24. * 24. {
            let pulse = (2. * phase).cos();
            f.glow(
                heart + Vec3::Z * 0.85,
                2.2 + 0.24 * pulse,
                OCHRE,
                0.28 + 0.09 * pulse,
            );
            for i in 0..8 {
                let angle = phase + i as f32 * std::f32::consts::FRAC_PI_4;
                let offset = Vec3::new(0.86 * angle.cos(), 1.14 * angle.sin(), 0.48);
                f.mote(
                    heart + offset,
                    0.028,
                    OCHRE,
                    0.58 + 0.3 * (angle * 3.).cos(),
                );
            }
        }
    }
    let stride = if f.low { 2 } else { 1 };
    for (left, right) in SPANS {
        let [a, z, w, _, height] = map::COLUMNS[left];
        let b = map::COLUMNS[right][0];
        if (z - f.eye.z).abs() > 59. {
            continue;
        }
        // Offset the banks below even a fully lowered deck. Motion is periodic
        // about fixed anchors so there are no cloud respawns at the gorge rim.
        for n in (0..36).step_by(stride) {
            let seed = (n + left * 36) as f32;
            let depth = (n % 3) as f32 - 1.;
            let phase = seed * 2.39996;
            let swell = phase + f.t * (0.085 + depth * 0.022);
            let x = a - w - 4. + (b - a + 2. * w + 8.) * (n / 3) as f32 / 11.;
            let p = Vec3::new(
                x + 2. * swell.sin(),
                height - 6.8 + 0.5 * swell.cos() - 1.6 * depth.abs(),
                z + 6.5 * depth + 1.7 * (phase + 0.053 * f.t).cos(),
            );
            let opacity = (0.14 + 0.04 * phase.sin()) * if f.low { 1.45 } else { 1. };
            let tint = if depth == 0. {
                [0.48, 0.66, 0.86]
            } else {
                [0.19, 0.33, 0.56]
            };
            f.mist(p, 10. + 1.6 * phase.cos(), tint, opacity);
        }
    }

    // Fine suspended mineral glints move within an eye-local volume. The edge
    // fades to zero before wrapping, including during the summit introduction.
    let mut seed = 0x18491234u32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    for i in 0..if f.low { 84 } else { 168 } {
        let phase = random() * 6.2831855;
        let drift = f.t * 0.43 + phase;
        let point = Vec3::new(random(), random(), random()) * 16.
            + Vec3::new(0.09 * f.t, 0.17 * drift.sin(), 0.24 * drift.cos());
        let d = (point - f.eye + Vec3::splat(8.)).rem_euclid(Vec3::splat(16.)) - Vec3::splat(8.);
        let fade = ((8. - d.length()) * 0.5).clamp(0., 1.);
        if fade > 0. && d.length_squared() > 1. {
            f.mote(
                f.eye + d,
                0.009,
                if i % 6 == 0 { OCHRE } else { ICE },
                fade * (0.48 + 0.22 * drift.cos()),
            );
        }
    }
}

// Use the same 18-tick smoothstep as step_span. A/D can move the preview
// while these three columns are still in transit.
pub(crate) fn lift(remaining: i32) -> f32 {
    let t = 1. - remaining.clamp(0, 18) as f32 / 18.;
    t * t * (3. - 2. * t)
}

fn travel(f: &mut Frame<'_>) {
    let center = f.get("mountain.center") as usize;
    if center == 0 || center >= map::COLUMNS.len() - 1 {
        return;
    }
    let direction = f.get("mountain.delta") as f32;
    let remaining = f.get("mountain.moving");
    let u = lift(remaining);
    let tint = if direction > 0. { OCHRE } else { ICE };
    for (slot, key) in STARTS.into_iter().enumerate() {
        let [x, z, w, depth, h] = map::COLUMNS[center + slot - 1];
        let top = h + (f.get(key) as f32 + direction * u) * 1.4;
        for side in [-1., 1.] {
            // Flecks shear off the long outer lips and lag behind the stone.
            let count = if f.low { 3 } else { 6 };
            for i in 0..count {
                let s = (i as f32 + 0.5) / count as f32;
                let rim = Vec3::new(
                    x + (2. * s - 1.) * w,
                    top + 0.047,
                    z + side * (depth - 0.236),
                );
                f.glow(rim, 0.66, tint, 0.5);
                f.mote(rim, 0.069, tint, 0.94);
                if !f.reduced {
                    let lag = 1.4 * (u - lift(remaining + 3 + i % 4));
                    let d = Vec3::new(0., -direction * lag, side * 0.14);
                    f.mote(rim + d, 0.042, tint, 0.81);
                    f.glow(rim + d * 0.5, 0.36, tint, 0.34);
                }
            }
        }
    }
}

// Only answer a rejected click. In particular, no stone is singled out
// before the player tries the move.
fn reject(f: &mut Frame<'_>) {
    let ticks = f.get("hud.reject");
    let group = f.get("mountain.near");
    if ticks <= 0 || f.get("mountain.invalid") == 0 || !(1..=3).contains(&group) {
        return;
    }
    let (first, last) = SPANS[group as usize - 1];
    let life = (ticks as f32 / 16.).min(1.);
    let t = if f.reduced { 0. } else { 1. - life };
    let coral = [1., 0.13, 0.055];
    for j in first..=last {
        if f.get("mountain.ghost") & (1 << j) == 0 {
            continue;
        }
        let [x, z, w, depth, h] = map::COLUMNS[j];
        let offset = ((f.get("mountain.heights") >> (2 * (j - first))) & 3) - 1;
        let y = h + 1.4 * offset as f32 + 0.08;
        for dx in [-1., 1.] {
            for i in 0..if f.low { 5 } else { 9 } {
                let angle = i as f32 * 2.4;
                let p = Vec3::new(
                    x + dx * (w - 0.18 - t * (0.42 + 0.2 * angle.sin())),
                    y + 4. * t * (1. - t) * (0.21 + 0.17 * angle.cos()),
                    z + angle.sin() * depth * 0.91,
                );
                f.glow(p, 0.57, coral, life * 0.68);
                f.mote(p, 0.069, coral, life);
            }
        }
    }
}

fn level(heights: i32, count: usize) -> bool {
    (0..count).all(|i| (heights >> (2 * i)) & 3 == 1)
}

fn latch(f: &mut Frame<'_>) {
    let group = f.get("mountain.near");
    if !(1..=3).contains(&group) {
        return;
    }
    let (first, last) = SPANS[group as usize - 1];
    let count = last + 1 - first;
    if !(first..=last).contains(&(f.get("mountain.center") as usize))
        || !level(f.get("mountain.heights"), count)
    {
        return;
    }
    let life = (f.get("terra.settle") as f32 / 24.).min(1.);
    let front = if f.get("mountain.reverse") != 0 {
        life
    } else {
        1. - life
    };
    let [x, z, w, depth, h] = map::COLUMNS[first];
    let n = count * if f.low { 4 } else { 8 };
    // A single line of gold seats along each continuous, level edge.
    for i in 0..n {
        let s = (i as f32 + 0.5) / n as f32;
        let strength = if f.reduced {
            life * 0.6
        } else {
            (life * 0.55 + (1. - 4. * (s - front).abs()).max(0.) * 0.8).min(1.)
                * (life * 4.).min(1.)
        };
        for side in [-1., 1.] {
            let p = Vec3::new(
                x - w + s * 2. * w * count as f32,
                h + 0.08,
                z + side * (depth - 0.236),
            );
            f.glow(p, 0.94, AMBER, strength * 0.77);
            if !f.low && i % 2 == 0 {
                f.mote(p, 0.095, OCHRE, strength);
            }
        }
    }
}

fn settle(f: &mut Frame<'_>) {
    let ticks = f.get("terra.settle");
    let center = f.get("mountain.center") as usize;
    if !(1..=24).contains(&ticks) || center == 0 || center >= map::COLUMNS.len() - 1 {
        return;
    }
    let t = (24 - ticks) as f32 / 24.;
    let fade = (1. - t).powi(2);
    let delta = f.get("mountain.delta");
    for (slot, key) in STARTS.into_iter().enumerate() {
        let [x, z, w, depth, h] = map::COLUMNS[center + slot - 1];
        let y = h + (delta + f.get(key)) as f32 * 1.4;
        for n in (0..24).step_by(if f.low { 2 } else { 1 }) {
            let phase = (n + slot * 24) as f32 * 2.39996;
            let sign = if n % 4 < 2 { 1. } else { -1. };
            let offset = sign * (w - 0.06 + 0.23 * t);
            let p = Vec3::new(x + offset, y + 0.04, z + depth * 0.91 * phase.sin());
            let lift = 0.45 + 0.22 * phase.cos();
            if n % 4 == 0 {
                f.mist(
                    p + Vec3::Y * (0.11 + lift * t),
                    0.52 + t,
                    [0.73, 0.65, 0.53],
                    0.46 * fade,
                );
            }
            f.mote(
                p + Vec3::new(phase.sin() * t, (2. * lift - 1.1 * t) * t, phase.cos() * t),
                0.036,
                OCHRE,
                0.91 * fade,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survey_follows_the_same_aim_point_from_either_end() {
        for (span, &(first, last)) in SPANS.iter().enumerate() {
            for reverse in [false, true] {
                let [x, z, _, _, y] = map::COLUMNS[if reverse { last } else { first }];
                let bank = eye_at_landing(x, y, z, reverse, span);
                for i in first + 1..last {
                    let target = Vec3::new(map::COLUMNS[i][0], y, z);
                    let ray = (target - bank).normalize();
                    for phase in [1, 8, 16, 24] {
                        let v = BTreeMap::from([
                            ("mountain.active".into(), 1),
                            ("terra.focus".into(), span as i32 * 32 + phase),
                        ]);
                        let m = focus(bank, ray, &v, false);
                        let new_eye = m.transform_point3(bank);
                        let new_ray = m.transform_vector3(ray);
                        assert!(new_eye.y > bank.y);
                        assert!(new_ray.distance((target - new_eye).normalize()) < 0.0001);
                    }
                }
            }
        }
    }

    fn eye_at_landing(x: f32, y: f32, z: f32, reverse: bool, span: usize) -> Vec3 {
        let side = if reverse { 1. } else { -1. };
        Vec3::new(
            x + side * (map::COLUMNS[SPANS[span].0][2] + 1.72),
            y + 1.64,
            z,
        )
    }

    #[test]
    fn looking_away_or_leaving_the_bank_returns_normal_view() {
        let eye = Vec3::new(9.25, 8.57, 10.);
        let v = BTreeMap::from([("mountain.active".into(), 1), ("terra.focus".into(), 56)]);
        for ray in [Vec3::X, Vec3::Z, Vec3::Y, -Vec3::Y] {
            assert_eq!(focus(eye, ray, &v, false), Mat4::IDENTITY);
        }
        assert_eq!(
            focus(eye, -Vec3::X, &BTreeMap::new(), false),
            Mat4::IDENTITY
        );
    }

    #[test]
    fn eyes_only_wake_on_the_completed_bridge() {
        assert_eq!(aperture(false, 0, false), 0.);
        assert_eq!(aperture(false, 0, true), 0.);
        assert_eq!(aperture(true, 72, false), 0.);
        assert_eq!(aperture(true, 72, true), 1.);
        assert_eq!(aperture(true, 0, false), 1.);
        assert!((0.35..0.65).contains(&aperture(true, 48, false)));
        for n in 1..=72 {
            assert!(aperture(true, n, false) <= aperture(true, n - 1, false));
        }
    }

    #[test]
    fn lock_requires_every_stone_in_the_crossing() {
        for (first, last) in SPANS {
            let count = last + 1 - first;
            let flat = (0..count).fold(0, |a, i| a | (1 << (2 * i)));
            assert!(level(flat, count));
            for i in 0..count {
                assert!(!level(flat - (1 << (2 * i)), count));
                assert!(!level(flat + (1 << (2 * i)), count));
            }
        }
    }

    #[test]
    fn moving_rim_matches_the_simulated_deck() {
        assert_eq!(lift(18), 0.);
        assert_eq!(lift(9), 0.5);
        assert_eq!(lift(0), 1.);
        for i in 1..=18 {
            assert!(lift(i) < lift(i - 1));
        }
    }
}
