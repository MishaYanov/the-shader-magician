//! Send focus, availability and value changes to Windows screen readers.
use super::{Journey, JourneyUi, Panel};
use windows::{
    Win32::{Foundation::HWND, UI::Accessibility::*},
    core::BSTR,
};
use winit::{
    raw_window_handle::{HasWindowHandle, RawWindowHandle},
    window::Window,
};

impl JourneyUi {
    fn spoken_control(&self, f: &Journey) -> String {
        let i = self.focus;
        if let Some(s) = f.loading() {
            return format!("Loading {s}");
        }
        match self.panel {
            Panel::Settings if i < 3 => format!(
                "{}, slider, {} percent, minimum zero, maximum 100",
                ["Sound", "Brightness", "Mouse sensitivity"][i],
                self.settings.sliders()[i]
            ),
            Panel::Settings if i < 7 => {
                let state = match (i >= 5, self.settings.flags()[i - 3]) {
                    (false, true) => "on",
                    (false, false) => "off",
                    (true, true) => "toggle",
                    (true, false) => "hold",
                };
                format!(
                    "{}, toggle button, {state}",
                    [
                        "Reduce camera motion",
                        "Larger interface and text",
                        "Sprint",
                        "Crouch"
                    ][i - 3]
                )
            }
            Panel::Settings if i == 7 && f.vegetation().is_some() => format!(
                "Graphics preset, {}, switch with left or right",
                if self.settings.low_graphics {
                    "Low"
                } else {
                    "Standard"
                }
            ),
            Panel::Settings => "Back, button".into(),
            Panel::Confirm => {
                let confirm = if f.title() {
                    "Start Game"
                } else if self.returning {
                    "Exit to Main Menu"
                } else {
                    "Reset Level"
                };
                let message = if f.title() {
                    "Start over and replace your saved game?"
                } else {
                    "Changes since the last save will be lost."
                };
                let choice = if i == 0 { "Cancel" } else { confirm };
                format!("{confirm}. {message} {choice}, button")
            }
            Panel::Root if !f.title() => format!(
                "Paused. {}, button",
                ["Resume", "Reset Level", "Settings", "Exit to Main Menu"][i]
            ),
            Panel::Root if i == 1 => format!(
                "Load Last Journey, button. {}",
                f.saved().unwrap_or("Disabled. No saved game")
            ),
            Panel::Root if i == 0 && f.saved().is_none() => {
                "Start Game, button. Load Last Journey disabled. No saved game.".into()
            }
            Panel::Root => format!(
                "{}, button",
                ["Start Game", "Load Last Journey", "Settings", "Exit"][i]
            ),
        }
    }
    pub(crate) fn announce(&mut self, f: &Journey, window: &Window) {
        self.sync(f);
        // SAFETY: no arguments or retained state. Poll only when a menu is active.
        if !f.modal() || !unsafe { UiaClientsAreListening().as_bool() } {
            self.announcement.clear();
            return;
        }
        let mut text = self.spoken_control(f);
        if let Some(s) = f.error() {
            text.push_str(". ");
            text.push_str(s);
        }
        if self.announcement == text {
            return;
        }
        self.announcement = text;
        let Ok(handle) = window.window_handle() else {
            return;
        };
        let RawWindowHandle::Win32(handle) = handle.as_raw() else {
            return;
        };
        // SAFETY: the live winit window owns this HWND on the UI thread. The COM
        // provider and both BSTRs are scoped to this synchronous UIA notification.
        unsafe {
            let Ok(provider) = UiaHostProviderFromHwnd(HWND(handle.hwnd.get() as *mut _)) else {
                return;
            };
            if let Err(error) = UiaRaiseNotificationEvent(
                &provider,
                NotificationKind_Other,
                NotificationProcessing_MostRecent,
                &BSTR::from(self.announcement.as_str()),
                &BSTR::from("JourneyMenu"),
            ) {
                tracing::debug!(%error,"Journey announcement unavailable");
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn announce_slider_values() {
        let mut ui = JourneyUi {
            panel: Panel::Settings,
            ..Default::default()
        };
        ui.settings.sound = 65;
        assert!(
            ui.spoken_control(&Journey::default())
                .starts_with("Sound, slider, 65 percent")
        );
    }
}
