# Game architecture

[Implementation](README.md) · [Data contracts](data-contracts.md) · [Requirements](engine/engine-requirements.md) · [Decisions](progress/decisions.md)

**Working architecture for M0.** The game owns campaign rules. The engine resolves physical interactions, validates requests and presents the result. Keep the same decisions in Editor Play, deterministic tests and the exported Player. [Assignment A](engine/a-gameplay-integration.md) will determine the executable integration route.

## Layout and identity

| Location | Responsibility |
| --- | --- |
| [project.json](../project.json) | Scene registrations, startup identity and fixed-step configuration. Resolve the startup ID to its asset path at launch. |
| [assets/scenes](../assets/scenes/) | Initial scene documents. Bind puzzle targets, entries and actors by stable identity. Main is the current startup. Credits stays empty and unreachable. |
| [assets](../assets/) and [authoring](../authoring/) | Catalog-backed runtime dependencies and Editor-owned authoring data. Preserve references and generated revisions. |
| [.design](../.design/) | Game intent, proposed tuning and narrative. |
| [implementation](README.md) | Contracts, acceptance briefs, decisions and evidence. These files are outside runtime state. |
| Project gameplay source, location pending A | Keep the rules below together in the standalone project. Use approved project scripts or a project-owned linked crate according to the two-scene result. Record the actual paths and build commands in M0. |
| Host-managed user storage | Separate campaign saves from settings. Isolate Editor tests from the Player profile. Never write progress into a scene, the game checkout or a shipped asset. |

Use stable lowercase names for game-defined keys, for example `valley.garden.deer`. Keep the engine's existing opaque scene and asset IDs. Resolve the mapping at load. Changing a display name, translating a prompt or reordering a scene list must leave saved identities intact.

## Who owns each decision

A module here is a responsibility with a small interface. Several may share one source file. Split them when callers, invariants or tests justify it.

| Module | Accepts and returns | Sole responsibility |
| --- | --- | --- |
| Session | New game, Continue, retry, travel and fixed-step inputs → a committed game state and effects | Serialize changes, enforce transition ordering and reject obsolete work. Other modules propose changes to their own domain. |
| Input | Host input, active view and focus → player intentions | Decide who consumes a press, release or scroll. Keep host key codes out of puzzle logic. |
| Movement | Movement intent and contact sample → stance, motor request and cast eligibility | Normal movement, sprint, hover, crouch and forced runner motion. Engine owns physical clearance. |
| Spells and resources | Equipped slot, target and action → cost, effect and cooldown | Validate learning, resources and interruptions once. Own HP, mana, potions and the paint sample. |
| Region | Valid interaction and puzzle state → local changes, retry or region cleared | Own each area's puzzle, ordered transitions, exits, shortcut flags and pickup placement. |
| Encounters | Senses, combat effects and actor state → movement, attacks and life changes | Own patrols, targeting, damage and animal life transitions. Apply each hit once. |
| Campaign | Entry, clear, committed life changes and reunion → persistent progress and eligible destinations | Own learned abilities, clear flags, ending outcome and eligibility for travel. Derive restoration and recovery tiers. |
| Presentation | Committed state and events → camera, book, material, animation, sound and UI requests | Present state, discard stale effects and release scene-owned resources. No puzzle completion from an animation callback. |
| Save and restore | Validated entrance snapshot ↔ versioned storage | Decode, migrate, validate, replace atomically and report errors. Session decides when saving is allowed. |

**Dependency direction.** Host input and physics observations enter the session. The session invokes game rules using read-only facts and definitions. Rules return proposed changes. The session validates and commits them, then publishes results to presentation and storage. The UI can send an intention such as travel. It cannot write a clear flag. A puzzle requests a height change and receives success or failure without knowing how a collider is implemented.

Keep graph programs, particles, camera rigs and audio voices in the engine. Use the same game rules with recorded observations in a replay and live observations in Play. Avoid a separate version of the game for the test runner.

## Lifetime of a session

