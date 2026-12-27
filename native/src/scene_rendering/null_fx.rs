//! Native encounter presentation. All decisions and hit volumes remain script-owned.
mod drift;
pub(crate) mod skins;
use super::lake::{self, Draw};
use glam::{Mat4, Quat, Vec3};
use renderer::vulkan::RenderObject;
use runtime::{
    EntityKey,
    scene::{RenderVisibility, Scene},
};
use std::{collections::BTreeMap, sync::Arc};

const VALLEY: &str = "646b333c-b1c7-5c5b-a6ea-c4e0c7519c12";
const FOREST: &str = "94e5f738-3bba-4e53-97c4-9245c135e403";
const MOUNTAINS: &str = "35b6c41b-38cb-4889-90e8-6da264305faa";
const CITY: &str = "fd94bb67-c207-4d27-ada0-7b66316288a4";
const CAVES: &str = "8e27ffaf-80b2-4246-9b8e-a5e20d66adcf";
const MIST: &str = "6fc8e29f-6896-5c7d-a58f-d5f5bc938440";
const DEER: &str = "1157fcff-355f-5dc2-98d9-b43c23e7b758";
const INK: [f32; 4] = [0.17, 0.034, 0.32, 1.];
const FLASH: [f32; 4] = [0.94, 0.5, 1., 1.];

// Retain the editor fallback and suppress its combined shard groups and fog
// only for the native draw pass, where we can animate individual transforms.
pub(super) fn prepare(visibility: &mut RenderVisibility, id: &str) {
    let keys: &[&str] = match id {
        VALLEY => &[
            MIST,
            "0613f75d-7ce8-50e6-87d2-15242b159887",
            "cloud-coil",
            "cloud-wake",
            "cloud-thin",
            "cloud-trace",
            "cloud-thin-shards",
            "cloud-trace-shards",
        ],
        FOREST => &["forest-cloud"],
        MOUNTAINS => &["mountain-cloud"],
        _ => return,
    };
    let hidden = Arc::make_mut(visibility.excluded_meshes.get_or_insert_with(Arc::default));
    for key in keys {
        hidden.insert(EntityKey::new(*key).unwrap());
    }
}

fn position(scene: &Scene, key: &str) -> Option<Vec3> {
    let id = scene.entity_by_key(&EntityKey::new(key).ok()?)?;
    Some(scene.world_matrix(id).ok()?.w_axis.truncate())
}

// Use the same centered beam as impact::Stream. The script decides whether
// it hit, this only places chips on the nearest visible side of the shell.
fn impact_offset(scene: &Scene, center: Vec3, radius: f32) -> Option<Vec3> {
    let beam = scene.entity_by_key(&EntityKey::new("paint-stream").ok()?)?;
    let camera = scene
        .world_matrix(scene.entity_by_key(scene.parent(beam)?)?)
        .ok()?;
    let ray = -camera.z_axis.truncate().normalize_or_zero();
    let delta = camera.w_axis.truncate() - center;
    let closest = delta - ray * delta.dot(ray);
    let depth = (radius * radius - closest.length_squared()).max(0.).sqrt();
    Some(closest.clamp_length_max(radius) - ray * depth)
}

#[derive(Default)]
pub(crate) struct NullFx {
    scene: String,
    previous_hp: i32,
    last_hit: Option<f32>,
    fracture: drift::Fracture,
    hit_offset: Vec3,
    last_center: Vec3,
    last_strength: f32,
    mask: i32,
    collapse: [Option<f32>; 3],
}

struct Frame<'a> {
    state: &'a BTreeMap<String, i32>,
    eye: Vec3,
    time: f32,
    drift: f32,
    low: bool,
}
impl Frame<'_> {
    fn get(&self, k: &str) -> i32 {
        self.state.get(k).copied().unwrap_or_default()
    }
}

