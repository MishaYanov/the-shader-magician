//! Projects committed motor contact events onto authored scene Audio Sources.
use crate::campaign_audio::Campaign;
use engine_core::{
    SceneData,
    gameplay_events::Signal,
    scene_audio::{AudioOnsetCause, SceneAudioVoice},
};
use runtime::scene_audio::{CommittedAudioOnset, SceneAudioOwner};

const FOOT: [&str; 6] = ["grass", "road", "pavement", "concrete", "wood", "rock"];
const STAFF: [&str; 6] = ["grass", "grass", "rock", "rock", "wood", "rock"];

// Snapshot committed state once per rendered update. A reset or a peaceful
// revisit must never replay the crossing's bells or Echo counters.
#[derive(Clone, Copy, Default)]
pub(super) struct LakeAudio {
    pub page: bool,
    pub bells: i32,
    pub chime: bool,
    pub bolt: i32,
}

impl LakeAudio {
    fn cues(self, before: Self) -> [Option<(&'static str, f32)>; 4] {
        [
            (self.page && !before.page).then_some(("audio-lumina", 1.)),
            (self.bells > before.bells && self.bells == before.bells + 1)
                .then_some(("audio-ah-14562559", if self.bells == 3 { 1. } else { 0.76 })),
            (self.chime && !before.chime && self.bells == 2).then_some(("audio-pier", 1.)),
            (matches!(self.bolt, 2 | 3) && self.bolt != before.bolt)
                .then_some(("audio-ah-14490258-release", 1.)),
        ]
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct CityAudio {
    ignis: bool,
    cast: i32,
    bull: i32,
    redirect: bool,
    furnace: i32,
    solved: bool,
}

impl CityAudio {
    pub(super) fn read(value: impl Fn(&str) -> i32) -> Option<Self> {
        (value("city.active") == 1).then(|| Self {
            ignis: value("ignis_unlocked") == 1,
            cast: value("city.cast"),
            bull: value("city.bull"),
            redirect: value("city.redirect") == 1,
            furnace: value("city.new"),
            solved: value("city.solved") == 1,
        })
    }

    fn cues(self, before: Self) -> [Option<(&'static str, f32)>; 6] {
        let bell = if self.solved && !before.solved {
            Some(("audio-dawn", 1.))
        } else if self.ignis && !before.ignis {
            Some(("audio-lumina", 1.))
        } else if self.furnace > 0 && self.furnace != before.furnace {
            Some(("audio-lumina", 0.68))
        } else {
            None
        };
        [
            bell,
            (self.cast > before.cast && self.cast > 25).then_some(("audio-ah-14582001", 0.8)),
            (self.redirect && !before.redirect).then_some(("audio-ah-14662633", 0.95)),
            (self.bull == 1 && before.bull != 1).then_some(("audio-ah-14683816", 1.)),
            (self.bull == 2 && before.bull != 2).then_some(("audio-local-53", 0.85)),
            (self.bull == 3 && before.bull == 2).then_some(("audio-ah-14513833", 0.9)),
        ]
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(super) struct Hooves {
    species: usize,
    mode: i32,
    timer: i32,
    stride: i32,
}
impl Hooves {
    pub(super) fn read(get: impl Fn(&str) -> i32) -> Option<Self> {
        ["deer", "horse", "goat"]
            .into_iter()
            .enumerate()
            .find_map(|(species, name)| {
                let field = |key: &str| get(&format!("{name}.ai.{key}"));
                (field("enabled") == 1 && field("sense") != 0).then(|| Self {
                    species,
                    mode: field("mode"),
                    timer: field("timer"),
                    stride: field("stride"),
                })
            })
    }

    fn cue(self, previous: Option<Self>) -> Option<(&'static str, f32)> {
        let before = previous
            .filter(|p| p.species == self.species)
            .unwrap_or_default();
        match (self.species, self.mode) {
            (0, 4) if before.mode != 4 => Some(("audio-ah-14683903", 0.74)),
            (1, 4) if before.mode != 4 => Some(("audio-ah-14558218", 0.85)),
            (2, 4) if before.mode != 4 => Some(("audio-ah-14661962", 0.72)),
            (2, 4) if before.timer > 30 && self.timer <= 30 => Some(("audio-ah-14619712", 1.)),
            (_, 4) if before.timer > 30 && self.timer <= 30 => Some(("audio-ah-14683903", 1.)),
            (0 | 1, 5) if before.mode != 5 => Some(("audio-ah-58005895", 0.82)),
            (2, 5) if before.mode != 5 || self.timer / 8 != before.timer / 8 => {
                Some(("audio-foot-rock-1", 0.85))
            }
            (2, 6) if before.mode == 5 => Some(("audio-foot-rock-2", 1.)),
            (_, 6) if before.mode == 5 => Some(("audio-local-50", 0.84)),
            (1, 1 | 3 | 8)
                if before.mode == self.mode && self.stride / 950 != before.stride / 950 =>
            {
                Some(("audio-ah-14683903", 0.30))
            }
            _ => None,
        }
    }
}

#[derive(Default)]
pub(super) struct MovementAudio {
    owner: Option<SceneAudioOwner>,
    last: i32,
    hooves: Option<Hooves>,
    rays: Option<i32>,
    lake: Option<LakeAudio>,
    city: Option<CityAudio>,
    campaign: Campaign,
    wheel: Option<Option<runtime::Key>>,
    ambient_due: u64,
    title_bed: Option<(SceneAudioOwner, std::time::Instant)>,
}

impl MovementAudio {
    pub(super) fn title(
        &mut self,
        owner: &SceneAudioOwner,
        scene: &SceneData,
    ) -> Option<CommittedAudioOnset> {
        let now = std::time::Instant::now();
        if self
            .title_bed
            .as_ref()
            .is_some_and(|(prev, at)| prev == owner && now < *at)
        {
            return None;
        }
        self.title_bed = Some((owner.clone(), now + std::time::Duration::from_secs(8)));
        onset(scene, "audio-ah-14509218", 0.54, 0)
    }

    pub(super) fn consume(
        &mut self,
        owner: &SceneAudioOwner,
        scene: &SceneData,
        value: impl Fn(&str) -> i32,
        scene_id: &str,
        wheel: Option<Option<runtime::Key>>,
        departing: bool,
        tick: u64,
    ) -> Vec<CommittedAudioOnset> {
        let contact = value("audio.contact");
        let rays = (value("chapel.active") == 1).then(|| value("chapel.rays"));
        let lake = (value("lake.active") == 1).then(|| LakeAudio {
            page: value("specula_unlocked") == 1,
            bells: value("lake.bells"),
            chime: value("lake.chime") == 1,
            bolt: value("lake.bolt"),
        });
        let city = CityAudio::read(&value);
        let hooves = Hooves::read(&value);
        let campaign = Campaign::read(&value);
        if self.owner.as_ref() != Some(owner) {
            self.owner = Some(owner.clone());
            self.hooves = hooves;
            self.rays = rays;
            self.lake = lake;
            self.city = city;
            self.last = contact;
            self.campaign = campaign;
            self.ambient_due = 0;
            self.wheel = wheel;
            return Vec::new();
        }
        let mut result = Vec::with_capacity(5);
        let mut play = |key, gain| {
            if let Some(sound) = onset(scene, key, gain, tick) {
                result.push(sound);
            }
        };
        if let Some((key, gain)) = hooves.and_then(|h| h.cue(self.hooves)) {
            play(key, gain);
        }
        self.hooves = hooves;
        if let (Some(before), Some(now)) = (self.lake, lake) {
            for (key, gain) in now.cues(before).into_iter().flatten() {
                play(key, gain);
            }
        }
        self.lake = lake;
        if let (Some(before), Some(now)) = (self.city, city) {
            for (key, gain) in now.cues(before).into_iter().flatten() {
                play(key, gain);
            }
        }
        self.city = city;
        campaign.events(&self.campaign, |key, gain| {
            // If the awakening already started the river, let it run through
            // the cut into the painting without doubling the same clip.
            if key == "audio-ah-14633503" {
                self.ambient_due = tick.saturating_add(480);
            }
            play(key, gain);
        });
        self.campaign = campaign;
        if wheel != self.wheel {
            play("audio-local-57", if wheel.is_some() { 0.46 } else { 0.78 });
        }
        self.wheel = wheel;
        if departing {
            play("audio-local-36", 0.65);
        }
        // Beds are finite, scene-owned 8 s clips. Avoid unbounded looping
        // handles and leave the two reunion cuts to their authored timeline.
        if tick >= self.ambient_due
            && hooves.is_none()
            && let Some(bed) = campaign.atmosphere(scene_id)
        {
            play(bed, 0.58);
            self.ambient_due = tick.saturating_add(480);
        }
        let cue = match (self.rays, rays) {
            (Some(0), Some(6)) => Some("audio-lumina"),
            (Some(2), Some(1)) => Some("audio-ah-14562559"),
            (Some(before), Some(after)) if before > after && after > 0 => Some("audio-local-24"),
            _ => None,
        };
        self.rays = rays;
        if let Some(sound) = cue.and_then(|key| onset(scene, key, 1., tick)) {
            result.push(sound);
        }
        if contact == self.last {
            return result;
        }
        self.last = contact;
        let surface = (contact & 7) as usize;
        let Some(foot) = FOOT.get(surface) else {
            return result;
        };
        let pace = (contact >> 3) & 3;
        let variant = ((contact >> 6) & 0x00ff_ffff) % 3;
        let gain = match pace {
            0 => 0.42,
            1 => 0.8,
            2 => 1.0,
            _ => 0.95,
        };

        if let Some(onset) = onset(scene, &format!("audio-foot-{foot}-{variant}"), gain, tick) {
            result.push(onset);
        }
        if (contact & 32) != 0 {
            let staff = STAFF[surface];
            if let Some(onset) = onset(scene, &format!("audio-staff-{staff}-{variant}"), 0.8, tick)
            {
                result.push(onset);
            }
        }
        result
    }
}

fn onset(scene: &SceneData, key: &str, gain: f32, tick: u64) -> Option<CommittedAudioOnset> {
    let entity = scene
        .entities
        .iter()
        .find(|entity| entity.key.as_str() == key)?;
    let source = entity
        .audio_source
        .as_ref()
        .filter(|source| source.enabled)?;
    let settings = &source.settings;
    let clip = settings.clip.as_ref()?;
    Some(CommittedAudioOnset {
        voice: SceneAudioVoice {
            entity: entity.key.clone(),
            component: source.id.clone(),
            clip: clip.asset.clone(),
            gain: (settings.gain * gain).clamp(0., 1.),
            looping: false,
            bus: settings.bus,
            spatial: settings.spatial,
            occlusion: false,
        },
        tick,
        cause: AudioOnsetCause::GameplaySignal {
            signal: Signal::Activated,
        },
        replaces_cue: None,
    })
}

#[cfg(test)]
mod tests {
    use super::{CityAudio, Hooves, LakeAudio};
    #[test]
    fn lock_crossing_survives_skipped_render_ticks() {
        let early = Hooves {
            species: 0,
            mode: 4,
            timer: 32,
            stride: 0,
        };
        let lock = Hooves { timer: 29, ..early };
        assert_ne!(early.cue(None), lock.cue(Some(early)));
        assert!(lock.cue(Some(early)).is_some());
        assert!(lock.cue(Some(lock)).is_none());
    }

    #[test]
    fn city_tracks_events_once_and_preserves_quiet_revisits() {
        let start = CityAudio::default();
        let cast = CityAudio {
            ignis: true,
            cast: 60,
            bull: 1,
            ..start
        };
        let cues = cast.cues(start);
        assert_eq!(cues[0].unwrap().0, "audio-lumina");
        assert_eq!(cues[1].unwrap().0, "audio-ah-14582001");
        assert_eq!(cues[3].unwrap().0, "audio-ah-14683816");
        let charge = CityAudio {
            cast: 45,
            bull: 2,
            redirect: true,
            ..cast
        };
        let cues = charge.cues(cast);
        assert!(cues[1].is_none() && cues[2].is_some() && cues[4].is_some() && cues[5].is_none());
        assert_eq!(charge.cues(charge), [None; 6]);
        assert_eq!(start.cues(charge), [None; 6]);
        let solved = CityAudio {
            ignis: true,
            solved: true,
            ..start
        };
        assert_eq!(solved.cues(charge)[0].unwrap().0, "audio-dawn");
        assert_eq!(solved.cues(solved), [None; 6]);
    }

    #[test]
    fn lake_tracks_rising_edges_only() {
        let pier = LakeAudio {
            page: true,
            ..Default::default()
        };
        assert_eq!(
            pier.cues(LakeAudio::default())[0].unwrap().0,
            "audio-lumina"
        );
        let first = LakeAudio { bells: 1, ..pier };
        assert_eq!(first.cues(pier)[1].unwrap().0, "audio-ah-14562559");
        let far = LakeAudio {
            bells: 2,
            chime: true,
            bolt: 2,
            ..pier
        };
        let cues = far.cues(first);
        assert_eq!(cues[2].unwrap().0, "audio-pier");
        assert_eq!(cues[3].unwrap().0, "audio-ah-14490258-release");
        assert_eq!(far.cues(far), [None; 4]);
        assert_eq!(pier.cues(far), [None; 4]);
        assert_eq!(LakeAudio { bells: 3, ..pier }.cues(pier), [None; 4]);
    }
}
