//! Choreography and camera for the crossing. Distances follow the first span.
use super::{Actor, ECHOES, SIZE, bend, joint, pose, ramp, route, yaw};
use engine_core::{
    animation::{AnimationAsset, blend_poses},
    camera::Camera,
};
use glam::{Quat, Vec3};
use std::{collections::BTreeMap, f32::consts::TAU};

fn line(s: f32, side: f32, y: f32) -> Vec3 {
    let f = Vec3::new(10., 0., -6.9).normalize();
    f * s + f.cross(Vec3::Y) * side + Vec3::Y * y
}

pub(super) struct Shot {
    pub(super) t: f32,
    steps: f32,
    human: Vec3,
    pub(super) water: Vec3,
    pub(super) risen: Vec3,
    target: Vec3,
}

impl Shot {
    pub(super) fn at(left: i32) -> Self {
        let t = (route::INTRO - left) as f32 / 60.;
        let steps = (t / 0.61 + 0.26).min(5.);
        let dist = 0.91 * steps + 1.05;
        let human = line(dist, 0., 0.50);
        let target = ECHOES[0] - Vec3::Y * 1.74;
        let pool = line(8.26, 3.98, 0.);
        let water = line(dist + 0.97 * ramp(t, 3.04, 3.90), 0., 0.50)
            .lerp(pool + Vec3::Y * 0.04, ramp(t, 3.72, 5.10));
        let risen = (pool + Vec3::Y * (-2.98 + 3.61 * ramp(t, 4.99, 6.87)))
            .lerp(target, ramp(t, 6.42, 7.5));
        Self {
            t,
            steps,
            human,
            water,
            risen,
            target,
        }
    }
    fn frame(&self) -> (Vec3, Vec3, f32) {
        let t = self.t;
        if t < 5.02 {
            let drift = ramp(t, 0., 4.88);
            let track = ramp(t, 3.26, 5.04);
            let x = self.human.with_y(0.).length();
            (
                line(
                    x + 1.33 - 1.88 * drift,
                    8.35 - 0.68 * drift + 0.62 * track,
                    2.25 + 0.37 * track,
                ),
                line(
                    x + 0.23 + 1.38 * track,
                    1.16 + 2.29 * track,
                    0.22 + 0.36 * track,
                ),
                0.89 + 0.037 * drift + 0.072 * track,
            )
        } else {
            let v = ramp(t, 5., 7.5);
            let turn = ramp(t, 6.42, 7.5);
            let focus = self.risen.with_y(0.).lerp(self.target.with_y(0.), 0.03);
            // Finish on the double alone. The player's footprint never moves
            // during the shot, so a wide shot here would imply a step back.
            let push = ramp(t, 6.53, 7.44);
            let eye = self.human
                + line(
                    -3.08 - 0.45 * v + 4.08 * push,
                    0.14 + 1.6 * turn,
                    1.62 + 0.35 * v,
                );
            (
                eye,
                self.human.lerp(focus, 0.76 + 0.24 * turn)
                    + Vec3::Y * (0.64 + 1.18 * v + 0.76 * push),
                0.90 - 0.25 * v,
            )
        }
    }
}

pub(in crate::scene_rendering) fn stage(
    camera: &mut Camera,
    state: &BTreeMap<String, i32>,
) -> bool {
    let ticks = state.get("lake.intro").copied().unwrap_or_default();
    if ticks <= 0 {
        return false;
    }
    let (eye, focus, fov) = Shot::at(ticks).frame();
    let gaze = (focus - eye).normalize();
    camera.position = eye.into();
    camera.yaw = gaze.x.atan2(-gaze.z);
    camera.pitch = gaze.y.asin();
    camera.vertical_fov = fov;
    true
}

impl Shot {
    pub(super) fn cast(&self, asset: &AnimationAsset, out: &mut Vec<Actor>) -> Result<(), String> {
        let t = self.t;
        let idle = pose(asset, "Idle", (t * 0.295).fract())?;
        let stride = |count: f32, rest: f32| {
            let mut walk = pose(asset, "Walk", (count * 0.5).fract())?;
            let book = joint(asset, "Book.L")?;
            walk[book] = idle[book];
            blend_poses(&walk, &idle, rest)
        };
        let rest = ramp(t, 2.67, 3.13);
        let mut real = stride(self.steps, rest)?;
        let look = ramp(t, 3.47, 3.94) * (1. - ramp(t, 4.68, 5.51));
        if look > 0. {
            bend(
                asset,
                &mut real,
                "Head",
                Quat::from_rotation_y(-0.54 * look) * Quat::from_rotation_x(0.57 * look),
            )?;
            bend(
                asset,
                &mut real,
                "Chest",
                Quat::from_rotation_y(-0.26 * look),
            )?;
        }
        let forward = yaw(line(1., 0., 0.));
        let turn = yaw(self.risen - self.human);
        let mut human = Actor::new(
            asset,
            &real,
            self.human,
            forward + (turn - forward) * ramp(t, 4.4, 5.97),
            1.,
        )?;
        human.mirror = t >= 5.02;
        human.ink = 0.;
        out.push(human);
        let extra = ramp(t, 3.04, 3.90);
        let mut copy = stride(
            self.steps + extra,
            rest * (1. - ramp(t, 2.94, 3.16)) + ramp(t, 3.76, 4.17),
        )?;
        let wake = ramp(t, 6.01, 7.25);
        if t > 4.24 {
            let amount = ramp(t, 4.24, 5.20);
            for (name, angle) in [
                ("Arm.R", 0.39),
                ("Forearm.R", 0.18),
                ("Hand.R", 0.62),
                ("Head", 0.45 * (1. - 2.1 * wake).max(0.)),
            ] {
                bend(
                    asset,
                    &mut copy,
                    name,
                    Quat::from_rotation_x(angle * (1. - wake) * amount),
                )?;
            }
            copy = blend_poses(
                &copy,
                &pose(asset, "SpeculaReflect", 6. / 16.)?,
                ramp(t, 6.83, 7.5),
            )?;
        }
        let mut back = yaw(self.human - if t < 5.02 { self.water } else { self.risen });
        if back < forward {
            back += TAU
        }
        let angle = forward + (back - forward) * ramp(t, 3.97, 5.63);
        if t < 5.02 {
            let mut image = Actor::new(asset, &copy, self.water, angle, 1.)?;
            image.direct = false;
            image.ink = ramp(t, 3.67, 5.02);
            out.push(image);
        } else {
            let mut emerging = Actor::new(asset, &copy, self.risen, angle, SIZE)?;
            emerging.power = 0.19 * ramp(t, 6.59, 7.5);
            out.push(emerging);
        }
        Ok(())
    }
}
