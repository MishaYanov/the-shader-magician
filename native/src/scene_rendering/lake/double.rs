//! One shared rig, two independent clocks. The extra stride exists only in
//! the water pass. Hit tests and bolt timing stay in the Lake script.
use super::motion::ease;
use super::route::{self, Intent};
use super::{Draw, ECHOES, GOLD, Motion, SILVER};
use engine_core::animation::{
    AnimationAsset, LocalTrs, blend_poses,
};
use glam::{Mat4, Quat, Vec3};
use crate::scene_rendering::magician::{Skin, bend, joint, pose, skin};
use renderer::vulkan::{ModelPushConstants, RenderObject};
use runtime::EntityKey;
use std::f32::consts::PI;
mod glass;
mod shot;
use shot::Shot;
pub(in crate::scene_rendering) use shot::stage;

const WHITE: [f32; 4] = [0.94, 0.98, 1., 1.];
const IRIS: [f32; 4] = [0.57, 0.36, 1., 1.];
const SIZE: f32 = 1.24;
fn ramp(t: f32, a: f32, b: f32) -> f32 {
    ease((t - a) / (b - a))
}
fn yaw(to: Vec3) -> f32 {
    to.x.atan2(to.z)
}
pub(in crate::scene_rendering) struct Actor {
    bones: Vec<[f32; 16]>,
    matrix: Mat4,
    foot: Vec3,
    tip: Vec3,
    direct: bool,
    mirror: bool,
    ink: f32,
    power: f32,
    locked: bool,
    crack: f32,
    slot: Option<usize>,
}
impl Actor {
    fn new(
        asset: &AnimationAsset,
        local: &[LocalTrs],
        foot: Vec3,
        angle: f32,
        size: f32,
    ) -> Result<Self, String> {
        let world = Mat4::from_scale_rotation_translation(
            Vec3::splat(size),
            Quat::from_rotation_y(angle),
            foot,
        );
        let Skin {matrix, tip, bones} = skin(asset,local,world)?;
        Ok(Self {
            bones,
            matrix,
            foot,
            tip,
            direct: true,
            mirror: true,
            ink: 1.,
            power: 0.,
            locked: false,
            crack: 0.,
            slot: None,
        })
    }
}

