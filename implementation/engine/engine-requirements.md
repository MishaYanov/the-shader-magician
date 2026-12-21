# Technical requirements for The Shader Magician

[Implementation index](README.md) · [Engine audit and test evidence](../../.design/structure/engine-audit.md) · [Game manifest](../../project.json)

**Purpose.** Give engine builders a reproducible contract for a short, standalone puzzle adventure. The first proof is a player sampling color, changing a separate object, crossing a scene boundary and seeing the persisted result. The first integrated deliverable is [the village](m2-valley.md).

**Planning baseline, 17 December 2026.** The audit covered engine `376b97e1060f8e2c541434ff7cd3e850637697f2` and game `3e237cc40811d55403b9b7d64970a51aea5ad9d5`. That engine checkout was 17 commits ahead of its local tracking ref. Record the actual revision on every host. The installed Alpha was not qualified by the audit. Main is currently a camera scene and Credits is empty. Prior engine tests establish individual capabilities only.

## Ownership and build contract

| Boundary | Engine provides | Project supplies |
| --- | --- | --- |
| Authoring | Stable scene and asset IDs, validated references, camera, collider, animation, audio and material components | Eight areas, routes, arrival transforms, spell receivers, patrols, props and cues |
| Runtime | Fixed steps, routed inputs, collision queries, validated actions, progress, scene replacement and presentation | Spell decisions, puzzle state, AI choices, progression, death policy, lane patterns and endings |
| Storage | Atomic save replacement, validation, isolated Play data, version handling and recovery on error | Versioned campaign payload and decisions about what persists |
| Hosts | Same project resolution in Editor, headless, compiler and Player. Preserve authored data on Stop. | Build recipe, configuration and project-owned logic. Ship all runtime dependencies. |

**A · Gameplay interface.** Prefer the existing project Rust/Wasm path if the two-scene proof passes. Otherwise evaluate a bounded project state and action API or a linked project crate with matching custom hosts. A manifest string alone cannot register a native factory. Record the chosen route, clean build commands, distribution impact and rejected alternative in [A](a-gameplay-integration.md). Avoid adding story rules or per-spell engine commands.

## Execution order

The current manifest uses 60 fixed steps per second with up to eight catch-up steps. Preserve that baseline for the first test. Render rate may vary. The following describes externally observable order, independent of internal scheduling.

