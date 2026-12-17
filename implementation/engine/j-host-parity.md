# J · Host parity and performance

[Plan](README.md) · [Requirements](engine-requirements.md) · [Hardware targets](../../.design/structure/performance.md)

**QA and release engineering** · Planned · Depends on [M7](m7-menus-and-postgame.md)

Qualify one candidate build against the same saved journeys and input sequences in Editor Play and the independent Player.

## Implementation

1. Prepare an immutable test manifest of engine and game revisions, package identity, machine, GPU, driver, settings and save fixtures. Test on an actual compatible integrated GPU for the modest-PC claim.
2. Compare normalized state after the village gate, Terra reset, blue-to-purple drop in the caves, second bell, bull redirect, final handoff and post-game travel. Ignore volatile handles and run IDs. Compare saves, equipped spells, animal lives, puzzle completion and active camera.
3. Measure 720p first. Record frame-time distribution, slowest frames, CPU and GPU time where available, memory after warm-up and after repeated travel. Repeat at 1080p. Separate loading and shader warm-up from steady play.
4. Run a fresh package in isolation with no source assets, editor or compiler required. Check controls, settings, saves, cutscene skip, sound and assistive behavior. Re-test after fixing every release blocker.

## Acceptance checks

- [ ] Cover first person, side view, overhead and paired runner. No missing dependencies or stale controls on camera changes.
- [ ] Run a peaceful route, a casualty route and a full revival route. Verify the two outcomes match across hosts.
- [ ] Repeat ten round trips between demanding areas. Record memory, active entities, old audio voices and retained resources. Investigate unbounded growth.
- [ ] Report 720p/30 and 1080p/60 separately, with frame-time references of 33.3 ms and 16.7 ms. Record unmet goals and untested hardware.
- [ ] Compare quitting immediately after a revival, at the unfinished canvas and after choosing a mixed flower. Confirm identical outcomes and peaceful travel on both hosts.

## Handoff

Return a signed-off comparison matrix or explicit blockers with reproducible saves and clips. A passing replay alone cannot qualify native presentation. Feeds [M8](m8-release.md).
