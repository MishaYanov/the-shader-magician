# 05 · Crystal Caverns

[Design index](../../README.md) · [World map](../world.md#working-map) · [Velora](../spells.md#velora)

**Velora** · Passive · Shift · Working visit budget of 15 minutes

## Side-scrolling route

The whole cavern uses a [side-scrolling view](../controls.md#crystal-caverns-camera). The working route runs left to right with the giant closing in from behind. Let the player see how each new surface lines up with the next landing. The last drop should be readable before the magician commits. See the [side camera and hover poses](../third-person-views.md#crystal-caverns).

## Two movement states

Velora upgrades Shift automatically. Walk to stay in the ordinary state. Hold Shift to [hover just above the surface](../controls.md#velora-on-shift) and release it to walk again. Use the change in posture to read which crystals are solid. The hover needs a supporting surface. The same crystal can hold the magician up as a bridge or block the magician as a wall.

| Surface | Walking | Magical sprint |
| --- | --- | --- |
| Blue crystal | Solid | Pass through |
| Purple crystal | Pass through | Solid |
| Basalt | Solid | Solid |

This [two-state machine](../puzzle-concepts.md) lets the player predict the next step. Basalt is a dependable place to change state.

## The chase

The chase builds across the caverns. The giant starts alone. Each new section adds one [unkillable beast](../nullborn.md#cavern-pursuers), and every earlier pursuer stays in the chase. Escape through movement alone. There is no countdown.

There are [no potion pickups](../resources.md#potion-placement) and no checkpoints between sections. If any beast catches the magician, he dies and returns immediately without a cutscene to the [cavern entrance](../world.md#saves-and-checkpoints) with Velora and full mana. The camera stays side-on. The chase starts again with the giant alone.

## Working route

![Crystal Caverns side view](05-crystal-caverns.png)

Find Velora in a gemcutter's unfinished stone. Give the player a safe stretch to test both crystal types before crossing a clear chase threshold. Try three sections in a longer geode. The count, beast names and attack patterns are working ideas.

### 1. The giant

The giant closes in from the left. Sprint through a blue wall on basalt, release Shift on the far side and walk across the blue bridge. On the next basalt landing, hold Shift to sprint across the purple bridge.

### 2. The ceiling climber joins

Release Shift on basalt and walk through a purple wall. The giant keeps coming. Over a wide stretch of basalt, the climber marks the magician's position, then strikes that spot after he has time to move away. Follow with another blue bridge at a walk and a purple bridge at a sprint. Give each change of pace its own basalt landing.

### 3. The tunneler joins

Cracks spread across a marked stretch of road before the tunneler breaks through. Leave time to move past the warning. Show all three beasts for the final escape. Walk onto the blue floor and start sprinting to drop through it. Keep Shift held in the air, land on the broad purple shelf and sprint to basalt beyond their reach.

## Working retry and safety rules

- Stagger the ceiling strike and ground breach. Keep required landings and the final drop clear. Test that a player at walking speed can escape each warning without the giant cutting off the only route.
- On retry, check that earlier progress and animal outcomes survive without an ending penalty.
- Give the player wide basalt landings and a view of the shelf below. Test the drop at different speeds. It should need no precise jump or midair switch.
- Test the [free hover](../balance.md#spells) with empty mana and no potions. Check that a state change inside a wall cannot trap the magician.
- For an unintended fall, test a lower basalt landing the player can reach while still being chased. Keep the deliberate drop distinct from a missed bridge. A full restart always returns to the entrance.
- Try parallel stripes on blue crystal and diamonds on purple. Test the route in grayscale. Telegraph pursuit through sound and visible movement.

## Pace and return route

Target about one minute from the giant waking until the player reaches safety below the final drop. The opening practice stretch is untimed. Six gold ridges break up the crystal runs with jumps. The second section adds three marked climber attacks. The third alternates five breach and climb warnings with less room to outrun the giant. Allow the rest of the visit for safe practice, exploration and retries. Opening Q keeps the current crystal support until fresh movement input. The pursuit continues.

As translucency returns the giant settles into boulder stairs out of the lower shelf, the climber becomes a natural arch and the tunneler leaves an underground passage. Verify traversal in both directions without a chase.
