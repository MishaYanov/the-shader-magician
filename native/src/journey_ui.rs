//! Native journey menu. The flow owns game transitions and this layer owns panel state.
#[cfg(windows)]
mod accessibility;
mod preferences;
mod visual;

use crate::flow::{Action, Journey};
use preferences::Settings;
use std::path::PathBuf;
use winit::{
    event::{ElementState, MouseButton},
    keyboard::{KeyCode as K, PhysicalKey},
};

#[derive(Default)]
pub(crate) struct JourneyUi {
    #[cfg(windows)]
    announcement: String,
    title: String,
    pub settings: Settings,
    pub(crate) foliage: crate::scene_rendering::foliage::Cache,
    profile: Option<PathBuf>,
    unsaved: bool,
    returning: bool,
    panel: Panel,
    focus: usize,
    last_screen: Option<(bool, bool, bool)>,
    shift: [bool; 2],
    viewport: [u32; 4],
    buttons: Vec<[f32; 4]>,
    graphics: Option<visual::Graphics>,
    dragging: Option<usize>,
}

#[derive(Default, Copy, Clone, PartialEq)]
enum Panel {
    #[default]
    Root,
    Settings,
    Confirm,
}

impl JourneyUi {
    fn sync(&mut self, f: &Journey) {
        let screen = (f.title(), f.paused(), f.loading().is_some());
        if self.last_screen != Some(screen) {
            self.last_screen = Some(screen);
            self.panel = Panel::Root;
            self.focus = usize::from(f.title() && f.saved().is_some());
            self.buttons.clear();
            self.dragging = None;
            self.shift = [false; 2];
        }
    }

    fn enabled(&self, f: &Journey, i: usize) -> bool {
        !(self.panel == Panel::Root && f.title() && i == 1 && f.saved().is_none())
    }

    fn select(&mut self, panel: Panel, focus: usize) {
        self.panel = panel;
        self.focus = focus;
        self.buttons.clear();
        self.dragging = None;
    }

    fn activate(&mut self, f: &Journey, back: bool) -> Option<Action> {
        match self.panel {
            Panel::Settings if back || self.focus == f.settings_back() => {
                self.select(Panel::Root, 2)
            }
            Panel::Settings => self.adjust(1, None),
            Panel::Confirm => {
                let source = self.confirm_source(f);
                if back || self.focus == 0 {
                    self.select(Panel::Root, source);
                } else {
                    self.select(Panel::Root, source);
                    return Some(if f.title() {
                        Action::Start
                    } else if source == 1 {
                        Action::Reset
                    } else {
                        Action::Return
                    });
                }
            }
            Panel::Root if back => return (!f.title()).then_some(Action::Resume),
            Panel::Root => match (f.title(), self.focus) {
                (_, 2) => self.select(Panel::Settings, 0),
                (true, 0) if f.saved().is_none() => return Some(Action::Start),
                (true, 1) if f.saved().is_some() => return Some(Action::Load),
                (true, 3) => return Some(Action::Quit),
                (false, 0) => return Some(Action::Resume),
                (true, 1) => (),
                _ => {
                    self.returning = self.focus == 3;
                    self.select(Panel::Confirm, 0);
                }
            },
        }
        None
    }

    fn confirm_source(&self, f: &Journey) -> usize {
        if f.title() {
            0
        } else if self.returning {
            3
        } else {
            1
        }
    }

    pub fn key(
        &mut self,
        f: &Journey,
        key: PhysicalKey,
        state: ElementState,
        repeat: bool,
    ) -> Option<Action> {
        self.sync(f);
        let PhysicalKey::Code(k) = key else {
            return None;
        };
        let pressed = state == ElementState::Pressed;
        if matches!(k, K::ShiftLeft | K::ShiftRight) {
            self.shift[usize::from(k == K::ShiftRight)] = pressed;
        }
        if !pressed || f.loading().is_some() {
            return None;
        }
        let slider = self.panel == Panel::Settings && self.focus < 3;
        match k {
            K::Escape if !repeat => return self.activate(f, true),
            K::Enter | K::NumpadEnter | K::Space if !repeat => return self.activate(f, false),
            K::Home | K::End if slider => self.adjust(0, Some(if k == K::Home { 0 } else { 100 })),
            K::ArrowLeft | K::ArrowRight
                if self.panel == Panel::Settings && self.focus != f.settings_back() =>
            {
                if slider || !repeat {
                    self.adjust(if k == K::ArrowLeft { -1 } else { 1 }, None);
                }
            }
            K::Tab | K::ArrowDown | K::ArrowUp | K::ArrowLeft | K::ArrowRight => {
                let n = match self.panel {
                    Panel::Root => 4,
                    Panel::Confirm => 2,
                    Panel::Settings => f.settings_back() + 1,
                };
                let prev = matches!(k, K::ArrowUp | K::ArrowLeft)
                    || k == K::Tab && self.shift.contains(&true);
                loop {
                    self.focus = (self.focus + if prev { n - 1 } else { 1 }) % n;
                    if self.enabled(f, self.focus) {
                        break;
                    }
                }
            }
            _ => (),
        }
        None
    }

