# The Shader Magician · Scope freeze 1.0

**Approved 17 December 2026 · Questions 1–100 and final summary confirmed.** This is the production baseline for a solo developer. Scope approval describes the intended game. The [progress board](../implementation/progress/README.md) records what actually works. This page takes precedence over earlier explorations, art annotations and prototype footage.

[Design library](README.md) · [Implementation](../implementation/README.md) · [Decisions](../implementation/progress/decisions.md) · [Acceptance briefs](../implementation/engine/README.md)

## The promise

Make a short, whimsical Windows puzzle adventure about restoring a handmade world. The first flower has a correct color. The last flower belongs to the player.

One difficulty. Eight small maps in a fixed order, with optional return trips. Target **130 minutes** through the painting, including typical retries, paths and loads. Allow another 30–45 minutes for optional visits and exploration. The peaceful post-game has no time limit. See the [route and timing](structure/world.md).

## Approved journey

| Area | Required discovery | Permanent change |
| --- | --- | --- |
| Valley · 15 min | Sample three pigments and match the statue to the seals. Sneak past or fight the deer. | Chroma restores color and unfolds the gate. |
| Forest · 10 min | Read three marked forks, then compare sketches and confirm the carving. | Textura restores surface detail and reveals a root shortcut. |
| Mountains · 15 min | Raise or lower three neighboring stones together. Level the whole bridge. | Terra adds relief, locks the span and opens the summit. |
| Kingdom · 20 min | Carry six rays uphill on the shortest rod chain. | Lumina restores lighting and opens the chapel. |
| Caverns · 15 min | Alternate crystal support while three pursuers join a side-scrolling chase. | Velora restores translucency. The beasts form a stair, arch and passage. |
| Lake · 20 min | Redirect moonlight to three reflected bells around an obstruction. | Specula restores reflections and a permanent causeway. |
| City · 15 min | Manage two fires in ignition order while evading the bull, grates and Echoes overhead. | Ignis restores emission and powers the tower gate. |
| Heart · 20 min | Climb three lanes in first person. Cooperate with the original on parallel 2.5D tracks. Finish the flower. | Aeternum restores environmental motion and locks animal outcomes. |

## Decisions from the interview

| Round | Frozen behavior | Detail |
| --- | --- | --- |
| 1 · Q1–6 | No population. Give players a chance to stop attacking. Use patterned paint, automatic sketches and immediate saves for restoration and revival. | [World](structure/world.md) |
| 2 · Q7–14 | The magician made the world. Protect puzzle shots, permit airborne casting after sprint release and preserve crystal support while reading. Time ends revival. | [Controls](structure/controls.md) |
| 3 · Q15–21 | Keep the story playful and unexplained. No dog or tragic motivation. Null must erase the right obstruction. Warn before the ascent. Save at reunion. No boss replay. | [Story](structure/story.md) and [endings](structure/finale.md) |
| 4 · Q22–28 | Refill on first arrival. Preserve resources on revisits. Reset puzzles locally, allow peaceful completion and give no unsolicited hints. | [Resources](structure/resources.md) |
| 5 · Q29–37 | Six active spells in two slots and two passives. Secondary uses remain optional. A required action always works at zero mana. | [Spells](structure/spells.md) |
| 6 · Q38–45 | Discover permanent swatches, mix simple pairs, color selected parts temporarily and preserve the chosen final flower. | [Painting](structure/spells.md#painting-the-world) |
| 7 · Q46–53 | Shared animal AI, local territories and readable warnings. Keep a safe path through overlapping threats. Pure Null has no animal outcome. | [Creatures](structure/nullborn.md) |
| 8 · Q54–62 | Keep three forest forks. Make physical transformations permanent. Show all seven earlier shaders in the mirror encounter. | [Puzzle principles](structure/puzzle-concepts.md) |
| 9 · Q63–71 | Hands and floating book carry the HUD. Five ribbons, two resource arcs, clear focus, accessible menus and visual equivalents for warnings. | [Grimoire](structure/spellbook.md) |
| 10 · Q72–80 | Short retries and arrivals, safe discovery spaces, page-turn loads and an illustrated journey page. No collectible checklist. | [Presentation](structure/narrative.md) |
| 11 · Q81–90 | Faceted storybook art. The magician stays gray until reunion. The book, staff and ancient-tree menu evolve with restoration. | [Art](structure/assets.md) |
| 12 · Q91–96 | Three music themes. No voice acting. Silence at reunion, then the sounds of the first moving second. | [Sound](structure/sfx-sources.md#sound-direction) |
| Final · Q97–100 | Finish the village first, prove risky mechanics early, reuse systems and hold the scope. | [Production sequence](next-steps.md) |

## How to spend development time

1. **Essential.** Preserve all eight regions and shaders, their puzzles, world restoration, four camera modes, creature encounters, saves, mirror finale and two endings.
2. **Identity.** Protect the evolving book and menu, painting, animal resurrection before reunion, personalized flower, return of natural sound and final journey page.
3. **Simplify first.** Keep a short mixing table, share animal reactions, limit secondary interactions to selected objects, reuse particles and trim secondary animations. These features remain planned.

Use one magician model and skeleton, a scripted partner, configurable animal AI, reusable corruption and casting, modular construction kits, shared page layouts, in-engine camera shots, one forest menu setting and a shared ending scene driven by saved state.

**Excluded from 1.0** — extra levels, spells or endings, multiplayer, crafting, equipment progression, experience, skill trees, procedural generation, quest systems, complex NPC populations and voice acting. Leave Credits empty and disconnected until content is supplied.

## Change control

Tune distances, timings, damage, costs, geometry and technical methods against the existing acceptance checks. Working values and sample routes are playtest baselines. Proposed implementation details and historical audits do not reopen approved design decisions. Flag changes to player promises, new features or cuts for explicit owner approval. Record approved changes in the decision log and update affected briefs, contracts and checks together. Keep delivery status separate from scope.
