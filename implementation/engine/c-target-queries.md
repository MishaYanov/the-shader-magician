# C · Gameplay targeting

[Plan](README.md) · [Requirements](engine-requirements.md) · [Interaction](../../.design/structure/interaction.md)

**Physics and gameplay API** · Planned · Can start independently

Provide one predictable hit query for the FPS crosshair, the overhead cursor, object inspection and reflected beams.

## Implementation

1. Start with `crates/engine-core/src/picking.rs`, `crates/engine-core/src/collision.rs` and `crates/engine-core/src/collision/projectile.rs`. Expose existing collision behavior through a read-only game-facing query where possible.
2. Accept a bounded ray, layer mask, maximum distance and exclusions. Convert a screen sample through the active viewport. Ignore samples outside its content area. Return the nearest eligible hit with stable entity identity, world point, normal and distance.
3. Define how solid blockers, triggers, equal-distance hits and unloaded handles are handled. Allow the game to distinguish blocked from actionable. The first solid must prevent reaching an object through it.
4. Use the same scene to compare a centered FPS shot, an orthographic click and an oblique beam. Keep held props out of their owner's query.

## Acceptance checks

- [ ] Place a painting and a bucket beside each other. Each can be selected separately. A wall blocks both.
- [ ] Resize and letterbox the overhead viewport. Clicking the same iron sign still selects it.
- [ ] Fire past the end of the allowed range, unload a target and repeat a tied hit. No stale action or unstable selection occurs.
- [ ] Block the moonlight beam with a pillar. A change in player position can clear the obstruction. Verify a known incoming direction against the returned normal.
- [ ] Cross a moving deer through a pigment shot. Report the obstruction without retargeting the cast as damage. Distinguish protected markings from paintable surfaces.

## Handoff

Return the game-facing query signature, mask policy, fixed test coordinates and expected hit records. Feeds [D](d-movement-and-camera.md), [H](h-reflected-targets.md), [M1](m1-magician.md).
