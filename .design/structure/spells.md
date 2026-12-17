# Spells

[Design index](../README.md) · [Controls](controls.md) · [Resources](resources.md)

Each new active spell auto-equips in its own slot. Equip one attack on LMB and one defense on RMB. The [staff crystal and aura](spellbook.md#grimoire-and-staff) identify the two selections. Unlocking all six active spells gives nine pairs. The two passive shaders change existing behavior and take no slot. A place grants only its own shader. The first attack must work before either defensive magic or healing is available.

[Sprinting blocks all active casts](controls.md#sprinting-and-casting), including puzzle interactions and held defenses. The rule applies before and after Velora unlocks.

Hold Textura while attacking. Lumina and Specula require concentration and block LMB until released. Puzzle, cosmetic and designated environmental actions, animal revival and passive effects work at zero mana. Use the [balance table](balance.md#spells) for paid combat, damage protection and healing.

## Combat rules

Only Chroma and Ignis can kill ordinary hostile Nullborn. Reflected magic cannot kill an animal-shaped Nullborn. A [pure Null creature](nullborn.md#pure-null-creatures) can be dispersed by its own returned bolt. The [city bull](nullborn.md#eternal-city-bull) and [cavern pursuers](nullborn.md#cavern-pursuers) cannot be killed by any spell. Every region can be cleared without killing a creature.

See the [first balance proposal](balance.md#spells) for mana, damage, range and timing. Values still need playtesting.

## Chroma

**Attack · Colorless Valley.** Find Chroma in the unfinished painting on the artist's bench in the [village square](areas/01-colorless-valley.md#village-courtyard).

Launch a precise, low-damage bolt. The same attack works as a color picker in the [artist's puzzle](areas/01-colorless-valley.md#paint-buckets-and-seals). Shoot into one of the paint buckets left by the artist who painted the statue. That LMB shot samples the color. Aim the next LMB shot at a seal to paint it with the sampled color.

**Working visual.** Try a white opal crystal with red, green and blue facets for Chroma. Suspend a small drop of the sampled paint beside the crystal. The crystal keeps its Chroma appearance, so picking up red paint cannot be mistaken for switching to Ignis.

A puzzle or cosmetic cast stays harmless if an animal intercepts it. Keep the sample on a miss or interruption. A combat bolt requires a hostile target at launch and a fresh press. A harmless impact can still draw attention.

## Painting the world

Before the gate opens, only the three magical pigments and seals participate. After clearance allow sampling from restored color sources and painting selected parts anywhere, including a tree on the first forest visit. Use authored surface colors, with a separate visible sample in the crystal. Keep the interaction independent of display brightness.

| LMB target | Outcome |
| --- | --- |
| Pigment source | Replace the held pigment and permanently add its swatch if new. |
| Empty or painted seal | Apply a held pigment once and clear the drop. Evaluate after the third seal. |
| Paintable part | Tap to recolor the selected part. Hold on a painted part to restore its original finish. Resolve tap and hold once each, with no tap before a hold. |
| Living restored animal | Recolor temporarily and play its small reaction. |
| Hostile creature | Fire a paid bolt when eligible. |
| Invalid paint target | Harmless splash. No cost, attack or loss of pigment. |

Reserve the markings that teach puzzles, crystal support cues and mechanical surfaces. Exclude corpses and hostile creatures from painting. Assign distinct source and destination roles to avoid ambiguity. Separate paintable bark from the carved clue, shutters from roofs and a movable stone's cosmetic face from its controls. Keep tints local to the visit.

The [Palette](spellbook.md#q--magic-book) lets the player select a discovered swatch or mix two using a small predefined table. A mix is temporary. Save the final flower's resolved color even when it was mixed. No color collection goal.

## Textura

**Defense · Forgotten Forest.** Hold RMB to wear protective armor and reveal markings on tree trunks in the [forest maze](areas/02-forgotten-forest.md#the-maze). Release RMB to lower the armor and hide the markings. A brief look at each fork should be enough to choose a trail.

On acquisition, the original cabin carving appears on Textura's Grimoire page. At the [ancient tree](areas/02-forgotten-forest.md#the-ancient-tree), use RMB to reveal the scrambled carvings and Q to check the original. Find the exact match to restore the forest. Revealing nearby surface detail is free. Protecting against a physical hit spends mana. Look for cracks, artwork and the machinery beneath city grates. At the tree, press F while aiming at a revealed carving.

## Terra

**Attack · Hollow Mountains.** An eruption knocks enemies back without dealing damage. On a [stone crossing](areas/03-hollow-mountains.md#level-the-crossing), aim at the middle of exactly three adjacent columns. Scroll up for raise or down for lower. A ghost preview shows the result. Click LMB to move all three by one equal step. Environmental casts are free. Selected stones elsewhere can provide optional cover, a shortcut or a viewpoint. Keep each regional shader necessary.

## Lumina

**Defense · Sunless Kingdom.** Heal the magician or revive a dead animal in a cleared region. Learning Lumina also grants one permanent level of passive health recovery. Living animals and all Nullborn are ineligible. Keep the regional puzzle solvable on a peaceful run. At the [Chapel of Light](areas/04-sunless-kingdom.md), guide light along linked rods on the hillside.

Aim at a linked rod first, then a reachable eligible body in a cleared region before reunion. Show a blooming flower for revival. Invalid rods reject the cast. Otherwise holding RMB creates a free light and channels a paid self-heal if injured. A full health bar leaves only illumination. Damage, sprint, wheel or journal interrupt without charging an unfinished channel. Commit revival immediately.

## Velora

**Passive · Crystal Caverns.** Velora upgrades ordinary Shift running to a [low hover](controls.md#velora-on-shift) without taking a wheel slot. The magician glides silently without head bob. He still needs to jump over gaps and hazards. Changing between walking and sprinting reverses which [crystal surfaces](areas/05-crystal-caverns.md#two-movement-states) are solid. Try unlimited hovering at zero mana cost so a required landing is always possible.

## Specula

**Defense · Mirror Lake.** Hold RMB to raise a magical mirror that reflects incoming magic. Move the mouse to angle it. At [the three bells](areas/06-mirror-lake.md#the-three-bells), redirect moonlight to restore the causeway. Face an [Echo](areas/06-mirror-lake.md#one-reflection-too-many) to send its bolt back through its open ring. Holding the mirror and aiming moonlight are free. Also deflect a directional flame burst in the city. Test a 10 mana cost per protected hit. The bull still catches the player.

## Ignis

**Attack · Eternal City.** The fireball deals high damage in an area. Use it to [ignite the city's workshops](areas/07-eternal-city.md#keep-two-fires-burning). A regular cast draws the bull toward the magician's casting position. Hit an iron sign to draw the charge to the ringing sign instead. The decoy leaves the fire queue unchanged.

## Aeternum

**Passive · Heart of Creation.** The [reunion at the Heart](finale.md#the-reunion) restores environmental motion automatically. Rivers flow, leaves stir and flames flicker. The magician can move and cast before and after the change. Keep the spell wheel's temporary slowdown independent of this story event.

## Integration checks

Try all nine attack and defense pairs at full and empty mana. Hold Textura while casting, then repeat with a blocking defense and verify no unintended bolt. Confirm each primary puzzle remains solvable with its own shader. Compare a missed free shot with a launched combat miss. Test sign and workshop casts near an Echo to exclude splash damage. Verify that sprint cancels active casts, an airborne release enables a fresh one and no paid action is required for progress.
