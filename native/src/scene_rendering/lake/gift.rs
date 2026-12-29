//! The missing leaf crosses the water plane once. Its facing is composed in
//! image space before folding the submerged part into the reflection pass.
use super::{Draw, Motion, SILVER, VIOLET, face, motion::ease, water_contact};
use glam::{Mat4, Quat, Vec3};
use std::f32::consts::PI;

#[test]
fn prompt_requires_the_wrist_and_ink_in_frame() {
    for aspect in [16. / 9., 21. / 9.] {
        let projection = Mat4::perspective_rh(1.18, aspect, 0.045, 165.);
        let eye = Vec3::new(-0.53, 2.03, 0.);
        for forward in [Vec3::X, Vec3::new(3.18, -3.44, 0.).normalize()] {
            assert!(page_visible(
                projection * Mat4::look_to_rh(eye, forward, Vec3::Y)
            ));
        }
        assert!(!page_visible(
            projection * Mat4::look_to_rh(eye, -Vec3::X, Vec3::Y)
        ));
    }
}

const BODY: usize = 41;
const FLIP: Vec3 = Vec3::new(1., -1., 1.);
const WRIST: Vec3 = Vec3::new(-0.389, 1.005, -0.342);

fn ray(inv: Mat4, x: f32, y: f32) -> Vec3 {
    (inv.project_point3(Vec3::new(x, y, 0.5)) - inv.z_axis.truncate() / inv.z_axis.w)
        .normalize_or_zero()
}

struct Offering {
    body: Mat4,
    wrist: Mat4,
    leaf: Vec3,
}

fn staging(eye: Vec3, forward: Vec3) -> Offering {
    // A level view sees the apparition out on the lake. Looking down brings
    // it up under the boards. The player never loses camera or movement.
    let near = ease((-forward.y - 0.02) / 0.56);
    // Keep the level-gaze silhouette above the lower prompt strip.
    let anchor = Vec3::new(10.65 - 7.8 * near, 0.04, 0.);
    let facing = face(eye, anchor);
    let body = Mat4::from_rotation_translation(facing, anchor);
    let reach = ease((eye.x + 4.65) / 2.15);
    let wrist = body
        * Mat4::from_rotation_translation(
            Quat::from_rotation_x(-1.05 + 0.86 * reach) * Quat::from_rotation_z(0.24),
            WRIST,
        );
    let leaf = wrist.transform_point3(Vec3::new(0., 0.44, -0.35));
    Offering { body, wrist, leaf }
}

pub(crate) fn page_visible(vp: Mat4) -> bool {
    let inv = vp.inverse();
    let forward = ray(inv, 0., 0.);
    let eye = inv.z_axis.truncate() / inv.z_axis.w;
    let gift = staging(eye, forward);
    [gift.leaf, gift.wrist.transform_point3(Vec3::Y * 0.16)]
        .into_iter()
        .all(|point| {
            let p = vp * (point * FLIP).extend(1.);
            p.w > 0. && p.x.abs() < p.w * 0.86 && p.y.abs() < p.w * 0.89
        })
}

impl Motion<'_> {
    pub(super) fn offering(&self, d: &mut Draw, vp: Mat4) {
        let inv = vp.inverse();
        let forward = ray(inv, 0., 0.);
        let gift = staging(self.eye, forward);
        let taken = self.get("specula_unlocked") != 0;
        let age = if taken {
            42. - self.get("lake.flash") as f32
        } else {
            0.
        };
        let transfer = ease((age - 30.) / 12.);
        let away = ease((age - 9.) / 23.);
        let sink = Mat4::from_translation(-Vec3::Y * (away * 2.5));
        if !taken || (!self.reduced && away < 1.) {
            d.parts("lake-mage", 0..BODY, sink * gift.body, [1.; 4], false, true);
            d.parts(
                "lake-mage",
                BODY..BODY + 3,
                sink * gift.wrist,
                [1.; 4],
                false,
                true,
            );
        }
        let hit = water_contact(self.eye, gift.leaf).with_y(0.018);
        let breath = if self.reduced {
            0.
        } else {
            (self.clock * 2.3).sin()
        };
        let radius = 0.32 + 0.035 * breath + if self.reduced { 0. } else { away * 1.35 };
        d.ring(
            hit,
            Vec3::X * radius,
            Vec3::Z * radius,
            0.019 * (1. - away),
            SILVER,
        );
        // Keep the ink upright for the first thirty ticks. The palm at lower
        // left catches the same mesh, including both engraved faces.
        let show = self.eye + ray(inv, -0.22, -0.085) * 2.27;
        let palm = self.eye + ray(inv, -0.48, 0.56) * 0.71;
        let lift = if self.reduced && taken {
            1.
        } else {
            ease(age / 10.)
        };
        let under = gift.leaf * FLIP;
        let crest = under.lerp(hit, ease(age / 5.));
        let emerge = if self.reduced {
            lift
        } else {
            ease((age - 5.) / 7.)
        };
        let page = crest.lerp(show, emerge).lerp(palm, transfer)
            + Vec3::Y * (transfer * (1. - transfer) * 0.61);
        let normal = (self.eye - page).normalize_or_zero();
        let right = Vec3::Y.cross(normal).normalize_or_zero();
        let up = normal.cross(right);
        let basis = Mat4::from_cols(
            right.extend(0.),
            up.extend(0.),
            normal.extend(0.),
            page.extend(1.),
        );
        let scale = (1.58 - 0.55 * lift) * (1. - transfer * 0.965);
        let pose =
            basis * Mat4::from_rotation_z(-0.58 * transfer) * Mat4::from_scale(Vec3::splat(scale));
        if page.y < 0. {
            d.parts(
                "lake-mage",
                BODY + 3..BODY + 5,
                Mat4::from_scale(FLIP) * pose,
                [1.; 4],
                false,
                true,
            );
        } else {
            d.parts("lake-mage", BODY + 3..BODY + 5, pose, [1.; 4], true, false);
        }
    }

    pub(super) fn hands(&self, d: &mut Draw, stage: usize, ticks: i32) {
        let first = stage == 1 && ticks > 0;
        let last = stage == 2 && self.get("lake.chime") == 1 || stage == 3 && ticks > 0;
        if !first && !last {
            return;
        }
        let t = if first {
            ease((45 - ticks) as f32 / 15.)
        } else {
            1.
        };
        let bell = super::BELLS[if first { 0 } else { 2 }];
        let q = face(self.eye, bell);
        // Reprise the glove, never the vellum. The Echo's second wrist is
        // already raised in the reflection when its open ring breaks surface.
        for side in 0..if first { 2 } else { 1 } {
            let scale = if first { 1.78 } else { 3.7 };
            let off = if side == 0 { -1.43 } else { -2.35 };
            let p = bell + q * Vec3::new(off * scale / 1.78, -0.33, 0.);
            let turn = if self.reduced { 0. } else { -0.66 * (1. - t) };
            let pose = Mat4::from_scale_rotation_translation(
                Vec3::splat(scale),
                q * Quat::from_rotation_x(turn) * Quat::from_rotation_z(0.09 * PI),
                p,
            );
            d.parts(
                "lake-mage",
                BODY..BODY + 3,
                pose,
                if side == 0 { [1.; 4] } else { VIOLET },
                false,
                true,
            );
        }
    }
}