fn ribs(scene: &Scene, body: &str, id: &str) -> Option<Vec3> {
    let h = scene.entity_by_key(&EntityKey::new(body).ok()?)?;
    let model = scene.get(h)?;
    let rig = model.model().animation_asset()?;
    let name = if id == VALLEY { "Chest_M" } else { "Body" };
    let i = rig
        .skin
        .joints
        .iter()
        .position(|&j| rig.nodes[j as usize].name.as_deref() == Some(name))?;
    let world = scene.world_matrix(h).ok()?
        * model.animation_mesh_matrix()
        * Mat4::from_cols_array(model.animation_palette()?.get(i)?);
    let y = match id {
        FOREST => 1.24,
        MOUNTAINS => 0.87,
        _ => 1.06,
    };
    Some(world.transform_point3(Vec3::Y * y))
}
impl NullFx {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn append<'a>(
        &mut self,
        scene: &'a Scene,
        library: &'a skins::Library,
        objects: &mut Vec<RenderObject<'a>>,
        fog: &mut super::ambience::Frame<'_>,
        id: &str,
        state: &BTreeMap<String, i32>,
        eye: Vec3,
        time: f32,
        reduce: bool,
        low: bool,
    ) {
        if self.scene != id {
            *self = Self {
                scene: id.to_owned(),
                ..Self::default()
            };
        }
        let frame = Frame {
            state,
            eye,
            time,
            drift: if reduce { 0. } else { time },
            low,
        };
        let mut draw = Draw { scene, objects };
        match id {
            VALLEY => self.animal(
                library,
                &mut draw,
                &frame,
                "deer",
                DEER,
                fog,
                "valley_solved",
                30.,
                1.,
                60.,
            ),
            FOREST => self.animal(
                library,
                &mut draw,
                &frame,
                "horse",
                "forest-horse",
                fog,
                "forest.solved",
                40.,
                1.21,
                72.,
            ),
            MOUNTAINS => self.animal(
                library,
                &mut draw,
                &frame,
                "goat",
                "mountain-goat",
                fog,
                "mountain.solved",
                50.,
                0.83,
                66.,
            ),
            lake::ID => self.echoes(&mut draw, &frame, false),
            CITY => {
                self.echoes(&mut draw, &frame, true);
                bull(&mut draw, &frame, fog, library);
            }
            CAVES => caverns(&mut draw, &frame),
            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn animal<'a>(
        &mut self,
        library: &'a skins::Library,
        d: &mut Draw<'a, '_>,
        f: &Frame,
        name: &str,
        body: &str,
        fog: &mut super::ambience::Frame<'_>,
        solved: &str,
        max: f32,
        size: f32,
        warn_ticks: f32,
    ) {
        let val = |key: &str| f.get(&format!("{name}.{key}"));
        let hp = if f.get(solved) != 0 || val("dead") != 0 {
            0
        } else {
            val("hp")
        };
        let damaged = hp < self.previous_hp && f.get(solved) == 0;
        let fracture = damaged && crate::contact_time::fractured(self.previous_hp, hp, max as i32);
        if hp > self.previous_hp || hp == 0 {
            self.fracture = drift::Fracture::default();
            self.last_hit = None;
        }
        if hp == 0 && self.previous_hp > 0 {
            self.collapse[0] = Some(f.time);
        }
        self.previous_hp = hp;
        if hp > 0 {
            self.collapse[0] = None;
            let Some(base) = position(d.scene, body) else {
                return;
            };
            self.last_center = ribs(d.scene, body, &self.scene).unwrap_or(base + Vec3::Y * size);
            self.last_strength = drift::strength(hp, max as i32);
        }
        let remaining = if hp > 0 {
            1.
        } else {
            fade(self.collapse[0], f.time, 0.43)
        };
        let center = self.last_center;
        if remaining <= 0. || center.distance_squared(f.eye) > 36. * 36. {
            return;
        }
        let strength = self.last_strength;

        let mode = val("ai.mode");
        let warn = match mode {
            4 => (1. - val("ai.timer") as f32 / warn_ticks).clamp(0., 1.),
            5 => 1.,
            6 => ((val("ai.timer") as f32 - 108.) / 12.).clamp(0., 1.),
            _ => 0.,
        };
        // Commit to the heading on the same tick as the planted foreleg.
        let locked = mode == 4 && val("ai.timer") <= 30;
        let deflected = mode == 9 && super::animal_motion::ward_recoil(f.state);
        let launch = if mode == 5 { 1. } else { 0. };
        let facing = Quat::from_rotation_y(val("ai.yaw") as f32 * 0.001);

        let t = f.drift;
        let radius = size * remaining;
        let low = f.low || center.distance_squared(f.eye) > 18. * 18.;
        if damaged {
            self.last_hit = Some(f.time);
            self.hit_offset = impact_offset(d.scene, center, 0.69 * size)
                .unwrap_or_else(|| (f.eye - center).normalize_or_zero() * 0.69 * size);
        }
        if fracture {
            self.fracture = drift::Fracture::at(f.time, center, self.hit_offset);
        }
        let hit = fade(self.last_hit, f.time, 0.2);
        let incoming = self.hit_offset.normalize_or_zero();
        // Depth-tested mist at staggered depths around the ribs. Keep the
        // close approach clear even when the camera crosses the charge.
        let proximity = ((center.distance(f.eye) - 0.85 * size) / size).clamp(0., 1.);
        if locked || deflected {
            let color = if deflected {
                [0.16, 1., 0.68]
            } else {
                [1., 0.16, 0.32]
            };
            let timer = val("ai.timer") as f32;
            let intensity = if fog.reduced {
                0.62
            } else if deflected {
                (timer / 18.).clamp(0., 1.)
            } else {
                0.48 + 0.42 * ((timer - 20.) / 10.).clamp(0., 1.)
            };
            for side in [-1., 1.] {
                let p = center + facing * Vec3::new(side * 0.38, 0.08, 0.62) * radius;
                fog.glow(p, size * 0.49, color, intensity * proximity * remaining);
            }
        }
        self.fracture
            .append(d, f, fog, library.shard.as_deref(), size, proximity);
        let count = if low { 12 } else { 24 };
        for i in 0..count {
            let seed = i as f32 * 2.39996;
            let sign = if i % 2 == 0 { -1. } else { 1. };
            let phase = seed + t * (0.52 + 0.25 * seed.sin()) * sign;
            let off = Vec3::new(
                0.56 * phase.cos(),
                0.39 * (phase * 1.6 + seed).sin(),
                (0.88 + launch * 0.28) * phase.sin() - 0.24 * warn,
            );
            let gap = incoming.cross(Vec3::Y).normalize_or_zero() * (sign * hit * 0.48);
            // Dense rim around the coat, with translucent vapor curling
            // across the chest. Keep the antlers and hooves clear.
            let veil = i < if low { 3 } else { 6 };
            let offset = if veil {
                Vec3::new(
                    sign * (0.25 + 0.17 * phase.sin()),
                    0.19 * phase.cos() - 0.06,
                    0.88 + 0.13 * phase.sin() - 0.24 * warn,
                )
            } else {
                off
            };
            let p = center + (facing * offset * (1. - 0.14 * warn) + gap) * radius;
            let width = (if veil { 1.22 } else { 1.63 + 0.37 * seed.cos() })
                * radius
                * (0.55 + 0.45 * strength);
            let shade = if deflected && veil {
                [0.025, 0.34, 0.28]
            } else if locked && veil {
                [0.39, 0.014, 0.16]
            } else if i % 5 == 0 {
                [0.16 + warn * 0.16, 0.012, 0.32]
            } else {
                [0.034, 0.005, 0.086]
            };
            let prior = fog.out.len();
            fog.mist(
                p,
                width,
                shade,
                (if veil {
                    0.24
                } else if low {
                    0.62
                } else {
                    0.49
                }) * remaining
                    * strength
                    * proximity
                    * (1. - hit * 0.51),
            );
            if let Some(sample) = fog.out.get_mut(prior) {
                sample.rotation_radians = seed + sign * t * 0.38;
            }
        }
        if proximity <= 0.01 {
            return;
        }
        drift::rise(
            d,
            f,
            fog,
            library.shard.as_deref(),
            center,
            facing,
            size,
            strength * remaining * proximity,
            false,
        );
        if hit > 0. {
            let u = 1. - hit;
            for sign in [-1., 1.] {
                let p = center
                    + self.hit_offset
                    + size
                        * (incoming.cross(Vec3::Y) * sign * u * 0.47
                            + Vec3::Y * u * (0.9 - 0.68 * u));
                d.model(
                    "paint-tail-0",
                    Mat4::from_scale_rotation_translation(
                        Vec3::new(0.04, 0.09, 0.05) * hit,
                        Quat::from_rotation_z(u * sign * 5.),
                        p,
                    ),
                    FLASH,
                    true,
                    false,
                );
            }
        }
    }

    fn echoes(&mut self, d: &mut Draw, f: &Frame, city: bool) {
        const STREET: [Vec3; 2] = [Vec3::new(-24.6, 1.7, -6.2), Vec3::new(25.23, 1.7, 3.68)];
        // City records defeated echoes. Lake records the living ones.
        let (mask, centers, sender, wind, bolt) = if city {
            (
                if f.get("city.solved") == 1 {
                    0
                } else {
                    !f.get("city.echo") & 3
                },
                STREET.as_slice(),
                f.get("city.side"),
                f.get("city.wind") as f32 / 66.,
                f.get("city.bolt"),
            )
        } else {
            (
                f.get("lake.echo"),
                lake::ECHOES.as_slice(),
                f.get("lake.sender") - 1,
                f.get("lake.wind") as f32 / 72.,
                f.get("lake.bolt"),
            )
        };
        for (i, &center) in centers.iter().enumerate() {
            let bit = 1 << i;
            let alive = mask & bit != 0;
            if alive {
                self.collapse[i] = None;
            } else if self.mask & bit != 0 {
                self.collapse[i] = Some(f.time);
            }
            let r = if alive {
                1.
            } else {
                fade(self.collapse[i], f.time, 0.35)
            };
            if r <= 0. {
                continue;
            }
            if !city {
                lake::Motion {
                    eye: f.eye,
                    state: f.state,
                    clock: f.drift,
                    low: f.low,
                    reduced: f.drift == 0.,
                }.echo(d, i, alive, r);
                continue;
            }
            let casting = alive && sender == i as i32 && wind > 0.;
            let charge = if casting { 1. - wind } else { 0. };
            let exposed = alive && sender == i as i32 && bolt != 0;
            let lift = if city && casting { 0.5 } else { 0. };
            let p = center + Vec3::Y * (lift + 0.055 * (f.drift * 1.8 + i as f32).sin());
            let away = p - f.eye;
            let face = if city {
                Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)
            } else {
                Quat::from_rotation_y(away.x.atan2(away.z))
            };
            let key = if city { "city-bolt" } else { "lake-spark" };
            let unit = if city { 3. } else { 1. };
            let radius = if city { 1.3 } else { 0.54 };
            let ring_center = if city {
                p + Vec3::Y * 2.58 * r
            } else {
                p - away.normalize_or_zero() * 0.8 * r
            };
            if city && !alive {
                // The authored City mesh vanishes on the defeat tick. Shrink
                // a transient copy about its torso during the ring collapse.
                d.model(
                    if i == 0 { "city-echo-0" } else { "city-echo-1" },
                    Mat4::from_scale_rotation_translation(
                        Vec3::splat(r),
                        Quat::IDENTITY,
                        p - Vec3::Y * 1.7 * r,
                    ),
                    [1.; 4],
                    true,
                    false,
                );
            }
            let tint = if exposed || !alive {
                [0.32, 0.95, 1., 1.]
            } else if casting {
                FLASH
            } else {
                INK
            };
            let count = if f.low { 6 } else { 10 };
            for j in 0..count {
                let a = j as f32 * std::f32::consts::TAU / count as f32 + f.drift * 2.;
                let (sin, cos) = a.sin_cos();
                let offset = face * Vec3::new(cos, sin, 0.) * radius * r * (1. - charge * 0.74);
                let scale =
                    Vec3::new(0.05, if exposed { 0.24 } else { 0.101 }, 0.055) * unit * radius * r;
                d.model(
                    key,
                    Mat4::from_scale_rotation_translation(
                        scale,
                        face * Quat::from_rotation_z(a),
                        ring_center + offset,
                    ),
                    tint,
                    true,
                    !city,
                );
            }
            if casting {
                let size = radius * unit * (0.05 + 0.18 * charge);
                d.model(
                    key,
                    Mat4::from_scale_rotation_translation(Vec3::splat(size), face, ring_center),
                    FLASH,
                    true,
                    !city,
                );
            }
        }
        self.mask = mask;
    }
}

