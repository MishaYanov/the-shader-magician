# Spellbook and interface

[Design index](../README.md) · [Controls](controls.md) · [Spells](spells.md)

## Grimoire and staff

In first person, the magician carries the closed Grimoire in his **left hand**. The book floats in the [side-scrolling Crystal Caverns](controls.md#crystal-caverns-camera), the [top-down Eternal City](controls.md#eternal-city-camera) and the [2.5D mirror run](controls.md#dark-mirror-camera). One circular sigil in the center of the cover shows health and mana in every view.

The magician holds a wooden staff in his **right hand**. The staff shows both [equipped spells](spells.md) at a glance.

| Equipped spell | Cast | Visible on the staff |
| --- | --- | --- |
| Attack | LMB | The color of the crystal at the tip identifies the attack. |
| Defense | RMB | An aura around the wooden shaft identifies the defense. |

The shaft stays bare until the player equips a first defense. Use the E wheel to change either spell independently. Changing the attack updates only the crystal. Changing the defense updates only the aura.

## Q · Magic book

In every camera view, press Q to open the Grimoire and enter [journal mode](controls.md#journal-mode). All controls now belong to the book. Find a quiet moment to read. The world continues at normal speed, including enemies and hazards. Press Q again to close the book immediately.

The pages start scrambled. Each unlocked spell has its own readable page.

Lead with what the spell does, how to use it and what it changes in the world. Under that guidance, give the magician a short memory in his own voice, written in the first person. Read the [draft memories](narrative.md#memories-under-the-spells) and the [front-cover inscription](narrative.md#opening-in-the-ruined-sanctuary). Keep the entries available for later reading. Unlocking a spell never forces the book open.

**Working page layout.** Try reopening to the last page so players can pick up where they left off.

| Page | What the player can learn |
| --- | --- |
| Grimoire | Recovered shader, casting input, passive effect and environmental use |
| Inventory | Potion counts and what each potion restores |
| Map | Current and cleared levels, local shortcuts and a proposed [illustrated travel map with a return ribbon](interaction.md#the-grimoire-map) |
| Clues | Discovered inscriptions and puzzle clues |
| Progress | Mana recovery, Lumina's healing unlock and animal recovery by region |

Let the illustrations gain color, texture and motion as the world does.

## Discovering the rules

**Design direction.** Let players make the connection themselves. The book holds a spell's input, a memory and observations the magician could have made. The world supplies the other half of the clue. Leave the book closed until the player opens it. A failed attempt never adds a hint, highlights the next target or turns the camera toward the answer.

**Examples to test**

| Place | In the book | In the world |
| --- | --- | --- |
| Village | A sketch of a brush carrying a drop of paint between two strokes. | From the yellow bucket the player can see the statue's crown and a crown-shaped recess on the gate. |
| Forest | The original carving, copied exactly. | Several carvings share the same outline. A tiny difference in a twig matters. |
| Mountains | A sketch of three stones moving together, with the scroll and cast controls. | A seam runs across the bridge at the height of both landings. |
| Chapel | Six rays around the Lumina glyph. | Each transfer snuffs out one ray. The last ray can die against the door. |
| Caverns | A sketch of Velora lifting the robe off the ground. | A safe pair of crystals responds differently when the player walks and hovers. |
| Lake | Specula's memory of handing the page up from below. | An empty space beneath the pier has a bell in its reflection. A chime and a ripple can draw attention to the water. |
| City | Two soot marks on the margin of the Ignis page. | A third ignition extinguishes the oldest flame. Workshop signs show which fires each building needs. |
| Heart | The original inscription about the hand. Aeternum's page stays scrambled until reunion. | The two paths first match, then require different actions. Let the player discover which magician answers their input. |

Keep the clues available from the start of each puzzle. Show the effects of an action clearly, including a failed one. Use shape, position and motion alongside color and sound. Try the road's low beam and gap without instruction panels. An F prompt may name an action within reach. A reset warning may explain what will be lost.

**Playtest.** Ask a stuck player what they noticed and what they expected their last action to do. If they never saw the crown, check the sightline from the bench. If they saw it but never knew they could carry paint, check the spell sketch and the drop inside the crystal. Preserve the satisfaction of finding the match.

## Textura's Grimoire page

Acquiring Textura automatically copies the original carving from the woodcarver's cabin onto this page. Keep it available through Q, including after the forest is restored. At the [ancient tree](areas/02-forgotten-forest.md#the-ancient-tree), the player can return to the page as often as needed to compare details. The puzzle rewards observation without requiring memorization.

## Hold E · Spell wheel

Slow game time to one quarter while the player chooses a spell. Put Chroma, Terra and Ignis on the attack side. Put Textura, Lumina and Specula on the defense side. Releasing E changes only the selected side. Show Velora and Aeternum as passive unlocks outside the selectable wedges.

## Working HUD

**Sigil study.** Try a red left semicircle with a heart for health and a blue right semicircle with a crystal for mana. As each resource falls, its fill drains down its own arc. Keep both icons visible even when empty and check the levels in grayscale. Keep potion counts on the inventory page and the equipped spells on the staff.

**Floating placement to test.** Try the closed book near the lower left, with the cover facing the camera. Keep the next cavern landing, the bull's charge, flame warnings and both runners' paths clear.

Check that the cover and both staff cues stay readable in each camera view. Keep enemy health bars and damage numbers off the screen. Let players read [damage on the creature itself](nullborn.md#damage-cues). Give targets clear feedback when a cast can restore a surface or revive an animal. Use distinct shapes alongside color.

For the [Eternal City](areas/07-eternal-city.md), try two small furnace symbols in the same order as the active fires. The left symbol is the oldest. When a third furnace lights, the right symbol slides left and the new symbol appears on the right. Keep the middle of the view clear for jumps and the bull's charge.

## Open questions

- How does the player cancel a wheel choice?
- When should animal counts appear? Early counts could spoil the first reveal. Consider revealing them with Lumina.
- How does someone find the last corpse without searching the entire map?
