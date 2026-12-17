# M4 · Forest, mountains and chapel

[Plan](README.md) · [Requirements](engine-requirements.md) · [Forest](../../.design/structure/areas/02-forgotten-forest.md) · [Mountains](../../.design/structure/areas/03-hollow-mountains.md) · [Chapel](../../.design/structure/areas/04-sunless-kingdom.md)

**World and puzzles** · Planned · Depends on [M3](m3-spells-and-animals.md)

Connect the forest, mountains and chapel. Finish with a reason to revisit the village and a way to do so.

## Implementation

1. **Forgotten Forest.** Place the woodcarver’s relief, three forks, looping detours and ancient tree. Textura copies the carving into the book. Hold RMB to reveal markings. Test releasing and reapplying Textura after Q. Press F while revealing the chosen carving. Keep discovered sketches and open the root shortcut. Target ten minutes. Keep the horse at the second fork and preserve the swallow beside the tree.
2. **Hollow Mountains.** Teach three-column raising and lowering on supported stone boxes. Preview the selected group and direction. Include both the goat shelf and mine bypass. Keep the bridge and level reset independent.
3. **Sunless Kingdom.** Recover Lumina from the priest statue. Walk uphill between transfers. Keep the hill quiet. Route rays between linked rods, consuming one per hop. Show the remaining supply. Give an aimed rod priority over a corpse and self-heal.
4. Wire the illustrated Atlas, region status and return ribbon. Travel from a restored area to another restored region or back to the furthest entrance. Keep the garden, forest track and goat shelf reachable for revival. Include the optional whistle, stone ear and chisel, introduction and restoration sounds.

## Acceptance checks

- [ ] Read the original carving, choose a wrong one, then finish without crossing the maze again. The first fork and reading area stay safe.
- [ ] Reject any move outside −1 to +1 as a group. On the proposed bridge, ABC+, BCD−, DEF+, EFG− produces a level crossing. Test all 24 orders and reset while standing near a moving stone.
- [ ] With six rays, A–B–F–I–M–Seal succeeds with one remaining. A–C–G–J–K–N–Seal resets the light at A. The magician stays on the hill.
- [ ] Return to the village after the chapel. Revive a dead deer and quit immediately. Verify the same living deer after a separate trip with travel and reload. Repeat with all animals alive from the start. Both routes advance.

## Handoff

Return three connected regions, puzzle traces, the restored village comparison and a committed revival save. Feeds [M5](m5-caverns-to-city.md).
