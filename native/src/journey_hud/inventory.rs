//! Potion feedback uses the two bottle joints, independent of the cover animation.
use super::{BLUE, Color, GOLD, INK, Mat4, RED, ScreenCanvas, UV, Vec2, Vec4, WHITE};

const PAPER: Color = [0.79, 0.65, 0.41];
const BRASS: Color = [0.34, 0.17, 0.036];
const GLASS: Color = [0.032, 0.055, 0.088];

pub(super) struct Bag {
    counts: [i32; 2],
    notice: i32,
    near: i32,
}

impl Bag {
    pub(super) fn read(get: impl Fn(&str) -> i32) -> Self {
        Self {
            counts: ["inventory.health", "inventory.mana"].map(|key| get(key).clamp(0, 3)),
            notice: if get("inventory.ticks") > 0 {
                get("inventory.notice")
            } else {
                0
            },
            near: get("inventory.near"),
        }
    }

    pub(super) fn prompt(&self, c: &mut ScreenCanvas, scale: f32) {
        let (label, color) = match self.near {
            1 => ("HEALTH POTION   1 TO DRINK", RED),
            2 => ("MANA POTION   2 TO DRINK", BLUE),
            3 => ("HEALTH BAG FULL", RED),
            4 => ("MANA BAG FULL", BLUE),
            _ => return,
        };
        tag(c, Vec2::new(640., 421.), label, color, scale);
    }

    pub(super) fn bottles(
        &self,
        c: &mut ScreenCanvas,
        transform: Mat4,
        skin: &[[f32; 16]],
        scale: f32,
    ) {
        for (slot, (joint, x, color, name)) in
            [(34, 0.541, RED, "HEALTH"), (33, 0.7105, BLUE, "MANA")]
                .into_iter()
                .enumerate()
        {
            let projection = transform * Mat4::from_cols_array(&skin[joint]);
            let p = projection * Vec4::new(x, 0.665, 0.072, 1.);
            if !p.is_finite() || p.w < 0.001 {
                continue;
            }
            let at = Vec2::new((1. + p.x / p.w) * 640., (1. + p.y / p.w) * 360.);
            // Project the radius in view space. Keep the liquid level horizontal.
            let radius =
                (projection.row(1).truncate().length() * 360. * 0.014 / p.w).clamp(6., 14.);
            let count = self.counts[slot];
            flask(c, at, radius, count, color);
            if self.notice == slot as i32 + 1 {
                let anchor = Vec2::new(
                    at.x.clamp(110., 1170.),
                    (at.y + 34. * scale).clamp(22., 694.),
                );
                tag(
                    c,
                    anchor,
                    &format!("{}  {name} {count}/3", slot + 1),
                    color,
                    scale,
                );
            }
        }
    }

    pub(super) fn spread(&self, c: &mut ScreenCanvas, large: bool) {
        let s = if large { 1.28 } else { 1. };
        let mid = Vec2::new(650., 391.);
        c.rect(
            [mid.x - 172. * s, mid.y - 106. * s, 344. * s, 212. * s],
            INK,
        );
        for (i, (side, color, label, key, effect, recovery)) in [
            (-1., RED, "HEALTH", "1", "+50 HP", "NO REGEN"),
            (1., BLUE, "MANA", "2", "+50 MANA", "2 PER SEC"),
        ]
        .into_iter()
        .enumerate()
        {
            let at = mid + Vec2::X * (side * 88. * s);
            let count = self.counts[i];
            c.rect([at.x - 80. * s, at.y - 102. * s, 160. * s, 204. * s], PAPER);
            c.rect([at.x - 73. * s, at.y - 95. * s, 146. * s, 190. * s], BRASS);
            c.rect([at.x - 72. * s, at.y - 94. * s, 144. * s, 188. * s], PAPER);
            text(c, at - Vec2::Y * 75. * s, label, INK, s);
            c.rect([at.x - 49. * s, at.y - 61. * s, 98. * s, s], BRASS);
            let center = at - Vec2::Y * 30. * s;
            c.rect(
                [center.x - 7. * s, center.y - 23. * s, 14. * s, 12. * s],
                BRASS,
            );
            c.rect(
                [center.x - 9. * s, center.y - 19. * s, 18. * s, 5. * s],
                INK,
            );
            flask(c, center, 17. * s, count, color);
            text(c, at + Vec2::Y * 4. * s, &format!("{count} / 3"), INK, s);
            text(c, at + Vec2::Y * 26. * s, effect, INK, s);
            text(c, at + Vec2::Y * 49. * s, recovery, BRASS, s * 0.93);
            c.rect([at.x - 11. * s, at.y + 63. * s, 22. * s, 22. * s], INK);
            text(c, at + Vec2::Y * 74. * s, key, WHITE, s);
        }
    }
}

