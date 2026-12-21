# Decision log

[Game board](README.md) · [Architecture](../architecture.md) · [Data contracts](../data-contracts.md) · [Known issues](known-issues.md)

Recorded 2026-12-17. Confirmed entries summarize the game design. Proposed entries guide implementation experiments. Open entries need evidence or a design choice. When changing an entry, append a dated resolution with its ID, rationale, affected interfaces and checks to repeat. Link the replacement if a later decision supersedes it.

## D01

**Confirmed · The game owns the rules.** Keep this project standalone. The engine provides reusable behavior. The game selects the paint, decides which creature can die and owns progression. This lets an [engine fixture](../engine/a-gameplay-integration.md) use a minimal rule while M2 tests the real village. The module boundaries in the [architecture](../architecture.md) are proposed.

## D02

**Open · Execution route · A and M0.** Try project scripts first. Prove the bucket, seal, label, round trip and clean export on a shared build. If an operation is missing, compare extending the public API with linking a game crate. Record distribution cost, supported hosts, build recipe and state traces before choosing. See [I01](known-issues.md#i01).

## D03

**Confirmed · One entrance per level.** The player can experiment without losing a committed region. Local failure resets a puzzle. Death or Reset Level restores the visit's entrance and skips the intro. Preserve the [Velora exception](../../.design/structure/world.md#saves-and-checkpoints). Test the difference at the garden and during the chase in M2 and M5.

## D04

**Confirmed · Ability and restoration are separate.** Getting the page enables an ability. Regional success restores the world feature. Each newly opened area improves mana recovery once. Lumina adds one health recovery tier. The [first-arrival calculation and rates](../../.design/structure/resources.md) are proposed. Check duplicate visits and retries in M2–M4.

## D05

**Confirmed · Animal outcomes.** A mortal animal can live, die or be revived. Store two life states and derive appearance from the region. Pure Null creatures do not affect the ending. The [encounter plan](../../.design/structure/encounters.md) identifies the deer, horse and goat as the three animals that count. Test sparing, killing and reviving the same animal before reunion in M3 and M6.

## D06

**Confirmed 2026-12-17 · Saves and post-game · E, M6 and M7.** Save each arrival, clearance and revival immediately. A new swatch persists independently. A detour keeps campaign Continue at the furthest entrance. Lock animal outcomes at reunion and resume at the safe canvas until the chosen color is saved. Then start at the sanctuary and remember the latest peaceful visit. No boss replay or revival after reunion.

This supersedes deferred revival saves and the proposed repeatable ending. A player can leave immediately after saving an animal. The return of time has lasting consequences. Test closing the process before and after each change against the [reset and travel table](../data-contracts.md#reset-and-travel-rules).

## D07

**Proposed · Same-step conflicts · M2.** A fatal hit on the departure tick wins over travel. This prevents accidental progress through death. Replay a hit before, during and after the trigger. Expect exactly one retry or arrival, a coherent inventory and no duplicate write. Confirm the rule before reusing it in later regions.

## D08

**Confirmed 2026-12-17 · Potions · M3 and M5.** [Placement](../../.design/structure/resources.md#potion-placement) depends on killable threats. The city has stationary Echoes and eligible slots. The caverns have none. Carried potions use the normal shortcuts when gameplay owns them. Compare empty and full bags and keep every required action available without items.

## D09

**Confirmed 2026-12-17 · Scope freeze 1.0.** The owner approved all 100 interview decisions and the final summary. See the [round index and change policy](../../.design/scope-freeze.md). The target is a 130-minute journey through eight regions for one developer. Finish the village in the independent Player and prove the [five risky mechanics](../../.design/next-steps.md#early-mechanical-tests) before full production. Check the [board](README.md) for actual progress. D02 and D07 remain technical work.

## D10

**Confirmed 2026-12-17 · Painting and presentation.** Protect puzzle casts and permit temporary painting on selected surfaces. Give the player the last color choice. Use the [phase records](../data-contracts.md#campaign-phases) to retain the exact flower on the canvas, final page, sanctuary and menu. Compare both endings, including a mixed pigment. Check the grayscale player beside changing equipment, the original's seven shaders and the first natural sounds at the tree. These details connect the opening puzzle to the reunion without dialogue.


## D11

**Confirmed 2026-12-20 / Valley deer territory and restoration / M2 and M3.** The owner requested a visibly larger hostile patrol and for the living deer to leave the village after restoration. Use the existing northern flower-bed apron and the open gate to send the restored animal along the woodland road. The garden no longer serves as its resting location. Preserve the actual death site and the existing revival/life outcome. On cleared arrivals, reconstruct a living deer at the woodland destination from the persistent clearance and life flags. See the [revised area](../../.design/structure/areas/01-colorless-valley.md#deer-in-the-garden) and [verification](M3.md#work-log).
