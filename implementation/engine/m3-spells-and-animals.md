# M3 · Shared spells, combat and animal restoration

[Plan](README.md) · [Requirements](engine-requirements.md) · [Spells](../../.design/structure/spells.md) · [Nullborn](../../.design/structure/nullborn.md)

**Gameplay systems** · Planned · Depends on [M2](m2-valley.md)

Turn the village implementation into reusable game rules. Verify every spell in a small test scene before populating the remaining regions.

## Implementation

1. Build a shared cast sequence for input, equipped slot, sprint exclusion, target classification, resource check, execution, feedback and cooldown. Distinguish a free puzzle operation from a paid combat cast. Use [balance values](../../.design/structure/balance.md) as configurable test data.
2. Wire Chroma, Terra and Ignis to attack. Wire Textura, Lumina and Specula to defense. Velora and Aeternum occupy no wheel slot. Bind active attack to crystal color and defense to shaft aura. Test all nine equipped pairs in the fixture.
3. Start at 100 HP and mana for tuning. Trial mana recovery at 2 per second, increasing by 0.5 on first arrival in each later region. Enable a single passive healing tier after Lumina. Test the initial three-per-type potion cap and automatic collection.
4. Build perception, warning, committed attack, recovery and loss of pursuit around the supplied deer, horse and goat motions. Keep patrols and knockback on reachable ground. Preserve identity, alive/dead and death location. Use clearance to choose hostile, animal or corpse presentation.
5. Bind the bull, pursuers and pure Null Echoes to separate encounter policies. The bull and pursuers cannot die. Echoes can disperse. None can add an animal death. Validate feedback for each category.

## Acceptance checks

- [ ] Exercise all casts at full and empty mana. Every required environmental operation remains possible. Cancel a heal on damage or Q without charging for an incomplete channel.
- [ ] Spare, wound, kill and revive an ordinary animal in separate runs. Lumina only revives a dead animal in a cleared region. Repeating the cast has no additional reward.
- [ ] Test full inventory, a potion at full HP, local puzzle reset, death and a revisit. No duplication or second mana-rate increase occurs.
- [ ] Launch and retire repeated effects and projectiles. Reuse cannot retain a target, prior owner, trail or expired collision contact.
- [ ] Test all nine pairs. Allow attacks during Textura alone among held defenses. Protect puzzle shots, check permanent swatches, temporary mixes and removable tints. Verify zero-cost revival and no accidental attacks through a clue.

## Handoff

Return a spell and target test matrix, reusable encounter definitions and fixtures for every animal outcome. Feeds [M4](m4-forest-to-chapel.md).
