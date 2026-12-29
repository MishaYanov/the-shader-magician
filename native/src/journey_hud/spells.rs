//! A projected staff seal. Mouse motion is in real time even during slow motion.
use super::{BLUE, Color, GOLD, INK, RED, ScreenCanvas, UV, Vec2, WHITE, inventory::text, line};
use crate::Key;
use std::f32::consts::FRAC_PI_3;

const CENTER: Vec2 = Vec2::new(640., 360.);
const JADE: Color = [0.2, 1., 0.54];
const DORMANT: Color = [0.2, 0.23, 0.35];
const GLYPHS: [(&str, Color); 6] = [
    ("CHROMA", [0.3, 0.88, 1.]),
    ("TERRA", GOLD),
    ("SPECULA", BLUE),
    ("TEXTURA", JADE),
    ("LUMINA", WHITE),
    ("IGNIS", RED),
];

#[derive(Clone, Copy)]
pub(crate) struct Wheel {
    cursor: Vec2,
    // Clockwise from three o'clock. Each slot is selected independently.
    known: [bool; 6],
    attack: usize,
    defense: usize,
}

impl Wheel {
    pub(crate) fn read(get: impl Fn(&str) -> i32) -> Option<Self> {
        if get("caverns.active") == 1 || get("chroma_unlocked") != 1
            || get("player.hp") <= 0
            || matches!(get("fps.pose"), 7..=10 | 13)
            || get("lake.intro") > 0
            || get("forest.intro") > 0
            || get("mountain.intro") > 0
            || get("chapel.intro") > 0
            || get("chapter.end") != 0
            || get("mountain.exit") != 0
        {
            return None;
        }
        let terra = get("terra_unlocked") == 1;
        let city = get("city.active") == 1;
        let ignis = city && get("ignis_unlocked") == 1;
        let specula = (city || get("lake.active") == 1) && get("specula_unlocked") == 1;
        Some(Self {
            cursor: Vec2::ZERO,
            known: [
                true,
                terra,
                specula,
                get("textura_unlocked") == 1,
                get("lumina_unlocked") == 1,
                ignis,
            ],
            defense: if specula && get("specula.equipped") == 1 {
                2
            } else if get("lumina_unlocked") == 1 && get("lumina.equipped") == 1 {
                4
            } else {
                3
            },
            attack: if ignis && get("ignis.equipped") == 1 { 5 } else { usize::from(terra && get("mountain.attack") == 1) },
        })
    }

    pub(crate) fn motion(&mut self, dx: f64, dy: f64) {
        self.cursor = (self.cursor + Vec2::new(dx as f32, dy as f32)).clamp_length_max(175.);
    }

    fn hover(self) -> Option<usize> {
        (self.cursor.length_squared() > 32. * 32.)
            .then(|| ((self.cursor.to_angle() / FRAC_PI_3).round() as i32).rem_euclid(6) as usize)
    }

    pub(crate) fn choice(self) -> Option<Key> {
        let i = self.hover()?;
        if !self.known[i] || i == self.attack || i == self.defense {
            return None;
        }
        match i {
            0 => Some(Key::Z),
            1 => Some(Key::X),
            2 => Some(Key::N),
            3 => Some(Key::B),
            4 => Some(Key::V),
            5 => Some(Key::I),
            _ => None,
        }
    }

    pub(crate) fn draw(
        &self,
        c: &mut ScreenCanvas,
        large: bool,
        objects: &[super::RenderObject],
        camera: &super::CameraUniform,
    ) {
        // Use the same animated crystal as the low-mana indicator on the HUD.
        let staff = objects.iter().find_map(|obj| {
            let skin = obj.skin_palette()?;
            if skin.len() != 35 {
                return None;
            }
            let p = super::Mat4::from_cols_array(&camera.view_projection)
                * super::Mat4::from_cols_array(&obj.transform().model)
                * super::Mat4::from_cols_array(&skin[26])
                * super::Vec4::new(-0.626, 1.015, 0.060, 1.);
            (p.w > 0.).then(|| Vec2::new((1. + p.x / p.w) * 640., (1. + p.y / p.w) * 360.))
        });
        self.seal(c, large, staff);
    }

