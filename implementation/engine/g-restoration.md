# G · World restoration on arrival

[Plan](README.md) · [Requirements](engine-requirements.md) · [World changes](../../.design/structure/world.md)

**Runtime and rendering** · Planned · Depends on [A](a-gameplay-integration.md), [E](e-entrance-saves.md)

Apply every earned visual feature before the player sees a loaded scene. Keep puzzle, collision and environmental state synchronized.

## Implementation

1. Assemble two maps with different environment profiles, shared materials, one exempt clue, a moving actor, one ambient single clip, a flame and a water surface. Apply a project-defined list of receiver values on prepared entry.
2. Compare the first and subsequent frames after walk-in, teleport, retry and Continue. Use committed progress to select values even when E suppresses sequence cues. Check `crates/engine-core/src/simulation_session/environment.rs` and the default environmental scale.
3. Change three root box heights together using the supported physical operation. Validate the entire group, including navigation and player support, before publishing. Test an invalid final column.
4. Count writes, distinct graph programs and instance reuse. Start with existing material actions. If budgets or a one-frame flash prevent correct output, introduce the smallest reusable pre-presentation operation.

## Acceptance checks

- [ ] Before completion, a deer moves and an ambient bird stays still. The exception at the bucket keeps its intended color.
- [ ] After restoration and teleport, capture the first visible frame. No gray flash, stray motion or stale local light appears.
- [ ] Reject one height change. All three columns, colliders and navigation remain at the prior state. Stop restores the authored scene.
- [ ] On reunion, ambient motion starts once. Load a different profile and return. No effect is lost or counted twice.
- [ ] Show restored gear on a grayscale magician, a temporary tint beside a protected puzzle surface and a saved tree background with the chosen flower after completion.

## Handoff

Return first-frame comparisons, the number of receiver writes and a trace of the failed group update. Feeds [M2](m2-valley.md).
