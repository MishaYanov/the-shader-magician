//! Terra's live elevation. The golden seam is fixed to the two landings.
//! The view faces from the player's bank, even at the east end of the mine.
use super::{Color, GOLD, INK, RED, ScreenCanvas, Vec2, WHITE, inventory::text, line};
use crate::scene_rendering::highlands::lift;

const JADE: Color = [0.16, 1., 0.81];
const ICE: Color = [0.48, 0.84, 1.];
const BRASS: Color = [0.44, 0.21, 0.058];

const STARTS: [&str; 3] = ["terra.start0", "terra.start1", "terra.start2"];

#[derive(Clone, Copy)]
struct Stone {
    height: f32,
    selected: bool,
    pending: bool,
}

fn row(first: usize, count: usize, get: &impl Fn(&str) -> i32) -> Vec<Stone> {
    let bits = get("mountain.heights");
    let reverse = get("mountain.reverse") == 1;
    let remaining = get("mountain.moving");
    let center = get("mountain.center");
    let queued = get("terra.queue");
    let pending = if queued != 0 {
        queued.abs() - 1
    } else {
        get("mountain.manual")
    };
    (0..count)
        .map(|slot| {
            let i = if reverse { count - 1 - slot } else { slot };
            let index = first + i;
            let delta = index as i32 - center;
            let in_motion = remaining > 0 && delta.abs() <= 1;
            // The gameplay bit field rounds halfway through a cast. Use the
            // actual easing and start positions until the stone seats.
            let height = if in_motion {
                get(STARTS[(delta + 1) as usize]) as f32
                    + get("mountain.delta") as f32 * lift(remaining)
            } else {
                (((bits >> (2 * i)) & 3) - 1) as f32
            };
            Stone {
                height,
                selected: if remaining > 0 {
                    in_motion
                } else {
                    get("mountain.ghost") & (1 << index) != 0
                },
                pending: remaining > 0
                    && pending > 0
                    && (pending != center || queued != 0)
                    && (index as i32 - pending).abs() <= 1,
            }
        })
        .collect()
}

