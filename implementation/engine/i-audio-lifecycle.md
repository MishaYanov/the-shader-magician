# I · Audio import and voice lifetime

[Plan](README.md) · [Requirements](engine-requirements.md) · [Audio sources](../../.design/structure/sfx-sources.md)

**Audio and tools** · Planned · Can start independently

Integrate the supplied sound library so one-shots, held spell layers and environmental loops start and stop with their owners.

## Implementation

1. Preserve the full-quality masters. Prepare engine derivatives through the current Audio Clip path. Validate headers, duration, channel count and sample rate before import. Compare the original with the result on headphones and small speakers.
2. Use `crates/bridge/src/audio_clip.rs`, `crates/engine-core/src/components/audio_source.rs` and `crates/engine-core/src/scene_audio.rs`. Prove a two-stamp warning, one spatial impact, a held spell, a cancel and a landscape bed.
3. Start with animation markers, scene-entry loops and signal one-shots. Where that fails for a held source, expose keyed start, stop and fade operations with scene ownership. Clear active handles on retry and travel.
4. Prioritize warnings and contact cues under load. Measure the existing 16 scene-voice ceiling. Request a broader format or streaming path only for a demonstrated quality or playback gap.

## Acceptance checks

- [ ] Hold a spell for ten seconds. Exactly one sustained instance plays. Damage, release, sprint, Q, retry and scene unload each end it cleanly.
- [ ] Hear the two deer stamps even with overlapping effects. Hover suppresses footsteps. A normal walk restores them.
- [ ] An ambient bed stays silent while a live threat sounds. Release environmental time once and verify one continuous bed after travel.
- [ ] Export and play a scene with both spatial and UI sounds. Confirm volume persists and mute works. Report any import rejection with the source format.
- [ ] Test loops for Exploration, Danger and Reunion. Silence the score at reunion. Check the first natural sounds and identify any format or duration blocker for music.

## Handoff

Return cue-to-asset references, format report, voice counts and audio evidence for cancellations and travel. Feeds [M2](m2-valley.md).
