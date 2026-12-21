# Engine capability audit for The Shader Magician

[Design index](../README.md) · [World rules](world.md) · [Encounter plan](encounters.md) · [SFX sources](sfx-sources.md)

[Frozen game scope](../scope-freeze.md) governs the acceptance examples below. Engine observations describe the audited build only.

**17 December 2026 · Decision for the first playable village**

Use the existing renderer, camera rigs, controller, project scripts, navigation and scene flow. **First prove how a standalone game owns shared state and talks to the engine.** The stock build rejected an unregistered gameplay module in both the compiler and headless runner. A working project script is a useful starting point, but its public context only exposes a subset of the native gameplay API.

| Start here | Give this to | First proof |
| --- | --- | --- |
| A · Project gameplay | Runtime and compiler builders | One project-owned rule changes two objects and survives a scene change in Play and a source-free export. |
| B · Input and time | Input and simulation builders | Aim and cast, open a live journal, use a quarter-speed wheel, then resume without leaking inputs. |
| C · Targeting | Physics and gameplay API builders | Aim at a bucket, reject occluded targets and return a reliable surface normal. |
| D · Movement | Controller and camera builders | Sprint, crouch under a beam and stop against a wall while keeping the staff out of it. |

Start A first. B–D can use independent fixtures while A is settled. E–G follow with proof of the village loop. H–J are targeted investigations with inexpensive fallbacks. Each item below is a proposed assignment, not an estimate or a commitment.

## Evidence boundary

- Inspected local engine main at `376b97e1060f8e2c541434ff7cd3e850637697f2`, clean at start and 17 commits ahead of the local origin/main tracking ref. Give builders this revision or a build made from it. No fetch, publish or update of the installed Alpha was performed. Paths below are relative to that engine checkout.
- Inspected game main at `3e237cc40811d55403b9b7d64970a51aea5ad9d5`. The manifest has Main with one camera and an empty Credits scene, zero authored behaviors and no selected gameplay module. The eight regions, spells and saves exist in the design. None has been demonstrated end to end.
- **Available** means there is source and a usable primitive. **Partial** means the primitives exist but delivery through the stock project or a required combination needs work. **Gap** means this review did not find a supported route for the specified behavior. **Game** means the project owns the rule or content. An item marked for a proof should be closed if a stock project demonstrates it already.
- Do not add game-specific enum values or puzzle types to the engine. Return reusable APIs and a minimal test fixture. The game owns what the player learns, what a cast means and how an ending is chosen.

## What the engine already provides