pub(super) fn draw(
    c: &mut ScreenCanvas,
    large: bool,
    sprint_toggle: bool,
    get: impl Fn(&str) -> i32,
) {
    let (first, count) = match get("mountain.near") {
        1 => (0, 3),
        2 => (3, 4),
        3 => (7, 7),
        _ => return,
    };
    let stones = row(first, count, &get);
    let moving = get("mountain.moving") > 0;
    let level = !moving && stones.iter().all(|s| s.height == 0.);
    let ready = get("mountain.attack") == 1 && get("terra_unlocked") == 1;
    let blocked = get("mountain.invalid") == 1;
    let standing = get("mountain.standing") == 1;
    let sprint = get("mountain.sprinting") == 1;
    let accent = if blocked {
        RED
    } else if moving {
        if get("mountain.delta") > 0 { GOLD } else { ICE }
    } else {
        JADE
    };
    let s = if large { 1.20 } else { 1. };
    let center = 20. + 254. * s;
    let top = 76.;
    if level {
        // Once level the path itself is the answer. Clear its sightline.
        c.rect([20., top, 256. * s, 32. * s], INK);
        text(
            c,
            Vec2::new(20. + 128. * s, top + 16. * s),
            "CROSSING LEVEL",
            GOLD,
            s,
        );
        return;
    }
    let title = if !ready {
        if get("terra_unlocked") == 0 {
            "FIND THE GIANT IN THE CAVE"
        } else {
            "HOLD E AND POINT AT TERRA"
        }
    } else if standing {
        if get("hud.interact") == 5 {
            "RETURN TO THE BANK TO CAST"
        } else {
            "STEP OFF THE SELECTED STONES"
        }
    } else if sprint {
        if sprint_toggle {
            "TAP SHIFT TO STOP SPRINTING"
        } else {
            "RELEASE SHIFT TO CAST"
        }
    } else if moving {
        match get("terra.queue").signum() {
            1 => "NEXT   RAISE THREE STONES",
            -1 => "NEXT   LOWER THREE STONES",
            _ if get("mountain.delta") > 0 => "RAISING THREE STONES",
            _ => "LOWERING THREE STONES",
        }
    } else if blocked {
        match get("mountain.direction") {
            1 => "LOWER LIMIT   RAISE WITH LMB",
            -1 => "UPPER LIMIT   LOWER WITH RMB",
            _ => "HEIGHT LIMIT   CHANGE GROUP",
        }
    } else {
        "LEVEL THE TOPS WITH THE GOLD LINE"
    };
    let width = 508. * s;
    let left = center - width * 0.5;
    let mid = top + 56. * s;
    c.rect([left, top, width, 116. * s], INK);
    for dy in [1., 114.] {
        c.rect([left, top + dy * s, width, 1. * s], BRASS);
    }
    text(
        c,
        Vec2::new(center, top + 16. * s),
        title,
        if blocked { RED } else { GOLD },
        s,
    );

    let half = if count == 7 { 23. } else { 32. } * s;
    let r = half * count as f32;
    for side in [-1., 1.] {
        let x = center + side * (r + 15. * s);
        c.rect([x - 12. * s, mid, 24. * s, 24. * s], BRASS);
        c.rect([x - 12. * s, mid, 24. * s, 4. * s], GOLD);
        text(
            c,
            Vec2::new(x + side * 43. * s, mid),
            if side < 0. { "NEAR" } else { "FAR" },
            WHITE,
            s,
        );
    }
    let dir = get("mountain.direction");
    for (i, stone) in stones.iter().enumerate() {
        let x = center - r + half * (2 * i + 1) as f32;
        let y = mid - stone.height * 16. * s;
        let w = half - 3. * s;
        let cap = if stone.selected { accent } else { WHITE };
        let body = if stone.selected {
            [0.024, 0.21, 0.22]
        } else {
            [0.07, 0.095, 0.15]
        };
        c.rect([x - w, y, w * 2., mid + 25. * s - y], body);
        c.rect([x - w, y, w * 2., 4. * s], cap);
        if stone.selected {
            c.rect([x - w, y, 2. * s, mid + 25. * s - y], cap);
            c.rect([x + w - 2. * s, y, 2. * s, mid + 25. * s - y], cap);
            // A three-part bracket groups uneven selected tops. Small
            // chevrons indicate valid directions without suggesting an order.
            c.rect([x - half, mid + 24. * s, half * 2., 2. * s], cap);
            if !moving && !blocked {
                for sign in [-1, 1] {
                    if dir != 0 && dir != sign {
                        continue;
                    }
                    let d = sign as f32;
                    let tip = Vec2::new(x, y + (2. - d * 10.) * s);
                    for side in [-1., 1.] {
                        line(c, tip, tip + Vec2::new(4. * side, 4. * d) * s, 2. * s, cap);
                    }
                }
            }
        }
        if stone.pending {
            c.rect([x - half, mid + 28. * s, 2. * half, 2. * s], JADE);
        }
    }
    c.rect(
        [center - r - 4. * s, mid - s, r * 2. + 8. * s, s * 1.4],
        GOLD,
    );
    if !ready {
        let msg = if get("terra_unlocked") == 0 {
            "PRESS F AT ITS HEART TO LEARN TERRA"
        } else {
            "RELEASE E TO EQUIP"
        };
        text(c, Vec2::new(center, top + 99. * s), msg, WHITE, s);
    } else {
        let color = |sign| {
            if !moving && !standing && !sprint && (dir == 0 && !blocked || dir == sign) {
                WHITE
            } else {
                [0.48, 0.54, 0.64]
            }
        };
        let x = if count == 3 { 85. } else { 153. };
        let y = top + 99. * s;
        text(c, Vec2::new(center - x * s, y), "LMB RAISE", color(1), s);
        if count > 3 {
            text(c, Vec2::new(center, y), "A / D SELECT", JADE, s);
        }
        text(c, Vec2::new(center + x * s, y), "RMB LOWER", color(-1), s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mine(reverse: bool) -> Vec<Stone> {
        row(3, 4, &|k| match k {
            "mountain.heights" => 0b10_01_01_00,
            "mountain.ghost" => 0b111 << 3,
            "mountain.reverse" => i32::from(reverse),
            _ => 0,
        })
    }
    #[test]
    fn mine_reverses_both_height_and_selection_at_far_bank() {
        let chart = |reverse| {
            mine(reverse)
                .iter()
                .map(|s| (s.height, s.selected))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            chart(false),
            [(-1., true), (0., true), (0., true), (1., false)]
        );
        assert_eq!(
            chart(true),
            [(1., false), (0., true), (0., true), (-1., true)]
        );
    }
    #[test]
    fn moving_formation_keeps_its_three_caps_and_a_separate_next_selection() {
        for ticks in 1..=18 {
            let stones = row(3, 4, &|k| match k {
                "mountain.heights" => 0b10_01_01_00,
                "mountain.moving" => ticks,
                "mountain.center" => 4,
                "mountain.delta" => 1,
                "terra.start0" => -1,
                "terra.queue" => -6,
                _ => 0,
            });
            assert_eq!(
                stones.iter().map(|s| s.selected).collect::<Vec<_>>(),
                [true, true, true, false]
            );
            assert_eq!(
                stones.iter().map(|s| s.pending).collect::<Vec<_>>(),
                [false, true, true, true]
            );
            if ticks == 9 {
                assert_eq!(
                    stones.iter().map(|s| s.height).collect::<Vec<_>>(),
                    [-0.5, 0.5, 0.5, 1.]
                );
            }
        }
    }
}