    fn seal(&self, c: &mut ScreenCanvas, large: bool, staff: Option<Vec2>) {
        let s = if large { 1.2 } else { 1. };
        let hovered = self.hover();
        // The staff's luminous filament meets the attack side of the seal.
        if let Some(staff) = staff.filter(|p| p.is_finite() && p.distance(CENTER) > 245.) {
            let foot = CENTER + (staff - CENTER).normalize() * 223.;
            line(c, foot, staff, 4., INK);
            line(c, foot, staff, 1.6, GOLD);
            diamond(c, staff, 6., GOLD);
        }
        for (i, (name, color)) in GLYPHS.into_iter().enumerate() {
            let angle = i as f32 * FRAC_PI_3;
            let direction = Vec2::from_angle(angle);
            let hot = hovered == Some(i);
            let known = self.known[i];
            let active = known && (i == self.attack || i == self.defense);
            let rim = if hot && known {
                WHITE
            } else if active {
                GOLD
            } else if known {
                color
            } else {
                DORMANT
            };
            let fill = if !known {
                INK
            } else if hot {
                color.map(|v| v * 0.21 + 0.018)
            } else {
                [0.022, 0.039, 0.088]
            };
            let outer = if hot && known { 235. } else { 223. };
            let a = angle - FRAC_PI_3 * 0.5 + 0.012;
            let b = angle + FRAC_PI_3 * 0.5 - 0.012;
            for n in 0..16 {
                let point = |j: i32| Vec2::from_angle(a + (b - a) * (j as f32 / 16.));
                let (u, v) = (point(n), point(n + 1));
                c.push_quad(
                    [u * 94., u * outer, v * outer, v * 94.].map(|p| (CENTER + p).to_array()),
                    [UV; 4],
                    [fill; 4],
                );
                for r in [94., outer] {
                    line(
                        c,
                        CENTER + u * r,
                        CENTER + v * r,
                        if active { 3. } else { 1.5 },
                        rim,
                    );
                }
                if active {
                    line(
                        c,
                        CENTER + u * (outer - 7.),
                        CENTER + v * (outer - 7.),
                        1.5,
                        color,
                    );
                }
            }
            for t in [a, b] {
                let u = Vec2::from_angle(t);
                line(c, CENTER + u * 94., CENTER + u * outer, 1.6, rim);
            }
            let p = CENTER + direction * 158.;
            if known {
                glyph(c, p - Vec2::Y * 14., i, color);
                text(c, p + Vec2::Y * 20., name, WHITE, s);
                if active {
                    diamond(c, CENTER + direction * outer, 7., GOLD);
                }
            } else {
                // Scrambled fragments reveal neither the name nor the spell shape.
                for (j, (x, y)) in [(-12., -7.), (6., -12.), (-3., 6.), (14., 5.)]
                    .into_iter()
                    .enumerate()
                {
                    let d = Vec2::from_angle(angle + j as f32 * 2.1) * 9.;
                    let q = p + Vec2::new(x, y);
                    line(c, q - d, q + d, 3., DORMANT);
                    line(c, q + d, q + d + d.perp() * 0.5, 2., DORMANT);
                }
            }
        }
        for j in 0..60 {
            let u = Vec2::from_angle(j as f32 * FRAC_PI_3 / 10.);
            let v = Vec2::from_angle((j + 1) as f32 * FRAC_PI_3 / 10.);
            line(c, CENTER + u * 84., CENTER + v * 84., 2., GOLD);
            line(c, CENTER + u * 244., CENTER + v * 244., 1.4, INK);
            if j % 5 == 0 {
                diamond(c, CENTER + u * 244., 4., GOLD);
            }
        }
        // Explain the held defense at selection time without covering play.
        let help = match hovered.filter(|&i| self.known[i]) {
            Some(3) => "HOLD RMB TO GUARD   LMB CAN STILL CAST",
            Some(2) => "HOLD RMB TO REFLECT   RELEASE TO ATTACK",
            Some(4) => "HOLD RMB TO HEAL   RELEASE TO ATTACK",
            _ => "RMB  DEFENSE     /     ATTACK  LMB",
        };
        for (y, label) in [
            (-282., help),
            (282., "RELEASE E TO EQUIP     ESC TO CANCEL"),
        ] {
            let w = (label.len() as f32 * 12. + 36.) * s;
            c.rect([640. - w / 2., 360. + y - 17. * s, w, 34. * s], INK);
            text(c, CENTER + Vec2::Y * y, label, WHITE, s);
        }
        let label = match hovered {
            Some(i) if !self.known[i] => "LOCKED",
            Some(i) => GLYPHS[i].0,
            None => "KEEP",
        };
        c.rect([581., 318., 118., 34.], INK);
        text(c, CENTER - Vec2::Y * 25., label, GOLD, s);
        diamond(c, CENTER + self.cursor, 10., INK);
        diamond(c, CENTER + self.cursor, 6., WHITE);
    }
}

fn diamond(c: &mut ScreenCanvas, p: Vec2, r: f32, color: Color) {
    c.push_quad(
        [-Vec2::Y, Vec2::X, Vec2::Y, -Vec2::X].map(|d| (p + d * r).to_array()),
        [UV; 4],
        [color; 4],
    );
}

