# Game progress

[Implementation](../README.md) · [Engine dependencies](dependencies.md) · [Decisions](decisions.md) · [Known issues](known-issues.md) · [Acceptance briefs](../engine/README.md)

**Scope frozen · 2026-12-17.** [Version 1.0](../../.design/scope-freeze.md) and [D09](decisions.md#d09) govern all milestones. Scope approval leaves implementation status unchanged.

**Initial review · 2026-12-17.** Start with the [two-room test](../engine/a-gameplay-integration.md). The first playable review is the village in M2. The [audit](../../.design/structure/engine-audit.md) tested engine capabilities. No game milestone has acceptance evidence yet.

**Local asset intake · 2026-12-17.** Five Hivemind packs are available locally. See the [M0 record](M0.md#work-log) for conversion results, rights checks and the Editor test still due.

**Encounter pass · 2026-12-23.** Local seven-map build Encounter-Campaign from ee8c37a plus working changes, 645 assets and 14 LOD chains. Full simulation replay reached the City ending with all animals alive. The standalone Valley and City replays were inspected separately. See [M2](M2.md), [M4](M4.md), [M5](M5.md) and the [encounter review](../../.design/structure/encounter-revision.md). The Heart remains a Blender preview. No release or milestone sign-off.

**Null material · 2026-12-23.** Local Null-Bismuth build on ee8c37a plus the existing game work, 647 assets and 14 LOD chains. See [M2](M2.md) for the deer replay and material controls and [M4](M4.md) for the horse and goat. No published release.

### 2026-12-23 · Fitted Null crystals

Null-Mantle fits crystals to the animated deer, horse and goat with outer purple mist. The packaged deer replay completed 2,172 ticks. See M2 and M4.

### 2026-12-23 · Null animal skins and particles

The game-only Null-Drift build uses the approved floating fragments on the deer, horse, goat and bull. See [M2](M2.md), [M4](M4.md) and [M5](M5.md). Gameplay sources now live under [gameplay](../../gameplay) by chapter or subject. Run `python -B tools/sync_gameplay.py --write` after editing. Exports check the editor copies and refuse to package stale scripts.

### 2026-12-23 · Immersion and chapter replay checks

The local Immersion package covers the seven playable chapters. The standalone player adds reactive movement, magic, light, weather and illustrated spell memories. See [M2](M2.md), [M3](M3.md), [M4](M4.md) and [M5](M5.md). A fresh campaign replay reached the Eternal City ending with all three animals alive. Sound and the finale remain separate.

### 2026-12-23 · Spellpower presentation pass

The local Spellpower build adds crystal and shaft auras, stronger release feedback and impact effects. See [M3](M3.md). The new save profile has its own seven chapter recordings. No balance, sound or save schema changes.

### 2026-12-23 · Ward and Bloom

Local Ward and Bloom build with Textura and Lumina feedback. See [M3](M3.md). The QA checkpoint used to record the spells stays outside the playable build.

### 2026-12-24 · Heart of Creation and epilogue

The local eight-region campaign and separate Heart start are in `build/Heart-of-Creation`. Each uses a fresh profile. See [the encounter and painting](M6.md#work-log) and [post-game verification](M7.md#work-log).

### 2026-12-24 - Windows 0.2.0

See [M8](M8.md#work-log) for the distribution build, hash and test limits.

### 2026-12-27 · First Light

[Eight-map rework plan](../world-rework.md) · [Build, validation and limits](M4.md#2026-12-27--first-light). All eight standalone puzzle routes passed in the local game. The proposed encounter redesigns remain open.

### 2026-12-27 · Reciprocity

The local campaign in `build/Reciprocity` includes the [Lake offering and City bellows](M5.md#2026-12-27-reciprocity) and [48-second duet](M6.md#2026-12-27-reciprocity). The earlier First Light recording remains available for comparison.

### 2026-12-27 · Brushwork

Local review build `build/Brushwork/The Shader Magician/game.exe` starts a fresh profile. [Valley](M2.md#2026-12-27-brushwork), [Forest through Chapel](M4.md#2026-12-27-brushwork) and [Caverns](M5.md#2026-12-27-brushwork) now share one campaign with the existing three later chapters. The comparison and player cuts are under `build/Brushwork-Review`. The published version is unchanged.

### 2026-12-27 · Wildwood

Local eight-map build `build/Wildwood/The Shader Magician/game.exe`, fresh profile. Watch `build/Wildwood-Review/Two-Notes.mp4`. [Animal behavior and verification](M3.md#2026-12-27-wildwood) · [Forest encounter](M4.md#2026-12-27-wildwood) · [Echo counterplay](M5.md#2026-12-27-wildwood) · [Stair crash and ending checks](M6.md#2026-12-27-wildwood). For review. No changes to release or milestone acceptance.

### 2026-12-28 · Mirrorfall

[Mirror Lake recording and checks](M5.md#2026-12-28-mirrorfall) cover the extra step, the twin handoff and replay through the restored lake. The fresh campaign is local to this machine.

### 2026-12-28 · Palimpsest

The [City Afterimages](M5.md#2026-12-28-palimpsest) and the [Fragments and Original](M6.md#2026-12-28-palimpsest) now share the magician's animation rig. The local eight-chapter build is `build/Palimpsest/The Shader Magician/game.exe`. See `build/Palimpsest-Review/Three-Encounters.mp4` and `build/Palimpsest-Review/Heart-of-Creation.mp4`.

## Milestone board

This table owns the current status and assignee for each game milestone. Open the ID for its handoff, or the title for the full acceptance checklist. Suggested teams in the briefs are available roles. A dash means unassigned.

| ID | Brief | Status | Owner | Needs for acceptance | Player or builder can verify |
| --- | --- | --- | --- | --- | --- |
| [M0](M0.md) | [Project architecture and engine readiness](../engine/m0-foundation.md) | Waiting | — | [A](../engine/a-gameplay-integration.md) | Build and reopen the standalone project with its chosen gameplay path. |
| [M1](M1.md) | [Movement, camera, staff and book](../engine/m1-magician.md) | Waiting | — | [M0](M0.md), [B](../engine/b-input-and-clocks.md), [C](../engine/c-target-queries.md), [D](../engine/d-movement-and-camera.md) | Walk the sanctuary road and control both hands. [ForestWalk movement, low rock traversal, Grimoire, vegetation presets, Valley 1024, shared Null material and game-owned host, Chroma, animated hands, movement and LOD checks](M1.md#work-log). |
| [M2](M2.md) | [Colorless Valley vertical slice](../engine/m2-valley.md) | Waiting | — | [M1](M1.md), [E](../engine/e-entrance-saves.md), [F](../engine/f-ui-and-accessibility.md), [G](../engine/g-restoration.md), [I](../engine/i-audio-lifecycle.md) | Restore the village, travel, return and reload. [Keeper and Chroma replay](M2.md#2026-12-26-the-keeper) and [earlier combat checks](M2.md#work-log). [Chroma transfers and five-map verification](M2.md#2026-12-28-five-wards). [Wayfarer](M2.md#2026-12-29-wayfarer). |
| [M3](M3.md) | [Shared spells, combat and animal restoration](../engine/m3-spells-and-animals.md) | Active | Codex | [M2](M2.md) | Reuse the village systems across spells, animals and saves. [Shared Nullborn AI and sensor verification](M3.md#work-log). [Movement and combat](M3.md#2026-12-27-movement-and-combat) passed eight local standalone replays. [Spell mastery](M3.md#2026-12-27-spell-mastery) verified all nine pairings in the City and the first-person combinations locally. [Animal behavior and playtest findings](M3.md#2026-12-28-instinct). [Wayfarer](M3.md#2026-12-29-wayfarer). |
| [M4](M4.md) | [Forest, mountains and chapel](../engine/m4-forest-to-chapel.md) | Active | Codex | [M3](M3.md) | Solve three new regions and return for a lost animal. [Four-region atmosphere, campaign replay and animal revival checks](M4.md#work-log). [Forest detours and bridge view](M4.md#2026-12-28-clear-paths). [Lumina relay and dawn](M4.md#2026-12-28-five-wards). [Mountain assets, travel and outstanding scenery](M4.md#2026-12-28-instinct). [Wayfarer](M4.md#2026-12-29-wayfarer). |
| [M5](M5.md) | [Caverns, lake and city](../engine/m5-caverns-to-city.md) | Active | Codex | [M4](M4.md), [H](../engine/h-reflected-targets.md) | Review [the burning trail](M5.md#2026-12-28-palimpsest) after [the Lake doubles](M5.md#2026-12-28-mirrorfall). [Foundry perimeter](M5.md#work-log) and [Lamplight city review](M5.md#2026-12-26-lamplight) completed locally. [City charge and fire visibility](M5.md#2026-12-28-clear-paths). [Claw warnings and Specula](M5.md#2026-12-28-five-wards). [Separate fracture and claw warnings](M5.md#2026-12-28-counterpoint). [Eight-map interactive review](M5.md#2026-12-28-instinct). [Wayfarer](M5.md#2026-12-29-wayfarer). |
| [M6](M6.md) | [The Heart and both endings](../engine/m6-heart-and-endings.md) | Review | Codex | [M5](M5.md) | [Check recognition of the Original and the three exchanges](M6.md#2026-12-28-palimpsest). [Prism and flame exchanges](M6.md#2026-12-28-five-wards). [One prompt for the first clamp](M6.md#2026-12-28-counterpoint). [Final pages and return to menu](M6.md#2026-12-28-instinct). [Wayfarer](M6.md#2026-12-29-wayfarer). |
| [M7](M7.md) | [Menus, Continue and restored-world travel](../engine/m7-menus-and-postgame.md) | Review | Codex | [M6](M6.md) | [Check the completed menu and revisit flow](M7.md#work-log) on a fresh launch. |
| [M8](M8.md) | [Polish and release candidate](../engine/m8-release.md) | Waiting | — | [M7](M7.md), [J](../engine/j-host-parity.md) | Deliver a verified build and test record. [Hybrid GPU alpha check](M8.md#work-log) awaits laptop confirmation. [Campaign audio](M8.md#2026-12-26-campaign-audio) passed standalone replays. [Enchanted campaign art](M8.md#2026-12-26-enchanted-campaign-art) passed both routes and four chapter replays locally. [Wildlight](M8.md#2026-12-26-wildlight) passed both routes and standalone visual checks in all eight chapters. [Windows v2.5.0](M8.md#2026-12-29-wayfarer) passed extracted package checks. |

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
