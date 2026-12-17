# E · Entrance saves and restore

[Plan](README.md) · [Requirements](engine-requirements.md) · [Save rules](../../.design/structure/world.md)

**Runtime and storage** · Planned · Depends on [A](a-gameplay-integration.md)

Provide a reliable project-defined save and restore operation that separates the current visit, campaign Continue destination and new game.

## Implementation

1. Use typed progress and the prepared replacement path in `crates/engine-core/src/game_session.rs`. Inspect `apps/game/src/play.rs` before binding Reset Level. The stock startup restart creates a new run.
2. Validate version, scene IDs and project payload before replacing live state. Prepare and verify destination dependencies first. Publish saves atomically with a recoverable last valid record. Separate Editor tests and standalone user storage.
3. In a fixture record HP, mana, a collected potion, one animal identity and its death location, a cleared puzzle and the return entrance. Save the inventory and the available pickup IDs together.
4. On restore recreate runtime handles, camera, timers and enemies from the last saved facts at the visit entrance. Skip intros. Support the game supplying alternate retry values, including the cavern exception.

## Acceptance checks

- [ ] Drink one potion and collect another. Die before any new save and match the entrance bag and ground. Repeat after clearance and match the new saved facts at that same entrance.
- [ ] Visit the valley from the Heart. Death reloads the valley entrance. Continue retains the Heart destination. Quit immediately after revival. Continue already has the live animal, even before travelling back.
- [ ] Corrupt a test save, interrupt a write and fail a destination load separately. Report each failure without overwriting a valid save or losing the playable origin.
- [ ] Reload in a separate Player process. An Editor test cannot alter that campaign. Reset Level in a later map never resets the entire journey.
- [ ] Save a newly sampled swatch without persisting a partial puzzle. Test full first arrival versus repeat travel. Reopen after reunion at the canvas, then after painting in peaceful exploration.

## Handoff

Return the save schema boundary, storage locations, recovery behavior and before/after state for the failure cases. Feeds [G](g-restoration.md), [M2](m2-valley.md).
