//! Side-on and overhead pose mixer. The controller alone owns support and translation.
//! Sample the shared skin in local joint space, before computing its palette.
use engine_core::animation::{
    AnimationAsset, AnimationPose, LocalTrs, MotionMode, animated_bounds, blend_poses, global_pose,
    mesh_local_palette, sample_local,
};
use glam::{Mat4, Quat, Vec3};
use runtime::{EntityKey, scene::Scene};
use std::{collections::BTreeMap, f32::consts::FRAC_PI_2, sync::Arc};

const CITY: &str = "fd94bb67-c207-4d27-ada0-7b66316288a4";
const CAVERNS: &str = "8e27ffaf-80b2-4246-9b8e-a5e20d66adcf";

#[derive(Default)]
pub(crate) struct Blend {
    tick: Option<i32>,
    x: i32,
    z: i32,
    city: bool,
    twist: f32,
    yaw: f32,
    direction: f32,
    clock: f32,
    stride: f32,
    air: bool,
    hover: bool,
    land_age: f32,
    switch_age: f32,
    local: Vec<LocalTrs>,
}

fn sample(asset: &AnimationAsset, name: &str, phase: f32) -> Result<Vec<LocalTrs>, String> {
    let index = asset
        .clips
        .iter()
        .position(|c| c.name == name)
        .ok_or_else(|| format!("Missing Caverns clip {name}"))?;
    sample_local(
        asset,
        index,
        (phase.clamp(0., 1.) * asset.clips[index].duration_seconds) as f64,
    )
}

impl Blend {
    pub(crate) fn apply(
        &mut self,
        scene: &mut Scene,
        id: &str,
        values: &BTreeMap<String, i32>,
    ) -> Result<(), String> {
        if id != CAVERNS && id != CITY {
            if self.tick.is_some() {
                *self = Self::default();
            }
            return Ok(());
        }
        if self.city != (id == CITY) {
            *self = Self {
                city: id == CITY,
                ..Self::default()
            };
        }
        let key = EntityKey::new(if self.city {
            "city-mage"
        } else {
            "cavern-hero"
        })?;
        let Some(entity) = scene.entity_by_key(&key) else {
            return Ok(());
        };
        let Some(model) = scene.get_mut(entity) else {
            return Ok(());
        };
        let Some(asset) = model.model().animation_asset().cloned() else {
            return Ok(());
        };
        if self.city {
            self.advance_city(&asset, values)?;
        } else {
            self.advance(&asset, values)?;
        }
        model.transform_mut().rotation[1] = self.yaw;
        let pose = self.pose(asset, model.transform().matrix())?;
        model.set_animation_pose(&pose, false)
    }

    fn advance_city(
        &mut self,
        asset: &AnimationAsset,
        values: &BTreeMap<String, i32>,
    ) -> Result<(), String> {
        let get = |k: &str| values.get(k).copied().unwrap_or_default();
        let tick = get("city.tick");
        let (x, z) = (get("city.x"), get("city.z"));
        let jump = get("city.jump");
        let air = jump > 0;
        let hover = get("city.hover") == 1;
        let aim = (get("city.aimx") as f32).atan2(get("city.aimz") as f32);
        let reset = self
            .tick
            .is_none_or(|t| tick < t || self.x.abs_diff(x) > 4000 || self.z.abs_diff(z) > 4000);
        if reset {
            *self = Self {
                city: true,
                x,
                z,
                air,
                hover,
                yaw: aim,
                land_age: 1.,
                ..Self::default()
            };
        } else if self.tick == Some(tick) {
            return Ok(());
        }
        let dt = (tick - self.tick.unwrap_or(tick)).clamp(0, 12) as f32 / 60.;
        let (dx, dz) = ((x - self.x) as f32 / 1000., (z - self.z) as f32 / 1000.);
        let distance = dx.hypot(dz);
        self.tick = Some(tick);
        self.x = x;
        self.z = z;
        self.clock += dt;
        self.land_age = if self.air && !air {
            0.
        } else {
            self.land_age + dt
        };
        self.air = air;
        self.hover = hover;
        // Turn the feet towards travel while preserving aim. Reverse the walk
        // phase when retreating so a backward step does not spin the body.
        let wrap = |angle: f32| angle.sin().atan2(angle.cos());
        let mut travel = wrap(dx.atan2(dz) - aim);
        let back = travel.abs() > FRAC_PI_2;
        if back {
            travel = wrap(travel + std::f32::consts::PI);
        }
        let base = aim
            + if distance > 0.001 {
                travel.clamp(-0.85, 0.85)
            } else {
                0.
            };
        self.yaw = wrap(self.yaw + wrap(base - self.yaw).clamp(-dt * 18., dt * 18.));
        self.twist = wrap(aim - self.yaw).clamp(-1., 1.);
        let mut target = if air {
            sample(asset, "Jump", 0.265 + (1. - jump as f32 / 46.) * 0.515)?
        } else if hover {
            sample(asset, "VeloraHover", (self.clock * 0.75).fract())?
        } else {
            self.stride = (self.stride + distance / if back { -2.4 } else { 2.4 }).rem_euclid(1.);
            let ground = if distance > 0.001 {
                sample(asset, "Walk", self.stride)?
            } else {
                sample(asset, "Idle", (self.clock * 0.375).fract())?
            };
            if self.land_age < 0.16 {
                blend_poses(
                    &sample(asset, "Land", self.land_age / 0.32)?,
                    &ground,
                    self.land_age / 0.16,
                )?
            } else {
                ground
            }
        };
        let cast = get("city.cast");
        let gesture = if cast > 30 {
            Some(("IgnisSweep", (60 - cast) as f32 / 30.))
        } else if get("city.ward") == 1 {
            Some(("SpeculaReflect", (self.clock * 0.8).fract()))
        } else {
            None
        };
        if let Some((name, phase)) = gesture {
            let upper = sample(asset, name, phase)?;
            for (i, pose) in target.iter_mut().enumerate() {
                let mut ancestor = Some(i);
                while let Some(j) = ancestor {
                    if asset.nodes[j].name.as_deref() == Some("Spine") {
                        *pose = upper[i].clone();
                        break;
                    }
                    ancestor = asset.nodes[j].parent.map(|p| p as usize);
                }
            }
        }
        self.local = if reset {
            target
        } else {
            blend_poses(&self.local, &target, 1. - (-dt * 23.).exp())?
        };
        Ok(())
    }