| Need | Assessment and boundary | Evidence in this checkout |
| --- | --- | --- |
| Standalone project and shipping | **Available.** Scene IDs, asset catalog, package dependency validation, compiler staging and headless replay work. Project Rust object scripts can be packaged as Wasm. A native game factory is a separate integration decision. | `crates/gameplay-catalog/src/lib.rs`, `compiler/src/preflight.rs`, `compiler/tests/rust_script_package.rs` |
| Eight maps, paths, loading | **Available + game.** Use scene routes, sensor exits, arrival markers and prepared transitions. The game picks destinations, locks, retry behavior, arrival illustrations and the Atlas. No open-world streamer is required for this plan. | `crates/engine-core/src/game_session.rs`, `crates/engine-core/tests/scene_flow_api.rs`, `apps/game/src/scene_transitions.rs` |
| Campaign, death and post-game | **Partial.** Typed progress, atomic batches and prepare_restored_game exist. Shipped checkpoint code is specific to particular games. The Player's ordinary Restart uses the startup scene and a new run. It will not give our current-entrance retry by itself. | `crates/engine-core/src/game_progress.rs`, `apps/game/src/play.rs`, `apps/game/src/expedition.rs` |
| Controls and camera | **Partial.** Action profiles, mouse buttons, pointer delta, orthographic projection, fixed, follow, orbit and FPS rigs exist. Camera selection and first-person children work. Side view, overhead and parallel runs can use existing 3D scenes. Game owns rail motion, look-ahead and three-lane rules. | `crates/engine-core/src/input/profile.rs`, `crates/engine-core/src/game_camera/object.rs`, `crates/engine-core/src/camera.rs` |
| Character and animations | **Partial.** Root box controller has gravity, acceleration, steps, jump buffering and coyote time. FPS has eye height, stride bob and a held-object group. Clip playback, graph parameters and skinned assets exist. Runtime stance changes, independent wall tucking and impulse shake need proof. | `crates/engine-core/src/character_controller.rs`, `crates/engine-core/src/game_camera/first_person.rs`, `crates/engine-core/src/simulation_session/camera_objects/held.rs` |
| Enemies, sensors and spells | **Available + game.** Paths, followers, sensors, timers, AI motor intent, projectile travel, hit normals, impact particles, despawn and bounded live counts exist. Game owns sensing decisions, nonlethal knockback, attacks, HP, mana, potions and resurrection. A live-count limit alone does not prove allocation reuse. | `crates/engine-core/src/npc_navigation.rs`, `crates/engine-core/src/state_machine.rs`, `crates/engine-core/src/projectile.rs`, `crates/engine-core/src/components/projectile.rs` |
| Menus, book and wheel | **Partial.** HUD and pause documents, image, label, button, crosshair and progress bar exist. Stock fields are health, grounded and speed. Actions are Pause, Resume, Restart and Quit. No generic book data, live modal journal, native slider or arbitrary project command appears in that contract. | `crates/engine-core/src/ui_document.rs`, `crates/runtime/src/game_ui.rs`, `apps/game/src/game_ui.rs` |
| Cutscenes and animation | **Available + game.** Sequences provide camera cuts, clip, sound, subtitle, material and environment cues plus a skip action. Game owns E versus wheel routing and final state after a skip. Prototype continuous camera travel with an animated rig. Keep the mirror fight playable. | `crates/engine-core/src/sequence.rs`, `crates/engine-core/src/simulation_session/sequence.rs`, `crates/engine-core/tests/animator_graph_api.rs` |
| Audio and particles | **Partial.** Entry loops, effects, music, spatial attenuation, animation markers, gameplay signals, bursts and emitters exist. Event audio requires a non-looping effect. Prove starting and stopping a held spell and switching ambience at restoration. See [format limits](sfx-sources.md#engine-import-check). | `crates/engine-core/src/components/audio_source.rs`, `crates/engine-core/src/scene_audio.rs`, `crates/runtime/src/scene_audio.rs`, `crates/engine-core/src/particles.rs` |

## The eight recoveries

A learned ability and its permanent world change are two different events. Use the [restoration rules](world.md#what-changes-where) to derive feature flags on scene entry. Start by authoring groups of receivers rather than modifying every shader stage. The graph system allows 16 expressions per effect and eight distinct programs per scene. Eight recoveries do not require eight custom GPU programs.

| Region and spell | Reuse | Proof or gap |
| --- | --- | --- |
| Valley · Chroma | Per-instance saturation and color overrides. Use an authored paint ID on the bucket. | Show color on selected clues while the village is gray. Change one shared-material instance independently. No GPU pixel readback needed. Confirm gray skies, terrain and water separately. |
| Forest · Textura | Texture contribution, normal strength and visibility. | Reveal nearby carving meshes while RMB is held. Give the game distance and visibility tests. Let Q show the copied original without forcing the correct choice. |
| Mountains · Terra | SetSurfaceHeight resizes supported axis-aligned root static mesh boxes with the bottom fixed. Displacement alone is visual. | Apply three heights as a single validated change. Keep heights positive, use a baseline for negative offsets, check player support and reset safely. Test a failed third write for rollback. |
| Chapel · Lumina | SetLight, emission, triggered state machines. | Game maintains the six-ray budget, rod graph, target priority and 1.5-second revive. Prove cancel on hit and that an invalid rod never consumes healing mana. |
| Caverns · Velora | Visibility, transparency, collision enable, held input and orthographic camera. | Prove collision switches before the contact decision on a sprint drop. Keep the hover lift cosmetic. Test a stylized leaf material first. Alpha blending alone does not simulate light transmission. |
| Lake · Specula | Environment/probe reflection and one height-based horizontal planar reflection. | The optical pass does not calculate gameplay hits. Use C for beam paths. Try a reflected-space proxy for the hidden bell. Verify whether content can be confined to the mirror view. |
| City · Ignis | Emission, lights, sensors, projectiles and particle events. | Game owns the two-fire queue, grate phases, decoy and bull. Prove screen-to-ground aim via B/C. Active jets must run while ambient flames are frozen. |
| Heart · Aeternum | Environment clock, flagged particles, supported single animation clips and material time. | Start frozen before the first visible frame. The scale defaults to 1000 and changes on the next step. Clock carry-over is conditional on matching profiles. Restore across dissimilar maps and reloads. Test the swallow, leaf, river and sound separately. |

**Rendering evidence.** `crates/engine-core/src/material.rs` exposes saturation, texture contribution, normal strength, emission intensity, dissolve, transparency, displacement and reflection. See `crates/engine-core/src/material/effect.rs`, `crates/engine-core/src/surface_deformation.rs`, `crates/renderer/src/window_renderer/reflection.rs` and `crates/engine-core/src/simulation_session/environment.rs`. Environment-timed clips cannot share an Animator under `crates/engine-core/src/components/scene_validation.rs`. Use one clip on the frozen bird and ordinary animation for living deer.

## Builder assignments

**Acceptance for all projects.** Demonstrate a minimal fixture in Editor Play and the independently staged Player without depending on editor state or source files. Include a repeatable automated check for the logic. Record the build revision and any native-only differences. The proposed acceptance tests below have not been run on authored magician content.

### A · Decide how the standalone project runs gameplay

**Priority 0 · Runtime, scripting and compiler.** Compare `crates/script-sdk/src/lib.rs` with `crates/engine-core/src/simulation_session/gameplay.rs`. Script context can operate on an owner, react to hits, set saturation, burst particles and update widgets. Native modules can plan cross-object actions, inspect progress and request scenes. Stock factory registration lives in `crates/gameplay-catalog/src/lib.rs`.

1. Try a two-scene project with one project-owned rule. An action on a bucket must change a second object, store a typed value, display it and restore it after travel.
2. Prefer a stock-build path using project scripts and a shared, validated game-state interface. If this is too large, agree on a linked project crate and custom host builds. Register the same factory in the Editor, compiler, headless runner and Player. Document the build dependency for the standalone repository.
3. Require a rejected invalid command to leave both entities unchanged. Show that the project still works when source is unavailable to the Player. Do not add a built-in Shader Magician module to every distribution by default.

### B · Route input and separate gameplay time from UI time

**Priority 0 · Input, host and simulation.** `crates/engine-core/src/input/action_map.rs` includes pointer delta and scene/grounded layouts. The legacy profile supports mouse buttons. `apps/game/src/main.rs` routes captured wheel input through camera handling. `crates/engine-core/src/simulation_session/input.rs` supports held and pressed actions. Expose scroll steps, viewport pointer coordinates, relative motion and modal consumption to project rules in both hosts. Keep pointer capture and focus transitions consistent.

- Q captures movement, casts and camera input while hazards continue. Esc pauses simulation. The first Esc in the book closes it. A held key cannot recast on close. E skips a cutscene without opening the wheel. A/D and both clicks must have only one owner at a Terra crossing.
- Test quarter speed with a moving projectile and an AI timer. At 60 Hz over four seconds of wall time, normal play should advance 240 steps and slow play about 60, with responsive UI. Avoid shrinking physics steps. Keep input edges until consumed. Clear stale edges on focus loss. Restore the previous rate after pause.
- The separate environmental clock in `crates/engine-core/src/simulation_session/environment_clock.rs` can stay at zero through both rates. It is not a combat slow-motion control.

### C · Expose a reusable gameplay hit query

**Priority 0 · Physics and gameplay API.** Reuse `crates/engine-core/src/picking.rs` for screen rays, `crates/engine-core/src/collision.rs` for solid obstruction and `crates/engine-core/src/collision/projectile.rs` for contact behavior. A point-to-point visibility boolean, editor picking and a consumed projectile hit each cover part of the need.

Expose the nearest valid hit with stable identity, distance, position and normal, plus max range, mask and self exclusion. Test a seal behind a wall, a bucket beside its painting, an overhead click after resizing, a beam intercepted by the pillar and a reflected bolt. A centered shot must remain stable during bob and camera shake. A missing or stale target must spend no puzzle resource.

### D · Add safe movement changes and camera feedback

**Priority 0 · Character and camera.** Extend or demonstrate validated speed changes and a foot-anchored stance with a headroom check. Test C under a beam, stand blocked until clear, sprint into a wall and a one-frame Shift change on a crystal. Verify that two hands can react independently using child transforms and clearance queries. Try the existing held group before introducing a new view model system. Keep aim stable, support reduced motion and preserve collision on the forward runner slide. Game owns the no-cast-while-sprinting rule, animations and speed values.

### E · Expose entrance saves and atomic restore

**Priority 1 · Runtime and storage, after A.** Give the host a project-defined, versioned payload with validated load, atomic replacement, failure recovery and an isolated test save. Reuse `GameSession::prepare_restored_game`. Distinguish restart current entrance, local puzzle reset, new game and Continue. Do not call the Player's startup restart for a death at the lake.

Test a spent potion, an animal killed then revived, an interrupted map transition, an invalid save, cavern retry and a failed mirror jump. Check that items do not duplicate, revivals commit immediately, and death never replays a cutscene. The game owns save contents. Scope 1.0 locks animal outcomes at reunion and saves the chosen color at the painting.

### F · Bind game data and actions to accessible screens

**Priority 1 · UI, after A/B.** Expose typed values and commands in UI documents, a non-pausing focused screen and keyboard traversal. Prove HP and mana change independently, a spell wedge can be selected, a journal page changes without casting, and a map button requests travel. Prototype the circular cover with two authored images or material parameters before requesting a new radial widget.

Demonstrate menu Continue state, saved volume and brightness, keyboard slider increments, name, role, value, disabled state and screen-reader focus. Check native accessibility directly in the Player. ARIA applies to web controls only. Verify the book sigil remains readable in all four cameras.

### G · Apply restoration before presenting a map

**Priority 1 · Runtime and rendering, after A/E.** First test authored receiver lists, existing material actions and lights on map load. The native action writer has a 4,096-action tick budget. Measure a representative scene. If the first frame flashes or casts exceed budget, provide a validated pre-presentation initialization step or grouped parameter application. Keep original material assets untouched on Stop.

Test two shared-material meshes, an exempt gold bucket, a frozen ambient clip and an active enemy. Reopen a scene with a different environment profile, retry and teleport. Verify the same state on frame one. A failed batch must not leave half the bridge raised.

### H · Prove the reflected bell before building a new mirror renderer

**Priority 2 · Rendering and game team, after C.** Put a bell in reflected space only and an opaque pillar between two beam anchors. Test the existing planar pass and a submerged proxy or authored reflected image. If those cannot hide the direct-view bell convincingly, request per-pass visibility. Use the second animated magician for the upright final mirror. Recursion and arbitrary mirror planes are unnecessary for that design.

### I · Test audio import and control of loops

**Priority 2 · Audio and tools, alongside A.** Use canonical WAV conversions for the first village. Prove a held spell starts once, stops on cancellation, and never leaks into the next scene. Test environmental loops going from silence to motion with active gameplay sounds uninterrupted. If event one-shots and scene-entry playback fall short, expose keyed start, stop and fades. Only expand sample-rate support or add streaming if the mix test warrants it. Preserve source masters outside the runtime build.

### J · Verify the four cameras and export on target hardware

**Priority 2 · QA and game team.** Run the village, moving crystal drop, overhead sign, reflection crossing and curved paired run. Check camera handoff, clipping, controls and the simultaneous reach at normal and quarter speed. Measure frame pacing and memory after repeated travel on the [proposed 720p target](performance.md). Confirm the Vulkan driver on that machine. The audit's GPU checks are not a device specification.

## First integration milestone

Build one courtyard and a second test room with placeholder geometry. Touch the canvas, sample yellow, paint one seal, bypass or defeat the deer, restore color, travel and reload. Verify a death before clearing and a return after clearing. Keep one moving creature beside one frozen bird. Prove matching behavior in Play and an exported Player. This exercises the integration risks before eight finished maps depend on them.

**Keep in the game.** Spell costs, paint matching, the tree glyph, sliding-window solution, rod graph, crystal rules, bell order, two-fire queue, enemies, lane choreography, life flags, post-game choices and ending logic. Defer new render backends, generic AI frameworks, shader languages and content streaming until a real fixture demands them.

## Checks performed

| Local evidence | Result |
| --- | --- |
| Engine Core library and 21 focused integration targets | 252 + 163 passed. Includes scene flow, progress, input, controllers, cameras, projectiles, animation, navigation, particles, timelines and shader graphs. |
| Compiler packages, including opt-in UI and Rust/Wasm script coverage | 21 passed. Includes audio, material graphs, projectile hits, animated characters and event dependencies. |
| Bridge, headless replay and runtime | 26 + 12 + 249 passed. Runtime includes two opt-in Vulkan checks. |
| Renderer library and lighting | 117 passed, including 11 opt-in Vulkan checks covering effects, saturation, reflections, PBR, shadows and post-processing. |
| Total | **840 passed** in the selected runs. Excludes skipped tests. Not a full workspace run. |
| Current game | Offline compiler staging succeeded. Source and staged Main matched hash `bbe89b2b398d2a0f`. Staged Credits loaded with zero entities. Each received 120 tick calls and advanced zero fixed steps because the scenes were idle. |
| Negative test | An isolated copy with only gameplay_module set to `shader_magician` was rejected as unsupported by both stock tools. No change to the live manifest. |

The engine was built with Cargo offline and locked. No installed Editor, windowed Player, actual level playthrough, audio audition, screen reader or laptop performance test was completed in this audit. No engine implementation or installed binaries were changed.
