//! Lake-specific submissions to the stock horizontal reflection pass.
//! Lights live above y=0. The gameplay targets are their virtual images below it.
mod motion;
use glam::{Mat4, Quat, Vec3};
pub(super) use motion::Motion;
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

fn water_contact(eye: Vec3, bell: Vec3) -> Vec3 {
    let image = bell * Vec3::new(1., -1., 1.);
    eye.lerp(image, eye.y / (eye.y - image.y))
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

    fn chime(&mut self, eye: Vec3, bell: Vec3, ticks: i32, low: bool, reduced: bool) {
        let life = (ticks as f32 / 45.).clamp(0., 1.);
        let t = 1. - life;
        let center = water_contact(eye, bell).with_y(0.018);
        let radius = if reduced { 0.73 } else { 0.18 + 1.88 * t };
        self.ring(
            center,
            Vec3::X * radius,
            Vec3::Z * radius,
            0.036 * life,
            GOLD,
        );
        if reduced {
            return;
        }

        // The spent bell swings on its hanger only in the reflection pass.
        // It folds away before the last ripple reaches the shore.
        let scale = (2.35 - 3.6 * t).clamp(0., 1.);
        if scale > 0.01 {
            let swing = (t * 17.).sin() * 0.44 * life.powi(3);
            let q = face(eye, bell) * Quat::from_rotation_z(swing);
            let pivot = Vec3::Y * 0.6;
            self.model(
                "lake-bell",
                Mat4::from_scale_rotation_translation(
                    Vec3::splat(scale),
                    q,
                    bell + pivot - q * pivot * scale,
                ),
                [1., 0.92, 0.68, 1.],
                false,
                true,
            );
        }
        if !low && t > 0.13 {
            let r = (t - 0.13) * 1.46;
            self.ring(center, Vec3::X * r, Vec3::Z * r, 0.026 * life, SILVER);
        }
        // Individual droplets leave the water at the ray's intersection,
        // not at the bell's world XZ, which can be metres farther away.
        for i in 0..if low { 8 } else { 16 } {
            let (x, z) = (i as f32 * 2.39996).sin_cos();
            let age = t * (1.35 + 0.24 * x);
            if age >= 1. {
                continue;
            }
            let p = center + Vec3::new(x, 0., z) * (0.12 + age * (0.74 + 0.25 * z));
            let h = age * (1. - age) * (1.28 + 0.72 * x);
            self.spark(
                p + Vec3::Y * h,
                0.043 * (1. - age),
                if i % 3 == 0 { GOLD } else { SILVER },
            );
        }
    }

    // Broken crests open around the returning bolt. Use apparent size so
    // a point-blank catch leaves the Echo and the reticle visible.
    fn ripple(&mut self, eye: Vec3, p: Vec3, ticks: i32, low: bool, reduced: bool) {
        let ray = p - eye;
        let right = ray.cross(Vec3::Y).normalize_or_zero();
        let up = right.cross(ray).normalize_or_zero();
        let distance = ray.length();
        if distance < 0.1 || right == Vec3::ZERO {
            return;
        }
        let life = (ticks as f32 / 24.).clamp(0., 1.);
        let spread = if reduced { 0.45 } else { 1. - life.powi(3) };
        let radius = distance * (0.115 + 0.17 * spread);
        let width = distance * 0.005 * life * (2. - life);
        let pearl = [0.95, 1., 1., 1.];
        for i in 0..4 {
            let angle = std::f32::consts::FRAC_PI_4 + i as f32 * std::f32::consts::FRAC_PI_2;
            let (s, c) = angle.sin_cos();
            let outward = right * c + up * s;
            let tangent = up * c - right * s;
            let crest = p + outward * radius;
            for side in [-1., 1.] {
                let tip = p + (outward * 0.77 + tangent * side * 0.55) * radius;
                if low {
                    self.stroke(crest, tip, width, SILVER);
                } else {
                    let mid = p + (outward * 0.92 + tangent * side * 0.29) * radius;
                    self.stroke(crest, mid, width, pearl);
                    self.stroke(mid, tip, width * 0.72, SILVER);
                }
            }
            let length = radius * (0.32 - spread * 0.19);
            self.stroke(
                crest - outward * length * 0.2,
                crest + outward * length,
                width * 1.35,
                GOLD,
            );
            if !low {
                self.spark(crest, width * 2.2, pearl);
            }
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
    low: bool,
    reduced: bool,
) {
    let get = |k: &str| state.get(k).copied().unwrap_or_default();
    let mut draw = Draw { scene, objects };
    let bells = get("lake.bells").clamp(0, 3) as usize;
    let motion = Motion {
        eye,
        state,
        clock,
        low,
        reduced,
    };
    motion.glints(&mut draw);
    if get("specula_unlocked") == 0 || (bells == 0 && get("lake.flash") > 0) {
        motion.offering(&mut draw, vp);
    }
    if get("specula_unlocked") != 0
        && let Some(&p) = BELLS.get(bells)
    {
        draw.model(
            "lake-bell",
            Mat4::from_rotation_translation(face(eye, p), p),
            [1.; 4],
            false,
            true,
        );
        // The bell and its sightline stay fixed. Float pearls just outside
        // the baked 0.78 m halo, visible only in the same reflected pass.
        let facing = face(eye, p);
        for i in 0..8 {
            let angle = i as f32 * std::f32::consts::FRAC_PI_4 + clock * 0.23;
            let pulse = 0.5 + 0.5 * (clock * 2.2 - angle * 2.).cos();
            let radial = facing * Quat::from_rotation_z(angle);
            let center = p + radial * Vec3::Y * (0.9 + 0.045 * pulse);
            let scale = Vec3::new(0.029, 0.065 + 0.06 * pulse, 0.029);
            draw.model(
                "lake-spark",
                Mat4::from_scale_rotation_translation(scale, radial, center),
                if i % 2 == 0 { GOLD } else { SILVER },
                false,
                true,
            );
        }
    }
    let bolt = get("lake.bolt");
    if bolt > 0 {
        motion.bolt(&mut draw, bolt);
    }
    if bells > 0 && get("lake.flash") > 0 {
        draw.chime(eye, BELLS[bells - 1], get("lake.flash"), low, reduced);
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
    // The rim draws in as the moonbeam focuses, springs back on contact
    // and opens around returning magic. Its motion never moves the aim ray.
    let lock = get("lake.lock") as f32 / 10.;
    let guard = get("lake.guard").max(0) as f32 / 12.;
    let rebound = if bolt > 1 {
        ((get("lake.life") as f32 - 128.) / 17.).clamp(0., 1.)
    } else {
        0.
    };
    let width = if reduced {
        1.
    } else {
        1. - 0.18 * lock - 0.28 * guard * guard + 0.19 * rebound
    };
    let rx = right * (0.124 * width);
    let ry = up * (0.141 * width);
    draw.ring(center, rx, ry, 0.0038 + 0.0018 * lock, color);
    for i in 0..8 {
        let phase = if reduced {
            0.
        } else {
            clock * 0.61 + 0.58 * lock - 0.65 * rebound
        };
        let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_4 + phase).sin_cos();
        let spoke = rx * c + ry * s;
        let accent = if i % 2 == 0 { GOLD } else { SILVER };
        draw.stroke(
            center + spoke * 0.94,
            center + spoke * (1.11 + lock * 0.16),
            0.005,
            accent,
        );
        if !low {
            draw.spark(center + spoke * 1.19, 0.0048 + 0.0022 * rebound, accent);
        }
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
    draw.stroke(center, end, 0.009 + 0.008 * lock, color);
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
        let hit = water_contact(eye, bell);
        assert!(hit.y.abs() < 1e-5);
        let outgoing = (hit - eye).normalize().reflect(Vec3::Y);
        assert!(outgoing.dot((bell - hit).normalize()) > 0.99999);
    }
}
