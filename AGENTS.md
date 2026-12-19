# The Shader Magician

This repository holds a standalone first-person puzzle adventure. Open project.json in the Game Engine Editor. Resolve the startup scene through its ID and asset path in that file.

## Hard boundary for every game task

- Work only in The Shader Magician repository. Apply this to every prompt and every delegated task, even when the session starts in the engine workspace. Resolve this repository root before editing.
- Never edit, patch, stage, commit or publish changes in the engine repository, installed Editor, bundled Player or engine release folders. Never put game features, assets, identifiers, dependencies, tests or handoffs there. Keep build output, caches, temporary files and verification in game-owned paths.
- Use the Editor, its supported asset formats, game scripts and public engine APIs as a consumer. If support is missing, record a minimal requirement in this game's implementation folder for the engine team. Do not work around it by modifying the engine or injecting patches into an engine build.
- Check the game diff and verify the engine remains unchanged before handing off. Preserve existing engine work and live Editor drafts.

## Design and gameplay

- Read the [scope freeze](.design/scope-freeze.md), [design index](.design/README.md) and relevant area briefs. The approved 1.0 baseline governs production. Keep tuning and implementation choices distinct from changes to scope. Obtain the owner’s approval before adding features, removing promised behavior or changing the ending rules.
- Follow the [production sequence](.design/next-steps.md). Prove high-risk mechanics with small fixtures. Finish the village before full production of the remaining maps. Prefer shared systems and assets. Preserve reference images. During brainstorming, discuss changes before implementing gameplay.
- Keep the adventure completable without killing Nullborn. Check both routes through affected encounters and preserve animal outcomes on revisits.

## Implementation and handoffs

- Start at the [implementation index](implementation/README.md). Read the [milestone board](implementation/progress/README.md), the relevant M0–M8 work log, the linked acceptance brief and the current [engine dependencies](implementation/progress/dependencies.md). For an engine assignment use its A–J record and brief.
- Follow [agent coordination](implementation/agent-coordination.md) when claiming or resuming work, splitting an assignment, changing shared files or transferring ownership. Inspect Git history, staged, unstaged and untracked changes first. Preserve other contributors’ work.
- Check [architecture](implementation/architecture.md), [data contracts](implementation/data-contracts.md), [decisions](implementation/progress/decisions.md) and [known issues](implementation/progress/known-issues.md) for the affected behavior. Keep game-specific rules here. Record missing engine support with a small reproduction for the engine builders.
- Keep game IDs stable. For a contract change, update its producers, consumers, examples, validation and save compatibility plan together. Record the rationale and affected checks. Distinguish proposals from confirmed behavior.
- After a material change or blocker, update the board and append a [handoff](implementation/progress/README.md#handoff-entry) with revisions, work performed, evidence, skipped checks and the next action. Keep status in one place per assignment. Accept only with verified prerequisites and evidence for every brief check. Distinguish local work from shared builds.

## Working with game files

- Keep game rules and assets here. Treat changes to the engine as separate work.
- Inspect the working tree before editing. Preserve live Editor work, recovery data, asset locks and existing asset IDs. Prefer the Editor for scene and catalog changes.
- For incoming assets, follow [asset intake](implementation/assets/README.md). Inventory outside the public checkout, check permissions and map candidate files to roles before importing through the Editor.
- For staging, exporting or checking a package, follow [build and export](implementation/build-and-export.md). Record the exact build and keep disposable outputs outside the game checkout.
- Use [verification and playtesting](implementation/verification.md) to select checks, run discovery sessions and report results. After gameplay changes, check the affected route in Editor Play. For export changes, also check the standalone Player. Report any checks you could not run.

## Agent workspace

Start here for the game and its automation. The [.agents](.agents) directory contains the shared workflows and checks.

- **Skills** — Choose the relevant [skill](.agents/skills) and read its SKILL.md. See [skill installation](.agents/skills/README.md) for the source and version.
- **Hooks** — [Hook setup](.agents/hooks/README.md) covers Git and Codex. Both use [one validator](.agents/hooks/project_hooks.py). The [Codex registration](.codex/hooks.json) stays at the project root for discovery.
- **Validation** — Run `python -B .agents/hooks/project_hooks.py check` from the project root. Use `staged` instead of `check` to inspect the Git index.
- **Documentation checks** — Check local links and heading anchors in changed implementation pages and parse any JSON examples. Compare changed dependencies with the [plan](implementation/engine/README.md). The project hook alone does not verify these pages.
