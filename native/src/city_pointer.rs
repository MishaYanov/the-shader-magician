//! Project the OS cursor onto the paving. Ten held actions carry an absolute
//! sample, so slow motion, replays and missed frames never accumulate drift.
use crate::{GameApp, Key};
use engine_gameplay_catalog::project_gameplay::Progress;

fn encode([x, y]: [f32; 2]) -> usize {
    // Camera is 24 m above and 6 m south, looking at the mage with 56 degree vertical FOV.
    let slope = (28_f32.to_radians()).tan() / 360.;
    let down = (y - 360.) * slope;
    let distance = 24. * 17_f32.sqrt() / (4. + down);
    let dx = (x - 640.) * slope * distance;
    let dz = 6. + distance * (4. * down - 1.) / 17_f32.sqrt();
    let ix = (dx.round() + 15.).clamp(0., 30.) as usize;
    let iz = ((dz / 0.8).round() + 15.).clamp(0., 30.) as usize;
    // Codes 0..30 are ordinary paving. Reserve the final column and
    // row for overflow so far horizontal clicks cannot become 15 m shots.
    if dx.round() > 15. {
        31 | (iz << 5)
    } else if dx.round() < -15. {
        iz | (31 << 5)
    } else {
        ix | (iz << 5)
    }
}

// The profile allows 24 actions. The closed book and idle wheel lend their
// keys to the pointer while Enter marks the sample. The open book and wheel
// always receive the original input, including arrow navigation.
const POINTER: [Key; 11] = [
    Key::ArrowUp,
    Key::ArrowDown,
    Key::C,
    Key::E,
    Key::Z,
    Key::X,
    Key::N,
    Key::B,
    Key::V,
    Key::I,
    Key::Enter,
];
impl GameApp {
    pub(crate) fn release_city_pointer(&mut self) {
        for key in POINTER {
            self.input.release(key);
        }
    }

    pub(crate) fn city_view(&self) -> bool {
        self.flow.hud()
            && self
                .editor
                .play_progress::<Progress>()
                .is_some_and(|p| p.values().get("city.active") == Some(&1))
    }

    pub(crate) fn sync_city_pointer(&mut self) {
        if self.replaying_playtest() || !self.city_view() || self.flow.modal() {
            return;
        }
        if self.mouse_captured {
            self.set_mouse_capture(false);
        }
        let Some(window) = self.window.as_ref() else {
            return;
        };
        if self.flow.spells.is_some() || self.flow.wheel.is_some() || !window.has_focus() {
            return;
        }
        let Some(progress) = self.editor.play_progress::<Progress>() else {
            return;
        };

        let code = match progress.values().get("fps.pose").copied() {
            Some(7..=10 | 13) if progress.values().get("fps.page") != Some(&3) => {
                return self.release_city_pointer();
            }
            Some(7..=10 | 13) => return,
            _ => match self.journey_ui.coords(self.cursor_position) {
                Some([x, y]) => {
                    let size = window.inner_size();
                    let Some(rect) = runtime::GameContentRect::fit(size.width, size.height) else {
                        return;
                    };
                    let x = 640. + (x - 640.) * rect.aspect() * 9. / 16.;
                    encode([x, y]) | 1024
                }
                None => return,
            },
        };
        for (i, key) in POINTER.into_iter().enumerate() {
            let down = code & (1 << i) != 0;
            if down != self.input.is_held(key) {
                self.input.release(key);
                if down {
                    self.input.press(key);
                }
            }
        }
    }
}

#[test]
fn cursor_matches_paving() {
    assert_eq!(encode([640., 360.]), 15 | (15 << 5));
    assert_eq!(encode([913.7, 360.]), 25 | (15 << 5));
    assert_eq!(encode([640., 166.]), 15 | (5 << 5));
    assert_eq!(encode([640., 590.]), 15 | (25 << 5));
    assert_eq!(encode([1200., 360.]), 31 | (15 << 5));
    assert_eq!(encode([80., 360.]), 15 | (31 << 5));
}

#[test]
fn pointer_bits_do_not_swallow_spell_selection() {
    let mut app = GameApp::default();
    for key in POINTER {
        app.input.press(key);
    }
    app.release_city_pointer();
    app.input.suppress_held();
    let mut wheel = crate::journey_hud::spells::Wheel::read(|key| {
        i32::from(matches!(
            key,
            "city.active" | "ignis_unlocked" | "chroma_unlocked" | "player.hp"
        ))
    })
    .unwrap();
    wheel.motion(55., -89.);
    app.input.press(wheel.choice().unwrap());
    assert!(app.input.just_pressed(Key::I));
    assert!(!app.input.is_held(Key::Enter));
    assert!(!app.input.is_held(Key::ArrowUp));
}
