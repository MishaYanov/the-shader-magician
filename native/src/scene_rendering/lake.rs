//! Lake-specific submissions to the stock horizontal reflection pass.
//! Lights live above y=0. The gameplay targets are their virtual images below it.
use glam::{Mat4, Quat, Vec3};
use renderer::vulkan::{ModelPushConstants, RenderObject};
use runtime::{EntityKey, scene::Scene};
use std::collections::BTreeMap;

pub(super) const ID: &str = "319ced26-f74a-4b3e-8f35-4aac7102797e";
pub(super) const BELLS: [Vec3; 3] = [
    Vec3::new(10., 1.51, 1.2),
    Vec3::new(25., 1.51, -13.),
    Vec3::new(1., 1.51, 1.6),
];
pub(super) const ECHOES: [Vec3; 3] = [
    Vec3::new(8., 2.4, -5.55),
    Vec3::new(24., 2.4, -8.),
    Vec3::new(25., 2.4, -0.15),
];
const SILVER: [f32; 4] = [0.34, 0.91, 1., 1.];
const GOLD: [f32; 4] = [1., 0.69, 0.21, 1.];
const VIOLET: [f32; 4] = [0.58, 0.14, 1., 1.];

/// Cull both views independently. Above-camera geometry can be visible
/// in water. The real shadow selection is retained for the primary view.
pub(super) fn reflected_view<'a>(
    scene: &'a Scene,
    objects: &mut Vec<RenderObject<'a>>,
    vp: Mat4,
) -> Result<(), String> {
    let reflected = runtime::visibility::Frustum::from_view_projection(
        vp * Mat4::from_scale(Vec3::new(1., -1., 1.)),
    )?;
    let (secondary, _) = scene.try_render_visible(Some(&reflected))?;
    let main = std::mem::take(objects);
    objects.reserve(main.len() + secondary.len());
    objects.extend(
        main.into_iter()
            .map(|o| o.with_reflection_visibility(false)),
    );
    objects.extend(
        secondary
            .into_iter()
            .filter(|o| o.skin_palette().is_none())
            .map(|o| {
                o.with_pass_visibility(false, false)
                    .with_local_shadow_visibility(0)
            }),
    );
    Ok(())
}

fn face(eye: Vec3, target: Vec3) -> Quat {
    let away = target - eye;
    Quat::from_rotation_y(away.x.atan2(away.z))
}

pub(super) struct Draw<'a, 'b> {
    pub(super) scene: &'a Scene,
    pub(super) objects: &'b mut Vec<RenderObject<'a>>,
}
impl Draw<'_, '_> {
    pub(super) fn model(
        &mut self,
        key: &str,
        pose: Mat4,
        color: [f32; 4],
        direct: bool,
        mirror: bool,
    ) {
        let Some(item) = self
            .scene
            .entity_by_key(&EntityKey::new(key).unwrap())
            .and_then(|id| self.scene.get(id))
        else {
            return;
        };
        let transform = ModelPushConstants {
            model: pose.to_cols_array(),
            ..ModelPushConstants::identity()
        };
        for part in item.model().parts() {
            self.objects.push(
                RenderObject::new(part.mesh(), part.material(), transform)
                    .with_tint(color)
                    .unlit()
                    .with_pass_visibility(direct, false)
                    .with_reflection_visibility(mirror),
            );
        }
    }
    fn spark(&mut self, p: Vec3, r: f32, tint: [f32; 4]) {
        self.model(
            "lake-spark",
            Mat4::from_scale_rotation_translation(Vec3::splat(r), Quat::IDENTITY, p),
            tint,
            true,
            false,
        );
    }
    fn stroke(&mut self, a: Vec3, b: Vec3, r: f32, tint: [f32; 4]) {
        let d = b - a;
        if d.length() < 0.0001 {
            return;
        }
        self.model(
            "lake-spark",
            Mat4::from_scale_rotation_translation(
                Vec3::new(r, r, d.length() * 0.54),
                Quat::from_rotation_arc(Vec3::Z, d.normalize()),
                (a + b) * 0.5,
            ),
            tint,
            true,
            false,
        );
    }
    // A thin faceted rim leaves the sightline through the shield unobstructed.
    fn ring(&mut self, center: Vec3, x: Vec3, y: Vec3, r: f32, tint: [f32; 4]) {
        let mut p = center + x;
        for j in 1..=16 {
            let (s, c) = (std::f32::consts::TAU * j as f32 / 16.).sin_cos();
            let q = center + x * c + y * s;
            self.stroke(p, q, r, tint);
            p = q;
        }
    }
}

