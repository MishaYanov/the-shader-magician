# 03 · Hollow Mountains

[Design index](../../README.md) · [World map](../world.md#working-map) · [Terra](../spells.md#terra)

**Terra** · Attack · LMB · Working visit budget of 15 minutes

## Level the crossing

Terra teaches a **fixed-width sliding window**. Move the aim point along a row of stone columns. Every cast changes exactly three neighbors by the same amount. The player learns to cancel overlapping changes until the whole path sits level with its landings. The route requires neither Textura nor a kill.

1. Equip Terra and aim at the middle column of a group of three. A ghost preview shows all three proposed heights. An end column cannot be the center.
2. Scroll up to select raise or down to select lower. The preview changes before the stones move.
3. Click LMB to move all three columns up or down one step. Environmental casts cost no mana.

Use the level of the landings as the visual clue. Show which tops sit high, low or flush through their silhouettes and a continuous edge line. Keep letters and height values in the design notes. A mistaken cast can be reversed by casting the opposite direction on the same group. A reset restores this crossing's starting heights.

## Working route

![Hollow Mountains route](03-hollow-mountains.png)

[Editable route plan](03-hollow-mountains.svg)

- Enter from the Forgotten Forest. In the Sculptor’s Cave, find Terra in the heart of an unfinished giant.
- At the Ancient Quarry, raise a whole group. At the Mine Entrance, learn how a second cast cancels the overlap.
- Choose the cliffside trail or the mine passage. Both rejoin at the Puzzle Overlook, where the player can see the full Broken Bridge.
- Level the bridge and cross to the Summit Gate toward the Sunless Kingdom.

## Designer walkthrough

Read the columns from left to right. Zero is level with the landing. `ABC+` means aim at B and raise A, B and C together. `BCD-` means aim at C and lower B, C and D. The puzzle checks the final heights, so any order that reaches all zeros works.

| Crossing | Starting heights | Example solution | Minimum casts |
| --- | --- | --- | ---: |
| Ancient Quarry | `[-1,-1,-1]` | `ABC+` | 1 |
| Mine Entrance | `[-1,0,0,1]` | `ABC+` → `BCD-` | 2 |
| Broken Bridge | `[-1,0,0,0,0,0,1]` | `ABC+` → `BCD-` → `DEF+` → `EFG-` | 4 |

At the Mine Entrance, the first cast gives `[0,1,1,1]`. The second brings the last three columns back to the landing height. The bridge asks the player to use this idea twice.

![Terra bridge solution](03-terra-bridge.png)

[Editable bridge study](03-terra-bridge.svg)

| Bridge state | A | B | C | D | E | F | G |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Start | −1 | 0 | 0 | 0 | 0 | 0 | +1 |
| After `ABC+` | 0 | +1 | +1 | 0 | 0 | 0 | +1 |
| After `BCD-` | 0 | 0 | 0 | −1 | 0 | 0 | +1 |
| After `DEF+` | 0 | 0 | 0 | 0 | +1 | +1 | +1 |
| After `EFG-` | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

The first pair cancels at B and C, moving the deficit from A to D. The second pair cancels at E and F, moving that deficit to G where the extra step absorbs it. All 24 orders of these four casts solve the bridge.

## Traversal and open decisions

Keep visible stone tops and walkable collision together through movement and reset. Let players preview, reverse and reset from safe ground. Test a fall, an accidental change underfoot and the return crossing.

Confirm the route and decide how reset and fall recovery work. A goat or bear Nullborn, a return shortcut and a visible change to the surrounding mountains on restoration are working ideas. Choose what changes when the bridge is level.
