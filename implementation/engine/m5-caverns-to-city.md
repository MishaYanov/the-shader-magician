# M5 · Caverns, lake and city

[Plan](README.md) · [Requirements](engine-requirements.md) · [Caverns](../../.design/structure/areas/05-crystal-caverns.md) · [Lake](../../.design/structure/areas/06-mirror-lake.md) · [City](../../.design/structure/areas/07-eternal-city.md)

**World and encounters** · Planned · Depends on [M4](m4-forest-to-chapel.md), [H](h-reflected-targets.md)

Play from the chapel exit to the Heart’s first step through a side-scrolling chase, a first-person reflection puzzle and a top-down pursuit.

## Implementation

1. **Crystal Caverns.** Integrate the gemcutter’s stone, floating book, practice ledge, blue and purple crystal sets, giant, climber and tunneler. Ease camera lead into a run and back to rest. Stagger attacks. Cover the deliberate floor drop with one uninterrupted view. Keep the hourglass before the chase.
2. **Mirror Lake.** Restore FPS presentation at arrival. Take Specula from the reflection. Use the validated lake technique for three bells. The island pillar blocks light and bolts. Introduce one Echo on the first span and two alternating on the far span. Leave bell aiming areas safe. Place the fishing float by the hut.
3. **Eternal City.** Use overhead aim, the lamp ember, duty book, workshop dependencies and two ordered fire slots. Light a valid workshop before evicting the oldest fire. Make the iron sign redirect the bull without modifying either slot. Pair grate warnings with visible seams.
4. Integrate the regional cameras, sounds and passive world effects on both first entry and peaceful revisits. Return to first person before the Heart. Keep potions out of the caverns. Place two in the city because stationary Echoes can be dispersed. Keep a safe route through overlapping threats.

## Acceptance checks

- [ ] Hold Shift through blue to land on purple. A capture in the last section returns to the entrance with Velora and full mana. Only the giant starts the next chase.
- [ ] Solve the bells by dodging every shot at zero mana. Then reflect a bolt through an Echo. Neither affects the animal outcome. A lake reset removes spans only after returning the player to safety.
- [ ] Coal → Glass → Foundry → Lamp → Clockmaker → Tower succeeds. Swap Glass and Foundry, observe the failed dependency and recover without resetting the level.
- [ ] A direct bull catch restarts the city. A grate hit alone deals ordinary damage. After clearance, the bull survives, grates stop and ambient flames remain frozen until reunion.
- [ ] Keep crystal support through Q. Restore the stair, arch and passage formed by the three beasts on every return. Verify the city’s two fire positions on the book, including when sound is muted.

## Handoff

Return three completed regions and clips showing the crystal drop, pillar obstruction, bull redirect and calm revisits. Feeds [M6](m6-heart-and-endings.md).
