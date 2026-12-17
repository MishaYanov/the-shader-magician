# World, progression and pacing

[Design index](../README.md) · [Next design passes](../next-steps.md)

## The player loop

Explore a small map. Find its missing shader, learn one use in safety and solve the regional puzzle. Watch the area change, revisit its creatures and follow the newly opened path. Every region grants exactly one shader. Carry recovered shaders into later levels. The puzzle clears the region even if every Nullborn is still alive.

## Working map

The eight levels open in order. Within a level, trails can fork, circle a threat or lead to a shortcut. The road from the ruined sanctuary belongs to the valley. The mirror run belongs to the Heart.

| Level | Recovery | Next destination |
| --- | --- | --- |
| [01 · Colorless Valley](areas/01-colorless-valley.md) | Chroma | Forgotten Forest |
| [02 · Forgotten Forest](areas/02-forgotten-forest.md) | Textura | Hollow Mountains |
| [03 · Hollow Mountains](areas/03-hollow-mountains.md) | Terra | Sunless Kingdom |
| [04 · Sunless Kingdom](areas/04-sunless-kingdom.md) | Lumina | Crystal Caverns |
| [05 · Crystal Caverns](areas/05-crystal-caverns.md) | Velora | Mirror Lake |
| [06 · Mirror Lake](areas/06-mirror-lake.md) | Specula | Eternal City |
| [07 · Eternal City](areas/07-eternal-city.md) | Ignis | Heart of Creation |
| [08 · Heart of Creation](areas/08-heart-of-creation.md) | Aeternum | Ending |

## Travel between levels

**Walk down the path → loading screen → emerge at the far end of the same path.** The arrival is the next level's entrance. Keep the direction of travel clear and give the player a safe first step in the destination's [camera view](controls.md).

For example, beyond the village gate the lane narrows between the trees. After loading, the lane ends at the edge of the forest maze. The player can see where to go before needing Textura.

