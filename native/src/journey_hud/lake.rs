//! Keep the island's reflected chime legible through foreground reeds.
//! The real island and pillar still block it. The glyph points at the
//! exact virtual bell used by the camera probe, never a second target.
use super::{GOLD, INK, ScreenCanvas, Vec2, WHITE, line};
use crate::scene_rendering::lake::route;
use glam::{Mat4, Vec3};

const TURN: &str = "A CHIME BEHIND YOU   TURN TOWARD THE PIER";
const SHORE: &str = "A CHIME BEYOND THE BROKEN PILLAR";

fn locate(stage: i32, vp: Mat4) -> (Option<Vec2>, &'static str) {
    let inv = vp.inverse();
    let eye = inv.z_axis.truncate() / inv.z_axis.w;
    if !eye.is_finite() || eye.y < 1. || !matches!(stage, 1 | 2) {
        return (None, "");
    }
    // The near side remains quiet during the first volley. The third
    // chime is gated by the same seam which stops the far volley.
    if stage == 1 && eye.x < 8.7 {
        return (None, "");
    }
    match route::aim(stage, eye.to_array()) {
        0 => return (None, ""),
        2 => return (None, SHORE),
        _ => {}
    }
    let [x, y, z] = route::BELLS[stage as usize];
    let p = vp * Vec3::new(x, -y, z).extend(1.);
    if p.w <= 0. || p.x.abs() > p.w * 0.94 || p.y.abs() > p.w * 0.93 {
        let line = if stage == 2 && p.w <= 0. {
            TURN
        } else if stage == 2 {
            "THE PIER IS RINGING IN THE WATER"
        } else {
            "A CHIME OVER THE WATER"
        };
        return (None, line);
    }
    let center = Vec2::new(640. * (1. + p.x / p.w), 360. * (1. + p.y / p.w));
    (Some(center), "")
}

pub(super) fn draw(
    c: &mut ScreenCanvas,
    scale: f32,
    get: impl Fn(&str) -> i32,
    vp: Mat4,
) -> &'static str {
    let stage = get("lake.bells");
    if get("lake.reset") != 0
        || get("lake.flash") > 0
        || get("lake.solved") != 0
        || stage == 2 && get("lake.chime") == 0
        || !matches!(stage, 1 | 2)
    {
        return "";
    }
    let (point, cue) = locate(stage, vp);
    let Some(at) = point else {
        return cue;
    };
    let ready = get("lake.aim") == 1;
    let tint = if ready { GOLD } else { WHITE };
    // A hanging bell above a fine split halo. Keep the reticle and the
    // world-space beam unobscured even at large text size.
    let k = scale.min(1.25);
    let top = at - Vec2::Y * (59. * k).min(at.y - 19. * k);
    let mut mark = |a: Vec2, b: Vec2| {
        line(c, a, b, 5. * k, INK);
        line(c, a, b, 2.3 * k, tint);
    };
    let v = Vec2::new;
    let pts = [
        v(-10., 6.),
        v(-7., 1.),
        v(-6., -6.),
        v(-3., -9.),
        v(3., -9.),
        v(6., -6.),
        v(7., 1.),
        v(10., 6.),
        v(-10., 6.),
    ];
    for pair in pts.windows(2) {
        mark(top + pair[0] * k, top + pair[1] * k);
    }
    mark(top - v(0., 14.) * k, top - v(0., 9.) * k);
    mark(top + v(-2., 10.) * k, top + v(2., 10.) * k);
    let radius = (17. - get("lake.lock") as f32 * 0.6) * k;
    for sign in [-1., 1.] {
        let arc = |i: i32| {
            let a = i as f32 * 0.22;
            at + v(sign * a.cos(), a.sin()) * radius
        };
        for i in -3..3 {
            mark(arc(i), arc(i + 1));
        }
    }
    ""
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(eye: Vec3, to: Vec3) -> Mat4 {
        Mat4::perspective_rh(1.1, 16. / 9., 0.05, 99.) * Mat4::look_at_rh(eye, to, Vec3::Y)
    }

    #[test]
    fn reeds_do_not_hide_a_clear_image_but_stone_does() {
        let bell = Vec3::new(25., -1.51, -13.);
        let vp = view(Vec3::new(13., 2.17, -12.), bell);
        let (pin, label) = locate(1, vp);
        assert!(pin.unwrap().distance(Vec2::new(640., 360.)) < 0.01);
        assert_eq!(label, "");
        let blocked = view(Vec3::new(12., 2.17, -7.), bell);
        assert_eq!(locate(1, blocked), (None, SHORE));
        let volley = view(Vec3::new(7., 2.17, -5.), bell);
        assert_eq!(locate(1, volley), (None, ""));
    }

    #[test]
    fn turn_cue_starts_after_volley_and_resolves_into_a_reflection() {
        let last = Vec3::new(27., 2.17, -3.5);
        let pier = Vec3::new(1., -1.51, 1.6);
        assert_eq!(locate(2, view(last, last + Vec3::X)), (None, TURN));
        assert!(locate(2, view(last, pier)).0.is_some());
        assert_eq!(locate(2, view(Vec3::new(22., 2.17, -5.), pier)), (None, ""));
    }
}
