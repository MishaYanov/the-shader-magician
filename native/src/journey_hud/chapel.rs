//! Six rays remain legible even when the active rod is behind the player.
use super::{GOLD, INK, ScreenCanvas, Vec2, WHITE, inventory::text, line};

pub(super) fn draw(c: &mut ScreenCanvas, s: f32, get: impl Fn(&str) -> i32) {
    let hill = get("chapel.active") == 1 && get("chapel.solved") == 0;
    let trace = hill && get("chapel.trace") > 0;
    if hill {
        let p = Vec2::new(640., 52.);
        c.rect([p.x - 83. * s, p.y - 17. * s, 166. * s, 34. * s], INK);
        let rays = get("chapel.rays");
        let empty = trace && get("chapel.retry") == 1;
        let pulse = get("chapel.pulse").clamp(0, 30) as f32 / 30.;
        for i in 0..6 {
            let q = p + Vec2::X * (if i == 0 { -62. } else { i as f32 * 24. - 56. }) * s;
            // The failure readout counts the spent links. Show the renewed
            // supply immediately on a voluntary return or the next transfer.
            let lit = i < rays && !empty;
            let spending = if i == (if empty { 0 } else { rays }) {
                pulse
            } else {
                0.
            };
            let dim = Vec2::new(0.17, 0.21).lerp(Vec2::new(1., 0.58), spending);
            let color = if lit { GOLD } else { [dim.x, dim.y, 0.3] };
            // An eight-spoked halo matches the seal. Its one ray must survive.
            if i == 0 {
                for j in 0..8 {
                    let dir = Vec2::from_angle(j as f32 * std::f32::consts::TAU / 8.);
                    line(c, q + dir * 9. * s, q + dir * 13. * s, 2. * s, color);
                }
                let bar = q + Vec2::X * 18. * s;
                line(
                    c,
                    bar - Vec2::Y * 10. * s,
                    bar + Vec2::Y * 10. * s,
                    s,
                    [0.24, 0.24, 0.3],
                );
            }
            let q = q - Vec2::Y * (spending * (1. - spending) * 19. * s);
            for dx in [-1., 1.] {
                let side = q + Vec2::X * dx * 5. * s;
                for dy in [-1., 1.] {
                    line(c, side, q + Vec2::Y * dy * 9. * s, 2. * s, color);
                }
            }
            if lit {
                line(c, q - Vec2::Y * 4. * s, q + Vec2::Y * 4. * s, 2. * s, WHITE);
            }
        }
    }
    if hill && get("chapel.offer") == 3 {
        let label = "[F]  RETURN TO THE FIRST ROD";
        let width = (label.len() as f32 * 12. + 30.) * s;
        c.rect([640. - width * 0.5, 595. - 18. * s, width, 36. * s], INK);
        text(c, Vec2::new(640., 595.), label, GOLD, s);
    }
    let msg = match get("lumina.mode") {
        _ if get("lumina.bloom") > 0 => "LIFE RESTORED",
        _ if trace && get("chapel.retry") == 1 => {
            "6 LINKS SPENT ALL 6 RAYS. THE SEAL NEEDS 1 LEFT."
        }
        _ if hill && get("chapel.aim") == 3 => "MOVE CLOSER",
        _ if hill && get("chapel.reject") > 0 => "FOLLOW A LIT LINK",
        2 => "HEALING",
        3 => "REVIVING",
        _ => return,
    };
    let width = (msg.len() as f32 * 12. + 32.) * s;
    // Leave the dying spark and the stone steps clear of the failure text.
    let y = if trace { 52. + 35. * s } else { 475. };
    c.rect([640. - width / 2., y - 18. * s, width, 36. * s], INK);
    text(c, Vec2::new(640., y), msg, WHITE, s);
    let count = get("lumina.channel");
    if count > 0 {
        let duration = if get("lumina.mode") == 3 { 90. } else { 45. };
        c.rect(
            [
                640. - width / 2.,
                y + 15. * s,
                width * count as f32 / duration,
                3. * s,
            ],
            GOLD,
        );
    }
}
