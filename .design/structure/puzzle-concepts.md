# Computer science in the puzzles

[Design index](../README.md) · [World and progression](world.md)

Give each region one idea the player can discover by casting a spell and watching what changes. Keep algorithm names and calculations in the design notes. Let the world show the rule without putting a programming lesson on the HUD.

## Established puzzles

| Region and shader | Concept | What the player discovers |
| --- | --- | --- |
| [Colorless Valley](areas/01-colorless-valley.md) · Chroma | Key–value mapping | Each seal shape is a key. The matching detail on the statue gives its color. The player can look up the crown, cloak and flower in any order. |
| [Forgotten Forest](areas/02-forgotten-forest.md) · Textura | Graph traversal and exact matching | At each fork, a carving points along one path through the maze. At the ancient tree, only one carving matches the full mark in the book. |
| [Hollow Mountains](areas/03-hollow-mountains.md) · Terra | Fixed-width sliding window and range updates | A cast moves three adjacent pillars together. Shift the window by one and reverse the cast. The two overlapping pillars return to their original heights. |
| [Sunless Kingdom · Chapel of Light](areas/04-sunless-kingdom.md) · Lumina | Unweighted shortest path | Each hop spends the same amount of light. The route with the fewest hops leaves the most light to ignite the door seal. |
| [Crystal Caverns](areas/05-crystal-caverns.md) · Velora | Finite-state machine | Walking and magical sprinting swap which crystal is solid. The same rule governs walls, bridges and the landing after a fall. |
| [Mirror Lake](areas/06-mirror-lake.md) · Specula | Vector reflection and raycasting | Angling the mirror steers moonlight. The beam stops at the first obstruction, so reaching the second bell requires moving past the pillar. |
| [Eternal City](areas/07-eternal-city.md) · Ignis | Dependencies and a first-in, first-out queue | A workshop checks its sources before the oldest fire goes out. With room for two fires, order determines which source survives. |
| [Heart of Creation](areas/08-heart-of-creation.md) · Aeternum | Ordering and synchronization | The two runners can take different actions on the same beat. At a barrier, one must clear the path before the other magician's spell arrives. The final action requires both magicians together. |

In the mountains, raising A–B–C and lowering B–C–D leaves A one level higher and D one level lower. The player can predict that result by watching B and C return to their starting positions.
