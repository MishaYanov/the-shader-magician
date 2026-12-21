# B · Input routing and clocks

[Plan](README.md) · [Requirements](engine-requirements.md) · [Controls](../../.design/structure/controls.md)

**Input and simulation** · Planned · Can start independently

Keep inputs responsive while the journal, wheel, pause menu and scripted sequences use different clocks.

## Implementation

1. Trace physical input through `crates/engine-core/src/input/action_map.rs`, `crates/engine-core/src/input/profile.rs`, the Editor host and `apps/game/src/main.rs`. Identify where wheel delta becomes camera zoom. Expose discrete scroll and viewport-local pointer position alongside relative look and mouse buttons.
2. Route events to a single owner. Cover gameplay, book, wheel, cutscene, pause and scripted runs. Consume the release of E after skipping. Reset held edges on lost focus or owner changes. Test both hosts with the same mapping.
3. Separate real-time UI, fixed-step gameplay rate and environmental motion. Reuse environmental scale for frozen scenery. For slow gameplay, advance fewer fixed steps per second while keeping the step duration constant. Preserve presses between steps.
4. Exercise the camera with a wheel, page and Terra preview on screen at different times. Verify that A/D turn pages in the book and select a trio at an unfinished crossing. LMB and RMB must move the selected trio once per click without triggering defense.

## Acceptance checks

- [ ] Over four steady real seconds at 60 Hz, observe about 240 normal or 60 slow steps, zero paused steps and no frozen bird movement.
- [ ] A threat moves during Q. Keys 1 and 2, mouse clicks and movement affect no game actions while the page owns input.
- [ ] Release E, close Q, resume after Esc and tab back into the app. Each requires fresh action presses, with no camera jump or repeat cast.
- [ ] A single E skips an intro. E cannot skip the playable stairs. Scripted slow motion never falls to one-sixteenth speed.
- [ ] Open Q mid-hover without dropping through a platform. Check a fresh airborne cast after releasing Shift, cancellation on focus loss and the hold and toggle settings.

## Handoff

Return the input ownership table, rate traces and a replay with focus loss and wheel release at low frame rate. Feeds [F](f-ui-and-accessibility.md), [M1](m1-magician.md).
