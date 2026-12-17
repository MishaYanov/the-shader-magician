# The Shader Magician implementation plan

[Technical requirements](engine-requirements.md) · [Build and export](../build-and-export.md) · [Capability audit](../../.design/structure/engine-audit.md) · [Design index](../../.design/README.md)

**Start with [A](a-gameplay-integration.md).** Give the runtime builder the two-scene test before anyone commits the game to a host-specific implementation. [B](b-input-and-clocks.md), [C](c-target-queries.md) and [I](i-audio-lifecycle.md) can start at the same time. The first player-facing review is [M2](m2-valley.md), a complete village that survives travel and reload.

These are planned deliverables. The file letters match the audit assignments. The numbers follow the playable roadmap. Dependencies describe what must work for acceptance. Teams can build fixtures earlier. The engine team supplies reusable capabilities and the game team consumes them. Closing a builder assignment with a successful demonstration of existing behavior is valid.

## Engine assignments

| File | Suggested owner | Needs | Observable result |
| --- | --- | --- | --- |
| [A · Project-owned gameplay](a-gameplay-integration.md) | Runtime and compiler | Start now | A rule survives a round trip between scenes. |
| [B · Input routing and clocks](b-input-and-clocks.md) | Input and simulation | Start now | Book, wheel, pause and skip each own the right inputs and time. |
| [C · Gameplay targeting](c-target-queries.md) | Physics and gameplay API | Start now | The closest visible hit is reliable in every projection. |
| [D · Movement and first-person presentation](d-movement-and-camera.md) | Controller and camera | [C](c-target-queries.md) | A crouching player fits under a beam and the staff clears a wall. |
| [E · Entrance saves and restore](e-entrance-saves.md) | Runtime and storage | [A](a-gameplay-integration.md) | Reload and death select the correct entrance and inventory. |
| [F · Live UI and accessible controls](f-ui-and-accessibility.md) | UI and host integration | [A](a-gameplay-integration.md), [B](b-input-and-clocks.md) | The book accepts input while threats keep moving. |
| [G · World restoration on arrival](g-restoration.md) | Runtime and rendering | [A](a-gameplay-integration.md), [E](e-entrance-saves.md) | A restored map is correct on the first visible frame. |
| [H · Reflected targets](h-reflected-targets.md) | Rendering and gameplay | [C](c-target-queries.md) | The lake bell appears only in reflection and respects occlusion. |
| [I · Audio import and voice lifetime](i-audio-lifecycle.md) | Audio and tools | Start now | Held sounds stop correctly and ambience follows world state. |
| [J · Host parity and performance](j-host-parity.md) | QA and release engineering | [M7](m7-menus-and-postgame.md) | The same game works in Play and a clean standalone export. |

## Playable milestones

| File | Suggested owner | Needs | Observable result |
| --- | --- | --- | --- |
| [M0 · Project architecture and engine readiness](m0-foundation.md) | Game integration | [A](a-gameplay-integration.md) | Build and reopen the standalone project with its chosen gameplay path. |
| [M1 · Movement, camera, staff and book](m1-magician.md) | Player systems | [M0](m0-foundation.md), [B](b-input-and-clocks.md), [C](c-target-queries.md), [D](d-movement-and-camera.md) | Walk the sanctuary road and control both hands. |
| [M2 · Colorless Valley vertical slice](m2-valley.md) | Gameplay and level design | [M1](m1-magician.md), [E](e-entrance-saves.md), [F](f-ui-and-accessibility.md), [G](g-restoration.md), [I](i-audio-lifecycle.md) | Restore the village, travel, return and reload. |
| [M3 · Shared spells, combat and animal restoration](m3-spells-and-animals.md) | Gameplay systems | [M2](m2-valley.md) | Reuse the village systems across spells, animals and saves. |
| [M4 · Forest, mountains and chapel](m4-forest-to-chapel.md) | World and puzzles | [M3](m3-spells-and-animals.md) | Solve three new regions and return for a lost animal. |
| [M5 · Caverns, lake and city](m5-caverns-to-city.md) | World and encounters | [M4](m4-forest-to-chapel.md), [H](h-reflected-targets.md) | Finish three different camera and encounter sequences. |
| [M6 · The Heart and both endings](m6-heart-and-endings.md) | Finale and narrative | [M5](m5-caverns-to-city.md) | Complete the run and earn each ending. |
| [M7 · Menus, Continue and restored-world travel](m7-menus-and-postgame.md) | Game flow and UI | [M6](m6-heart-and-endings.md) | Resume after completion and visit a moving world. |
| [M8 · Polish and release candidate](m8-release.md) | Game lead and QA | [M7](m7-menus-and-postgame.md), [J](j-host-parity.md) | Deliver a verified build and test record. |

## Working conventions

- **Asset assumption.** Plan with final models, animations, materials, effects and sounds available. Use their catalog references, collision shapes, clips and cues in each milestone. Sourcing is outside this schedule. This assumption makes no claim about files currently on disk or their publication rights.
- Each file contains the work, acceptance checks and evidence to return. Read the linked requirements for shared behavior. Give each owner the same engine revision. Record the actual build and asset revisions with results.
- Start with the smallest test in each assignment. Show behavior in Editor Play and an exported Player. Use replay or unit tests for logic and native captures for visual, audio and accessibility checks. Report a missing check explicitly.
- The [1.0 scope freeze](../../.design/scope-freeze.md) governs all briefs. Tune values and geometry through playtesting. Protect the village review, early mechanical tests, ancient-tree reunion scene and peaceful travel without a boss replay. No milestone publishes a build or changes the empty Credits scene.
