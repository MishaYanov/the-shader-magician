//! Six rays remain legible even when the active rod is behind the player.
use super::{GOLD, INK, ScreenCanvas, Vec2, WHITE, inventory::text, line};

pub(super) fn draw(c: &mut ScreenCanvas, s: f32, get: impl Fn(&str) -> i32) {
    let hill = get("chapel.active") == 1 && get("chapel.solved") == 0;
    if hill {
        let p = Vec2::new(640., 52.);
        c.rect([p.x - 72. * s, p.y - 16. * s, 144. * s, 32. * s], INK);
        for i in 0..6 {
            let q = p + Vec2::X * (i as f32 - 2.5) * 22. * s;
            let lit = i < get("chapel.rays");
            let color = if lit { GOLD } else { [0.21, 0.25, 0.36] };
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
    let msg = match get("lumina.mode") {
        _ if get("lumina.bloom") > 0 => "LIFE RESTORED",
        _ if hill && get("chapel.fade") > 0 => "LIGHT RETURNED TO THE FIRST ROD",
        _ if hill && get("chapel.aim") == 3 => "MOVE CLOSER",
        _ if hill && get("chapel.reject") > 0 => "FOLLOW A LIT LINK",
        2 => "HEALING",
        3 => "REVIVING",
        _ => return,
    };
    let width = (msg.len() as f32 * 12. + 32.) * s;
    c.rect([640. - width / 2., 475. - 18. * s, width, 36. * s], INK);
    text(c, Vec2::new(640., 475.), msg, WHITE, s);
    let count = get("lumina.channel");
    if count > 0 {
        let duration = if get("lumina.mode") == 3 { 90. } else { 45. };
        c.rect(
            [
                640. - width / 2.,
                475. + 15. * s,
                width * count as f32 / duration,
                3. * s,
            ],
            GOLD,
        );
    }
}
