# Resources and recovery

[Design index](../README.md) · [Spells](spells.md) · [Regional progress](world.md)

## Progression rules

First arrival at each new region fills HP and mana. Carry the bag forward. Never refill on a return trip. Mana returns slowly from the start. Each newly opened region increases the recovery rate once. Revisits, retries and repeated gate interactions must never stack the increase.

Health starts without passive regeneration. Recovering Lumina grants slow health regeneration, once. Further regions only improve mana recovery. Lumina's active healing and animal revival remain separate from this passive benefit.

## Potion placement

Reserve health and mana bottle models in the world for real pickups. Keep decorative copies out of the scene. A glowing ring marks each Valley pickup. Show 1 for health and 2 for mana as the player approaches and when the count changes. A full resource never consumes a dose.

Scatter health and mana potions randomly around levels that contain killable monsters. Eligibility depends on the level's encounters. A player can collect potions while sneaking past every enemy. Killing a creature earns no drops.

| Level | Placement |
| --- | --- |
| Colorless Valley | Eligible because of the deer in the garden. |
| Crystal Caverns | No potions. All pursuers are unkillable. Test the entire escape with empty inventory. |
| Eternal City | Eligible because stationary Echoes can be dispersed. Choose quiet spots reachable without a kill. |
| Mirror Lake | Eligible because the Echoes can be destroyed. Choose reachable spots on the shore or island away from the firing lanes. |
| Heart of Creation | Use the safe area at the foot of the stairs for any pickups. Keep the lane run clear. |
| Forgotten Forest and Hollow Mountains | Eligible with the horse and goat. Test [pickup spots](encounters.md#potion-candidates) on the peaceful routes. |
| Sunless Kingdom | No pickups on the quiet chapel hill. Small animals in limbo never qualify a region. |

The rule governs placement. Use carried potions with 1 and 2 when gameplay owns the shortcuts. No required action depends on carrying one.

Randomly choose from reachable spots when the level is first entered. Keep that selection stable for the run. Check that a teleport cannot duplicate a pickup and a peaceful route can reach it. Decide how many of each type to place. On death, [restore the checkpoint](world.md#saves-and-checkpoints) for both inventory and collected pickups. Test picking up one potion, drinking another and dying. Both the bag and ground match the last permanent save. Repeat after a clear and after revival to exclude refunds.

## Working balance values

Try fixed pools of 100 HP and 100 mana. Count the starting valley as the first opened region. Time to refill assumes an empty pool and uninterrupted recovery, rounded to the nearest second.

| Regions opened | Mana per second | Seconds to full |
| ---: | ---: | ---: |
| 1 | 2.0 | 50 |
| 2 | 2.5 | 40 |
| 3 | 3.0 | 33 |
| 4 | 3.5 | 29 |
| 5 | 4.0 | 25 |
| 6 | 4.5 | 22 |
| 7 | 5.0 | 20 |
| 8 | 5.5 | 18 |

Try pausing recovery during mana use and resuming one second afterward. With Lumina, try 1 HP per second after five seconds without damage.

| Potion | Key | Immediate effect | Carry limit |
| --- | --- | --- | ---: |
| Health | 1 | Restore 50 HP | 3 |
| Mana | 2 | Restore 50 mana | 3 |

## Test before locking values

Check repeated misses, back-to-back uses of Lumina and the entire cavern chase with empty mana. Try the [proposed spell costs and potion rules](balance.md) against both a peaceful and a fighting route.
