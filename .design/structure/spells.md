# Spells

[Design index](../README.md) · [Controls](controls.md) · [Resources](resources.md)

Equip one attack on LMB and one defense on RMB. The [staff crystal and aura](spellbook.md#grimoire-and-staff) identify the two selections. Unlocking all six active spells gives nine pairs. The two passive shaders change existing behavior and take no slot. A place grants only its own shader. The first attack must work before either defensive magic or healing is available.

[Sprinting blocks all active casts](controls.md#sprinting-and-casting), including puzzle interactions and held defenses. The rule applies before and after Velora unlocks.

## Combat rules

Only Chroma and Ignis can kill ordinary hostile Nullborn. Reflected magic cannot kill an animal-shaped Nullborn. A [pure Null creature](nullborn.md#pure-null-creatures) can be dispersed by its own returned bolt. The [city bull](nullborn.md#eternal-city-bull) and [cavern pursuers](nullborn.md#cavern-pursuers) cannot be killed by any spell. Every region can be cleared without killing a creature.

See the [first balance proposal](balance.md#spells) for mana, damage, range and timing. Values still need playtesting.

## Chroma

**Attack · Colorless Valley.** Find Chroma in the unfinished painting on the artist's bench in the [village square](areas/01-colorless-valley.md#village-courtyard).

Launch a precise, low-damage bolt. The same attack works as a color picker in the [artist's puzzle](areas/01-colorless-valley.md#paint-buckets-and-seals). Shoot into one of the paint buckets left by the artist who painted the statue. That LMB shot samples the color. Aim the next LMB shot at a seal to paint it with the sampled color.

**Working visual.** Try a white opal crystal with red, green and blue facets for Chroma. Suspend a small drop of the sampled paint beside the crystal. The crystal keeps its Chroma appearance, so picking up red paint cannot be mistaken for switching to Ignis.

The tutorial needs no defensive magic. The first hostile creature can be bypassed. Additional accessibility cues, missed shots, reset rules and mana costs remain open.

## Textura

**Defense · Forgotten Forest.** Hold RMB to wear protective armor and reveal markings on tree trunks in the [forest maze](areas/02-forgotten-forest.md#the-maze). Release RMB to lower the armor and hide the markings. A brief look at each fork should be enough to choose a trail.

On acquisition, the original cabin carving appears on Textura's Grimoire page. At the [ancient tree](areas/02-forgotten-forest.md#the-ancient-tree), use RMB to reveal the scrambled carvings and Q to check the original. Find the exact match to restore the forest. Mana drain, reveal distance and protection remain open.

## Terra

**Attack · Hollow Mountains.** An eruption knocks enemies back without dealing damage. On a [stone crossing](areas/03-hollow-mountains.md#level-the-crossing), aim at the middle of exactly three adjacent columns. Scroll up for raise or down for lower. A ghost preview shows the result. Click LMB to move all three by one equal step. Environmental casts are free.

## Lumina

**Defense · Sunless Kingdom.** Heal the magician or revive a dead animal in a cleared region. Learning Lumina also grants one permanent level of passive health recovery. Living animals and all Nullborn are ineligible. Keep the regional puzzle solvable on a peaceful run. At the [Chapel of Light](areas/04-sunless-kingdom.md), guide light along linked rods on the hillside.

**Open question.** How does RMB distinguish a cast on yourself from a revival? One option is a clear target indicator over a valid corpse and a longer channel to revive. Decide how interruptions affect the cost.

## Velora

**Passive · Crystal Caverns.** Velora upgrades ordinary Shift running to a [low hover](controls.md#velora-on-shift) without taking a wheel slot. The magician glides silently without head bob. He still needs to jump over gaps and hazards. Changing between walking and sprinting reverses which [crystal surfaces](areas/05-crystal-caverns.md#two-movement-states) are solid. Try unlimited hovering at zero mana cost so a required landing is always possible.

## Specula

**Defense · Mirror Lake.** Hold RMB to raise a magical mirror that reflects incoming magic. Move the mouse to angle it. At [the three bells](areas/06-mirror-lake.md#the-three-bells), redirect moonlight to restore the causeway. Face an [Echo](areas/06-mirror-lake.md#one-reflection-too-many) to send its bolt back through its open ring. Holding the mirror and aiming moonlight are free. Test a cost of 10 mana for each bolt reflected.

## Ignis

**Attack · Eternal City.** The fireball deals high damage in an area. Use it to [ignite the city's workshops](areas/07-eternal-city.md#keep-two-fires-burning). A regular cast draws the bull toward the magician's casting position. Hit an iron sign to draw the charge to the ringing sign instead. The decoy leaves the fire queue unchanged.

## Aeternum

**Passive · Heart of Creation.** The [reunion at the Heart](finale.md#the-reunion) restores environmental motion automatically. Rivers flow, leaves stir and flames flicker. The magician can move and cast before and after the change. Keep the spell wheel's temporary slowdown independent of this story event.

## Optional uses to test

Chroma could leave trail marks, Terra could raise temporary cover, and Ignis could distract other creatures. Test these only where an existing puzzle or encounter benefits. No route depends on them.

## Next spell pass

Test the [proposed values](balance.md) in [level order](world.md#working-map). For each cast, test valid targets, range, timing, mana spent on a hit or miss, and how the player cancels or retries. Keep shared regeneration rules on the [resources page](resources.md).

| Spell | Questions for the first playtest |
| --- | --- |
| Chroma | Does a miss or a spell swap lose the sample? Can a wrong seal be repainted immediately? Set paint cost, bolt cost, firing rate and hits to defeat the deer. |
| Textura | Set armor protection, mana drain and reveal distance. How does the player confirm a carving after opening Q interrupts RMB? |
| Terra | Set knockback distance, combat cost and recovery time. How do ledges and hazards respect the nonlethal rule? Moving three puzzle columns stays free. |
| Lumina | How does RMB choose a rod, a corpse or self-healing? Set healing amount, costs, revival time and what an interruption consumes. |
| Velora | Can the player cross the blue wall and fall onto the purple landing with an empty mana bar? A full chase must work without potions. |
| Specula | Which attacks can be reflected and what happens on a return hit? Set hold duration, drain and aiming tolerance for the bells. Can the player return an Echo bolt with the same aiming gesture used for moonlight? |
| Ignis | Set ignition range, blast radius, casting interval and how often the bull can be redirected. Check that one fireball clears a rushing Echo on the proposed final stairs. |
| Aeternum | The reunion triggers it automatically, with no cast input. Can the player explore earlier maps with time restored after the ending? |

**Working recommendation.** Try free interactions with puzzle targets and free Velora movement in every level. Keep mana pressure on combat, protection and healing. Test every required puzzle with an empty potion inventory.

**Late combat check.** Use Specula to reflect a bolt at the lake, then try the [three-lane ascent](areas/08-heart-of-creation.md#the-three-lane-ascent) with Ignis. The same creature that once made the player wait for an opening can now be cleared with a single shot.