    fn advance(
        &mut self,
        asset: &AnimationAsset,
        values: &BTreeMap<String, i32>,
    ) -> Result<(), String> {
        let get = |key: &str| values.get(key).copied().unwrap_or(0);
        let tick = get("cav.tick");
        let x = get("cav.x");
        let vx = get("cav.vx") as f32 / 1000.;
        let vy = get("cav.vy") as f32 / 1000.;
        let hover = get("cav.hover") != 0;
        let air = get("cav.ground") == 0 && values.contains_key("cav.ground");
        let reset = self
            .tick
            .is_none_or(|prev| tick < prev || self.x.abs_diff(x) > 4000);
        if reset {
            *self = Self {
                direction: 1.,
                yaw: FRAC_PI_2,
                land_age: 1.,
                switch_age: 1.,
                air,
                hover,
                ..Self::default()
            };
        } else if self.tick == Some(tick) {
            return Ok(());
        }
        let dt = (tick - self.tick.unwrap_or(tick)).clamp(0, 12) as f32 / 60.;
        self.tick = Some(tick);
        self.x = x;
        self.clock += dt;
        if vx.abs() > 0.12 {
            self.direction = vx.signum();
        }
        let step = dt * 22.;
        self.yaw += (self.direction * FRAC_PI_2 - self.yaw).clamp(-step, step);
        if !air && !hover {
            self.stride = (self.stride + dt * vx.abs() / 1.87).fract();
        }
        self.land_age = if self.air && !air {
            0.
        } else {
            self.land_age + dt
        };
        self.switch_age = if self.hover != hover {
            0.
        } else {
            self.switch_age + dt
        };
        self.air = air;
        self.hover = hover;
        let speed = vx.abs();
        let mut target = if air {
            // Jump was authored with lift at frame 6 and contact at frame 20.
            let rise = sample(asset, "Jump", (0.53 - vy * 0.036).clamp(0.265, 0.78))?;
            let fall = sample(asset, "Fall", (self.clock * 2.).fract())?;
            blend_poses(&rise, &fall, (-vy / 3.5).clamp(0., 1.))?
        } else if get("cav.duck") != 0 {
            let low = sample(asset, "Crouch", 1.)?;
            blend_poses(
                &low,
                &sample(asset, "Sneak", self.stride)?,
                (speed / 1.6).min(1.),
            )?
        } else if hover {
            let glide = sample(asset, "VeloraHover", (self.clock * 0.75).fract())?;
            if self.switch_age < 0.29 {
                let lift = sample(asset, "VeloraStart", self.switch_age / 0.29)?;
                blend_poses(
                    &lift,
                    &glide,
                    ((self.switch_age - 0.12) / 0.17).clamp(0., 1.),
                )?
            } else {
                glide
            }
        } else {
            let idle = sample(asset, "Idle", (self.clock * 0.375).fract())?;
            let walk = sample(asset, "Walk", self.stride)?;
            let ground = blend_poses(&idle, &walk, (speed / 2.5).min(1.))?;
            if self.switch_age < 0.24 {
                let stop = sample(asset, "VeloraStop", self.switch_age / 0.24)?;
                blend_poses(&stop, &ground, self.switch_age / 0.24)?
            } else {
                ground
            }
        };
        if !air && self.land_age < 0.24 {
            let land = sample(asset, "Land", self.land_age / 0.32)?;
            // A moving landing absorbs weight without locking both feet
            // for a full standing recovery, especially on the violet shelf.
            let moving = (speed / 3.2).min(1.);
            let recovery = 0.24 - 0.095 * moving;
            let weight = (1. - self.land_age / recovery).max(0.) * (1. - 0.38 * moving);
            target = blend_poses(&target, &land, weight)?;
        }
        // Exponential follow is independent of the render rate. For joints
        // on a continuous gait keep the response quick enough to read footfall.
        self.local = if reset {
            target
        } else {
            blend_poses(
                &self.local,
                &target,
                1. - (-dt * if self.land_age < 0.09 { 29. } else { 21. }).exp(),
            )?
        };
        Ok(())
    }