1. **Open.** Resolve the manifest, required catalog IDs, scene roles and project logic. Verify all required roles before showing a playable scene. Report the region, role and missing ID on failure. Keep the last usable session available on a failed load.
2. **Start or continue.** Load settings separately. For a new game, confirm replacement before committing it. For Continue, validate the versioned save, choose the correct destination and construct the entrance state. Create a fresh scene generation.
3. **Prepare.** Resolve the player's spawn, active camera, collisions, material receivers, pickups, animals and shortcuts. Apply all earned features and set the environmental clock before the first visible frame. Schedule an arrival shot only for an eligible first visit.
4. **Play.** Run the fixed-step sequence below. Keep a single entrance position for this visit. Refresh its saved facts on clearance and revival. Store discovered swatches separately from attempt rollback. A puzzle reset stays inside the attempt. Death discards the attempt and rebuilds from the entrance. See the [reset table](data-contracts.md#reset-and-travel-rules).
5. **Travel.** Lock additional departure requests. Prepare the destination using a candidate copy of current progress. Validate the candidate and its dependencies before replacing the old session. Commit destination, departure outcomes and resource inventory together. If preparation fails, restore control at the origin. If storage fails, keep the old file, identify the unsaved revision and allow retry.
6. **Stop.** Release input capture, reset rates, cancel channels and outstanding loads, discard projectiles, unsubscribe scene events, stop loops and release runtime handles. Keep shared immutable assets reusable. Editor Stop must return to untouched authored data.

## One simulation step

The manifest starts at 60 Hz. Use ticks for simulation deadlines and real time for UI and scripted input windows where the design specifies it. Draw rate must not change a charge, jump or spell cost.

1. Resolve the active owner and consume each input edge once. If paused, only UI handling advances. The journal consumes input while gameplay continues. The wheel runs gameplay at quarter speed. A scripted slowdown cannot stack with it.
2. Determine the motion mode before support checks. For a Velora drop, the new crystal collision state must apply to the same step as Shift. Query from stable aim, excluding view props and cosmetic camera offsets.
3. Resolve the target and validate the proposed action. Reject stale handles, blocked lines of sight, sprint casts and unavailable targets before resource changes. Resolve hit and cancellation rules before completing a held heal.
4. Validate changes as a group. A failed third Terra height write must leave all three columns and collision unchanged. Proposed tie-breaker for a fatal hit and travel on the same tick is retry before departure. Record the tested policy in [decisions](progress/decisions.md).
5. Commit once and publish events in order. A consumer must tolerate replay or a repeated delivery without granting a second reward. If the scene generation changed, drop queued work from the old scene.

## Worked example · the first seal

| Step | What changes | What stays unchanged |
| --- | --- | --- |
| Press F at the painting | Add Chroma to the attempt and equip it. The crystal shows the attack spell. | Valley remains gray. There is no sampled paint. |
| LMB at the yellow bucket | A valid sample sets the held paint ID. Show a drop in the crystal. | No combat projectile, mana debit or seal change. |
| LMB at the crown seal | A valid paint action transfers the sample and consumes it once. | No region completion until the entire puzzle succeeds. |
| The final seal is correct | Complete the region, reveal the animal outcome and enable color. Save immediately and issue one gate-open event. Keep the magician gray. | The entrance checkpoint remains at the sanctuary. |
| Walk into the forest | Commit the forest entrance and the first-arrival refill. Initialize the forest with color enabled. | No automatic texture recovery before its puzzle. |

Replaying only the presentation of the last seal must never reopen a saved decision. Test a death in the garden, a missed shot, an occluded seal and a failed destination load. The first playable acceptance brief is [M2](engine/m2-valley.md).

## Where the design varies

- **Input and camera.** Side-scrolling movement, overhead aiming and automatic parallel running change the allowed intentions. Reuse one player and one resource model. The staircase retains FPS presentation. The mirror encounter controls Null on the lower path.
- **Puzzles.** Each region supplies its own transition rules. The shared interface accepts a validated operation and returns progress, a local reset or success. Do not force the maze, fire queue and timed run into a single puzzle algorithm.
- **Restoration.** Derive visual state from clearance. Preserve selected clues, working hazards and living actors while environmental time is frozen. Recovery of a spell page and world restoration remain separate.
- **Finale.** Capture animal outcomes at reunion. Persist Aeternum and the locked animal outcome immediately. Until the flower is saved, Continue opens the safe canvas. Store its resolved color and journey duration at completion. Post-game refuses resurrection and replay. See [endings](../.design/structure/finale.md).
- **Build selection.** Test project-owned scripts first. If they cannot express the required changes, document the missing operations and the cost of a linked implementation across all hosts. Do not assume either route is ready.

## Shared presentation and content

Use one rig with separate magician, equipment and environment material groups. The partner follows scripted actions. Null chooses what to erase. Present the same restoration mask on the book, scene and ancient-tree menu. Keep functional lights, puzzle clarity and ambient motion independently controllable. Reuse the same flower value in the final picture, menu, sanctuary and book.

The input owner distinguishes tap, hold, sprint and focus changes before dispatch. Targeting supplies a stable role and hit. Spells decide if a shot samples a swatch, paints a surface, distracts an animal or causes damage. Never promote a free cast to combat in flight. Separate cosmetic part overrides from authored puzzle state. Clear overrides on departure.

## Verification seams

| Check | Observe | Evidence |
| --- | --- | --- |
| Rule replay | Same inputs and world facts produce the same state and costs. | Normalized state before and after each event, including rejected actions |
| Scene integration | IDs, physical hits and restoration values agree through a transition. | Editor Play route, first frame and clean Stop |
| Persistence | Reopen a valid save, interrupt a write and reject an incompatible record. | Previous usable save, exact failure reason and successful retry |
| Delivery | Launch without source assets, visit another scene and reload. | Player build identity, result and deviations from Play |

Separate an engine limitation from a game-rule defect using the smallest failing example. Link the result to the corresponding [engine dependency](progress/dependencies.md) or [game handoff](progress/README.md).