1. Resolve the active input owner. Apply a press or wheel step at most once, including when a frame executes multiple simulation steps. Clear held state across capture changes until fresh input arrives.
2. Apply the chosen motion mode and prospective collision changes before testing ground support. Resolve movement and clearance. Aim from a stable camera pose. Cosmetic bob, shake, held meshes and robe motion must never steer a cast.
3. Select the first permitted hit, classify the action and validate cost, range and actor state. Apply the accepted changes together. Rejected actions cannot charge mana, trigger hits or partly alter a puzzle.
4. Resolve clear, death and travel once per transition. The proposed conflict rule gives a fatal event priority over a pending departure on the same step. Persist travel only after a valid arrival. Persist a new swatch independently. Also persist region clearance, revival, reunion and final painting immediately. Use the [phase contract](../data-contracts.md#campaign-phases). Use stable identity to ignore callbacks from unloaded scenes.
5. Present committed state to HUD, materials, audio and camera. A skip may omit presentation cues. A skipped sequence must reach the same playable state and never be the only place that grants a permanent change.

## B · Input ownership and clocks

| Owner | Simulation | Required behavior |
| --- | --- | --- |
| Gameplay | Normal | WASD, Space, C, Shift, LMB/RMB, F, Q, E, 1 and 2 follow [controls](../../.design/structure/controls.md). At unfinished Terra crossings, A/D select the trio and LMB/RMB raise or lower it. |
| Journal or Atlas | Normal outside scripted slowdowns | Q takes exclusive input. Hazards and automatic runs continue. Preserve crystal support through close until fresh movement. Q or Esc closes. Never consume a potion, cast or steer the camera through the page. |
| Spell wheel | Quarter speed | Hold E to select. Release on a wedge to equip. Center release cancels. Esc cancels. Keep the pointer responsive. End wheel slowdown before opening the book. |
| Cutscene | Sequence timing | Fresh E skips and consumes its release. Keep the interactive staircase and mirror run outside cutscene skip. |
| Pause | Stopped | Esc opens from gameplay. Resume restores the prior rate. Keep navigation and confirmations responsive. |
| Paired run | Normal or scripted quarter speed | Automatic forward motion on both tracks. Space jumps, C slides and LMB performs the current joint action. A scripted slowdown cannot multiply with wheel slowdown. |

Treat environmental time as a separate channel. Hold it at zero through the seven recoveries, then run at normal environmental scale on reunion. Keep actors, spells, hazards and puzzle mechanisms active while the world is still. Four real seconds at quarter speed should advance about 60 simulation steps at 60 Hz under steady load. Measure UI latency separately. [Input assignment](b-input-and-clocks.md)

## C and D · Query and movement contract

- A viewport sample must identify the active content rectangle and camera. Convert screen position to a ray after resizing or letterboxing. Query by origin, direction, range, included layers and excluded owner. Return no hit or nearest valid identity, world position, surface normal and distance. Define deterministic equal-distance behavior.
- Reuse solid obstruction, terrain and projectile contact logic. Reject stale targets after scene replacement. Test an occluded bucket, shape behind a wall, bell behind a pillar and a top-down sign. Color comes from an authored paint ID.
- Keep lower contact fixed when changing stance. A blocked stand remains crouched. Sprint prevents casting. Velora changes presentation and crystal eligibility. Its cosmetic lift must not extend jumps or move the collision origin.
- Support FPS camera children, fixed and follow rigs, orthographic views and scripted camera selection. The game constrains side-on motion to a plane, top-down movement to the screen, and both runners to synchronized tracks.
- [Targeting assignment](c-target-queries.md) · [Movement assignment](d-movement-and-camera.md) · [Other cameras](../../.design/structure/third-person-views.md)

## E · Campaign and transition contract

The following is a logical data model for the implementation team. Field names describe information, not an existing serialized API.

| Lifetime | Required state |
| --- | --- |
| Settings per installation | Master volume, brightness, sensitivity, reduced motion, larger interface and text, sprint and crouch modes. Survive a new journey. |
| Campaign | Save format version, campaign identity, furthest visited entrance, Continue destination, learned spells, cleared regions, opened shortcuts, first visits, animal states, stable pickup locations, swatches, sketches, phase, duration, locked outcome and final flower color. |
| Per region | Stable animal and pickup IDs, life and death location, consumed pickup IDs, restored routes and first-view status. Derive appearance from region clearance and life. |
| Entrance snapshot | Scene ID, entrance ID, HP, mana, potions, equipped pair and a consistent copy or revision of campaign state. The current visit can differ from the Continue destination. |
| Attempt only | Active enemies, uncommitted changes, puzzle moves, pending casts, projectile handles, camera offsets, wheel selection and chase phase. Never serialize runtime handles as durable IDs. |

**Transition protocol.** Validate destination and permissions, prepare dependencies and new scene, derive features from progress, apply entrance state before presentation, then commit arrival and save the matching snapshot. On failed preparation retain the origin and save. If a save write fails, preserve the prior valid file, report the failure and allow retry. Never claim a failed write succeeded.

| Event | Expected boundary |
| --- | --- |
| Failed color set, rejected carving, bridge reset, exhausted light or bell reset | Reset the local puzzle only. Move to safe ground before removing supporting geometry. Preserve the live attempt. |
| Death or Reset Level during the journey | Return straight to this level's entrance without the intro. Restore the last committed resources and discard unfinished state. Cavern capture after learning Velora retains Velora and full mana. Both final runs share the foot of the stairs. |
| First visit | Walk the path, load, appear at the far entrance. Refill HP and mana, retain the bag, award the one-time recovery increase and show or skip the arrival sequence once. |
| Atlas visit | Travel only to eligible visited places. Commit the departing region's changes on successful travel. Keep campaign Continue at the furthest entrance. Do not duplicate potions, enemies or bonuses. |
| Completion | Save the locked outcome at reunion. Continue at the canvas until the chosen color is saved. Open at the sanctuary, then remember the latest post-game entrance. No replay, revival or Credits destination. |

See [entrance saves](e-entrance-saves.md), [retry rules](../../.design/structure/world.md) and [travel](../../.design/structure/interaction.md).

## F · Interface and accessibility

Expose typed project values, selection and commands to the book, wheel, menus and settings. Localize displayed labels independently of stored IDs. The two arcs of the book sigil report HP and mana independently. In non-FPS views the book floats clear of hazards. Keep the journal player-initiated. Never add an automatic hint after a failure. Make keyboard focus, labels, disabled state, slider values and a non-color cue available. Verify native assistive output in the shipped Player. [UI assignment](f-ui-and-accessibility.md)

## G and H · World restoration

Finding a page unlocks its ability. Clearing a region enables the corresponding visual change on every subsequent map. Derive active features from completed regions on load and restore. Aeternum is automatic at the reunion. Preserve puzzle cues and silhouettes. Keep the magician gray until reunion. Apply restoration separately to the book, equipment and tree menu. Support independent paint overrides on authored parts.

| Shader | Runtime operation to prove | Regression fixture |
| --- | --- | --- |
| Chroma | Per-instance saturation and color overrides | Two meshes share a material. Color one while its neighbor stays gray. |
| Textura | Texture contribution, normals and local visibility | Reveal nearby markings with RMB. Compare against the book with Q. |
| Terra | Visual relief plus physical height changes on supported root boxes | Three columns move as a unit. Collider tops match. Roll back all three on a rejected change. |
| Lumina | Light state, intensity and shadow changes | The six-ray relay works with zero mana. Targeted rods never trigger self-heal. |
| Velora | Stylized translucent surfaces and paired collision states | Hold Shift through a blue floor onto purple. Restore the same view after capture. |
| Specula | One horizontal reflective surface plus separate beam hit tests | Show a reflected bell without a direct-view duplicate. A pillar blocks the beam. |
| Ignis | Emission, local lights, particles and gameplay signals | Two live furnace slots. Active jets move while ordinary flames hold still. |
| Aeternum | Explicit per-map clock state, ambient clips, material time and sound | Frozen bird and moving deer coexist. On reunion the bird lands and water moves, including after reload. |

The audited effect compiler allows 16 expressions per program and eight distinct programs per scene. Reuse definitions and vary instance data. The native writer allows 4,096 actions per tick. Profile actual receiver counts before adding batching. A flagged ambient animation requires a compatible single clip without an Animator. Clock continuity across different profiles must be applied explicitly. [Restoration](g-restoration.md) · [Lake proof](h-reflected-targets.md)

## I and J · Content, export and evidence

Assume all supplied assets have stable catalog references. Resolve mesh, material, skeleton, clip, audio and UI dependencies through the project. Keep authoring sources separate from runtime packages. Preserve existing scene IDs and local recovery data. Validate actual asset permissions before publishing raw files.

The audited Audio Clip path expects canonical 16 kHz mono signed 16-bit PCM WAV up to 30 seconds. Verify a viable playback path for three reusable themes. Test spatial playback, scene voice limits, stop behavior, ambient restoration and signal timing. [Audio assignment](i-audio-lifecycle.md)

For every completed item, return revision, fixture, steps, expected and observed result, automated coverage, host evidence and known limits. Reopen after Stop to check authored data, and launch the export without the source tree. Headless state comparisons cover logic. Native captures cover rendering, focus, sound and assistive behavior. Measure 720p at 30 FPS on the proposed modest hardware before evaluating 1080p at 60 FPS. [Qualification](j-host-parity.md) · [Performance targets](../../.design/structure/performance.md)
