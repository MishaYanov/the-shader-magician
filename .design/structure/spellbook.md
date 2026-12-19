# Spellbook and interface

[Design index](../README.md) · [Controls](controls.md) · [Spells](spells.md)

## Grimoire and staff

In first person, the magician carries the closed Grimoire in his **left hand**. The book floats in the [side-scrolling Crystal Caverns](controls.md#crystal-caverns-camera), the [top-down Eternal City](controls.md#eternal-city-camera) and the [2.5D mirror run](controls.md#dark-mirror-camera). One circular sigil in the center of the cover shows health and mana in every view.

The magician holds a wooden staff in his **right hand**. The staff shows both [equipped spells](spells.md) at a glance.

| Equipped spell | Cast | Visible on the staff |
| --- | --- | --- |
| Attack | LMB | The color of the crystal at the tip identifies the attack. |
| Defense | RMB | An aura around the wooden shaft identifies the defense. |

The shaft stays bare until the first defense. Use E to change either slot independently. The crystal's outer facets identify the attack. Its center displays sampled paint, with the matching brush pattern independent of hue. [Spell shapes](assets.md#equipment-and-glyphs) distinguish equipment in grayscale.

## Q · Magic book

Q opens a live journal in every view. It takes exclusive input while threats advance and scripted slowdowns keep their intended rate. Q or Esc closes it. Reopen on the last page. A folded corner marks new content. Discovery restores one spell page in about two seconds without forcing it open. Restoration changes the whole book.

| Ribbon | Contents |
| --- | --- |
| Spells | Input, ability, environmental use and a [short memory](narrative.md#memories-under-the-spells) |
| Palette | Permanent pigment swatches and a small two-color mixing area |
| Sketches | Automatic tracings of discovered inscriptions for comparison |
| Atlas | Area sketches, shortcuts, travel, return ribbon and animal recovery |
| Inventory | Potion counts, effects, mana recovery and passive healing |

| Success | Change to the same book |
| --- | --- |
| Chroma | Color the illustrations. |
| Textura | Reveal leather grain and paper fibers. |
| Terra | Raise the embossed ornament. |
| Lumina | Illuminate the inscriptions. |
| Velora | Make the gems translucent. |
| Specula | Add mirrored metal corners. |
| Ignis | Light the runes along the spine. |
| Aeternum | Set the illustrations moving. |

## Final page

On completion draw the journey map with eight restored glyphs, the animals that survived, the exact chosen flower and the journey duration. Keep the time fixed while exploring after the ending. No ranking, kill count or collectible total.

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

Hold E for a magical circle projected from the staff at quarter speed. Three attack glyphs on the right, three defenses on the left, active pair lit. Keep undiscovered glyphs scrambled. Velora and Aeternum decorate the circle outside the wedges. On release change only the selected slot. Releasing at center or pressing Esc keeps the existing pair.

## Working HUD

Keep the closed cover readable in hand and floating at lower left in the other views. Test that it never hides a landing, charge, grate or runner. Use one center sigil, left red heart and right blue mana crystal. Both arcs empty from the top as their values drop. Show remaining points above each depleted half. Keep symbols visible at zero. Below 25% HP the heart beats visibly. Damage briefly fractures the ring. Low mana dims the staff and an unaffordable cast sparks weakly. Avoid flashing screens and permanent vignettes.

Two miniature bottles on the spine show stock by fill. Briefly show a count on pickup or use. Overhead in the city, mirror the two fires on the cover. Oldest on the left sputters, newest on the right burns steadily.

## Aim feedback

Use a tiny white dot that becomes four points over a hostile creature, a droplet over a pigment, a brush over a paintable part, a blooming flower over a valid revival or a hand with F for a physical action. A rejected cast briefly breaks the circle. Show no enemy bars or damage numbers. Check every cue without color or sound. Show the first recovery markers in the Atlas after Lumina, keeping the garden reveal intact.