fn fade(start: Option<f32>, now: f32, duration: f32) -> f32 {
    start
        .filter(|&t| t <= now)
        .map_or(0., |t| (1. - (now - t) / duration).max(0.))
}

fn bull<'a>(
    d: &mut Draw<'a, '_>,
    f: &Frame,
    fog: &mut super::ambience::Frame<'_>,
    library: &'a skins::Library,
) {
    if f.get("city.solved") != 0 {
        return;
    }
    let Some(p) = position(d.scene, "city-bull") else {
        return;
    };
    let yaw = -(f.get("city.dirz") as f32).atan2(f.get("city.dirx") as f32);
    let turn = Quat::from_rotation_y(yaw);
    let pressure = match f.get("city.bull") {
        1 => 1. - f.get("city.delay") as f32 / 90.,
        2 => 1.,
        _ => 0.,
    };
    let center = p + Vec3::Y * 1.45;
    drift::rise(
        d,
        f,
        fog,
        library.shard.as_deref(),
        center,
        turn * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
        1.52,
        1.,
        true,
    );
    for i in 0..if f.low { 5 } else { 10 } {
        let phase = i as f32 * 2.4 + f.drift * 0.6;
        let off = Vec3::new(
            1.65 * phase.cos() - pressure * 0.55,
            0.36 * (phase * 2.).sin(),
            1.16 * phase.sin(),
        );
        fog.mist(center + turn * off, 2.05, [0.08, 0.012, 0.18], 0.48);
    }
    if pressure <= 0. {
        return;
    }
    for i in 0..if f.low { 3 } else { 6 } {
        let u = (i as f32 * 0.37 + f.drift * 1.8).fract();
        let off = Vec3::new(-1.38 - 1.64 * u, 1.7 + u, 0.5 * (i as f32 * 2.4).sin());
        let size = Vec3::new(1.48, 0.84, 0.89) * (1. - u) * pressure;
        d.model(
            "city-bolt",
            Mat4::from_scale_rotation_translation(size, turn, p + turn * off),
            [0.09, 0.024, 0.14, 1.],
            true,
            false,
        );
    }
}

