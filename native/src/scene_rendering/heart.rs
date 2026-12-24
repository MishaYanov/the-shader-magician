use engine_core::{
    animation::{
        AnimationPose, MotionMode, animated_bounds, blend_poses, global_pose, mesh_local_palette,
        sample_local,
    },
    camera::Camera,
};
use runtime::{EntityKey, scene::Scene};
use std::collections::BTreeMap;
fn ease(u: f32) -> f32 {
    let x = u.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
pub(super) fn stage(
    scene: &mut Scene,
    camera: &mut Camera,
    values: &BTreeMap<String, i32>,
) -> Result<(), String> {
    let get = |k: &str| values.get(k).copied().unwrap_or_default();
    let phase = get("heart.phase");
    let t = get("heart.ms") as f32 * 0.001;
    let cut = get("heart.cut") as f32 / 60.;
    let travel = get("heart.travel") as f32 * 0.001;
    camera.yaw = 0.;
    camera.pitch = match phase {
        0 => 0.23,
        1 => 0.19 - 0.23 * ease((t - 21.) / 3.),
        2 | 4 => -0.07,
        5 => 0.15 + 0.04 * cut / 7.,
        _ => 0.,
    };
    if phase == 3 {
        let enter = ease(t / 3.);
        let meet = ease((t - 102.) / 16.);
        camera.position = [
            224. - 17. * enter - 2. * meet,
            14. - 7.5 * enter - 4.7 * meet,
            22. - 4. * enter - 17. * meet,
        ];
        camera.yaw = -(camera.position[0] - 200.).atan2(camera.position[2]);
        camera.pitch = -0.265 - 0.056 * enter + 0.22 * meet;
    }
    for name in [
        "wheel-null",
        "wheel-original",
        "leaf",
        "bird",
        "ripple",
        "ancient-crown",
        "glow",
        "prism",
        "gap-0",
        "gap-1",
        "arch-0",
        "arch-1",
        "null",
        "original",
        "reflection",
    ] {
        let Some(id) = scene.entity_by_key(&EntityKey::new(format!("heart-{name}"))?) else {
            continue;
        };
        let Some(model) = scene.get_mut(id) else {
            continue;
        };
        let tr = model.transform_mut();
        match name {
            "wheel-null" | "wheel-original" => tr.rotation[2] = -0.48 * travel,
            "leaf" => tr.rotation = [cut * 1.5, cut * 2., cut.sin()],
            "bird" => tr.rotation[2] = 0.29 * (cut * 16.).sin(),
            "ripple" => tr.scale = [0.01 + 0.65 * (cut - 4.1).max(0.); 3],
            "ancient-crown" => tr.rotation[2] = 0.018 * (cut * 2.).sin(),
            "glow" | "prism" => tr.rotation[1] = travel * 2.,
            "gap-0" | "gap-1" | "arch-0" | "arch-1" => {
                tr.rotation[2] = (tr.position[0] - 200.).atan2(5.6 - tr.position[1])
            }
            "null" | "original" if phase == 3 => {
                let upper = name == "original";
                let stance = get(if upper { "heart.upper" } else { "heart.lower" });
                let close = ease((t - 111.) / 7.5);
                tr.rotation[1] = 1.5707963 * (1. + if upper { -close } else { close });
                let Some(asset) = model.model().animation_asset().cloned() else {
                    continue;
                };
                let sample = |i: usize, p: f32| {
                    sample_local(
                        &asset,
                        i,
                        (asset.clips[i].duration_seconds * p.clamp(0., 1.)) as f64,
                    )
                };
                let mut local = sample(16, (travel * 1.65).fract())?;
                let shader = get("heart.shader") as usize;
                let (clip, p, weight) = if close > 0. {
                    (18, close, ease(close * 3.))
                } else if stance < 0 {
                    let p = if upper {
                        ((t + 0.45)
                            - [6., 13., 24., 33., 55., 69., 101.]
                                .into_iter()
                                .find(|at| (t - at).abs() < 0.46)
                                .unwrap_or(t))
                            / 0.9
                    } else {
                        1. - get("heart.slide") as f32 / 900.
                    };
                    (21, p, ease(p * 8.) * ease((1. - p) * 8.))
                } else if stance > 0 {
                    (15, 0.48, ease(stance as f32 / 500.))
                } else if upper && shader > 0 {
                    let p = (travel / 2.8).fract();
                    (
                        [16, 3, 27, 25, 12, 28, 23, 8][shader],
                        p,
                        0.84 * (std::f32::consts::PI * p).sin(),
                    )
                } else {
                    let p = 1. - get("heart.cast") as f32 / 350.;
                    (14, p, (3.14159 * p).sin().max(0.))
                };
                if weight > 0. {
                    local = blend_poses(&local, &sample(clip, p)?, weight)?;
                }
                // Pin the book to a hovering world-up frame through jumps and slides.
                if let Some(i) = asset
                    .nodes
                    .iter()
                    .position(|n| n.name.as_deref() == Some("Book.L"))
                {
                    use glam::{Mat4, Vec3};
                    let globals = global_pose(&asset, &local)?;
                    let parent = asset.nodes[i]
                        .parent
                        .map_or(Mat4::IDENTITY, |p| globals[p as usize]);
                    let yaw = model.transform().rotation[1];
                    let anchor = Vec3::new(-0.79, 1.39 + 0.05 * (travel * 4.).sin(), 0.34);
                    let upright = Mat4::from_rotation_y(-yaw) * Mat4::from_translation(anchor);
                    let (scale, rotation, translation) =
                        (parent.inverse() * upright).to_scale_rotation_translation();
                    local[i].scale = scale.to_array();
                    local[i].rotation_xyzw = rotation.normalize().to_array();
                    local[i].translation = translation.to_array();
                }
                let globals = global_pose(&asset, &local)?;
                let palette = mesh_local_palette(&asset, &globals)?;
                let bounds = animated_bounds(&asset, &globals, model.transform().matrix())?;
                let mesh_matrix = globals[asset.skin.mesh_node as usize];
                let tick = get("heart.travel") as u64;
                model.set_animation_pose(
                    &AnimationPose {
                        asset,
                        local,
                        globals,
                        palette,
                        bounds,
                        mesh_matrix,
                        elapsed_ticks: tick,
                        clip_index: 16,
                        mode: MotionMode::Walk,
                        revision: tick,
                    },
                    false,
                )?;
            }
            _ => (),
        }
    }
    Ok(())
}