impl Motion<'_> {
    fn adversary(
        &self,
        asset: &AnimationAsset,
        i: usize,
        center: Vec3,
        shards: i32,
    ) -> Result<Actor, String> {
        let sender = self.get("lake.sender") == i as i32 + 1;
        let wind = if sender { self.get("lake.wind") } else { 0 };
        let firing = sender && self.get("lake.bolt") == 1;
        let locked = wind > 0 && route::intent(i, wind) == Intent::Commit;
        let target = Vec3::new(self.get("lake.bx") as f32, 0., self.get("lake.bz") as f32) * 0.001;
        let dir = if locked {
            target - center
        } else if firing {
            Vec3::new(self.get("lake.dx") as f32, 0., self.get("lake.dz") as f32)
        } else {
            self.eye - center
        };
        let phase = self.clock * 2.5 + i as f32 * PI;
        let age = (145 - self.get("lake.life")) as f32;
        let idle = pose(asset, "Idle", (phase * 0.13).fract())?;
        let mut local = idle.clone();
        let mut power = 0.;
        let crack = if shards > 0 {
            (route::SHARDS + 1 - shards) as f32 / route::SHARDS as f32
        } else {
            0.
        };
        if shards > 0 {
            local = pose(asset, "Hit", (crack * 1.9).min(0.74))?;
        } else if wind > 0 {
            let w = 1. - wind as f32 / route::WIND as f32;
            let ready = pose(asset, "SpeculaReflect", 6. / 16.)?;
            let cast = pose(
                asset,
                "ChromaBolt",
                (4. * ramp(w, 0., 0.86) + 4. * ramp(w, 0.86, 1.)) / 17.,
            )?;
            local = blend_poses(&ready, &cast, ramp(w, 0., 0.75))?;
            power = 0.19 + 0.81 * ease(w);
        } else if firing && age < 34. {
            let recoil = pose(asset, "ChromaBolt", (8. + 9. * ramp(age, 0., 33.)) / 17.)?;
            local = blend_poses(&recoil, &idle, ramp(age, 18., 34.))?;
            power = 1. - ramp(age, 0., 10.);
        } else if sender && self.get("lake.life") == 0 && self.get("lake.cooldown") > 0 {
            let u = 1. - self.get("lake.cooldown") as f32 / route::STAGGER as f32;
            local = blend_poses(&pose(asset, "Hit", u)?, &idle, ramp(u, 0.52, 1.))?;
        }
        if self.get("stream.hit") == 1 && self.get("lake.mask") & (8 << i) != 0 && !self.reduced {
            let u = (self.get("stream.clock") % 12) as f32 / 12.;
            bend(
                asset,
                &mut local,
                "Chest",
                Quat::from_rotation_x(-0.19 * (u * PI).sin()),
            )?;
        }
        let step = self.get(route::TRACK[i]);
        let speed = self.get(route::SPEED[i]);
        let stun = if sender { self.get("lake.stun") } else { 0 };
        let mut facing = yaw(dir);
        let returning = sender && self.get("lake.bolt") == 2;
        if shards == 0 && returning {
            // Flinch behind the book as the reflected shot closes in.
            let distance = (self.point(["lake.bx", "lake.by", "lake.bz"]) - center).length();
            let brace = ramp(age, 0., 12.).max(1. - ramp(distance, 0.3, 1.5));
            local = blend_poses(&local, &pose(asset, "SpeculaReflect", 0.42)?, brace)?;
            bend(asset, &mut local, "Chest", Quat::from_rotation_x(-0.33 * brace))?;
            bend(asset, &mut local, "Forearm.L", Quat::from_rotation_x(0.61 * brace))?;
        } else if shards == 0 && !sender && i > 0 && self.get("lake.mirror") == 1 {
            // The watching twin copies the guard. The other hand is free
            // to take the charge when the first caster gives it up.
            local = pose(asset, "SpeculaReflect", 6. / 16.)?;
        }
        if shards == 0 && wind > 0 {
            // Each twin winds across the body from a different side.
            let u = 1. - wind as f32 / route::WIND as f32;
            let draw = (u * PI).sin();
            let side = [0., 1., -1.][i];
            bend(asset, &mut local, "Chest",
                Quat::from_rotation_y(0.43 * side * draw)
                    * Quat::from_rotation_x(-0.18 * draw))?;
            bend(asset, &mut local, "Arm.R", Quat::from_rotation_z(0.55 * side * draw))?;
        }
        let mut hover = if self.reduced { 0. } else { 0.052 * phase.sin() };
        if shards == 0 && stun > 0 {
            let fall = route::collapse(stun);
            local = blend_poses(&idle, &pose(asset, "Hit", 0.37)?, fall)?;
            bend(asset, &mut local, "Chest", Quat::from_rotation_x(0.63 * fall))?;
            bend(asset, &mut local, "Arm.R", Quat::from_rotation_z(-0.62 * fall))?;
            bend(asset, &mut local, "Head", Quat::from_rotation_x(0.26 * fall))?;
        } else if shards == 0 && speed != 0 && !self.reduced {
            // The same travelled distance drives the mesh, aim tests and
            // footfalls. Keep the staff hand free throughout the run.
            let gait = pose(asset, if i == 0 { "Walk" } else { "Sprint" },
                (step as f32 / 2140.).rem_euclid(1.))?;
            let speed_weight = (speed.abs() as f32 / 54.).min(1.);
            let walking = blend_poses(&local, &gait, speed_weight)?;
            for name in ["Thigh.L", "Shin.L", "Foot.L", "Thigh.R", "Shin.R", "Foot.R",
                         "Skirt.L", "Skirt.R", "Train"] {
                let bone = joint(asset, name)?;
                local[bone] = walking[bone];
            }
            if i > 0 {
                let previous = Vec3::from_array(route::caster(i, step - speed, 0));
                let tangent = (center - previous).normalize_or_zero();
                let angle = (yaw(tangent) - facing + PI).rem_euclid(2. * PI) - PI;
                let bank = angle.clamp(-1.42, 1.42) * speed_weight;
                facing += bank;
                bend(asset, &mut local, "Chest", Quat::from_rotation_y(-0.46 * bank)
                    * Quat::from_rotation_x(0.33 * speed_weight))?;
                bend(asset, &mut local, "Head", Quat::from_rotation_y(-0.39 * bank))?;
                hover += speed_weight * (-0.52 + 0.095 * (step as f32 * PI / 1070.).sin().abs());
            }
        }
        let mut actor = Actor::new(
            asset,
            &local,
            center - Vec3::Y * (1.74 - hover),
            facing,
            SIZE,
        )?;
        actor.power = power;
        actor.locked = locked;
        actor.crack = crack;
        actor.slot = Some(i);
        Ok(actor)
    }
    pub(super) fn doubles<'a>(
        &self,
        d: &mut Draw<'a, '_>,
        actors: &'a mut Vec<Actor>,
        fog: &mut crate::scene_rendering::ambience::Frame<'_>,
    ) -> Result<Option<Vec3>, String> {
        let intro = self.get("lake.intro");
        if intro == 0
            && ((self.get("lake.bells") == 1 && self.get("lake.witnessed") == 0)
                || (self.get("lake.echo") == 0 && self.get("lake.shards") == 0))
        {
            return Ok(None);
        }
        let item = d
            .scene
            .entity_by_key(&EntityKey::new("lake-echo")?)
            .and_then(|id| d.scene.get(id))
            .ok_or("Missing Lake reflection")?;
        let asset = item
            .model()
            .animation_asset()
            .ok_or("Lake reflection has no rig")?;
        if intro > 0 {
            let shot = Shot::at(intro);
            shot.cast(asset, actors)?;
            self.wake(d, &shot);
        } else {
            for i in 0..ECHOES.len() {
                let broken = if self.get("lake.broken") == i as i32 + 1 {
                    self.get("lake.shards")
                } else {
                    0
                };
                if self.get("lake.echo") & (1 << i) != 0 || broken > 0 {
                    actors.push(self.adversary(asset, i, self.caster(i), broken)?);
                }
            }
        }
        glass::light(actors, fog);
        let mut origin = None;
        for actor in actors.iter() {
            if actor
                .slot
                .is_some_and(|i| i as i32 + 1 == self.get("lake.sender"))
            {
                origin = Some(actor.tip)
            }
            let fade = 1. - ramp(actor.crack, 0.055, 0.61);
            if fade > 0.001 {
                for (index, part) in item.model().parts().iter().enumerate() {
                    let matrix = actor.fracture(index, fade, self.reduced);
                    let mut object = RenderObject::new(
                        part.mesh(),
                        part.material(),
                        ModelPushConstants {
                            model: matrix.to_cols_array(),
                            ..ModelPushConstants::identity()
                        },
                    )
                    .with_skin_palette(&actor.bones)
                    .with_pass_visibility(actor.direct, false)
                    .with_local_shadow_visibility(0)
                    .with_reflection_visibility(actor.mirror);
                    if actor.ink > 0. {
                        let (color, lit) = actor.glass(index, part.material().base_color_factor());
                        object = object.with_tint(color);
                        if lit {
                            object = object.unlit()
                        }
                    }
                    d.objects.push(object);
                }
            }
            if actor.crack > 0. {
                self.shatter(d, actor)
            } else if actor.direct && actor.ink > 0. {
                self.skimming(d, actor);
                self.channel(d, actor)
            }
        }
        Ok(origin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn magician() -> AnimationAsset {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../assets/models/magician/MagicianNull.glb");
        bridge::animation_asset::decode(&std::fs::read(path).unwrap()).unwrap()
    }

    #[test]
    fn one_extra_step_in_water_then_one_solid_caster() {
        let asset = magician();
        let mut cast = Vec::new();
        for tick in 0..route::INTRO {
            cast.clear();
            let shot = Shot::at(route::INTRO - tick);
            shot.cast(&asset, &mut cast).unwrap();
            assert_eq!(cast.len(), 2);
            let person = &cast[0];
            let copy = &cast[1];
            assert!(person.direct && copy.mirror);
            assert_eq!(copy.direct, tick >= 302);
            if tick < 175 {
                assert!(person.matrix.abs_diff_eq(copy.matrix, 0.0001));
                assert_eq!(person.bones, copy.bones);
            }
            if tick == 229 {
                assert!((person.foot.distance(copy.foot) - 0.97).abs() < 0.10);
                assert!(!person.mirror);
            }
            assert!(copy.tip.is_finite());
            assert!(copy.bones.iter().flatten().all(|v| v.is_finite()));
        }
        let state = BTreeMap::from([("lake.sender".into(), 1), ("lake.wind".into(), route::WIND)]);
        let motion = Motion {
            eye: Vec3::new(0.71, 2.17, -0.5),
            state: &state,
            clock: 0.,
            low: false,
            reduced: false,
        };
        let live = motion.adversary(&asset, 0, ECHOES[0], 0).unwrap();
        assert!(cast[1].foot.distance(live.foot) < 0.01);
        assert!(cast[1].tip.distance(live.tip) < 0.055);
    }
}
