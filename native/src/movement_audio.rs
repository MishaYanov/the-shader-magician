//! Projects committed motor contact events onto authored scene Audio Sources.
use crate::campaign_audio::Campaign;
use engine_core::{
    SceneData,
    components::AudioSourceSpatial,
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
    search: i32,
    delay: i32,
    snare: i32,
    ring: i32,
    bellows: i32,
    dial: i32,
    furnace: i32,
    solved: bool,
}

impl CityAudio {
    pub(super) fn read(value: impl Fn(&str) -> i32) -> Option<Self> {
        (value("city.active") == 1).then(|| Self {
            ignis: value("ignis_unlocked") == 1,
            cast: value("city.cast"),
            bull: value("city.bull"),
            search: value("city.search"),
            delay: value("city.delay"),
            snare: value("city.snare"),
            ring: value("city.ring"),
            bellows: value("city.bellows"),
            dial: value("city.dial"),
            furnace: value("city.new"),
            solved: value("city.solved") == 1,
        })
    }

    fn cues(self, before: Self) -> [Option<(&'static str, f32)>; 7] {
        let bell = if self.solved {
            (self.dial > before.dial).then_some(("audio-dawn", 0.83))
        } else if self.ignis && !before.ignis {
            Some(("audio-lumina", 1.))
        } else if self.furnace > 0 && self.furnace != before.furnace {
            Some(("audio-lumina", 0.48))
        } else {
            None
        };
        // The first three slots belong to the scene. All following cues
        // follow the moving bull and go quiet as soon as it is restored.
        let mut cues = [
            bell,
            (self.cast > before.cast && self.cast > 25).then_some(("audio-ah-14582001", 0.8)),
            // Reserving the bull's destination happens before impact.
            (self.ring > before.ring).then_some(("audio-ah-14662633", 0.83)),
            (self.bull == 1 && before.bull != 1).then_some(("audio-ah-14683816", 1.)),
            (self.bull == 2 && before.bull != 2).then_some(("audio-resonance-rush", 0.89)),
            // The bellows vent air instead of the regular stone strike.
            if self.bellows > before.bellows {
                Some(("audio-ah-14507004", 0.74))
            } else {
                (self.bull == 3 && before.bull == 2 && self.snare <= before.snare)
                    .then_some(("audio-ah-14513833", 0.75))
            },
            // A tentative hoof when the bull starts looking for a caster,
            // then one heavy plant in the last half-second before the rush.
            if self.bull == 0 && self.search > 0 && before.search == 0 {
                Some(("audio-local-52", 0.51))
            } else {
                (self.bull == 1 && before.bull == 1 && before.delay > 30 && self.delay <= 30)
                    .then_some(("audio-local-53", 0.84))
            },
        ];
        if self.solved {
            cues[3..].fill(None);
        }
        cues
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

    // Attack phases are explicit gameplay decisions. Never infer a stamp
    // from time spent chasing, or make a blocked creature gallop in place.
    fn cue(self, previous: Option<Self>) -> Option<(&'static str, f32)> {
        let before = previous
            .filter(|p| p.species == self.species)
            .unwrap_or_default();
        let plant = if self.species == 0 { 38 } else { 30 };
        let plant_now = self.timer <= plant && (before.mode != 4 || before.timer > plant);
        match (self.species, self.mode) {
            (2, 4) if plant_now => Some(("audio-ah-14619712", 1.)),
            (_, 4) if plant_now => Some(("audio-ah-14683903", 1.)),
            (0, 4) if before.mode != 4 => Some(("audio-ah-14683903", 0.74)),
            (1, 4) if before.mode != 4 => Some(("audio-ah-14558218", 0.85)),
            (2, 4) if before.mode != 4 => Some(("audio-ah-14661962", 0.72)),
            (0, 5) if before.mode != 5 => Some(("audio-ah-58005895", 0.69)),
            (1, 5) if before.mode != 5 => Some(("audio-ah-58005895", 0.92)),
            (2, 5) if before.mode != 5 => Some(("audio-foot-rock-1", 0.94)),
            (2, 6) if before.mode == 5 => Some(("audio-foot-rock-2", 1.)),
            (_, 6) if before.mode == 5 => Some(("audio-local-50", 0.84)),
            _ => None,
        }
    }
}

// A single animal guards each path. Timers belong to this scene generation,
// so a reload, cure or change of area cannot play an old cue on a new actor.
#[derive(Default)]
struct AnimalTrack {
    previous: Option<Hooves>,
    notice_due: u64,
    step_due: u64,
}

impl AnimalTrack {
    fn step(&mut self, current: Option<Hooves>, tick: u64) -> Option<(&'static str, f32)> {
        let previous = std::mem::replace(&mut self.previous, current);
        let now = current?;
        let prior = previous.filter(|p| p.species == now.species);
        if let Some(cue) = now.cue(prior) {
            self.step_due = tick + 12;
            return Some(cue);
        }
        let was_alert = prior.is_some_and(|p| matches!(p.mode, 2..=6 | 9 | 10));
        if tick >= self.notice_due && !was_alert && matches!(now.mode, 2 | 3 | 10) {
            self.notice_due = tick + 100;
            self.step_due = tick + 17;
            // A rustle, a single hoof and a loose stone precede the distinct
            // double stamp, head toss and warning bleat. Keep the lock louder.
            return Some(match now.species {
                0 => ("audio-local-56", 0.83),
                1 => ("audio-ah-14683903", 0.52),
                _ => ("audio-foot-rock-0", 0.74),
            });
        }
        let before = prior?;
        if now.mode != before.mode || tick < self.step_due {
            return None;
        }
        let loud = now.mode == 3 || (now.mode == 5 && now.species == 2);
        let gain = if loud {
            0.49
        } else if matches!(now.mode, 1 | 2 | 7 | 8) {
            0.25
        } else {
            return None;
        };
        // Committed stride wraps at 120 metres. Gate distance crossings by
        // tick as well, so dropped frames never replay a backlog of steps.
        let length = [800, 1000, 600][now.species];
        if now.stride / length == before.stride / length {
            return None;
        }
        self.step_due = tick + if loud { 11 } else { 20 };
        Some(if now.species == 2 {
            ("audio-foot-rock-1", gain * 1.22)
        } else {
            ("audio-ah-14683903", gain)
        })
    }
}

#[derive(Default)]
pub(super) struct MovementAudio {
    owner: Option<SceneAudioOwner>,
    last: i32,
    animals: AnimalTrack,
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
            self.animals = AnimalTrack {
                previous: hooves,
                ..Default::default()
            };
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
        if let Some(cue) = self.animals.step(hooves, tick)
            && let Some(actor) = hooves
            && let Some(sound) = animal_onset(scene, actor.species, cue, tick)
        {
            result.push(sound);
        }
        if let (Some(before), Some(now)) = (self.city, city) {
            for (slot, cue) in now.cues(before).into_iter().enumerate() {
                let Some((key, gain)) = cue else { continue };
                let sound = if slot < 3 {
                    onset(scene, key, gain, tick)
                } else {
                    animal_onset(scene, 3, (key, gain), tick)
                };
                result.extend(sound);
            }
        }
        self.city = city;
        let mut play = |key, gain| {
            if let Some(sound) = onset(scene, key, gain, tick) {
                result.push(sound);
            }
        };
        if let (Some(before), Some(now)) = (self.lake, lake) {
            for (key, gain) in now.cues(before).into_iter().flatten() {
                play(key, gain);
            }
        }
        self.lake = lake;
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

// Only this voice follows the animal. The original component still owns
// the clip and bus. Player footsteps and similar sounds keep their own mix.
fn animal_onset(
    scene: &SceneData,
    species: usize,
    (key, gain): (&str, f32),
    tick: u64,
) -> Option<CommittedAudioOnset> {
    let mut event = onset(scene, key, gain, tick)?;
    let (actor, near, far) = match species {
        0 => ("1157fcff-355f-5dc2-98d9-b43c23e7b758", 3.2, 12.),
        1 => ("forest-horse", 4., 15.),
        2 => ("mountain-goat", 3., 13.),
        // The top-down camera sits 24 m above and 6 m behind the mage.
        3 => ("city-bull", 25., 34.),
        _ => return Some(event),
    };
    if let Some(entity) = scene.entities.iter().find(|e| e.key.as_str() == actor) {
        event.voice.entity = entity.key.clone();
        event.voice.spatial = AudioSourceSpatial::Spatial { near, far };
    }
    Some(event)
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
    use super::{AnimalTrack, CityAudio, Hooves, LakeAudio};
    #[test]
    fn lock_crossing_survives_skipped_render_ticks() {
        for (species, plant) in [(0, 38), (1, 30), (2, 30)] {
            let early = Hooves {
                species,
                mode: 4,
                timer: plant + 2,
                stride: 0,
            };
            let lock = Hooves {
                timer: plant - 1,
                ..early
            };
            assert_ne!(early.cue(None), lock.cue(Some(early)));
            assert!(lock.cue(Some(early)).is_some(), "missed lock for {species}");
            assert!(lock.cue(Some(lock)).is_none());
        }
    }

    #[test]
    fn warnings_follow_the_animal_without_moving_shared_sources() {
        use super::{AudioSourceSpatial, MovementAudio, SceneAudioOwner, onset};
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/scenes");
        for (area, actor, mode, key) in [
            (
                "colorless-valley",
                "1157fcff-355f-5dc2-98d9-b43c23e7b758",
                "deer.ai.mode",
                "audio-ah-14683903",
            ),
            (
                "forgotten-forest",
                "forest-horse",
                "horse.ai.mode",
                "audio-ah-14558218",
            ),
            (
                "hollow-mountains",
                "mountain-goat",
                "goat.ai.mode",
                "audio-ah-14661962",
            ),
            (
                "eternal-city",
                "city-bull",
                "city.bull",
                "audio-ah-14683816",
            ),
        ] {
            let file = std::fs::read_to_string(assets.join(format!("{area}.json"))).unwrap();
            let scene = engine_core::scene_data::parse_json(&file).unwrap().data;
            let owner = SceneAudioOwner {
                run_id: "animal-audio".into(),
                scene_generation: 1,
            };
            let mut audio = MovementAudio::default();
            let mut consume = |warning: bool, tick| {
                audio.consume(
                    &owner,
                    &scene,
                    |field| {
                        let species = mode.split('.').next().unwrap();
                        match field {
                            "city.active" => i32::from(species == "city"),
                            _ if field == mode && warning => {
                                if species == "city" {
                                    1
                                } else {
                                    4
                                }
                            }
                            _ if field.starts_with(species) && field.ends_with(".ai.enabled") => 1,
                            _ if field.starts_with(species) && field.ends_with(".ai.sense") => 3,
                            _ if field.starts_with(species) && field.ends_with(".ai.timer") => 60,
                            _ => 0,
                        }
                    },
                    area,
                    None,
                    false,
                    tick,
                )
            };
            assert!(consume(false, 1).is_empty());
            let events = consume(true, 2);
            let source = onset(&scene, key, 1., 2).unwrap().voice;
            let cue = events
                .iter()
                .find(|e| e.voice.component == source.component)
                .unwrap();
            assert_eq!(cue.voice.entity.as_str(), actor);
            assert_eq!(cue.voice.clip, source.clip);
            assert!(matches!(
                cue.voice.spatial,
                AudioSourceSpatial::Spatial { .. }
            ));
            assert!(matches!(source.spatial, AudioSourceSpatial::TwoD));
            assert!(consume(true, 3).is_empty());
        }
    }

    #[test]
    fn alert_and_approach_respond_to_actual_motion_and_do_not_chatter() {
        for (species, notice, tread) in [
            (0, "audio-local-56", "audio-ah-14683903"),
            (1, "audio-ah-14683903", "audio-ah-14683903"),
            (2, "audio-foot-rock-0", "audio-foot-rock-1"),
        ] {
            let mut tracker = AnimalTrack::default();
            let patrol = Hooves {
                species,
                mode: 1,
                timer: 0,
                stride: 920,
            };
            let alert = Hooves { mode: 2, ..patrol };
            let chasing = Hooves { mode: 3, ..alert };
            assert_eq!(tracker.step(Some(patrol), 4), None);
            assert_eq!(tracker.step(Some(alert), 18).unwrap().0, notice);
            assert_eq!(tracker.step(Some(chasing), 19), None);
            assert_eq!(tracker.step(Some(chasing), 49), None);
            let advanced = Hooves {
                stride: 2010,
                ..chasing
            };
            assert_eq!(tracker.step(Some(advanced), 58).unwrap().0, tread);
            assert_eq!(tracker.step(Some(advanced), 70), None);
            assert_eq!(tracker.step(None, 71), None);
            assert_eq!(tracker.step(Some(alert), 72), None);
            // A real windup must cut through the contact cooldown.
            let warn = Hooves {
                mode: 4,
                timer: 60,
                ..alert
            };
            assert!(tracker.step(Some(warn), 73).is_some());
            assert_eq!(tracker.step(Some(warn), 74), None);
            assert_eq!(tracker.step(None, 80), None);
        }
    }

    #[test]
    fn bull_telegraphs_before_launch_and_its_snare_is_not_a_wall_impact() {
        let start = CityAudio::default();
        let listening = CityAudio {
            search: 175,
            ..start
        };
        let early = CityAudio {
            bull: 1,
            delay: 90,
            ..start
        };
        let paw = CityAudio { delay: 28, ..early };
        let rush = CityAudio { bull: 2, ..start };
        let snared = CityAudio {
            bull: 3,
            snare: 27,
            ..start
        };
        assert!(listening.cues(start)[6].is_some());
        assert!(early.cues(listening)[3].is_some());
        assert!(paw.cues(early)[6].is_some());
        assert!(paw.cues(paw).iter().all(Option::is_none));
        assert!(rush.cues(paw)[4].is_some());
        assert!(snared.cues(rush)[5].is_none());
        let solved = CityAudio {
            solved: true,
            ..early
        };
        assert!(solved.cues(start).iter().all(Option::is_none));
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
            ring: 45,
            ..cast
        };
        assert!(cast.cues(start)[2].is_none());
        let cues = charge.cues(cast);
        assert!(cues[1].is_none() && cues[2].is_some() && cues[4].is_some() && cues[5].is_none());
        assert_eq!(charge.cues(charge), [None; 7]);
        assert_eq!(start.cues(charge), [None; 7]);
        let crash = CityAudio { bull: 3, ..charge };
        let bellows = CityAudio {
            bellows: 240,
            ..crash
        };
        assert_eq!(crash.cues(charge)[5].unwrap().0, "audio-ah-14513833");
        assert_eq!(bellows.cues(charge)[5].unwrap().0, "audio-ah-14507004");
        assert_eq!(bellows.cues(bellows), [None; 7]);
        let solved = CityAudio {
            ignis: true,
            solved: true,
            dial: 96,
            ..start
        };
        assert_eq!(solved.cues(charge)[0].unwrap().0, "audio-dawn");
        assert_eq!(solved.cues(solved), [None; 7]);
        let revisit = CityAudio {
            dial: 0,
            furnace: 6,
            ..solved
        };
        assert_eq!(revisit.cues(start), [None; 7]);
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
