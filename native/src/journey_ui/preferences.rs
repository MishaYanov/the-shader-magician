use super::{JourneyUi, PathBuf};
use crate::local_player_files::{profile_directory, read_bounded};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, io::Write};

#[derive(Serialize, Deserialize, PartialEq, Clone, Copy)]
#[serde(default)]
pub(crate) struct Settings {
    pub low_graphics: bool,
    pub sound: u8,
    pub brightness: u8,
    pub sensitivity: u8,
    pub reduce_motion: bool,
    pub large: bool,
    pub sprint_toggle: bool,
    pub crouch_toggle: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            low_graphics: false,
            sound: 100,
            brightness: 50,
            sensitivity: 50,
            reduce_motion: false,
            large: false,
            sprint_toggle: false,
            crouch_toggle: false,
        }
    }
}
impl Settings {
    pub(super) fn sliders(&self) -> [u8; 3] {
        [self.sound, self.brightness, self.sensitivity]
    }
    pub(super) fn flags(&self) -> [bool; 4] {
        [
            self.reduce_motion,
            self.large,
            self.sprint_toggle,
            self.crouch_toggle,
        ]
    }
}
impl JourneyUi {
    pub fn init(&mut self, title: &str) {
        self.title = title.to_string();
        let dir = if cfg!(windows) {
            std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
        } else {
            std::env::var_os("XDG_STATE_HOME")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))
        };
        self.profile = dir
            .filter(|p| p.is_absolute())
            .and_then(|p| {
                profile_directory(&p, &["GameEngine", "journey"], true)
                    .ok()
                    .flatten()
            })
            .map(|p| p.join(format!("{:x}.json", Sha256::digest(title.as_bytes()))));
        if let Some(path) = &self.profile
            && let Ok(Some(raw)) = read_bounded(path, 2048)
            && let Ok(s) = serde_json::from_slice::<Settings>(&raw)
            && s.sliders().iter().all(|v| *v <= 100)
        {
            self.settings = s;
        }
    }
    fn save_settings(&self) -> std::io::Result<()> {
        let file = self
            .profile
            .as_ref()
            .ok_or_else(|| std::io::Error::other("No user storage"))?;

        let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
        let mut writer = fs::File::create_new(&tmp)?;
        let result = (|| {
            writer.write_all(&serde_json::to_vec(&self.settings)?)?;
            writer.sync_all()?;
            drop(writer);
            fs::rename(&tmp, file)
        })();
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result
    }
    pub(super) fn adjust(&mut self, sign: i16, exact: Option<u8>) {
        let before = self.settings;
        let s = &mut self.settings;
        if self.focus < 3 {
            let v = [&mut s.sound, &mut s.brightness, &mut s.sensitivity]
                .into_iter()
                .nth(self.focus)
                .unwrap();
            *v = exact.unwrap_or((i16::from(*v) + 5 * sign).clamp(0, 100) as u8);
        } else if self.focus < 7 {
            let v = [
                &mut s.reduce_motion,
                &mut s.large,
                &mut s.sprint_toggle,
                &mut s.crouch_toggle,
            ]
            .into_iter()
            .nth(self.focus - 3)
            .unwrap();
            *v = !*v;
        } else if self.focus == 7 {
            s.low_graphics = !s.low_graphics;
        }
        if self.settings != before {
            self.unsaved = self.save_settings().is_err();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sliders_and_toggles_persist_independently() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("settings.json");
        let mut ui = JourneyUi {
            profile: Some(path.clone()),
            ..Default::default()
        };
        ui.adjust(-1, None);
        ui.focus = 1;
        ui.adjust(0, Some(100));
        ui.adjust(1, None);
        ui.focus = 5;
        ui.adjust(1, None);
        ui.focus = 7;
        ui.adjust(1, None);
        assert!(!ui.unsaved);
        let s: Settings = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert!(s.low_graphics);
        assert!(
            !serde_json::from_str::<Settings>(r#"{"sound":50}"#)
                .unwrap()
                .low_graphics
        );
        assert_eq!(s.sliders(), [95, 100, 50]);
        assert_eq!(s.flags(), [false, false, true, false]);
    }
}