    fn pose(&self, asset: Arc<AnimationAsset>, placement: Mat4) -> Result<AnimationPose, String> {
        let mut local = self.local.clone();
        if self.city
            && let Some(i) = asset
                .nodes
                .iter()
                .position(|n| n.name.as_deref() == Some("Spine"))
        {
            let globals = global_pose(&asset, &local)?;
            let parent = asset.nodes[i]
                .parent
                .map_or(Mat4::IDENTITY, |p| globals[p as usize]);
            let (_, base, _) = parent.to_scale_rotation_translation();
            let q = base.inverse()
                * Quat::from_rotation_y(self.twist)
                * base
                * Quat::from_array(local[i].rotation_xyzw);
            local[i].rotation_xyzw = q.normalize().to_array();
        }
        // Override only the book parent. The cover, pages and both bottles
        // inherit this frame together, independent of arm swing.
        if let Some(i) = asset
            .nodes
            .iter()
            .position(|n| n.name.as_deref() == Some("Book.L"))
        {
            let globals = global_pose(&asset, &local)?;
            let parent = asset.nodes[i]
                .parent
                .map_or(Mat4::IDENTITY, |p| globals[p as usize]);
            let hover = 1.38 + 0.042 * (self.clock * 3.7).sin();
            let anchor = Vec3::new(-0.88 * self.yaw.sin(), hover, 0.37 + 0.28 * self.yaw.cos());
            let upright = if self.city {
                Mat4::from_rotation_translation(
                    Quat::from_rotation_x(-1.1),
                    Vec3::new(0.78, hover, -0.2),
                )
            } else {
                Mat4::from_rotation_y(-self.yaw)
                    * Mat4::from_rotation_translation(
                        Quat::from_rotation_z(0.09 * self.yaw.sin()),
                        anchor,
                    )
            };
            let (scale, rotation, translation) =
                (parent.inverse() * upright).to_scale_rotation_translation();
            local[i] = LocalTrs {
                scale: scale.to_array(),
                rotation_xyzw: rotation.normalize().to_array(),
                translation: translation.to_array(),
            };
        }
        let globals = global_pose(&asset, &local)?;
        let palette = mesh_local_palette(&asset, &globals)?;
        let bounds = animated_bounds(&asset, &globals, placement)?;
        let mesh_matrix = globals[asset.skin.mesh_node as usize];
        let tick = self.tick.unwrap_or(0).max(0) as u64;
        Ok(AnimationPose {
            asset,
            local,
            globals,
            palette,
            bounds,
            mesh_matrix,
            elapsed_ticks: tick,
            clip_index: 7,
            mode: if self.air {
                MotionMode::Air
            } else {
                MotionMode::Walk
            },
            revision: tick,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cavern_mixer_crossfades_the_shipped_rig() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../assets/models/magician/MagicianNull.glb");
        let asset =
            Arc::new(bridge::animation_asset::decode(&std::fs::read(path).unwrap()).unwrap());
        let book = asset
            .nodes
            .iter()
            .position(|n| n.name.as_deref() == Some("Book.L"))
            .unwrap();
        let mut mixer = Blend::default();
        let mut previous: Option<AnimationPose> = None;
        for tick in 0..180 {
            let air = (56..99).contains(&tick);
            let state = BTreeMap::from([
                ("cav.tick".into(), tick),
                ("cav.ground".into(), (!air) as i32),
                ("cav.hover".into(), (29..110).contains(&tick) as i32),
                ("cav.duck".into(), (145..166).contains(&tick) as i32),
                (
                    "cav.vx".into(),
                    match tick {
                        0..=9 => 0,
                        10..=28 => 3200,
                        29..=109 => 7200,
                        _ => -1600,
                    },
                ),
                ("cav.vy".into(), if air { (77 - tick) * 330 } else { 0 }),
            ]);
            mixer.advance(&asset, &state).unwrap();
            let facing = Mat4::from_rotation_y(mixer.yaw);
            let pose = mixer.pose(asset.clone(), facing).unwrap();
            let anchor = facing * pose.globals[book];
            assert!(anchor.z_axis.z > 0.99 && anchor.w_axis.y > 1.3);
            assert!(pose.palette.iter().all(Mat4::is_finite));
            if let Some(prev) = previous {
                for (i, (a, b)) in prev.local.iter().zip(&pose.local).enumerate() {
                    if i != book {
                        let delta = Quat::from_array(a.rotation_xyzw)
                            .angle_between(Quat::from_array(b.rotation_xyzw));
                        assert!(delta < 1.3, "abrupt joint {i} at {tick}: {delta}");
                    }
                }
            }
            previous = Some(pose);
        }
        assert!((mixer.yaw + FRAC_PI_2).abs() < 0.001);
        mixer.advance(&asset, &BTreeMap::new()).unwrap();
        assert_eq!(mixer.yaw, FRAC_PI_2);
    }
}
