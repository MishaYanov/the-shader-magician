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

Use the [Grimoire map](interaction.md#the-grimoire-map) from a restored region or the foot of the Heart's stairs before the ascent. Arrive at a restored region's entrance. A ribbon offers a direct return to the furthest entrance reached on foot.

## Saves and checkpoints

One physical restart point per region, at its entrance. A **save** changes which facts survive. It never moves the entrance to the place the player is standing.

- Save on every successful arrival, region restoration, animal revival, reunion and final painting. Commit learned abilities, outcomes, locations, shortcuts, resources, equipment, inventory and pickup placements and collection flags together. Refill HP and mana only on a region's first arrival. Keep the bag intact.
- Discovering a pigment permanently records its swatch. Preserve this independently of the retry state. Painting ordinary scenery or animals never changes the underlying puzzle or saved materials. Discard cosmetic paint on departure.
- Death and Reset Level restore the latest saved facts at this visit's entrance. Skip the intro and give control back in the usual view, aiming for under two seconds with a brief Null dissolve. Before the first Valley clear, dying loses Chroma. After clearance, color, Chroma and the deer's outcome survive.
- After Velora is found, chase capture restarts the caverns with Velora and full mana, the giant alone and no additional checkpoint.
- Campaign Continue starts at the furthest entrance reached on foot, using all committed changes from detours. Lock teleportation during unfinished puzzles and active runs. Death on a detour retries its local entrance. Neither retry nor Continue replays an intro.
- At reunion, permanently lock animal outcomes, restore motion and save the pending painting. Resume the safe canvas sequence until the flower is saved. [Post-game travel](finale.md#the-restored-world) begins at the sanctuary. No manual saves or limited lives.

## Failure and retry

A failed puzzle resets locally. Keep the shader, inventory, enemy state and animal outcomes of the live attempt. Use the entrance checkpoint for death or a deliberate [Reset Level](menu.md#pause-menu). Never replay the introduction on a retry.

| Encounter | What resets |
| --- | --- |
| Valley colors | Reset the seal puzzle. Check the set when all three are painted, then clear a failed set and the held sample. A missed shot alone is harmless to puzzle progress. |
| Forest tree | Clear the incorrect choice at the trunk. Keep the reference in the book and let the player try again at the tree. |
| Mountain bridge | Restore the starting heights of the current crossing. Put the player on the safe bank before moving any supporting stone. Reversible casts remain available. |
| Chapel | Return the light to A with six rays when the budget runs out. Leave the magician on the hill. |
| Mirror Lake | Reset the bell sequence and its spans. Move the magician to safe ground at the pier before removing a span. Avoid duplicating Echoes or undoing a dispersal. Aiming past a bell is a chance to re-aim. |
| Cavern chase and city bull | Being caught means death. Return to the entrance. Keep the cavern exception above. A rejected workshop cast is recoverable while the bull is still pursuing. |
| Stair run and mirror fight | A failed run resets to the foot of the stairs, the Heart's sole checkpoint. Clear both sequences and return to first person. There is no death scene. A miss the player can still recover from in motion can stay in play. |

Use F at an applicable physical reset object. Puzzle falls reset locally on safe ground without damage. A bull catch is fatal even through Textura. Flame jets deal ordinary damage unless avoided or deflected. A failed cast during the mirror run can repeat in motion. After a fatal failure the Atlas reopens at the foot.

## Regional progress

| Event | Consequence |
| --- | --- |
| A new region opens | Increase mana recovery once. Retries and teleports grant no extra increase. |
| The player recovers its shader | Add one book entry and grant one active ability or passive change. |
| The player solves the regional puzzle | Restore the area, reveal animal outcomes and open the path to the next level or the ending. |
| The player revisits a cleared region before reunion | Preserve its restoration, shortcuts and animal outcomes. Lumina can revive dead animals here before reunion. |

Count the first arrival at each level entrance for mana recovery. The starting valley counts as the first region in the [working balance table](resources.md).

## What changes where?

**One world feature per shader.** Start each feature disabled. Finding the shader gives the player its ability. Success in the region switches its feature on across the world. Apply all earned features together on arrival, including on a visit to an earlier region. Derive them from the completed regions in the active campaign. The local puzzle, shortcuts and animal outcomes still belong to their own region.

**Global visual assignments**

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
| Sanctuary and Valley | 15 |
| Forest | 10 |
| Mountains | 15 |
| Kingdom | 20 |
| Caverns | 15 |
| Lake | 20 |
| City | 15 |
| Heart including mirror and painting | 20 |
| Main journey | **130** |

Count paths, page turns during loading and typical retries. Optional exploration and revival add 30–45 minutes, for 160–175 minutes total. Peaceful post-game has no time limit. Keep a safe pause in the route near each discovery and restoration without forcing a wait.
