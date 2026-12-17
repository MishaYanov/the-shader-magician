# 04 · Sunless Kingdom

[Design index](../../README.md) · [World map](../world.md#working-map) · [Lumina](../spells.md#lumina)

**Lumina** · Defense · RMB · Working visit budget of 20 minutes

## Chapel of Light

The Sunless Kingdom centers on a secluded hilltop chapel built by the magician. Keep the hillside open so the player can see the rods and the seal on the chapel door from the approach.

[Lumina](../spells.md#lumina) lets the magician heal himself and revive dead animals in cleared regions. Learning it unlocks one permanent level of slow health regeneration. Nullborn cannot be healed. The region must be completable without killing anything or needing a corpse.

## Light the seal

![Chapel of Light hillside study](04-chapel-of-light.png)

[Editable plan](04-chapel-of-light.svg)

A stone statue of a priest kneels in prayer at the foot of the hill. The magician receives Lumina from his cupped hands while the chapel door is still locked. The first rod answers with a glow.

**Guide the light uphill along the shortest chain of links to open the chapel door.** Each hop uses the same amount of light, including the last hop to the seal. The player can pause to plan without losing light. The seal needs some light left on arrival.

When the seal lights, the doors open and sunlight reaches the valley. The statue remains stone.

## Playtest layout and controls

Use six visible rays. Start testing with 15 rods. Give Lumina limited reach so players walk uphill with the light. Preserve sight of the network from below.

1. Look uphill from the priest. Aim Lumina at a rod linked to the current one and use RMB to send the light there. Only connected targets respond. Each rod has two or three links.
2. Remove one ray per hop, regardless of distance. Transfers spend no additional mana.
3. Reach the seal with at least one ray left to open the door. If the last ray goes out, even at the door, let the light return to A with all six rays for another attempt.

## Designer check

The letters belong on the plan. Each link works in both directions. These three chains and three cross-links define the proposed network.

| Connections | Hops to the seal | Result from six rays |
| --- | ---: | --- |
| A–B–F–I–M–Seal | 5 | One ray remains. The door opens. |
| A–C–G–J–K–N–Seal | 6 | The straight central route fades at the door. |
| A–D–E–H–L–O–Seal | 6 | The light goes out at the door. |
| C–E, F–J, K–L | | Extra links between chains |

This is an [unweighted shortest-path puzzle](../puzzle-concepts.md). Breadth-first search verifies that A → B → F → I → M → Seal is the only five-hop solution. The player can compare routes by counting visible links. No knowledge of the algorithm is required.

## Checks

On exhaustion the light alone returns to A. Check that each legal connection is reachable on foot, that an invalid rod never triggers healing and that the book describes revival even on a peaceful route. After clearance allow return travel to earlier animals.
