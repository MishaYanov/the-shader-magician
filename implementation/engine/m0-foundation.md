# M0 · Project architecture and engine readiness

[Plan](README.md) · [Requirements](engine-requirements.md) · [Project assets](../../.design/structure/assets.md)

**Game integration** · Planned · Depends on [A](a-gameplay-integration.md)

Establish a clean build and a stable project structure that can support the whole journey.

## Implementation

1. Adopt the gameplay route demonstrated in A. Record the engine revision, game revision, toolchain, project module or script references and commands for Play, replay, staging and export.
2. Preserve Main and Credits IDs in [project.json](../../project.json). Keep the existing startup scene until the menu is ready. Reserve stable IDs for the eight entrances and register actual scenes as they become playable. Keep Credits empty and disconnected.
3. Catalog the supplied environment kits, characters, rigs, animations, materials, textures, UI, VFX and audio. Resolve clips, mesh slots and emitters by stable reference. Validate unit scale, pivots, normals, collision layers, rig compatibility and export dependencies on a representative set. Separate masters from runtime derivatives.
4. Define project-owned tables for regions, spells, puzzle targets, encounters, pickup slots and travel links. Bind each to IDs. Keep save data independent of runtime handles, rendered names and local paths.
5. Establish a two-room smoke route, one actor and one reusable prop. Make a minimal replay using the same entry point as the Player.

## Acceptance checks

- [ ] A clean checkout validates and produces a runnable package. No missing asset can fail silently.
- [ ] Travel between test rooms, stop, reopen and run again. Original authored transforms and scene IDs remain unchanged.
- [ ] Break a reference in a disposable copy. Report the scene and offending ID before export.
- [ ] The game opens without the authoring workspace present. Credits remains empty and cannot trap the player.
- [ ] Record owners and fixtures for the [five small mechanical tests](../../.design/next-steps.md#early-mechanical-tests). Use temporary geometry before investing in later maps.

## Handoff

Return the project layout, build recipe, content reference table and smoke-test results. Feeds [M1](m1-magician.md).
