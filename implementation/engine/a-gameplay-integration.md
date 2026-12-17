# A · Project-owned gameplay

[Plan](README.md) · [Requirements](engine-requirements.md) · [Audit](../../.design/structure/engine-audit.md)

**Runtime and compiler** · Planned · Can start independently

Prove that a game distributed separately from the engine can run its own rules. A paint sample taken in one room must affect a different object and survive visiting another room.

## Implementation

1. Open the project script context in `crates/script-sdk/src/lib.rs` and compare it with `crates/engine-core/src/simulation_session/gameplay.rs`. Identify which reads, cross-object actions and progress writes are available to the same implementation in both hosts.
2. Build a two-room test with the supplied paint bucket, a seal, a HUD label and an arrival trigger. A player action stores a paint ID and updates the label. A second action applies it to the seal. Persist the result through the round trip.
3. Try project-owned scripts with validated shared state first. If the public API cannot express this, record the missing operation and compare a bounded extension with a project-owned linked crate. For the linked route, resolve the same factory in Editor, compiler, headless and Player. Check `crates/gameplay-catalog/src/lib.rs` and `compiler/src/preflight.rs`.
4. Describe how to build from a clean checkout and how the export finds all required code. Preserve the normal behavior of projects without a gameplay module. Keep paint IDs and spell names in the game.

## Acceptance checks

- [ ] Run the interaction, leave and return. The same seal stays colored and no second reward fires.
- [ ] Remove a target in a test copy. Reject the action without changing the stored value or the remaining object.
- [ ] Verify an unknown module produces a readable error at validation. A valid export runs without source files or a compiler installed.
- [ ] Match the game state in Editor Play, headless and Player. Stop leaves the original scene unpainted.

## Handoff

Return the chosen integration route, API surface, build instructions, test project and matching state traces. Flag any custom distribution requirement before other teams bind to it. Feeds [E](e-entrance-saves.md), [F](f-ui-and-accessibility.md), [G](g-restoration.md), [M0](m0-foundation.md).
