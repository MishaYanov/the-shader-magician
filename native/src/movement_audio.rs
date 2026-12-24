//! Projects committed motor contact events onto authored scene Audio Sources.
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
                .then_some(("audio-dawn", if self.bells == 3 { 1. } else { 0.76 })),
            (self.chime && !before.chime && self.bells == 2).then_some(("audio-pier", 1.)),
            (matches!(self.bolt, 2 | 3) && self.bolt != before.bolt)
                .then_some(("audio-transfer", 1.)),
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
    grates: i32,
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
            grates: value("city.burn"),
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
            (self.cast > before.cast).then_some(("audio-transfer", 0.52)),
            (self.redirect && !before.redirect).then_some(("audio-dawn", 0.72)),
            (self.bull == 1 && before.bull != 1).then_some(("audio-staff-rock-2", 1.)),
            (self.bull == 2 && before.bull != 2).then_some(("audio-foot-rock-0", 1.)),
            (self.grates & !before.grates != 0).then_some(("audio-transfer", 0.28)),
        ]
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(super) struct Hooves {
    species: usize,
    mode: i32,
    timer: i32,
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
                })
            })
    }

    fn cue(self, previous: Option<Self>) -> Option<(&'static str, f32)> {
        let before = previous
            .filter(|p| p.species == self.species)
            .unwrap_or_default();
        let rock = self.species == 2;
        match self.mode {
            4 if before.mode != 4 => Some((
                if rock {
                    "audio-staff-rock-0"
                } else {
                    "audio-staff-grass-0"
                },
                0.64,
            )),
            4 if before.timer > 30 && self.timer <= 30 => Some((
                if rock {
                    "audio-staff-rock-2"
                } else {
                    "audio-staff-grass-2"
                },
                1.,
            )),
            5 if before.mode != 5 || self.timer / 8 != before.timer / 8 => Some((
                if rock {
                    "audio-foot-rock-1"
                } else {
                    "audio-foot-road-1"
                },
                0.85,
            )),
            6 if before.mode == 5 => Some((
                if rock {
                    "audio-foot-rock-2"
                } else {
                    "audio-foot-grass-2"
                },
                1.,
            )),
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
}

impl MovementAudio {
    pub(super) fn consume(
        &mut self,
        owner: &SceneAudioOwner,
        scene: &SceneData,
        contact: i32,
        rays: Option<i32>,
        lake: Option<LakeAudio>,
        city: Option<CityAudio>,
        hooves: Option<Hooves>,
        tick: u64,
    ) -> Vec<CommittedAudioOnset> {
        if self.owner.as_ref() != Some(owner) {
            self.owner = Some(owner.clone());
            self.hooves = hooves;
            self.rays = rays;
            self.lake = lake;
            self.city = city;
            self.last = contact;
            return Vec::new();
        }
        let mut result = Vec::with_capacity(5);
        if let Some((key, gain)) = hooves.and_then(|h| h.cue(self.hooves))
            && let Some(sound) = onset(scene, key, gain, tick)
        {
            result.push(sound);
        }
        self.hooves = hooves;
        if let (Some(before), Some(now)) = (self.lake, lake) {
            for (key, gain) in now.cues(before).into_iter().flatten() {
                if let Some(sound) = onset(scene, key, gain, tick) {
                    result.push(sound);
                }
            }
        }
        self.lake = lake;
        if let (Some(before), Some(now)) = (self.city, city) {
            for (key, gain) in now.cues(before).into_iter().flatten() {
                if let Some(sound) = onset(scene, key, gain, tick) {
                    result.push(sound);
                }
            }
        }
        self.city = city;
        let cue = match (self.rays, rays) {
            (Some(0), Some(6)) => Some("audio-lumina"),
            (Some(2), Some(1)) => Some("audio-dawn"),
            (Some(before), Some(after)) if before > after && after > 0 => Some("audio-transfer"),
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
            grates: 1,
            ..start
        };
        let cues = cast.cues(start);
        assert_eq!(cues[0].unwrap().0, "audio-lumina");
        assert_eq!(cues[1].unwrap().0, "audio-transfer");
        assert!(cues[3].is_some() && cues[5].is_some());
        let charge = CityAudio {
            cast: 45,
            bull: 2,
            redirect: true,
            grates: 3,
            ..cast
        };
        let cues = charge.cues(cast);
        assert!(cues[1].is_none() && cues[2].is_some() && cues[4].is_some() && cues[5].is_some());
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
        assert_eq!(first.cues(pier)[1].unwrap().0, "audio-dawn");
        let far = LakeAudio {
            bells: 2,
            chime: true,
            bolt: 2,
            ..pier
        };
        let cues = far.cues(first);
        assert_eq!(cues[2].unwrap().0, "audio-pier");
        assert_eq!(cues[3].unwrap().0, "audio-transfer");
        assert_eq!(far.cues(far), [None; 4]);
        assert_eq!(pier.cues(far), [None; 4]);
        assert_eq!(LakeAudio { bells: 3, ..pier }.cues(pier), [None; 4]);
    }
}
