# Encounter and movement review

[Design index](../README.md) · [Animal outcomes](nullborn.md) · [Encounter placement](encounters.md) · [Balance](balance.md)

**Revision for review.** Keep the seven maps, puzzle rules, peaceful routes and existing damage budgets. First prove that the player can see an enemy make a decision, dodge the committed attack and use the opening. The proposed numbers below are test values. The implementation findings refer to the working game tree at ee8c37a with local changes.

## What a player should experience

In the garden the deer lifts its head toward a footfall behind the flower bed. The player stops. The head follows the sound, but the body stays on the garden side. A shot changes that immediately. The deer turns, stamps twice and lowers its antlers. Its second stamp fixes the charge line. The player sidesteps. The deer passes, brakes, turns back and attacks again if the player is still exposed. That same recovery is enough time to sample red without hurting it.

**Build this encounter first.** One full-speed capture should show every beat with the HUD and sound disabled. Then listen without the picture. The second stamp, the passing hooves and the skid should each tell the player something different. Use this as the reference before applying the same machinery to the horse and goat.

## Decisions shared by the animals

Keep the existing state machine in [encounter_ai.rs](../../assets/gameplay/encounter_ai.rs). Each creature owns its patrol, territory, warning gesture, attack footprint and recovery. Give the same decision to movement, animation, audio and the cloud on the same simulation tick.

| Decision | Rule to test | What the player sees |
| --- | --- | --- |
| Patrol | Walk authored points inside the guard area. Turn before switching direction. | Head checks the next bend. Feet carry the turn. |
| Investigate | The awareness sphere admits candidates. Check view cone, height and solid cover. Footfalls supply a last heard position only. | Ears and head turn first. Approach that point at a walk. |
| Pursue | Seeing the player builds alert. A hit immediately breaks stealth and records its origin. Keep the larger chase sphere for retaining interest and a separate hard territory boundary. | Commit body weight toward the last known position. Do not track through walls. |
| Warn | Require an unobstructed approach. Aim early, then freeze the target for the last 0.5 s. | Species gesture, cloud draws inward, fragments align with the charge. |
| Attack | Sweep the moving attack shape from previous to current position. Stop at first solid cover. Allow one hit per charge. | Antlers, shoulder or horns lead. A clean sidestep remains safe. |
| Recover | Always show braking, even after a miss. Recheck sight at the end. Attack again if close, pursue if farther away, search if sight was lost. | The animal plants its feet and looks back. This is the safe interaction window. |
| Search and return | Search the last observed point for up to 3 s. Follow reachable patrol waypoints home. After 0.75 s with no progress, route around the obstacle via a visible neighbor. | Walk back without snapping, walking through cover or freezing in a corner. |

Start with a 100° field of view and the existing animal-specific radii. Compare crouched, walking and running noise at 1, 3 and 7 m, capped by territory. Velora suppresses footstep noise. Crouching reduces detection. Solid cover and the animal's facing decide whether the player is actually hidden. Keep direct sight at close range unless covered. Ignore minor changes of direction during the locked charge. Never teleport an actor in view.

For the small authored spaces, connect a few safe points around each obstacle. Reuse the same footprints for steering, line of sight, projectile hits and Terra displacement. If the last known position is unreachable, investigate the closest reachable point. Stop pursuing at the boundary. Preserve the existing saved animal results on death, travel and revival.

## Per-map direction

| Region | Implementation finding | Proposed change and acceptance check |
| --- | --- | --- |
| [Valley](../../assets/gameplay/garden.rs) | The initial sight test rejects crouching before checking occlusion. | Keep the flower-bed bypass. A crouched player in front of the nose should be noticed. Use a 1 s two-stamp tell, a straight 4 m rush and 2 s recovery. Shoot once, evade twice, hide, sample and clear. The spared deer leaves for the woods. |
| [Forest](../../assets/gameplay/forgotten.rs) | The horse patrol spans just 2.5 m in a tightly constrained strip. | Put a turning point at either end of the logging crossing. Let the horse look down the trail, toss its head for 1.2 s and gallop 6 m along it. Leave a trunk and the side loop safe. Test from both forks. The horse must never idle inside a clue. |
| [Mountains](../../assets/gameplay/mountains.rs) | Elevation samples alone cannot establish whether a boulder blocks a charge. | Use the actual quarry boulders. Sidestep into view, scrape for 1.1 s, then headbutt 3 m. A rock blocks both vision and damage. Keep the mine passage, controls, bridge and cliff edge outside the attack corridor. Test Terra from both sides. |
| [Chapel](../../assets/gameplay/chapel.rs) | This is the quiet interval between pursuits. | Clear incoming threat sounds and effects. Match the hand closing, the light transfer and the receiving rod's flash. On a failed chain, let the light recede toward the last connection. Confirm a peaceful return after using Lumina. |
| [Caverns](../../assets/gameplay/cavern_motion.rs) | Both secondary threats start at the coordinate just crossed. Constant movement can make them feel interchangeable. | Giant pressures from behind. Climber reaches ahead, braces on the lip, then sweeps the marked space. Tunneler sends a travelling crack under a lingering player. Move the warning before the strike and lock its position. Keep one walking escape and protect the final drop. No added chase length. |
| [Lake](../../assets/gameplay/lake.rs) | The far pair chooses a preferred shooter before checking its range. Its partner can stay silent. | Filter by range and pillar visibility first. Alternate eligible casters. Show the casting hand closing, bolt release, then the exposed return ring. A player should read the return with sound off, or finish without shooting at zero mana. |
| [City](../../assets/gameplay/city.rs) | An existing Echo wind-up can finish during a fresh bull charge. A blocked patrol can cycle destinations. | At launch, check the locked charge line, active jets and walkable exits. Delay the bolt when no safe lane remains. After a fountain impact, pick a reachable patrol segment. Keep the 1.5 s wind-up, one redirect, 9 m/s charge and 2.5 s recovery. Test the sign with both fire slots occupied. |

