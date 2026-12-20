//! Projects committed motor contact events onto authored scene Audio Sources.
use engine_core::{
    SceneData,
    gameplay_events::Signal,
    scene_audio::{AudioOnsetCause, SceneAudioVoice},
};
use runtime::scene_audio::{CommittedAudioOnset, SceneAudioOwner};

const FOOT: [&str; 6] = ["grass", "road", "pavement", "concrete", "wood", "rock"];
const STAFF: [&str; 6] = ["grass", "grass", "rock", "rock", "wood", "rock"];

#[derive(Default)]
pub(super) struct MovementAudio {
    owner: Option<SceneAudioOwner>,
    last: i32,
}

impl MovementAudio {
    pub(super) fn consume(
        &mut self,
        owner: &SceneAudioOwner,
        scene: &SceneData,
        contact: i32,
        tick: u64,
    ) -> Vec<CommittedAudioOnset> {
        if self.owner.as_ref() != Some(owner) {
            self.owner = Some(owner.clone());
            self.last = contact;
            return Vec::new();
        }
        if contact == self.last {
            return Vec::new();
        }
        self.last = contact;
        let surface = (contact & 7) as usize;
        let Some(foot) = FOOT.get(surface) else {
            return Vec::new();
        };
        let pace = (contact >> 3) & 3;
        let variant = ((contact >> 6) & 0x00ff_ffff) % 3;
        let gain = match pace {
            0 => 0.42,
            1 => 0.8,
            2 => 1.0,
            _ => 0.95,
        };
        let mut result = Vec::with_capacity(2);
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
