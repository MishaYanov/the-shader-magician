# Spell and monster balance

[Design index](../README.md) · [Spells](spells.md) · [Monsters](nullborn.md) · [Recovery](resources.md) · [Movement](controls.md#working-movement-model)

**First playtest proposal.** Start with one difficulty. Give the player time to read a warning, make a mistake and change their mind. Every required puzzle should work with empty mana and no potions. Keep the existing [combat rules](spells.md#combat-rules), including a peaceful route through every encounter. All numbers below are starting values.

## Player

Use the [recovery table](resources.md#working-balance-values). Start with 100 HP and 100 mana. Mana recovery starts at 2 per second and gains 0.5 per second for each later level opened, up to 5.5. Resume recovery one second after the last mana payment. Free interactions leave recovery running. Lumina adds a single passive heal of 1 HP per second after five seconds without damage.

- Try one health potion and one mana potion at random reachable locations per eligible level. Each restores 50 of its resource. Carry up to three of each. Apply the [placement and checkpoint rules](resources.md#potion-placement). Leave a pickup on the ground if the bag is full. Ignore use at a full bar.
- Give the player 0.8 seconds of protection after a damaging hit. Each rush or flame burst can hit once. A capture or fatal fall still follows its own restart rule.
- Use game time for combat and movement. The [spell wheel](spellbook.md#hold-e--spell-wheel) slows enemies, regeneration and cooldowns together. The mirror sequence below specifies its input windows in real seconds.

## Spells

| Spell | Mana | Effect to test | Timing |
| --- | --- | --- | --- |
| Chroma | 10 per combat bolt | 10 damage to one target within 15 m. Sampling and painting cost 0. | One press per shot, 0.6 s between bolts |
| Textura | 15 per protected hit | Reduce physical damage by 60%. Reveal markings within 8 m for free. | Hold RMB. Protection begins immediately. |
| Terra | 20 per combat eruption | Push ordinary enemies up to 3 m and stagger for 1 s. Zero damage. Moving columns costs 0. | 2 s between combat eruptions |
| Lumina | 30 to heal, 0 for rods and animal revival | Restore 30 HP to the magician. Revive a dead animal within 3 m in a restored region. | 0.75 s to heal, 3 s between successful heals, 1.5 s to revive |
| Velora | 0 | Hold Shift to hover at the proposed 7.2 m/s. Keep the current crystal state through a drop. | Unlimited while held |
| Specula | 10 per reflected attack | A returned bolt disperses its Echo in one hit. Reflections deal no damage to animals. Aiming moonlight costs 0. | Hold RMB without a time limit |
| Ignis | 25 per combat fireball, 0 for workshops and signs | Cast up to 15 m. A regular cast attracts the bull. A ringing sign redirects it. Deal 30 damage in a 2.5 m radius on regular combat casts. See the separate stair rule below. | 1 s between casts |
| Aeternum | 0 | Environmental time resumes automatically when the magicians reunite. | Once at the Heart |

**Aim and costs.** Identify a valid puzzle target under the crosshair before charging for a combat cast. Allow puzzle interactions at zero mana. A launched combat projectile costs mana even if it misses. A blocked input spends nothing. Keep the [sprint restriction](controls.md#sprinting-and-casting) for every active cast.

- **Chroma.** Keep the sampled color through a miss or spell swap. A bucket replaces the sample. A seal accepts the color and clears the sample. Try repainting before the third seal triggers the [whole puzzle check](world.md#failure-and-retry). An intercepted puzzle or cosmetic shot never damages the deer. Require a fresh, deliberately targeted press for each combat bolt.
- **Textura and Specula.** Without enough mana for the hit, the player takes the normal hit. Markings and reflected moonlight remain available. Armor covers ordinary physical attacks. Textura cannot stop fire, falls or captures. Specula can deflect a directional burst for the same proposed 10 mana as a bolt.
- **Terra.** Only push across safe, walkable ground. Stop short of hazards and ledges. A free column cast cannot double as a combat eruption. The bull and cavern beasts ignore knockback.
- **Lumina.** Aimed chapel rods take priority, then a valid corpse, then self-healing. Give an invalid rod feedback without healing by accident. Interrupt a channel on damage, sprint, journal or wheel use. Charge only for a completed heal. At full HP keep free illumination without charging a heal.
- **Late combat.** Try the [Echo encounters](#pure-null-encounters) for Specula and Ignis. Free sign and workshop casts deal no splash damage. A workshop cast still alerts the bull to the casting position. An iron sign leaves the two workshop fires unchanged.

## Ordinary Nullborn

Use the [shared behavior](nullborn.md#proposed-behavior-and-locomotion). Check the horse and goat rigs against the farm pack. Use the HP values internally. Show the damage on the creature.

| Encounter | HP | Chroma hits | Damage | With Textura | Warning | Attack travel | Recovery |
| --- | ---: | ---: | ---: | ---: | ---: | --- | ---: |
| Garden deer | 30 | 3 | 15 | Unavailable here | 1.0 s | 4 m at 7 m/s | 2.0 s |
| Forest horse | 40 | 4 | 20 | 8 | 1.2 s | 6 m along the logging track at 7 m/s | 2.0 s |
| Mountain goat | 50 | 5 | 25 | 10 | 1.1 s | 3 m at 6 m/s | 2.0 s |

**Detection to test.** Start with a 100-degree forward view out to 8 m. Solid cover breaks sight. Try hearing distances of 1 m crouched, 3 m walking and 7 m sprinting. Keep the horse on its track and leave a clear view of its warning from both approaches. Velora makes no footstep noise. Investigate the last sound and return after 3 seconds without a fresh clue. Restrict pursuit to the encounter's territory.

**Dodge test.** Hold the attack line fixed for the last 0.5 seconds of the warning and throughout the attack. At walking speed that leaves up to 1.6 m to sidestep before launch. Check actual collision widths, acceleration and the timing of the deer's second stamp. Give a clear path to the bucket during recovery.

## Pure Null encounters

**Proposed values.** Use the same [Echo](nullborn.md#pure-null-creatures) with 30 HP at the lake, in the city and on the stairs. Three Chroma hits, one accurate return of its own bolt or one Ignis hit will disperse it. Keep the player's health and mana visible on the book. Echoes have no animal outcome.

| Encounter | Warning and attack | Player response |
| --- | --- | --- |
| Mirror Lake | 1.2 s wind-up. Fire from about 8 m away at 6 m/s. A hit costs 15 HP. | A frontal Specula catch costs 10 mana. Within 15 degrees of the sender, guide the return through its ring. Elsewhere use the aimed reflection direction. An incoming miss costs nothing. |
| City | Use stationary Echoes in side streets. Delay shots during a charge if no safe route remains. | Ignis, Specula, designated Terra cover or a quiet bypass. |
| Heart stairs | Give at least 1.5 s to see a rushing Echo. Contact costs 15 HP once and the Echo passes. | A free scripted Ignis shot deals 30 damage to the first Echo in the chosen lane. Try a 0.4 s interval. A lateral jump takes 0.35 s. |

At the lake, keep the sender still for at least 3 seconds after launch or until the returned bolt passes, whichever comes later. At the proposed distance a round trip takes about 2.67 seconds. Stagger the pair's launches by at least 3.5 seconds. Keep shots clear of the bell aiming areas and give each bolt a visible path past the player at walking speed. At zero mana the player can sidestep or take cover. The first reflection becomes affordable after about 2.22 seconds of uninterrupted regeneration at the lake.

On the stairs, keep the free shot specific to this sequence. It spends no mana, has no splash and leaves ordinary Ignis costs unchanged. Use a fresh press per shot. Try at least 1.2 seconds between obstacle rows. Always leave one safe lane reachable from the previous safe lane in a single jump. Keep a no-shoot route through the full ascent. Within a 1.5-second approach, an early miss leaves time for a follow-up shot. Verify both approaches before fixing the lane layout.

## Special encounters

| Threat | Starting values | What the player can do |
| --- | --- | --- |
| Cavern giant | Start 8 m back. Pace mandatory walking stretches at 3.2 m/s and sprint stretches at 6.8 m/s. | Keep a lead by choosing the right movement state. Set the pace by route section. Check the size of the lead after long sprints so the giant stays in view. |
| Ceiling climber | Mark a fixed spot 1.4 s before striking. | Walk out of the marked area. |
| Tunneler | Warn for 1.2 s before breaching. | Leave the cracked strip. Keep the required landing clear. |
| City bull | A direct catch is fatal. Wind up for 1.5 s, charge at 9 m/s and recover for 2.5 s. | Ring a sign before launch or get behind cover. Allow one redirect per wind-up without extending the timer. |
| Flame grate | 20 damage. Warn for 0.8 s, burn for 0.6 s, then stay safe for 2 s. | Wait or jump across. Hover alone provides no protection. |
| Dark mirror | 0.25× speed and 1.5 real seconds per paired action. No mana payment. | Read the partner's hands, clear the clamp, then erase the barrier. A missed cast can come around again while both keep running. |

The cavern beasts and city bull are unkillable. Any cavern capture restarts the whole level with Velora and full mana. Stagger climber and tunneler warnings so the player can always escape at a walk. Never target the forced drop. A fatal mirror fall returns to the foot of the stairs. Keep all [entrance checkpoints](world.md#saves-and-checkpoints) intact.

## Checks before adjusting values

| Situation | Expected result using the proposal |
| --- | --- |
| Fire once at the deer, then stop | 20 HP remains. The player can still sneak away and restore a living deer. Three deliberate hits cost 30 mana over at least 1.2 s between the first and last shots. |
| Take one unarmored hit from each ordinary animal | 40 HP remains before Lumina, assuming no healing or other damage. With Textura for the horse and goat, 67 HP remains for 30 mana spent. |
| Climb the mountain without killing | A protected headbutt and one Terra push cost 35 mana together. All bridge moves remain available. |
| Enter the caverns with empty mana and no potions | Every movement change works. At 3.2 m/s, an 8 m starting lead gives 2.5 seconds before capture if the player stands still on a walking stretch. |
| Take a flame burst at full HP, then let the bull catch the magician | The grate leaves 80 HP. The catch returns the player to the city entrance without a cutscene, even with Textura active. |
| Spend the last mana on a heal in the city | All six workshop ignitions and every sign still work. At 5 mana per second, the next heal is affordable after 7 seconds including the recovery delay. |

Test at 30 and 60 FPS. Start with a peaceful route and empty bags. Repeat after one mistaken shot, with several misses, and after a death from low checkpoint HP. If players wait for mana at a required puzzle, fix the targeting or cost rule first. If they cannot avoid a hit after reading the warning, adjust the warning or the safe space before changing damage.