pub(super) fn glyph(c: &mut ScreenCanvas, p: Vec2, i: usize, color: Color) {
    match i {
        0 => {
            for (j, tint) in [RED, GOLD, BLUE].into_iter().enumerate() {
                diamond(
                    c,
                    p + Vec2::from_angle(-1.57 + j as f32 * 2.094) * 10.,
                    9.,
                    tint,
                );
            }
        }
        1 => {
            for (x, y, h) in [(-13., 6., 10.), (0., -4., 16.), (13., 3., 12.)] {
                c.rect([p.x + x - 4., p.y + y - h, 8., h * 2.], color);
                diamond(c, p + Vec2::new(x, y - h), 4., WHITE);
            }
        }
        2 => {
            diamond(c, p, 17., color);
            diamond(c, p, 13., INK);
            line(c, p - Vec2::new(6., -3.), p + Vec2::new(3., -6.), 2., WHITE);
        }
        4 => {
            for j in 0..6 {
                let ray = Vec2::from_angle(j as f32 * FRAC_PI_3);
                line(c, p + ray * 10., p + ray * 18., 2., GOLD);
            }
            diamond(c, p, 8., WHITE);
        }
        5 => {
            diamond(c, p, 17., color);
            diamond(c, p + Vec2::Y * 4., 9., GOLD);
            diamond(c, p + Vec2::Y * 6., 4., WHITE);
        }
        _ => {
            for x in [-7., 7.] {
                diamond(c, p + Vec2::X * x, 16., color);
                diamond(c, p + Vec2::X * x, 11., INK);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn available(k: &str) -> i32 {
        match k {
            "chroma_unlocked" | "textura_unlocked" | "terra_unlocked" | "player.hp" => 1,
            _ => 0,
        }
    }
    #[test]
    fn selection_cannot_toggle_or_unlock_a_spell() {
        let mut w = Wheel::read(available).unwrap();
        assert_eq!(w.choice(), None);
        for i in 0..6 {
            w.cursor = Vec2::from_angle(FRAC_PI_3 * i as f32) * 100.;
            assert_eq!(w.hover(), Some(i));
            assert_eq!(w.choice(), (i == 1).then_some(Key::X));
            w.seal(&mut ScreenCanvas::new([1280., 720.]), true, None);
        }
        w.known[1] = false;
        w.cursor = Vec2::new(70., 100.);
        assert_eq!(w.choice(), None);
    }
    #[test]
    fn mouse_crosses_center_and_changes_only_attack() {
        let mut w = Wheel::read(|k| {
            if k == "mountain.attack" {
                1
            } else {
                available(k)
            }
        })
        .unwrap();
        w.motion(-120., 0.);
        assert_eq!(w.choice(), None);
        w.motion(104., 0.);
        assert_eq!(w.hover(), None);
        w.motion(130., 0.);
        assert_eq!(w.choice(), Some(Key::Z));
    }
    #[test]
    fn specula_requires_the_page_and_can_switch_back_to_textura() {
        let mut w = Wheel::read(|k| match k {
            "specula_unlocked" | "lake.active" => 1,
            _ => available(k),
        }).unwrap();
        w.cursor = Vec2::from_angle(2. * FRAC_PI_3) * 100.;
        assert_eq!(w.choice(), Some(Key::N));
        w.defense = 2;
        assert_eq!(w.choice(), None);
        w.cursor = -Vec2::X * 100.;
        assert_eq!(w.choice(), Some(Key::B));
    }
    #[test]
    fn city_equips_ignis_without_losing_specula() {
        let mut wheel = Wheel::read(|k| match k {
            "city.active" | "ignis_unlocked" | "specula_unlocked" | "specula.equipped" => 1,
            _ => available(k),
        }).unwrap();
        wheel.motion(50., -85.);
        assert_eq!(wheel.choice(), Some(Key::I));
        assert_eq!(wheel.defense, 2);
        wheel.attack = 5;
        assert_eq!(wheel.choice(), None);
    }
    #[test]
    fn separate_defense_selection() {
        let mut w = Wheel::read(|k| {
            if k == "lumina_unlocked" {
                1
            } else {
                available(k)
            }
        })
        .unwrap();
        w.cursor = Vec2::from_angle(4. * FRAC_PI_3) * 100.;
        assert_eq!(w.choice(), Some(Key::V));
        w.defense = 4;
        w.cursor = -Vec2::X * 100.;
        assert_eq!(w.choice(), Some(Key::B));
    }
    #[test]
    fn unavailable_in_intros_and_journal() {
        for (key, v) in [
            ("chroma_unlocked", 0),
            ("player.hp", 0),
            ("lake.intro", 450),
            ("forest.intro", 300),
            ("mountain.intro", 30),
            ("fps.pose", 8),
        ] {
            assert!(Wheel::read(|k| if k == key { v } else { available(k) }).is_none());
        }
    }
}