fn flask(c: &mut ScreenCanvas, at: Vec2, radius: f32, count: i32, color: Color) {
    let mut band = |top: f32, bottom: f32, a: f32, b: f32, tint: Color| {
        let points = [[-a, top], [a, top], [b, bottom], [-b, bottom]];
        c.push_quad(
            points.map(|v| (at + Vec2::from_array(v) * radius).to_array()),
            [UV; 4],
            [tint; 4],
        );
    };
    band(-1., 0., 0.57, 1., INK);
    band(0., 1., 1., 0.57, INK);
    for i in 0..3 {
        let y = 0.3 - i as f32 * 0.6;
        let (a, b) = [(0.80, 0.48), (0.80, 0.80), (0.48, 0.80)][i as usize];
        band(y, y + 0.48, a, b, if i < count { color } else { GLASS });
    }
    c.rect(
        [
            at.x - radius * 0.36,
            at.y - radius * 0.76,
            radius * 0.19,
            radius * 0.29,
        ],
        WHITE,
    );
}

fn tag(c: &mut ScreenCanvas, at: Vec2, label: &str, color: Color, s: f32) {
    let width = (label.len() as f32 * 12. + 28.) * s;
    let left = at.x - width * 0.5;
    c.rect([left, at.y - 15. * s, width, 30. * s], GOLD);
    c.rect([left + s, at.y - 14. * s, width - 2. * s, 28. * s], INK);
    c.rect([left + 4. * s, at.y - 10. * s, 3. * s, 20. * s], color);
    text(c, at, label, WHITE, s);
}

// The Player bitmap atlas stores each ASCII glyph in the first 5x7 of an 8x8 cell.
pub(super) fn text(c: &mut ScreenCanvas, at: Vec2, label: &str, color: Color, s: f32) {
    let left = at.x - (label.len() as f32 * 6. - 1.) * s;
    for (i, ch) in label.bytes().enumerate() {
        let x = (ch % 16 * 8) as f32;
        let y = (ch / 16 * 8) as f32;
        c.quad(
            [left + i as f32 * 12. * s, at.y - 7. * s, 10. * s, 14. * s],
            [x / 128., y / 64., (x + 5.) / 128., (y + 7.) / 64.],
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_exactly_one_segment_per_dose() {
        for count in 0..=3 {
            let mut c = ScreenCanvas::new([1280., 720.]);
            flask(&mut c, Vec2::ZERO, 10., count, BLUE);
            assert_eq!(
                c.vertices().iter().filter(|v| v.normal == BLUE).count(),
                count as usize * 4
            );
        }
    }

    #[test]
    fn notice_ends_without_changing_stock() {
        for ticks in [0, 1, 60] {
            let bag = Bag::read(|k| match k {
                "inventory.health" => 2,
                "inventory.notice" => 1,
                "inventory.ticks" => ticks,
                _ => 0,
            });
            assert_eq!(bag.counts, [2, 0]);
            assert_eq!(bag.notice != 0, ticks > 0);
        }
    }
}