fn caverns(d: &mut Draw, f: &Frame) {
    if f.get("caverns.solved") != 0 {
        return;
    }
    for (i, key) in ["cavern-giant", "cavern-climber", "cavern-worm"]
        .iter()
        .enumerate()
    {
        if f.get("cav.phase") <= i as i32 {
            continue;
        }
        let Some(p) = position(d.scene, key) else {
            continue;
        };
        // Shed chips on the trailing side, away from the marked strike area.
        for j in 0..if f.low { 2 } else { 4 } {
            let a = j as f32 * 2.4 + i as f32;
            let u = (f.drift * 0.95 + j as f32 * 0.25).fract();
            let off = Vec3::new(
                -0.52 - 1.75 * u,
                if i == 1 {
                    -0.8 * u
                } else {
                    1.24 + 0.69 * a.sin() + u
                },
                0.58 * a.cos(),
            );
            let size = Vec3::new(0.37, 0.16, 0.23) * (std::f32::consts::PI * u).sin().max(0.01);
            d.model(
                "cavern-stone",
                Mat4::from_scale_rotation_translation(
                    size,
                    Quat::from_rotation_z(u * 4. + a),
                    p + off,
                ),
                INK,
                true,
                false,
            );
        }
    }
}

#[test]
fn rib_anchors_exist_on_every_shipped_rig() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/models");
    for (model, names) in [
        (
            "creatures/GardenDeer.glb",
            &["Neck_M", "Chest_M", "Spine2_M", "Spine1_M", "Root_M"][..],
        ),
        ("encounters/Bay.glb", &["Neck", "Body"][..]),
        ("encounters/Goat.glb", &["Neck", "Body"][..]),
    ] {
        let bytes = std::fs::read(root.join(model)).unwrap();
        let rig = bridge::animation_asset::decode(&bytes).unwrap();
        for name in names {
            assert!(
                rig.skin
                    .joints
                    .iter()
                    .any(|&j| rig.nodes[j as usize].name.as_deref() == Some(*name)),
                "Missing {name} on {model}"
            );
        }
    }
}

#[test]
fn transitions_end_without_replaying_on_clock_reset() {
    assert_eq!(fade(None, 2., 0.2), 0.);
    assert_eq!(fade(Some(2.), 2., 0.2), 1.);
    assert!((fade(Some(2.), 2.1, 0.2) - 0.5).abs() < 0.001);
    assert_eq!(fade(Some(2.), 2.5, 0.2), 0.);
    assert_eq!(fade(Some(2.), 0., 0.2), 0.);
}
