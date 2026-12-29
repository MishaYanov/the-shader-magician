//! Joint-space sampling shared by all copies of the magician.
use engine_core::animation::{
    AnimationAsset, LocalTrs, global_pose, mesh_local_palette, sample_local,
};
use glam::{Mat4, Quat, Vec3};

pub(super) fn joint(asset: &AnimationAsset, name: &str) -> Result<usize, String> {
    asset
        .nodes
        .iter()
        .position(|n| n.name.as_deref() == Some(name))
        .ok_or_else(|| format!("Missing magician joint {name}"))
}
pub(super) fn pose(
    asset: &AnimationAsset,
    name: &str,
    phase: f32,
) -> Result<Vec<LocalTrs>, String> {
    let i = asset
        .clips
        .iter()
        .position(|c| c.name == name)
        .ok_or_else(|| format!("Missing magician clip {name}"))?;
    sample_local(
        asset,
        i,
        (phase.clamp(0., 1.) * asset.clips[i].duration_seconds) as f64,
    )
}
// Apply the bow in character space without assuming a particular joint roll.
pub(super) fn bend(
    asset: &AnimationAsset,
    p: &mut [LocalTrs],
    name: &str,
    offset: Quat,
) -> Result<(), String> {
    let i = joint(asset, name)?;
    let basis = if let Some(parent) = asset.nodes[i].parent {
        global_pose(asset, p)?[parent as usize]
            .to_scale_rotation_translation()
            .1
    } else {
        Quat::IDENTITY
    };
    p[i].rotation_xyzw = (basis.inverse() * offset * basis * Quat::from_array(p[i].rotation_xyzw))
        .normalize()
        .to_array();
    Ok(())
}

pub(super) struct Skin {
    pub matrix: Mat4,
    pub tip: Vec3,
    pub bones: Vec<[f32; 16]>,
}

pub(super) fn skin(
    asset: &AnimationAsset,
    local: &[LocalTrs],
    world: Mat4,
) -> Result<Skin, String> {
    let globals = global_pose(asset, local)?;
    let matrix = world * globals[asset.skin.mesh_node as usize];
    let tip = world.transform_point3(globals[joint(asset, "Cast")?].w_axis.truncate());
    let bones = mesh_local_palette(asset, &globals)?
        .into_iter()
        .map(|m| m.to_cols_array())
        .collect();

    Ok(Skin { matrix, tip, bones })
}