## Animation and controls

- **First person.** The hand script reuses Chroma gestures for other spells. Start with the existing TerraLift, TerraLower, LuminaHeal, LuminaRevive, TexturaWard and SpeculaReflect clips in MagicianWide. Give each a distinct anticipation, release and follow-through. Bind the gameplay event to the release frame. Move the wrist away from the wall while sliding along it. Keep aim steady and shorten recovery visually when movement takes over. Preserve the book timers.
- **Animals.** The deer has a clip controller. The horse and goat currently turn and tilt whole bodies. Check source rigs before promising a shared skeleton. Start with planted idle, walk, turn, warning, rush and brake. Drive stride phase from distance travelled. Blend the upper body into the warning while the feet settle. Stop hooves sliding at the end of a rush.
- **Caverns.** Keep the existing velocity-based character mixer. Give the giant alternating weighted steps, the climber two distinct hand contacts and the tunneler a travelling ridge. Let rock dust precede the breach. The beasts must settle into their permanent landscape poses upon clearance.
- **City.** The baked pose rocks and turns as a unit. Reuse the cavern mixer with independent aim and travel direction. Blend walk, hover, jump, landing and Ignis over a grounded shadow. Keep the target under the pointer. Show the fireball reach the furnace when the queue changes. If a click reserves a valid cast, retain its target and dependencies through travel. Give a rejected cast immediate feedback. Release the wheel without firing or changing the other slot.
- **Velora and comfort.** After recovery, replace running footfalls with a soft sustained glide in first person and overhead. Drop the staff tap during hover. Return to contact audio on landing. Use a short recoil on spell release and a separate damage response. Reduced motion keeps direction, target and hit timing intact.

## Null effect

The [deer rig](../../assets/gameplay/combat.rs) already has 3D layers, but its light fades more continuously than its combined meshes. The horse and goat each carry a single fog instance. Fix the horse's duplicated height offset before tuning opacity.

Use one game-owned effect attached once at the rib cage. Orient a loose dark core around the torso, two smaller trailing wisps toward the hips and a broken outer band of independently tumbling fragments. Leave holes around the eyes, feet and attacking silhouette. Use deep aubergine shadows and brief violet highlights. Avoid a solid violet shell. Use existing fragments and one shared material. Keep the visual bounds independent of collision.

| Moment | Motion and readability |
| --- | --- |
| Patrol | Wisps pass through each other at different rates. Fragments appear from inside the mist and disappear into it. Preserve the animal's stance. |
| Alert | A pulse travels from the head toward the shoulders. The cloud leans with the animal's turn. |
| Lock and launch | Pull the mist in so the horns or head are visible. Stretch the wake behind the animal. Keep the floor ahead clear. |
| Hit | Open a hole at the impact point immediately. Eject two chips and let the shell settle over about 0.2 s. Use remaining health to drive density, glow and fragment visibility continuously. At half health the torso should be readable. At low health leave thin wisps and a few intermittent fragments. |
| Restoration | Draw fragments into a single point and let the cloud dissipate. Reveal the actual living animal or the correct fallen state. No extra healing state or change to ending eligibility. |

In the archived Lake replay at frame 1450 the purple projectile fills the view of its caster. Thin the solid center, brighten the moving rim and show the hand opening before the bolt obscures it. Cap the screen coverage of the opaque core without shrinking the collision volume. Use a common contracting ring, cast and collapse for Lake and City Echoes. Bull exhaust and orbiting iron pieces build during its warning and fall away at restoration. The bull never uses health-based thinning. Keep the cavern silhouettes clear against blue and purple crystal. Leave the Chapel quiet.

## Verification order

1. Record the garden from the same camera before and after. Include patrol, cover, one shot, two consecutive attacks, recovery, return and the peaceful route. Compare full, half and low health from front and side.
2. Repeat cover and blocked-return tests at the logging track and quarry. Check clear, death, revival and revisit. Replay an attack at 30, 60 and 120 FPS. Contact and the locked line should agree.
3. Test each FPS spell with and without motion reduction. Then record the Caverns drop, the Lake pair with only one eligible caster, and a City crossing during a grate warning. Compare the player’s visible landing to the actual hit volume.
4. Compare GPU frame time and transparent overdraw in a close-up and from across the area. On Low remove the outer wisp and reduce fragment count first. Always retain the attack gesture, impact and safe lane.

This is a design proposal. No balance, enemy logic, animations or runtime materials were changed by this review.
