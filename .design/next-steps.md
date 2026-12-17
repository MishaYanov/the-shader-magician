# Production sequence

[Design index](README.md) · [Frozen scope](scope-freeze.md) · [Milestones](../implementation/engine/README.md) · [Intake](../implementation/assets/README.md)

## Before full production

1. **M0.** Use [A](../implementation/engine/a-gameplay-integration.md) to prove shared state in two rooms. Inventory supplied assets and check the first small batch. Verify the same interaction after staging, export and reload.
2. **M1.** Walk the sanctuary road, test wall clearance, movement, the Grimoire and input ownership. Keep one grayscale magician and separate equipment materials.
3. **M2.** Finish the [village](structure/areas/01-colorless-valley.md) in the independent Player. Test a peaceful route, a casualty, death before clearance, immediate save, travel and return. Show a first-time player the route without coaching. Fix blockers here before producing later levels.

## Early mechanical tests

Use isolated primitives before building later environments. Each result needs a reproducible fixture and a recorded outcome, including limitations.

| Risk | Smallest proof |
| --- | --- |
| Crystal support | Drop through blue onto purple. Open and close Q without losing support. |
| Reflections | Aim at one reflected bell, block it with a pillar and find a clear angle. |
| Overhead controls | Move and aim independently while redirecting one bull charge. |
| Paired runner | Keep two paths synchronized through opposite jumps, slides and an erase action. |
| Environmental time | Hold a bird still while a living actor moves. Restore motion and ambient sound once across travel and reload. |

## After the village

M3 shares spell rules, tests all nine equipped pairs and verifies revival before expansion. M4 builds forest through chapel. M5 builds caverns through city. M6 completes the Heart and both endings. M7 completes menus and peaceful exploration. M8 qualifies the exact package with [J](../implementation/engine/j-host-parity.md). Track ownership and evidence on the [board](../implementation/progress/README.md).

Playtest readability, pacing, performance and accessibility throughout. Record measured values with their build. Preserve existing reference images as layout studies. Follow the current area text when an older caption differs.
