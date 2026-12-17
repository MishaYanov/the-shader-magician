# Art, audio and assets

[Design index](../README.md) · [Story](story.md) · [Next design passes](../next-steps.md)

## Visual direction

Use faceted low-poly shapes and strong silhouettes that read from eye level. Let geometry carry the opening when surfaces are gray. The same places gain texture, light, reflection and eventually motion. Keep the route recognizable across those changes.

**Working palette and motifs.** Hand-painted textures, ancient magical architecture, oversized vegetation, crystals, distant fog and floating ruins. A single distant landmark could help the player find their way back.

## Working asset inventory

| Group | What to plan |
| --- | --- |
| Magician | [Grimoire and wooden staff](spellbook.md#grimoire-and-staff), sleeves and potions. Show the closed book in the left hand in first person and floating in the side-scrolling, top-down and 2.5D views. Keep the full character readable from the side and overhead. |
| World | Reusable terrain and ruin pieces, paths, distinctive silhouettes and regional landmarks |
| Spells | Eight glyphs, pickup cues, independently adjustable crystal color and shaft aura, a bare shaft before the first defense, impacts and passive indicators |
| Restoration | Gray and restored appearances, transition cues, still and moving variants of water, plants and flame |
| Creatures | Shared silhouette for hostile and animal forms, fragment clouds, mist, collapse, corpse and revival |
| Finale | Reflected magician, arena, mirrored gestures and any approved aspect variations |
| Interface | One circular health and mana sigil centered on the closed cover, book diagrams, inventory symbols, wheel and non-color cues. Test [independent arcs and icon visibility](spellbook.md#working-hud) in all views. |
| Audio | Footsteps, altered animal calls, casting and failure sounds, puzzle responses, regional ambience and the first moving world |

## Colorless Valley

Plan the ruined sanctuary and the road to the village for a movement tutorial that needs no magic. Choose the individual obstacles after testing ordinary running, jumping and crouching.

Build the [village courtyard](areas/01-colorless-valley.md#village-courtyard) with long building fronts, angled corners and one or two recesses. The road enters this uneven square from the lower edge of the plan, opposite the sealed gate. Leave a walkable circuit around the central statue with a view of all three seals from the side.

Place an unfinished painting containing Chroma beside the single yellow bucket on the artist's bench in front of the statue. Keep the painting visible on approach and check that it leaves the crown, cloak and flower in view from the bench.

For the [artist's puzzle](areas/01-colorless-valley.md#reading-the-statue), repeat each statue detail on a gate seal. Give each bucket an exposed paint surface the player can target.

| Painted statue detail | Gate seal | Paint and working placement |
| --- | --- | --- |
| Gold crown | Crown | One yellow (gold) bucket on the artist's bench in front of the statue |
| Blue cloak | Cloak | Blue bucket at the workshop on the left rim |
| Red flower | Flower | Red bucket in the garden on the right rim |

Check that the shapes read from the player's viewpoint and that the sampled paint is visible on a seal after the second LMB shot. Additional cues for players who cannot distinguish the hues are open.

For the [garden encounter](areas/01-colorless-valley.md#deer-in-the-garden), keep the deer's silhouette recognizable across the Nullborn, living animal and bloody corpse. Test a planted bed as cover. Leave space to crouch around its southern end, aim at the red bucket and return to the statue for the flower shot.

## Forgotten Forest

The [maze](areas/02-forgotten-forest.md#the-maze) needs tree trunks with two readable appearances. Hide the trail markings at rest and reveal them while the player holds Textura. Check that each mark points unambiguously from the player's approach and remains legible without color.

Use the same original carving on the cabin relief, [Textura's page](spellbook.md#texturas-grimoire-page) and exactly one spot among the scrambled carvings on the [ancient tree](areas/02-forgotten-forest.md#the-ancient-tree). Check that the player can compare the details at normal viewing distance.

**Working set.** Try a simple leaning branch on smooth, faceted trail trunks. For the original carving, try a branching tree with uneven twigs above an open diamond root. Keep its outline distinct from the directional marks. Give the ancient tree a distinctive silhouette. Wolf and thorn assets depend on the hazard decision.

## Hollow Mountains

Build the [three crossings](areas/03-hollow-mountains.md#designer-walkthrough) from one repeatable stone column and fixed landings. Match collision to the moving top. Give all three selected columns a ghost silhouette at their proposed height. Test whether the player can read high, low and level from the overlook without numbers or color.

**Working set.** Plan the cave's unfinished giant and heart, quarry, mine entrance, cliff trail, mine passage, overlook, bridge and summit gate. Creature and restoration assets depend on the final route.

## Sunless Kingdom · Chapel of Light

Keep this [place of prayer](areas/04-sunless-kingdom.md#chapel-of-light) to one hillside and a secluded chapel. Check the view uphill from the approach. The player needs to see the connections and the seal on the locked door.

**Working set.** Place a kneeling priest at the foot of the hill with Lumina visible in both cupped hands. One pose is enough. The first rod glows when the magician receives Lumina.

Try 15 copies of one rod model with two or three visible links per rod. Show the current rod, the available links, six rays diminishing one by one, a failed route fading and the seal lighting with a ray left. Test the difference between fading at the door and opening it.

## Crystal Caverns

Show the magician in profile for the [side-scrolling route](controls.md#crystal-caverns-camera). Separate the playable path from distant crystals by contrast. Build distinct silhouettes and surface patterns for blue crystal, purple crystal and basalt. The working plan uses parallel stripes on blue and diamonds on purple. Show whether a surface will support the player as soon as the movement state changes. Check the view ahead at running speed and with color removed.

**Working set.** The [route study](areas/05-crystal-caverns.md#working-route) uses a geode, the gemcutter's unfinished stone, a chase threshold, reusable walls and bridges, basalt landings and a broad lower shelf. Try three distinct silhouettes and warning sounds for the giant behind, the climber above and the tunneler below. Plan a ceiling strike marker and warning cracks in the road. Check that all three beasts fit in the final view without hiding the blue floor or the purple shelf.

## Eternal City

The [top-down view](controls.md#eternal-city-camera) needs a full magician silhouette that reads from overhead. Keep the bull's horns, the direction of its charge, the landing shadow and the edge of each flame grate visible. Reuse one grate across the streets.

**Working set.** Plan the lamplighter with an ember, six workshop signs and matching furnace symbols, a broken fountain, market stalls, stone cover, a ringing iron sign and the tower clock. Try a dark grate, bright seams with a hiss, and a brief burst with a clear edge. Test the three states without sound. Distinguish the moving hazard from the still flames in the restored windows and lamps.

## Heart of Creation

Use the stairs, the dark mirror, the two curving paths and the Heart to frame the [final encounter](finale.md). The two magicians share a silhouette. Give each a distinct outline or piece of clothing so players can follow them without relying on color.

**Working set.** Try two variants of one character rig, paired running and casting poses, a low arch, a gap and a barrier. Keep both action cues visible in the same shot. Reuse the clock, the river and a flame to show the first moving second after the reunion.

## Next asset pass

After layouts and mechanics settle, list each asset's region, reuse, visible states, animations, collision needs, sound cues, source, license and export requirements. Count actual placements before committing to the working estimate of 30–40 animals. Verify that the opening, restoration and revisit can use the same landmarks.
