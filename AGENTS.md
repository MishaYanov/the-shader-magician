# The Shader Magician

This repository holds a standalone first-person puzzle adventure. Open project.json in the Game Engine Editor. Resolve the startup scene through its ID and asset path in that file.

## Design and gameplay

- Start with [.design/README.md](.design/README.md) and the relevant feature and area briefs. [Next design passes](.design/next-steps.md) tracks open work.
- Keep proposals and tuning values distinct from confirmed decisions. During brainstorming, discuss changes before implementing gameplay.
- Keep the adventure completable without killing Nullborn. Check both routes through affected encounters and preserve animal outcomes on revisits.

## Working with game files

- Keep game rules and assets here. Treat changes to the engine as separate work.
- Inspect the working tree before editing. Preserve live Editor work, recovery data, asset locks and existing asset IDs. Prefer the Editor for scene and catalog changes.
- After gameplay changes, check the affected route in Editor Play. For export changes, also check the standalone Player. Report any checks you could not run.

## Agent workspace

Start here for the game and its automation. The [.agents](.agents) directory contains the shared workflows and checks.

- **Skills** — Choose the relevant [skill](.agents/skills) and read its SKILL.md. See [skill installation](.agents/skills/README.md) for the source and version.
- **Hooks** — [Hook setup](.agents/hooks/README.md) covers Git and Codex. Both use [one validator](.agents/hooks/project_hooks.py). The [Codex registration](.codex/hooks.json) stays at the project root for discovery.
- **Validation** — Run `python -B .agents/hooks/project_hooks.py check` from the project root. Use `staged` instead of `check` to inspect the Git index.
