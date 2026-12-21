# Nullborn and animals

[Design index](../README.md) · [Story](story.md) · [Endings](finale.md)

## The encounter

The Valley deer guards the garden. Hitting it breaks stealth and provokes repeated charges while the magician stays in sight and within reach. Each warning fixes a target the player can dodge. The deer returns to guard when the magician escapes. Layer moving dark violet 3D clouds around the animal with independently orbiting fragments. Each hit weakens the effect. The animal becomes easier to see as the cloud thins.

A Nullborn attacks the magician. Its outline and motion resemble an animal. Through the silhouette the player sees disjointed objects, drifting black mist and empty space. Distorted calls can hint at the species. Preserve enough of the shape for the player to recognize the animal after the puzzle.

[Small animals in limbo](encounters.md#animals-in-limbo) remain suspended until Aeternum. They never become Nullborn.

Each animal affected by Null has one persistent life value, **alive** or **dead**. The region's cleared flag determines its form. There is no persistent wounded state.

| Life | Before the puzzle is solved | After the puzzle is solved |
| --- | --- | --- |
| Alive | Hostile Nullborn | Living animal |
| Dead | Collapsed fragments at the death site | Bloody animal corpse at the same site |

## Damage cues

As hits reveal the animal, let it hesitate or retreat briefly. Never add a persistent wound state. Track health internally during encounters. Show damage through gaps in the creature's silhouette and fragments breaking away. Keep its animal outline legible. If the creature survives until restoration, it returns as a living animal even if the magician hit it earlier.

Check the [nonlethal spells](spells.md#combat-rules) near hazards. Test Terra near ledges and Specula against incoming magic so a player choosing a peaceful route can rely on both spells.

Keep combat simple. Leave out critical hits, weapon upgrades, damage scaling and experience points.

## Rules for restoration

1. The puzzle clears the region regardless of how many creatures survive.
2. On clearance, keep each creature's identity and life value. Show the appropriate animal form.
3. Before reunion, Lumina can revive a dead animal in a cleared region. Save the revival immediately. A living animal is ineligible.
4. Lumina cannot heal a Nullborn. At reunion, [lock the outcome](finale.md#working-ending-check). After that, fallen animals remain dead.
5. Revisiting the area should preserve the outcome. Save design must account for location, life and regional clearance.

## The first deer

The first encounter comes after the player finds Chroma. A hostile deer-shaped Nullborn stands near the red paint in the [village garden](areas/01-colorless-valley.md#deer-in-the-garden). Test both fighting with Chroma and sneaking past with C. The paint must be accessible in either case. Test the [initial detection and combat values](balance.md#ordinary-nullborn) before settling the encounter trigger.

## Pure Null creatures

**Mirror Lake introduces hostile fragments of Null that fire magic the player can reflect with Specula.** Nothing alive is trapped inside them. They leave no corpse, have no Lumina target, drop no loot and never enter the [ending check](finale.md#working-ending-check).

**Working name · Echoes.** A broken ring of dark mirror shards hangs above an empty sleeve and three long fingers. There is a hole through the middle where a face should be. Through it the player can see the lake. Use the same shape for a [ranged attacker at the lake](areas/06-mirror-lake.md#one-reflection-too-many) and a [possible rushing variant on the stairs](areas/08-heart-of-creation.md#the-three-lane-ascent).

- **Watch.** Float between two points over the water. When the magician raises the staff, the hand makes the same gesture a beat late. Keep the creature's origin a secret until the mirror reveal.
- **Aim.** Stop moving. The fingers close and the fragments form a circle. A dark bolt with a bright rim gathers in the opening. The silhouette should communicate the warning without sound or color.
- **Fire.** Open the hand and launch one straight bolt at the player's last position. Keep the ring open and stationary long enough for the bolt to travel out and back.
- **Recover.** A bolt returned through the ring collapses the whole creature inward. On a miss the fragments separate and drift to the next position. Stop attacking when the player leaves the crossing or reaches a bell aiming spot.

Use the [balance proposal](balance.md#pure-null-encounters) for values. The same attack, wait and collapse motions can serve both encounters. The stair variant flies at the player in place of firing a bolt.

## Cavern pursuers

The [Crystal Caverns chase](areas/05-crystal-caverns.md#the-chase) begins with one giant Null creature. A new beast joins every subsequent section while all previous beasts keep chasing. None can be killed. Any capture restarts the encounter at the cavern entrance with Velora and full mana.

**Working roles.** The giant pressures from behind, a climber strikes the magician's last position from above, and a tunneler breaches the road from below. Separate their attack windows so a safe path always remains. Keep these threats separate from the animal life rules. These are pure Null. After clearance the giant becomes boulder steps, the climber becomes a stone arch and the tunneler leaves a passage.

## Eternal City bull

A huge, nearly blind bull-shaped Nullborn made of iron, roof tiles, smoke and chains prowls the [city streets](areas/07-eternal-city.md#street-hazards). It signals a charge toward the spot where the magician cast Ignis. If Ignis rings an iron sign, the bull charges the point of impact instead. Take cover or use the decoy. The bull cannot be killed. Restoring the city returns it to an ordinary bull.

## Working creature families

Use one configurable behavior model for the four large animals. Validate available animations before adapting rigs.

| Encounter | Movement and warning | Peaceful solution |
| --- | --- | --- |
| Deer at the [red bucket](areas/01-colorless-valley.md#deer-in-the-garden) | Walk a larger loop along the garden apron behind the flower beds. Lift the head to investigate. Stamp twice, lower the antlers and charge in a straight line. | Crouch behind the bed during the patrol or step aside after the second stamp. Use the recovery to sample red. |
| Horse at the second [forest fork](areas/02-forgotten-forest.md#the-maze) | Walk the logging track. Turn the ears toward a disturbance, toss the head and bolt along the track toward the crossing. | Watch from behind a trunk. Let it gallop past and cross behind it, or take the loop. |
| Goat on the [quarry approach](areas/03-hollow-mountains.md#working-route) | Guard a broad patch of level rock. Sidestep to face an intruder, scrape a hoof and make a short headbutt. Stay off the moving bridge. | Wait for the turn, take the mine route or push it aside with Terra. Keep the whole exchange clear of lethal drops. |
| Bull in the [city](#eternal-city-bull) | Reuse the deer's committed charge on a larger scale. Ignis sets the destination. The bull needs space to turn and time to recover. | Ring an iron sign, then move behind the fountain. |

Place the horse beyond the first safe fork and keep it away from the ancient tree where the player opens the book. The goat belongs on the optional cliffside route after the two Terra lessons. Test one creature at a time. Keep the chapel quiet. Reserve the lake crossings for [pure Null creatures](#pure-null-creatures). Keep the [cavern chase](#cavern-pursuers) scripted and the [mirror partner](third-person-views.md#the-mirror-sequence) on the shared obstacle sequence.

Use the [placement plan](encounters.md#first-visit) to test each safe route and [potion location](encounters.md#potion-candidates). A kill never earns loot.

## Proposed behavior and locomotion

Give ordinary Nullborn one simple routine. Keep these reactions local to the encounter. Only life and restoration determine which animal the player sees on a return visit.

1. **Roam.** Walk between two or three points, stop for a familiar animal habit and turn the head before turning the body. This creates a predictable opening to pass.
2. **Investigate.** A sound makes the animal face its source and approach the last place it heard the player. Crouching is quiet, walking carries a short distance and ordinary sprinting carries farther. Velora has silent footfalls. A clear view still exposes the magician. Solid cover breaks sight. Investigate magical impact sounds at the hit point. A harmless splash can distract a patrol. Follow the bull's specific Ignis and sign rules in the city.
3. **Warn.** On spotting the player, close to attack range inside the animal's territory. Show the warning through posture as well as sound. Lock the attack direction during the final part of the warning to leave time for a sidestep.
4. **Attack and recover.** Move along the chosen line. Stop at cover, the edge of the territory or the end of the attack. A single attack can hit once. Give the player time to move past while the creature regains its footing.
5. **Search and return.** After losing sight, check the last known position once. If the player stays hidden, return to the patrol. Never follow through a loading path or into a protected reading spot.

**Garden timing to test.** Try one second for the two stamps, a charge of up to four metres and two seconds to recover. Treat the sound of paint sampling as a reason to look toward the bucket. Give a hidden player time to slip away. Test with no potions, no armor and no damage to the deer. Then repeat after one Chroma hit and check that escape is still possible.

**Movement reuse.** Try idle, walk, fast movement and one species-specific warning. Use the fast movement for both approach and attack, with a short head or shoulder movement at contact. Match stride to ground speed. Keep the creature's feet and warning pose readable through its shifting outline. Reuse each animal's own motion after restoration. Check animation availability before committing to any shared rig.

**Restoration.** Cancel attacks and contact damage the moment the puzzle clears, even in mid-charge. A surviving or revived deer leaves the garden, walks through the open northern gate and settles along the woodland road outside the village. Keep a fallen deer at its death site unless revived before reunion. Keep animal paths on reachable ground, outside gates and moving puzzle pieces. Let living animals breathe and move before Aeternum while the surrounding world remains still.

## Restored behavior

Let the deer graze near the woodland road, the horse trot alongside, the goat watch from a rock and the bull rest beside the fountain. Reuse a small reaction when painted. Disable damage to restored animals and prevent them blocking the path.

Use stationary Echoes in the city and rushing ones on the stairs. When attacks overlap, delay an incoming shot if it would close the only escape. Keep flame timing predictable. Test peaceful and fighting routes, recovery from one hit and return access to each fallen animal.