Teleport to previously visited maps for exploration and [animal revival](nullborn.md#rules-for-restoration). Teleportation cannot unlock a new level or bypass a puzzle.

**Working idea.** Use the [Grimoire map](interaction.md#the-grimoire-map) from a restored region or the foot of the Heart's stairs before the ascent. Arrive at a restored region's entrance. A ribbon offers a direct return to the furthest entrance reached on foot.

## Saves and checkpoints

Each level has one checkpoint at its entrance. Death, a full retry and [Continue](menu.md#main-menu) start at a level entrance. There are no mid-level checkpoints. Picking up a shader, solving a puzzle, joining a new chase section or reaching the dark mirror never moves the restart point.

**Death teleports the magician straight to the level entrance.** Skip the arrival cutscene and give control back immediately in the level’s usual view. Restore the entrance checkpoint. HP, mana, potion inventory and available pickups return to their saved values. Reset unfinished puzzles and return enemies to their checkpoint positions and health. Spells found since entry must be rediscovered. Preserve previously completed levels and the animal outcomes recorded at entry. There are no manual saves, limited lives or additional death penalties.

- Start the valley at the ruined sanctuary. If the magician dies in the garden, find Chroma again at the bench. The deer is alive again for this attempt.
- A puzzle can reset in place during a live attempt. Running the chapel light dry returns it to the first rod and leaves the player on the hill.
- The [cavern chase](areas/05-crystal-caverns.md#the-chase) has one exception. Once the player has found Velora, a chase restart grants Velora and full mana at the same cavern entrance. The giant starts alone again.
- A full retry at the Heart starts at the foot of the stairs, including after the camera has changed.

**Working save policy.** Save the campaign on entering a level. During the campaign, keep the furthest unlocked entrance as the Continue destination during optional visits. After the final painting, try the [restored world](finale.md#after-the-credits) with Continue at the sanctuary first and the most recently visited entrance thereafter. Carry forward learned spells, cleared levels, opened shortcuts and each animal's location and life state. Record revivals on the next map transition. Test leaving the game during a visit and explain any progress that would be lost.

**Working retry rule.** Keep teleportation locked during unfinished puzzles. Quitting discards changes since the last entrance save. Test [quitting before and after a revival trip](interaction.md#save-and-retry-checks) and the [last chance to return](finale.md#working-ending-check).

## Failure and retry

A failed puzzle resets locally. Keep the shader, inventory, enemy state and animal outcomes of the live attempt. Use the entrance checkpoint for death or a deliberate [Reset Level](menu.md#pause-menu). Never replay the introduction on a retry.

| Encounter | What resets |
| --- | --- |
| Valley colors | Reset the seal puzzle. Try checking the set when all three are painted, then clear a failed set and the held sample. A missed shot alone is harmless to puzzle progress. |
| Forest tree | Clear the incorrect choice at the trunk. Keep the reference in the book and let the player try again at the tree. |
| Mountain bridge | Restore the starting heights of the current crossing. Put the player on the safe bank before moving any supporting stone. Reversible casts remain available. |
| Chapel | Return the light to A with six rays when the budget runs out. Leave the magician on the hill. |
| Mirror Lake | Reset the bell sequence and its spans. Move the magician to safe ground at the pier before removing a span. Avoid duplicating Echoes or undoing a dispersal. Aiming past a bell is a chance to re-aim. |
| Cavern chase and city bull | Being caught means death. Return to the entrance. Keep the cavern exception above. A rejected workshop cast is recoverable while the bull is still pursuing. |
| Stair run and mirror fight | A failed run resets to the foot of the stairs, the Heart's sole checkpoint. Clear both sequences and return to first person. There is no death scene. A miss the player can still recover from in motion can stay in play. |

**Working details.** Test the specific failure triggers separately from the reset locations. Try a fall into the lake or off the puzzle bridge as a local reset. An unrelated lethal attack still uses the death rule. Try a direct charge catching the player as fatal even through Textura. Keep flame bursts as ordinary damage.

## Regional progress

| Event | Consequence |
| --- | --- |
| A new region opens | Increase mana recovery once. Retries and teleports grant no extra increase. |
| The player recovers its shader | Add one book entry and grant one active ability or passive change. |
| The player solves the regional puzzle | Restore the area, reveal animal outcomes and open the path to the next level or the ending. |
| The player revisits a cleared region | Preserve its restoration, shortcuts and animal outcomes. Lumina can revive dead animals here. |

**Working idea.** Count the first arrival at each level entrance for mana recovery. The starting valley counts as the first region in the [working balance table](resources.md).

## What changes where?

**One world feature per shader.** Start each feature disabled. Finding the shader gives the player its ability. Success in the region switches its feature on across the world. Apply all earned features together on arrival, including on a visit to an earlier region. Derive them from the completed regions in the active campaign. The local puzzle, shortcuts and animal outcomes still belong to their own region.

**Proposed visual assignments**

| Success | Global change | At the ancient tree |
| --- | --- | --- |
| Chroma | Color | Green canopy and a single red leaf |
| Textura | Surface detail | Bark grain around the carving |
| Terra | Surface relief | Raised roots and deep bark ridges |
| Lumina | Light and shadow | A pattern of sunlight through the canopy |
| Velora | Translucency | Thin leaves transmit light along their veins |
| Specula | Reflections | The canopy appears in a puddle between roots |
| Ignis | Emitted light | Warm light from the woodcarver’s windows |
| Aeternum | Environmental motion | Wind moves the branches and the leaf falls into the water |

Keep puzzle cues, movement, combat, living creatures and hazards functional throughout. Before Aeternum, the bull can charge and a grate can erupt while a nearby lantern flame holds still. Terrain detail never moves the walkable ground or blocks a route. Test revisiting the forest after each success and the [first moving second](finale.md#the-ancient-tree) after the reunion.

## Working time budget

| Stretch | Minutes |
| --- | ---: |
| Sanctuary and valley | 15 |
| Forest and mountains | 30 |
| Kingdom | 20 |
| Caverns and lake | 35 |
| City and heart | 30 |
| Mirror encounter and ending | 15 |
| Main route | **145** |

Budget another 30–45 minutes for optional exploration and resurrection. The long end reaches 190 minutes. To fit a completion run into three hours, aim for 35 minutes or less of extra travel and activities.

Include path walks, loading screens and likely retries when timing the route. Test a run that avoids all kills and a return trip to revive earlier victims. The working scope excludes experience levels, loot grinding and crafting.
