# 07 · Eternal City

[Design index](../../README.md) · [World map](../world.md#working-map) · [Ignis](../spells.md#ignis)

**Ignis** · Attack · LMB · Working visit budget of 15 minutes

## The lamplighter's ember

At the gate, recover Ignis from the last ember in the lamplighter's lantern. The [camera moves overhead](../controls.md#eternal-city-camera) for the entire city and returns to first person on exit. Alleys connect the workshops around a market, a broken fountain and an arcade. The [overhead movement design](../third-person-views.md#eternal-city) keeps the bull, grates and casting direction readable together.

![Eternal City streets and hazards](07-eternal-city.png)

## Keep two fires burning

Each new fire needs the right workshops burning **at the moment of ignition**. Check the prerequisites first. If they are met, light the new fire and extinguish the oldest when the total would exceed two. A lit workshop keeps burning until displaced, even after its source goes out. Lighting the clock tower restores the city.

| Building | Location | Fires needed to ignite |
| --- | --- | --- |
| Coal oven | Bottom | None |
| Foundry | Left | Coal |
| Glass kiln | Right | Coal |
| Clockmaker | Upper left | Foundry |
| Lamp shop | Upper right | Foundry and Glass |
| Clock tower | Top | Clockmaker and Lamp |

**Shortest solution.** Coal → Glass → Foundry → Lamp → Clockmaker → Tower. The trick is to light Glass before Foundry. When Lamp lights, Glass goes out. Foundry survives long enough to ignite Clockmaker. Lamp and Clockmaker can now power the tower.

**Wrong order.** Coal → Foundry → Glass → Lamp leaves Glass and Lamp burning. Clockmaker needs Foundry, so the attempt fails and both fires stay as they were. Relight Coal to start rebuilding the sequence. As a working rule, hitting an already lit workshop leaves its place in the queue unchanged.

## Street hazards

The [bull](../nullborn.md#eternal-city-bull) cannot be killed. Watch its charge warning, then move behind cover or ring an iron sign with Ignis to draw it away. The sign leaves both fires unchanged. If the bull catches the magician, [death returns him to the gate](../world.md#failure-and-retry) without replaying the introduction.

Bursts of flame erupt from street grates. Try a flicker before each burst, a quiet gap for crossing and the option to jump a jet. Test the timing alongside the bull's charge so the player can spot an escape. Keep these active hazards distinct from the still ambient flames that await Aeternum.

**Working layout.** Test a single grate in the western alley and two alternating grates in the eastern arcade. Leave a stone landing between the two bursts. Let the player clear a jet with Space or wait out a burst. The broken fountain blocks a charge. Keep a way around it open even when the grates fire. The bull survives all hazards.

Give the older fire a sputter and falling embers. Keep the new one steady and inactive furnaces dark. Repeat the age order on the Grimoire. Leave a safe path between a charging bull and each returning spell. Offer designated Terra cover, Ignis, reflection and a peaceful bypass. Allow Specula to deflect directional bursts. Place two potions in safe candidate spots.

## Afterimages

The foundry holds heat just long enough to remember a movement. In each side arcade a dormant copy of the magician waits in the glow. Cross the street, turn a corner and cast where one can see you. Lighting Glass or the Foundry for the first time in the current pair can also wake a copy. Listen for the glass note, the second footfall and the tap of a staff behind you.

- **Follow the coals.** The burning magician repeats 0.6 seconds of the route you took, including the turn. It must have a clear trail. Casting from a standstill or directly at a watcher keeps it at the arcade.
- **Leave the mark.** The ring closes on the place where you cast. The copy plants its feet for 0.3 seconds and sweeps its staff. The shot travels through that spot. Step across the line, raise Specula toward the caster or let a charging bull cross it. The bull stumbles and survives.
- **Turn it back.** Follow the heat to the copy's new position. A successful return finds that position. Ignis or three Chroma hits can disperse a copy. No kill is required to light the tower. When a charge would seal the last escape, hold the shot.

## Restoration

When the tower lights, the bull becomes an ordinary living animal. The way to the Heart of Creation opens.

**Restored state.** Light the streetlamps and distant windows. Shut down the flame grates. Let the player notice that the new flames hold their shape and the tower clock still reads one minute to midnight.