pub(super) fn append<'a>(
    scene: &'a Scene,
    objects: &mut Vec<RenderObject<'a>>,
    state: &BTreeMap<String, i32>,
    eye: Vec3,
    vp: Mat4,
    clock: f32,
) {
    let get = |k: &str| state.get(k).copied().unwrap_or_default();
    let mut draw = Draw { scene, objects };
    let bells = get("lake.bells").clamp(0, 3) as usize;
    if get("specula_unlocked") == 0 {
        let p = Vec3::new(2.65, 0.06, 0.);
        draw.model(
            "lake-mage",
            Mat4::from_rotation_translation(face(eye, p), p),
            [1.; 4],
            false,
            true,
        );
        // Ripples point down to the offered page even at a shallow approach angle.
        let u = eye.y / (eye.y + 1.4);
        let mut center = eye.lerp(Vec3::new(2.2, -1.4, 0.4), u);
        center.y = 0.018;
        if center.x > 0.1 {
            let radius = 0.33 + 0.045 * (clock * 2.).sin();
            draw.ring(center, Vec3::X * radius, Vec3::Z * radius, 0.008, SILVER);
        }
    } else if let Some(&p) = BELLS.get(bells) {
        draw.model(
            "lake-bell",
            Mat4::from_rotation_translation(face(eye, p), p),
            [1.; 4],
            false,
            true,
        );
    }
    let bolt = get("lake.bolt");
    if bolt > 0 {
        let p = Vec3::new(
            get("lake.bx") as f32,
            get("lake.by") as f32,
            get("lake.bz") as f32,
        ) * 0.001;
        let c = if bolt == 1 { VIOLET } else { SILVER };
        // Keep the caster readable through the approaching projectile.
        draw.spark(p, (eye.distance(p) * 0.035).min(0.068), c);
        let q = face(eye, p);
        draw.ring(
            p,
            q * Vec3::X * 0.2,
            Vec3::Y * 0.2,
            0.013,
            if bolt == 1 { [1., 0.74, 1., 1.] } else { GOLD },
        );
    }
    if bells > 0 && get("lake.flash") > 0 {
        let progress = 1. - (get("lake.flash") as f32 / 45.).min(1.);
        let p = BELLS[bells - 1] * Vec3::new(1., -1., 1.);
        let mut center = eye.lerp(p, eye.y / (eye.y - p.y));
        center.y = 0.015;
        let r = 0.18 + progress * 1.55;
        draw.ring(
            center,
            Vec3::X * r,
            Vec3::Z * r,
            0.035 * (1. - progress),
            GOLD,
        );
    }
    if get("lake.mirror") == 0 {
        return;
    }
    let inverse = vp.inverse();
    let forward = (inverse.project_point3(Vec3::new(0., 0., 0.5)) - eye).normalize();
    let right = forward.cross(Vec3::Y).normalize_or_zero();
    let up = right.cross(forward);
    let center = eye + forward * 0.82 - right * 0.226 - up * 0.152;
    let color = match get("lake.aim") {
        1 => GOLD,
        2 => [1., 0.3, 0.09, 1.],
        _ => SILVER,
    };
    draw.ring(center, right * 0.124, up * 0.141, 0.0038, color);
    for i in 0..8 {
        let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        let spoke = right * (0.124 * c) + up * (0.141 * s);
        draw.stroke(center + spoke * 0.94, center + spoke * 1.11, 0.005, GOLD);
    }
    // Keep the opening clear when an Echo is lined up for the return.
    if get("lake.mask") >> 3 & get("lake.echo") != 0 || bells == 3 {
        return;
    }
    let moon = Vec3::new(107., 26., 31.5);
    let incoming = (moon - center).normalize();
    let length = if incoming.dot(forward) > 0. { 3. } else { 0.45 };
    draw.stroke(center, center + incoming * length, 0.0045, SILVER);
    let range = if forward.y < -0.001 {
        (-eye.y / forward.y).min(29.)
    } else {
        29.
    };
    let end = eye + forward * range;
    draw.stroke(center, end, 0.009, color);
    for j in 0..9 {
        let u = (clock * 0.66 + j as f32 / 9.).fract();
        draw.spark(center.lerp(end, u), 0.009 + u * 0.02, [1.; 4]);
    }
    if range < 29. {
        let r = 0.11 + 0.016 * (clock * 6.).sin();
        draw.ring(
            end + Vec3::Y * 0.018,
            right * r,
            forward
                .cross(right)
                .cross(right)
                .with_y(0.)
                .normalize_or_zero()
                * r,
            0.017,
            color,
        );
    }
}

#[test]
fn virtual_bells_share_the_water_pixel() {
    for (eye, bell) in [
        Vec3::new(-0.5, 2.21, 0.),
        Vec3::new(13., 2.1, -12.),
        Vec3::new(27., 2.21, -3.5),
    ]
    .into_iter()
    .zip(BELLS)
    {
        let virtual_bell = bell * Vec3::new(1., -1., 1.);
        let hit = eye.lerp(virtual_bell, eye.y / (eye.y + bell.y));
        assert!(hit.y.abs() < 1e-5);
        let outgoing = (hit - eye).normalize().reflect(Vec3::Y);
        assert!(outgoing.dot((bell - hit).normalize()) > 0.99999);
    }
}
