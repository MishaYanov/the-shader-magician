//! Standalone music and combat cues driven by committed project state.

use crate::player_controls::FeedbackMix;
use bridge::{feedback_audio::FeedbackBus, project_audio::ProjectAudio};
#[cfg(windows)]
use std::time::Duration;
use std::time::Instant;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum CombatCue {
    Swing,
    Hit,
    Hurt,
    Victory,
    Defeat,
}

impl CombatCue {
    pub(super) const ALL: [Self; 5] = [
        Self::Swing,
        Self::Hit,
        Self::Hurt,
        Self::Victory,
        Self::Defeat,
    ];

    pub(super) fn id(self) -> &'static str {
        match self {
            Self::Swing => "swing",
            Self::Hit => "hit",
            Self::Hurt => "hurt",
            Self::Victory => "victory",
            Self::Defeat => "defeat",
        }
    }

    pub(super) fn bus(self) -> FeedbackBus {
        match self {
            Self::Swing | Self::Hit => FeedbackBus::Collection,
            Self::Hurt => FeedbackBus::Mechanisms,
            Self::Victory | Self::Defeat => FeedbackBus::Completion,
        }
    }

    pub(super) fn gain(self, mix: FeedbackMix) -> u8 {
        (u16::from(mix.effective_percent()) * u16::from(mix.category_percent(self.bus())) / 100)
            as u8
    }

    pub(super) fn caption(self) -> &'static str {
        match self {
            Self::Swing => "Cast",
            Self::Hit => "Impact",
            Self::Hurt => "Damage taken",
            Self::Victory => "Victory",
            Self::Defeat => "Defeat",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum PreviewStatus {
    #[default]
    Ready,
    Playing {
        poll_at: Instant,
        timeout: Instant,
    },
    Finished,
    Interrupted,
    SilentMix,
    MissingClip,
    OutputUnavailable,
}

impl PreviewStatus {
    #[cfg(windows)]
    const POLL_INTERVAL: Duration = Duration::from_millis(50);
    #[cfg(windows)]
    const TIMEOUT: Duration = Duration::from_secs(5);

    pub(super) fn busy(self) -> bool {
        matches!(self, Self::Playing { .. })
    }
}

#[derive(Default)]
pub(super) struct ProjectSound {
    asset: Option<ProjectAudio>,
    preview: PreviewStatus,
    #[cfg(windows)]
    audio: Option<winmm::SoundSession>,
}

impl ProjectSound {
    pub(super) fn new(asset: Option<ProjectAudio>, enabled: bool) -> Self {
        #[cfg(not(windows))]
        if enabled && asset.is_some() {
            engine_logger::info!("Project soundtrack playback requires Windows");
        }
        Self {
            asset,
            preview: PreviewStatus::Ready,
            #[cfg(windows)]
            audio: enabled.then(winmm::SoundSession::new),
        }
    }

    pub(super) fn glide(&mut self, gain: u8) {
        #[cfg(windows)]
        if let Some(audio) = &mut self.audio { audio.glide(gain); }
        #[cfg(not(windows))]
        let _ = gain;
    }

    pub(super) fn has_soundtrack(&self) -> bool {
        self.asset.is_some()
    }

    pub(super) fn update(
        &mut self,
        playing: bool,
        active_window: bool,
        gain: u8,
        authored_music: bool,
    ) {
        if !active_window {
            self.interrupt_preview();
        }
        #[cfg(windows)]
        if let (Some(audio), Some(asset)) = (&mut self.audio, &self.asset) {
            audio.update(asset, playing, active_window, gain, authored_music);
        }
        #[cfg(not(windows))]
        let _ = (playing, gain, authored_music);
    }

    pub(super) fn stop_effect(&mut self) {
        #[cfg(windows)]
        if let Some(audio) = &mut self.audio {
            audio.stop_effect();
        }
        self.interrupt_preview();
    }

    pub(super) fn configured_cues(&self) -> Vec<CombatCue> {
        CombatCue::ALL
            .into_iter()
            .filter(|cue| {
                self.asset
                    .as_ref()
                    .is_some_and(|asset| asset.effect(cue.id()).is_some())
            })
            .collect()
    }

    pub(super) fn preview_status(&self) -> PreviewStatus {
        self.preview
    }

    pub(super) fn audition(&mut self, cue: CombatCue, mix: FeedbackMix, now: Instant) {
        if self.preview.busy() {
            return;
        }
        let Some(clip) = self.asset.as_ref().and_then(|asset| asset.effect(cue.id())) else {
            self.preview = PreviewStatus::MissingClip;
            return;
        };
        let gain = cue.gain(mix);
        if gain == 0 {
            self.preview = PreviewStatus::SilentMix;
            return;
        }
        #[cfg(windows)]
        if let Some(audio) = &mut self.audio
            && audio.can_audition()
            && audio.preview.play(clip.pcm_bytes(), gain, false)
        {
            self.preview = PreviewStatus::Playing {
                poll_at: now + PreviewStatus::POLL_INTERVAL,
                timeout: now + PreviewStatus::TIMEOUT,
            };
            return;
        }
        #[cfg(not(windows))]
        let _ = (clip, now);
        self.preview = PreviewStatus::OutputUnavailable;
    }

    pub(super) fn poll_preview(&mut self, now: Instant) -> bool {
        #[cfg(windows)]
        if let PreviewStatus::Playing { poll_at, timeout } = self.preview
            && now >= poll_at
        {
            let finished = self
                .audio
                .as_ref()
                .is_some_and(|audio| audio.preview.finished());
            if finished || now >= timeout {
                self.stop_preview_lane();
                self.preview = if finished {
                    PreviewStatus::Finished
                } else {
                    PreviewStatus::OutputUnavailable
                };
                return true;
            }
            self.preview = PreviewStatus::Playing {
                poll_at: (now + PreviewStatus::POLL_INTERVAL).min(timeout),
                timeout,
            };
        }
        #[cfg(not(windows))]
        let _ = now;
        false
    }

    pub(super) fn preview_deadline(&self) -> Option<Instant> {
        match self.preview {
            PreviewStatus::Playing { poll_at, .. } => Some(poll_at),
            _ => None,
        }
    }

    pub(super) fn reset_preview(&mut self) {
        self.stop_preview_lane();
        self.preview = PreviewStatus::Ready;
    }

    fn interrupt_preview(&mut self) {
        if self.preview.busy() {
            self.stop_preview_lane();
            self.preview = PreviewStatus::Interrupted;
        }
    }

    fn stop_preview_lane(&mut self) {
        #[cfg(windows)]
        if let Some(audio) = &mut self.audio {
            audio.stop_preview();
        }
    }
}

#[cfg(windows)]
mod winmm {
    use bridge::project_audio::ProjectAudio;
    #[cfg(test)]
    use runtime::scene_audio::scaled_pcm;
    use runtime::scene_audio::{WaveOutput, WinmmError};

    #[derive(Clone, Copy, Default, PartialEq, Eq)]
    struct Playback {
        playing: bool,
        active_window: bool,
        gain: u8,
        authored_music: bool,
    }

    impl Playback {
        fn audible(self) -> bool {
            self.playing && self.active_window && self.gain != 0
        }
    }

    pub(super) struct SoundSession {
        playback: Playback,
        music_gain: Option<u8>,
        music: OutputLane,
        wind: OutputLane,
        wind_gain: u8,
        pub(super) preview: OutputLane,
    }

    impl SoundSession {
        pub(super) fn new() -> Self {
            Self {
                playback: Playback::default(),
                music_gain: None,
                wind: OutputLane::new("Velora", false),
                wind_gain: 0,
                music: OutputLane::new("soundtrack", false),
                preview: OutputLane::new("audio-check preview", true),
            }
        }

        pub(super) fn update(
            &mut self,
            asset: &ProjectAudio,
            playing: bool,
            active_window: bool,
            gain: u8,
            authored_music: bool,
        ) {
            let next = Playback {
                playing,
                active_window,
                gain,
                authored_music,
            };
            if self.playback == next {
                return;
            }
            let prior = std::mem::replace(&mut self.playback, next);
            if !next.audible() || prior.gain != next.gain {
                self.stop_effect();
            }
            if !next.playing || next.gain == 0 || next.authored_music {
                self.music.with_output(WaveOutput::stop);
                self.music_gain = None;
            } else if !next.active_window {
                if prior.audible() {
                    self.music.with_output(WaveOutput::pause);
                }
            } else if self.music_gain != Some(next.gain) {
                let music = asset.music();
                if self.music.play(music.pcm_bytes(), next.gain, true) {
                    self.music_gain = Some(next.gain);
                    engine_logger::info!("Project soundtrack loop started");
                }
            } else if !prior.active_window {
                self.music.with_output(WaveOutput::resume);
            }
        }

        pub(super) fn can_audition(&self) -> bool {
            self.playback.active_window
        }

        pub(super) fn stop_preview(&mut self) {
            self.preview.with_output(WaveOutput::stop);
        }

        pub(super) fn glide(&mut self, gain: u8) {
            if gain == self.wind_gain {return;}
            self.wind_gain = gain;
            if gain == 0 {
                self.wind.with_output(WaveOutput::stop);
            } else {
                static WIND: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
                self.wind.play(WIND.get_or_init(wind_loop), gain, true);
            }
        }
        pub(super) fn stop_effect(&mut self) {}
    }

    // Two seconds of band-limited air with a quiet, pitched overtone.
    // Crossfade the filtered noise into the same sample at the loop boundary.
    fn wind_loop() -> Vec<u8> {
        const N: usize = 32000;
        const OVERLAP: usize = 1600;
        let mut rng = 71_u32;
        let (mut fast, mut slow) = (0.,0.);
        let noise: Vec<_> = (0..N+OVERLAP).map(|_| {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            fast += 0.22 * (rng as i32 as f32 / 2147483648. - fast);
            slow += 0.06 * (fast - slow);
            fast - slow
        }).collect();
        (0..N).flat_map(|i| {
            let angle = std::f32::consts::TAU * i as f32 / N as f32;
            let blend = (i as f32 / OVERLAP as f32).min(1.);
            let air = if i<OVERLAP {noise[i]*blend+noise[i+N]*(1.-blend)} else {noise[i]};
            ((air * (2500.+450.*angle.sin()) + (angle*660.).sin()*95.) as i16).to_le_bytes()
        }).collect()
    }

    pub(super) struct OutputLane {
        label: &'static str,
        report_completion: bool,
        device: Option<WaveOutput>,
        unavailable: bool,
    }

    impl OutputLane {
        fn new(label: &'static str, report_completion: bool) -> Self {
            Self {
                label,
                report_completion,
                device: None,
                unavailable: false,
            }
        }

        pub(super) fn play(&mut self, bytes: &[u8], gain: u8, repeat: bool) -> bool {
            if self.unavailable {
                return false;
            }
            if self.device.is_none() {
                match WaveOutput::open(self.report_completion) {
                    Ok(device) => self.device = Some(device),
                    Err(error) => {
                        self.disable(error);
                        return false;
                    }
                }
            }
            self.with_output(|device| device.submit(bytes, gain, repeat))
        }

        pub(super) fn finished(&self) -> bool {
            self.device.as_ref().is_some_and(|device| device.finished())
        }

        fn with_output(
            &mut self,
            command: impl FnOnce(&mut WaveOutput) -> Result<(), WinmmError>,
        ) -> bool {
            let Some(device) = &mut self.device else {
                return false;
            };
            if let Err(error) = command(device) {
                self.disable(error);
                return false;
            }
            true
        }

        fn disable(&mut self, error: WinmmError) {
            engine_logger::warn!("Project {} unavailable: {error}", self.label);
            self.unavailable = true;
            self.device = None;
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        #[ignore = "needs MAGICIAN_EXPORT and a Windows output device"]
        fn exported_score_starts_and_resumes_only_during_active_play() {
            let root = std::path::PathBuf::from(std::env::var_os("MAGICIAN_EXPORT").unwrap());
            let track = bridge::project_audio::load(&root.join("assets")).unwrap().unwrap();
            let mut session = SoundSession::new();
            session.update(&track, true, false, 35, false);
            assert!(session.music.device.is_none());
            session.update(&track, true, true, 35, false);
            assert_eq!(session.music_gain, Some(35));
            assert!(session.music.device.is_some() && !session.music.unavailable);
            session.update(&track, true, false, 35, false);
            session.update(&track, true, true, 35, false);
            assert!(!session.music.unavailable);
            session.update(&track, false, true, 35, false);
            assert_eq!(session.music_gain, None);
            session.update(&track, true, true, 0, false);
            assert_eq!(session.music_gain, None);
        }

        #[test]
        fn scales_signed_pcm_and_preserves_full_gain() {
            let input = [-32768_i16, -640, 0, 640, 32767]
                .into_iter()
                .flat_map(i16::to_le_bytes)
                .collect::<Vec<_>>();
            assert_eq!(&*scaled_pcm(&input, 100), &input);
            let half = [-16384_i16, -320, 0, 320, 16383]
                .into_iter()
                .flat_map(i16::to_le_bytes)
                .collect::<Vec<_>>();
            assert_eq!(&*scaled_pcm(&input, 50), &half);
        }
    }
}
