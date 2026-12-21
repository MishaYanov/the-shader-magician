# Game progress

[Implementation](../README.md) · [Engine dependencies](dependencies.md) · [Decisions](decisions.md) · [Known issues](known-issues.md) · [Acceptance briefs](../engine/README.md)

**Scope frozen · 2026-12-17.** [Version 1.0](../../.design/scope-freeze.md) and [D09](decisions.md#d09) govern all milestones. Scope approval leaves implementation status unchanged.

**Initial review · 2026-12-17.** Start with the [two-room test](../engine/a-gameplay-integration.md). The first playable review is the village in M2. The [audit](../../.design/structure/engine-audit.md) tested engine capabilities. No game milestone has acceptance evidence yet.

**Local asset intake · 2026-12-17.** Five Hivemind packs are available locally. See the [M0 record](M0.md#work-log) for conversion results, rights checks and the Editor test still due.

## Milestone board

This table owns the current status and assignee for each game milestone. Open the ID for its handoff, or the title for the full acceptance checklist. Suggested teams in the briefs are available roles. A dash means unassigned.

| ID | Brief | Status | Owner | Needs for acceptance | Player or builder can verify |
| --- | --- | --- | --- | --- | --- |
| [M0](M0.md) | [Project architecture and engine readiness](../engine/m0-foundation.md) | Waiting | — | [A](../engine/a-gameplay-integration.md) | Build and reopen the standalone project with its chosen gameplay path. |
| [M1](M1.md) | [Movement, camera, staff and book](../engine/m1-magician.md) | Waiting | — | [M0](M0.md), [B](../engine/b-input-and-clocks.md), [C](../engine/c-target-queries.md), [D](../engine/d-movement-and-camera.md) | Walk the sanctuary road and control both hands. [ForestWalk movement, low rock traversal, Grimoire, vegetation presets, Valley 1024, shared Null material and game-owned host, Chroma, animated hands, movement and LOD checks](M1.md#work-log). |
| [M2](M2.md) | [Colorless Valley vertical slice](../engine/m2-valley.md) | Waiting | — | [M1](M1.md), [E](../engine/e-entrance-saves.md), [F](../engine/f-ui-and-accessibility.md), [G](../engine/g-restoration.md), [I](../engine/i-audio-lifecycle.md) | Restore the village, travel, return and reload. [Slow-frame combat check, compact trail and deer retaliation](M2.md#work-log). |
| [M3](M3.md) | [Shared spells, combat and animal restoration](../engine/m3-spells-and-animals.md) | Active | Codex | [M2](M2.md) | Reuse the village systems across spells, animals and saves. [Shared Nullborn AI and sensor verification](M3.md#work-log). |
| [M4](M4.md) | [Forest, mountains and chapel](../engine/m4-forest-to-chapel.md) | Active | Codex | [M3](M3.md) | Solve three new regions and return for a lost animal. [Terra sprint recovery, early selection and all 24 bridge orders, Missing Branch playtests, Split Crown clearance and Chapel ground studies](M4.md#work-log). |
| [M5](M5.md) | [Caverns, lake and city](../engine/m5-caverns-to-city.md) | Waiting | — | [M4](M4.md), [H](../engine/h-reflected-targets.md) | Finish three different camera and encounter sequences. |
| [M6](M6.md) | [The Heart and both endings](../engine/m6-heart-and-endings.md) | Waiting | — | [M5](M5.md) | Complete the run and earn each ending. |
| [M7](M7.md) | [Menus, Continue and restored-world travel](../engine/m7-menus-and-postgame.md) | Waiting | — | [M6](M6.md) | Resume after completion and visit a moving world. [Title and Valley HUD](M7.md#work-log). |
| [M8](M8.md) | [Polish and release candidate](../engine/m8-release.md) | Waiting | — | [M7](M7.md), [J](../engine/j-host-parity.md) | Deliver a verified build and test record. |

## How to move work forward

1. **Claim.** Follow [agent coordination](../agent-coordination.md#claim-or-resume) when taking ownership or splitting work. Read the brief and the latest handoff. Check dependencies and existing changes, agree on file ownership and put your name on the row when work begins. A small fixture may start while a dependency is pending.
2. **Build and check.** Keep implementation and tests together. Record the actual engine build, game revision including local changes, asset revisions used and the hosts exercised. Link the evidence to the checks in the brief. Use the [verification guide](../verification.md#report-the-result) to record results, skips and failures.
3. **Hand off.** Append an entry to the milestone page or the relevant engine record. Update the row in the same change. Link a decision if a contract changed and an issue if progress depends on someone else.
4. **Accept.** Check every prerequisite and acceptance item against the recorded build. Record who verified the result and when. Review downstream rows and mark eligible waiting work Ready. If a regression invalidates evidence, reopen the affected row and identify which downstream checks require another run.

| Status | Meaning |
| --- | --- |
| Waiting | A prerequisite is pending and nobody is working on the item yet. |
| Ready | All prerequisites are accepted or none are required. Work can start. |
| Active | A named owner is working. List any pending prerequisites in the handoff. |
| Blocked | Progress has stopped. Link the issue, next action and person or team needed. |
| Review | Implementation and evidence are available for verification. |
| Accepted | Prerequisites and all brief checks passed on the recorded revisions. |

## Handoff entry

Copy this block under the relevant record. Keep the latest entry first. Preserve earlier evidence when reopening work. The board holds current status. The entry explains the change.

```md
### YYYY-MM-DD · contributor · change or verification
- Scope and changed paths —
- Revisions and delivery — game, engine, assets, local or shared reference
- Reproduce — host, commands, starting state, actions
- Results — expected and observed, evidence location, failed or skipped checks
- Dependencies, decisions and issues — linked IDs
- Next action — one reproducible step and owner
```

Keep logs, builds, personal saves and source assets outside these notes. Share sanitized evidence or a reproducible command. A local result and a published build have different delivery states.
