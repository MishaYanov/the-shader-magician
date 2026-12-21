//! Textura has separate free reveal and paid physical protection states.
use super::{GOLD, INK, ScreenCanvas, Vec2, WHITE, inventory::text, line};

const JADE: [f32; 3] = [0.16, 1., 0.64];

fn status(hint: i32, held: bool, mana: i32, absorbed: i32) -> Option<&'static str> {
    match (hint, held, mana, absorbed) {
        (_, _, _, 12) => Some("TEXTURA   12 DAMAGE BLOCKED"),
        (_, _, _, 15) => Some("TEXTURA   15 DAMAGE BLOCKED"),
        (1, ..) => Some("DEFENSE LOCKED   FIND TEXTURA"),
        (2, ..) => Some("STOP SPRINTING TO DEFEND"),
        (_, true, ..=14, _) => Some("REVEAL ONLY   ARMOR NEEDS 15 MANA"),
        (_, true, _, _) => Some("TEXTURA   ARMOR ACTIVE"),
        _ => None,
    }
}

pub(super) fn draw(c: &mut ScreenCanvas, large: bool, get: impl Fn(&str) -> i32) {
    let held = get("forest.defend") == 1;
    let mana = get("player.mana");
    let timer = get("player.invuln");
    let absorbed = if timer > 0 { get("ward.absorbed") } else { 0 };
    let Some(label) = status(get("ward.hint"), held, mana, absorbed) else {
        return;
    };
    let s = if large { 1.35 } else { 1. };
    let armed = held && mana >= 15;
    let color = if absorbed > 0 {
        WHITE
    } else if armed {
        JADE
    } else {
        GOLD
    };
    let width = (label.len() as f32 * 12. + 68.) * s;
    let x = (1280. - width) * 0.5;
    let y = 47.;
    c.rect([x, y - 21. * s, width, 42. * s], INK);
    text(c, Vec2::new(640. + 19. * s, y), label, color, s);
    if armed || absorbed > 0 {
        // Interlocking emerald diamonds. The ward expands on cast and on impact.
        let age = get("ward.age").clamp(0, 32) as f32;
        let pulse = if absorbed > 0 {
            (timer as f32 / 48.).powi(3)
        } else {
            (1. - age / 32.).powi(2)
        };
        let p = Vec2::new(x + 24. * s, y);
        for side in [-1., 1.] {
            let center = p + Vec2::X * side * 5. * s;
            let mut prev = center + Vec2::Y * 12. * s;
            for d in [Vec2::X, -Vec2::Y, -Vec2::X, Vec2::Y] {
                let next = center + d * 12. * s;
                line(c, prev, next, 2.5 * s, color);
                prev = next;
            }
            let inset = 12. + pulse * 22.;
            let mid = Vec2::new(640. + side * (640. - inset), 360.);
            for sign in [-1., 1.] {
                let a = mid + Vec2::Y * sign * 56.;
                let b = mid + Vec2::new(-side * 21., sign * 91.);
                let d = b + Vec2::Y * sign * (44. + pulse * 60.);
                for (start, end) in [(mid, a), (a, b), (b, d)] {
                    line(c, start, end, 6. * s, INK);
                    line(c, start, end, 2.5 * s, color);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::status;
    #[test]
    fn distinguishes_armor_reveal_and_last_paid_hit() {
        assert_eq!(status(0, false, 100, 0), None);
        assert!(status(0, true, 14, 0).unwrap().starts_with("REVEAL ONLY"));
        assert!(status(0, true, 15, 0).unwrap().ends_with("ARMOR ACTIVE"));
        assert!(status(0, false, 0, 12).unwrap().contains("12 DAMAGE"));
        assert!(status(0, true, 0, 15).unwrap().contains("15 DAMAGE"));
    }
}