    fn panel_scale(&self) -> [f32; 2] {
        let [_, _, w, h] = self.viewport;
        let aspect = w.max(1) as f32 / h.max(1) as f32;
        [((16. / 9.) / aspect).min(1.), (aspect * (9. / 16.)).min(1.)]
    }

    pub(super) fn coords(&self, pos: Option<[f64; 2]>) -> Option<[f32; 2]> {
        let [x, y] = pos?;
        let [left, top, w, h] = self.viewport;
        if w == 0 || h == 0 {
            return None;
        }
        Some([
            (x as f32 - left as f32) * 1280. / w as f32,
            (y as f32 - top as f32) * 720. / h as f32,
        ])
    }

    fn panel_coords(&self, pos: Option<[f64; 2]>) -> Option<[f32; 2]> {
        let [x, y] = self.coords(pos)?;
        let [sx, sy] = self.panel_scale();
        Some([640. + (x - 640.) / sx, 360. + (y - 360.) / sy])
    }

    fn hit(&self, pos: Option<[f64; 2]>) -> Option<usize> {
        let [x, y] = self.panel_coords(pos)?;
        self.buttons
            .iter()
            .position(|[l, t, w, h]| x >= *l && x < l + w && y >= *t && y < t + h)
    }

    fn drag(&mut self, pos: Option<[f64; 2]>) {
        if let Some([x, _]) = self.panel_coords(pos) {
            let value =
                (((x - visual::SLIDER_X) / visual::SLIDER_W).clamp(0., 1.) * 20.).round() as u8 * 5;
            self.adjust(0, Some(value));
        }
    }

    pub fn hover(&mut self, pos: Option<[f64; 2]>) {
        if self.dragging.is_some() {
            self.drag(pos)
        } else if let Some(i) = self.hit(pos) {
            self.focus = i;
        }
    }

    pub fn pointer(
        &mut self,
        f: &Journey,
        pos: Option<[f64; 2]>,
        button: MouseButton,
        state: ElementState,
    ) -> Option<Action> {
        self.sync(f);
        if button != MouseButton::Left || f.loading().is_some() {
            return None;
        }
        if state == ElementState::Released {
            self.dragging = None;
            return None;
        }
        let i = self.hit(pos)?;
        if !self.enabled(f, i) {
            return None;
        }
        self.focus = i;
        if self.panel == Panel::Settings && i < 3 {
            if self.panel_coords(pos)?[0] >= visual::SLIDER_X - 12. {
                self.dragging = Some(i);
                self.drag(pos);
            }
            return None;
        }
        self.activate(f, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_starts_on_cancel_and_back_restores_focus() {
        let mut ui = JourneyUi::default();
        let f = Journey::default();
        let mut press = |key| ui.key(&f, PhysicalKey::Code(key), ElementState::Pressed, false);
        press(K::Tab);
        assert!(press(K::Enter).is_none());
        assert!(press(K::Enter).is_none());
        press(K::Enter);
        press(K::Tab);
        assert!(matches!(press(K::Enter), Some(Action::Reset)));
    }
    #[test]
    fn mouse_adjusts_slider_and_keyboard_closes_to_origin() {
        let f = Journey::default();
        let tmp = tempfile::tempdir().unwrap();
        let mut ui = JourneyUi {
            viewport: [0, 0, 1280, 720],
            profile: Some(tmp.path().join("preferences.json")),
            ..Default::default()
        };
        ui.sync(&f);
        ui.buttons = vec![[0., 0., 0., 0.], [0., 0., 0., 0.], [100., 380., 300., 60.]];
        ui.pointer(
            &f,
            Some([110., 400.]),
            MouseButton::Left,
            ElementState::Pressed,
        );
        assert!(ui.panel == Panel::Settings);
        ui.buttons = vec![[200., 133., 800., 60.]];
        ui.pointer(
            &f,
            Some([788., 152.]),
            MouseButton::Left,
            ElementState::Pressed,
        );
        assert_eq!(ui.settings.sound, 50);
        ui.hover(Some([838., 152.]));
        assert_eq!(ui.settings.sound, 75);
        ui.pointer(&f, None, MouseButton::Left, ElementState::Released);
        ui.hover(Some([728., 152.]));
        assert_eq!(ui.settings.sound, 75);
        ui.key(
            &f,
            PhysicalKey::Code(K::Escape),
            ElementState::Pressed,
            false,
        );
        assert!(ui.panel == Panel::Root);
        assert_eq!(ui.focus, 2);
    }

    #[test]
    fn ultrawide_hitboxes_follow_the_centered_menu() {
        let ui = JourneyUi {
            viewport: [0, 0, 3440, 1440],
            buttons: vec![[40., 40., 100., 80.]],
            ..Default::default()
        };
        assert_eq!(ui.hit(Some([560., 100.])), Some(0));
        assert_eq!(ui.hit(Some([120., 100.])), None);
    }

    #[test]
    fn letterboxed_input_targets_only_the_expected_button() {
        let ui = JourneyUi {
            viewport: [320, 0, 640, 360],
            buttons: vec![[40., 40., 100., 80.]],
            ..Default::default()
        };
        assert_eq!(ui.hit(Some([350., 30.])), Some(0));
        assert_eq!(ui.hit(Some([30., 30.])), None);
    }
}
