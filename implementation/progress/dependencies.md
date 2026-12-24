# Engine dependencies

[Game board and status rules](README.md) · [Requirements](../engine/engine-requirements.md) · [Audit](../../.design/structure/engine-audit.md) · [Issues](known-issues.md)

The [scope freeze](../../.design/scope-freeze.md) defines the expected game behavior. Track capability evidence separately.

**2026-12-17.** A is underway. B, C and I can start independently. Engine builders may demonstrate an existing capability to satisfy a brief. Use one recorded engine revision across hosts. Confirm access to the audited build before comparing results.

This table owns engine assignment status. The brief names a suggested team. A dash in Owner means nobody has claimed the work. The final column lists direct consumers only.

| ID | Brief | Status | Owner | Needs for acceptance | Direct consumers |
| --- | --- | --- | --- | --- | --- |
| [A](#a) | [Project-owned gameplay](../engine/a-gameplay-integration.md) | Active | Game Engine · Agent A | None | [E](../engine/e-entrance-saves.md), [F](../engine/f-ui-and-accessibility.md), [G](../engine/g-restoration.md), [M0](M0.md) |
| [B](#b) | [Input routing and clocks](../engine/b-input-and-clocks.md) | Ready | — | None | [F](../engine/f-ui-and-accessibility.md), [M1](M1.md) |
| [C](#c) | [Gameplay targeting](../engine/c-target-queries.md) | Ready | — | None | [D](../engine/d-movement-and-camera.md), [H](../engine/h-reflected-targets.md), [M1](M1.md) |
| [D](#d) | [Movement and first-person presentation](../engine/d-movement-and-camera.md) | Waiting | — | [C](../engine/c-target-queries.md) | [M1](M1.md) |
| [E](#e) | [Entrance saves and restore](../engine/e-entrance-saves.md) | Waiting | — | [A](../engine/a-gameplay-integration.md) | [G](../engine/g-restoration.md), [M2](M2.md) |
| [F](#f) | [Live UI and accessible controls](../engine/f-ui-and-accessibility.md) | Waiting | — | [A](../engine/a-gameplay-integration.md), [B](../engine/b-input-and-clocks.md) | [M2](M2.md) |
| [G](#g) | [World restoration on arrival](../engine/g-restoration.md) | Waiting | — | [A](../engine/a-gameplay-integration.md), [E](../engine/e-entrance-saves.md) | [M2](M2.md) |
| [H](#h) | [Reflected targets](../engine/h-reflected-targets.md) | Active | Codex | [C](../engine/c-target-queries.md) | [M5](M5.md) |
| [I](#i) | [Audio import and voice lifetime](../engine/i-audio-lifecycle.md) | Ready | — | None | [M2](M2.md) |
| [J](#j) | [Host parity and performance](../engine/j-host-parity.md) | Waiting | — | [M7](M7.md) | [M8](M8.md) |

## Builder records

Use the [assignment template](../agent-coordination.md#assignment-template) when splitting a builder task. Append a [handoff entry](README.md#handoff-entry) under the letter. Include engine revision, delivery reference, smallest reproducible fixture and a result per required host. The prompts below identify the first observable result. They do not certify a pass.

### A

**Runtime and compiler** · A rule survives a round trip between scenes. [Acceptance checks](../engine/a-gameplay-integration.md#acceptance-checks)

#### 2026-12-17 · Assigned to Game Engine · Agent A

The local Game Engine thread **Shader Magician · A · Project-owned gameplay** received the complete [assignment](../engine/a-gameplay-integration.md). Use a disposable two-room fixture with primitive geometry while the art packs are pending. The starting engine revision is `376b97e1`. Keep live game files unchanged.

Next, the engine owner will report the supported integration route, repeatable build commands and state traces for Editor Play, headless and the exported Player. [D02](decisions.md#d02) remains open and [M0](M0.md) awaits acceptance evidence.

### B

**Input and simulation** · Book, wheel, pause and skip each own the right inputs and time. [Acceptance checks](../engine/b-input-and-clocks.md#acceptance-checks)

### C

**Physics and gameplay API** · The closest visible hit is reliable in every projection. [Acceptance checks](../engine/c-target-queries.md#acceptance-checks)

### D

**Controller and camera** · A crouching player fits under a beam and the staff clears a wall. [Acceptance checks](../engine/d-movement-and-camera.md#acceptance-checks)

#### 2026-12-20 · Gameplay-authored animal heading

The game-wide Game SDK provides local position and collision sensor events but no local rotation command. A generic validated rotation command for project-owned movable entities would allow the same authored animal heading in Editor Play and the native game host. Minimal fixture: an entity with child sphere sensors patrols, turns smoothly toward a target, commits a charge, and returns without breaking sensor hierarchy or resetting overlap state. The game currently uses the public native scene transform API for its rendered heading. Sphere perception and AI itself use the existing simulation SDK. See [M3](M3.md#work-log).


### E

**Runtime and storage** · Reload and death select the correct entrance and inventory. [Acceptance checks](../engine/e-entrance-saves.md#acceptance-checks)

### F

**UI and host integration** · The book accepts input while threats keep moving. [Acceptance checks](../engine/f-ui-and-accessibility.md#acceptance-checks)

### G

**Runtime and rendering** · A restored map is correct on the first visible frame. [Acceptance checks](../engine/g-restoration.md#acceptance-checks)

#### 2026-12-20 · Textura material channel parity

The renderer exposes per-instance texture contribution and normal strength. The game-wide WASM Game SDK exposes tint and visibility, but no command for these material channels. For Editor Play parity, a reusable project-authored material-channel hook should support conditional temporary reveal and permanent restoration from committed game state. A minimal fixture is a textured tree with normal detail: start with both channels zero, hold a game action to reveal, release to conceal, complete a puzzle to restore, then reload. Check all shared LOD variants and retained base colors. The game currently implements the native presentation with public instance controls in native/src/scene_rendering/forest_surface.rs and records its evidence in [M4](M4.md#work-log). The engine remains a separate assignment.

### H

#### 2026-12-22 · Local Mirror Lake evidence

The stock planar material at Y=0 plus independent render-pass visibility supports reflection-only geometry. No new renderer API needed. The native player culls the primary view and the mirrored view separately. Scene virtual targets in metres are (10, -1.51, 1.2), (25, -1.51, -13) and (1, -1.51, 1.6). Aiming at the second from (12, -7) in XZ fails while (13, -12) succeeds. In the packaged Vulkan trace, frame 216 shows one reflected bell. With the same material parameter set to zero in a disposable test copy the bell disappears. Standalone RTX 4070 at 1600×900, final GPU frame sample 8.83 ms with reflection and 3.30 ms without. Before separate culling that sample took 16.08 ms. These are single samples at the exit, not averages. Saved renders and replay with the local Quickstart. Additional window shapes and a visually inspected peaceful revisit remain open. [Integration evidence](M5.md#work-log).

**Rendering and gameplay** · The lake bell appears only in reflection and respects occlusion. [Acceptance checks](../engine/h-reflected-targets.md#acceptance-checks)

### I

**Audio and tools** · Held sounds stop correctly and ambience follows world state. [Acceptance checks](../engine/i-audio-lifecycle.md#acceptance-checks)

#### 2026-12-19 · Game movement audio API gap

The native game host can submit public CommittedAudioOnset values to the scene audio mixer. The game-wide WASM Game SDK offers no matching audio-onset command. A minimal case is the existing motor contact in assets/gameplay/movement_audio.rs, which records a surface only after accepted movement. To support Editor Play parity, expose an optional project-owned, validated audio cue trigger using the existing scene Audio Source and voice lifecycle. Test the same source in Editor Play and Player, including removal on scene transition. The game's current native adapter is evidenced in [M2](M2.md#work-log). No engine work was performed for this game integration.

### J

**QA and release engineering** · The same game works in Play and a clean standalone export. [Acceptance checks](../engine/j-host-parity.md#acceptance-checks)
