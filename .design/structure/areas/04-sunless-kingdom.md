# 04 · Sunless Kingdom

[Design index](../../README.md) · [World map](../world.md#working-map) · [Lumina](../spells.md#lumina)

**Lumina** · Defense · RMB · Working visit budget of 20 minutes

## Chapel of Light

The Sunless Kingdom centers on a secluded hilltop chapel where people came to pray. Keep the hillside open so the player can see the rods and the seal on the chapel door from the approach.

[Lumina](../spells.md#lumina) lets the magician heal himself and revive dead animals in cleared regions. Learning it unlocks one permanent level of slow health regeneration. Nullborn cannot be healed. The region must be completable without killing anything or needing a corpse.

## Light the seal

![Chapel of Light hillside study](04-chapel-of-light.png)

[Editable plan](04-chapel-of-light.svg)

A priest kneels in prayer at the foot of the hill. The magician receives Lumina from his cupped hands while the chapel door is still locked. The first rod answers with a glow.

**Guide the light uphill along the shortest chain of links to open the chapel door.** Each hop uses the same amount of light, including the last hop to the seal. The player can pause to plan without losing light. The seal needs some light left on arrival.

**Possible story beat.** When the seal lights, the kneeling priest could become human again. This would happen as part of the restoration. The player never has to revive a person.

## Playtest layout and controls

Try 15 rods and six visible rays. The rod count, light budget and targeting controls are provisional.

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

## Open questions

- Can the player read all connections and the remaining rays from the foot of the hill, especially the last link into the seal?
- How should targeting a rod differ from self-healing or reviving an animal? Is a six-ray budget clear on the first retry?
- How can the chapel teach revival on a peaceful run? When should it point players to [teleportation](../world.md#travel-between-levels) for a return to earlier animals?
