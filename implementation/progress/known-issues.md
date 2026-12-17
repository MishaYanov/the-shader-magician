# Known issues and verification gaps

[Game board](README.md) · [Engine assignments](dependencies.md) · [Audit evidence](../../.design/structure/engine-audit.md) · [Decisions](decisions.md)

Initial observations come from the 2026-12-17 audit at engine `376b97e1` and game `3e237cc`. Recheck on the assigned build. The baseline scene has no game behaviors. Its idle state match does not demonstrate gameplay.

Use a stable ID per issue. Record state, impact, responsible team, affected revision, smallest reproduction, expected result and closure evidence. On resolution, append the date, fix or decision reference and passing checks. Keep the ID for old handoffs.

## I01

**Open · Confirmed limitation for unregistered modules · Runtime and compiler · A → M0.** In a disposable copy, select an unknown module. The stock compiler and headless runner reject it. This is expected validation. A new ID alone cannot load game code. Project scripts remain a candidate. Close when [A](../engine/a-gameplay-integration.md) demonstrates a supported route in all required hosts and records [D02](decisions.md#d02).

## I02

**Open · Retry mismatch · Runtime and storage · E → M2.** The stock Player Restart starts a new run at startup. Using it directly after a death would lose the current entrance. In a two-room fixture change inventory, enter room two, spend a potion and die. Close when retry restores room two and its entry inventory, skips the intro and preserves room one. Verify New Game still starts at the beginning. See [E](../engine/e-entrance-saves.md).

## I03

**Open · Timing risk · Input and simulation · B → M1.** The environment clock controls scenery. Changing it alone cannot implement slow gameplay. Run the same moving threat with a closed book, an open journal, the wheel and pause. Verify normal, normal, quarter and zero gameplay rates respectively while the environment stays frozen. Close with [B](../engine/b-input-and-clocks.md) traces including release and lost focus.

## I04

**Open · Reproducibility risk · Integration team · A–J.** The audited engine checkout was 17 commits ahead of its local remote-tracking reference at inspection. Remote availability was unverified. Compare the exact checkout or package identity used by each builder with the [audit baseline](../../.design/structure/engine-audit.md#evidence-boundary). Close when builders can reproduce one recorded revision and any differences have been checked. A branch name alone cannot identify the tested build.
