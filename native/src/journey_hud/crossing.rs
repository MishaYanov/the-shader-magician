//! Side view of the current crossing, ordered from the near bank to the far bank.
use super::{GOLD, INK, RED, ScreenCanvas, Vec2, WHITE, inventory::text};

fn stones(heights: i32, ghost: i32, first: usize, count: usize, reverse: bool) -> Vec<(i32, bool)> {
    (0..count)
        .map(|slot| {
            let i = if reverse { count - 1 - slot } else { slot };
            (
                ((heights >> (2 * i)) & 3) - 1,
                ghost & (1 << (first + i)) != 0,
            )
        })
        .collect()
}

pub(super) fn draw(c: &mut ScreenCanvas, large: bool, sprint_toggle: bool, get: impl Fn(&str) -> i32) {
    let (first, count) = match get("mountain.near") {
        1 => (0, 3),
        2 => (3, 4),
        3 => (7, 7),
        _ => return,
    };
    let row = stones(
        get("mountain.heights"),
        get("mountain.ghost"),
        first,
        count,
        get("mountain.reverse") == 1,
    );
    let moving = get("mountain.moving") > 0;
    let level = row.iter().all(|&(height, _)| height == 0) && !moving;
    let ready = get("mountain.attack") == 1 && get("terra_unlocked") == 1;
    let blocked = get("mountain.invalid") == 1;
    let selected = get("mountain.preview") == 1;
    let direction = get("mountain.direction");
    let stranded = get("hud.interact") == 5 && get("mountain.standing") == 1;
    let title = if level {
        "LEVEL   CROSS TO THE OTHER SIDE"
    } else if !ready {
        "LEVEL THE STONES WITH BOTH BANKS"
    } else if moving {
        "MOVING THREE STONES"
    } else if get("mountain.sprinting") == 1 {
        if sprint_toggle {
            "TAP SHIFT TO STOP SPRINTING"
        } else {
            "RELEASE SHIFT TO CAST"
        }
    } else if stranded {
        "RETURN TO THE BANK TO CAST"
    } else if blocked && !selected {
        "END STONE   AIM ONE STONE INWARD"
    } else if get("mountain.standing") == 1 {
        "STEP OFF THE SELECTED STONES"
    } else if blocked {
        "HEIGHT LIMIT   CHANGE GROUP OR DIRECTION"
    } else if selected {
        match direction {
            1 => "LMB   RAISE THREE STONES",
            -1 => "RMB   LOWER THREE STONES",
            _ => "THREE STONES SELECTED",
        }
    } else {
        "AIM AT THE MIDDLE OF THREE STONES"
    };
    let s = if large { 1.3 } else { 1. };
    let top = 84.;
    let mid = top + 58. * s;
    let width = 504. * s;
    let accent = if blocked { RED } else { [0.21, 1., 0.87] };
    c.rect(
        [
            640. - width * 0.5,
            top,
            width,
            if level || stranded { 84. } else { 138. } * s,
        ],
        INK,
    );
    text(
        c,
        Vec2::new(640., top + 17. * s),
        title,
        if blocked { RED } else { GOLD },
        s,
    );
    let left = 640. - count as f32 * 19. * s;
    for (i, (h, active)) in row.into_iter().enumerate() {
        let x = left + (i as f32 * 38. + 3.) * s;
        let y = mid - h as f32 * 13. * s;
        c.rect([x, y, 32. * s, mid + 22. * s - y], [0.16, 0.21, 0.29]);
        c.rect([x, y, 32. * s, 5. * s], if active { accent } else { WHITE });
        if active && !blocked {
            for step in [-1, 1] {
                if direction == 0 || direction == step {
                    c.rect([x, y - step as f32 * 13. * s, 32. * s, 2. * s], GOLD);
                }
            }
        }
    }
    for dir in [-1., 1.] {
        let bank = 640. + dir * (count as f32 * 19. + 16.) * s;
        c.rect([bank - 12. * s, mid, 24. * s, 22. * s], GOLD);
        text(
            c,
            Vec2::new(bank + dir * 45. * s, mid),
            if dir < 0. { "NEAR" } else { "FAR" },
            GOLD,
            s,
        );
    }
    if level || stranded {
        return;
    }
    let (line1, line2) = if get("terra_unlocked") == 0 {
        (
            "FIND THE GIANT IN THE CAVE",
            "PRESS F AT ITS HEART TO LEARN TERRA",
        )
    } else if !ready {
        ("HOLD E AND POINT AT TERRA", "RELEASE E TO EQUIP")
    } else {
        (
            if count == 3 {
                "ONE GROUP   LEVEL WITH BOTH BANKS"
            } else {
                "A / D   SHIFT GROUP"
            },
            "LMB   RAISE      RMB   LOWER",
        )
    };
    for (dy, label) in [(96., line1), (120., line2)] {
        text(c, Vec2::new(640., top + dy * s), label, WHITE, s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mine_reverses_both_height_and_selection_at_far_bank() {
        let heights = 0b10_01_01_00;
        let ghost = 0b111 << 3;
        assert_eq!(
            stones(heights, ghost, 3, 4, false),
            [(-1, true), (0, true), (0, true), (1, false)]
        );
        assert_eq!(
            stones(heights, ghost, 3, 4, true),
            [(1, false), (0, true), (0, true), (-1, true)]
        );
    }
}
