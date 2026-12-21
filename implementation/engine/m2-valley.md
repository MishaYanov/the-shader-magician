# M2 · Colorless Valley vertical slice

[Plan](README.md) · [Requirements](engine-requirements.md) · [Valley](../../.design/structure/areas/01-colorless-valley.md) · [Encounters](../../.design/structure/encounters.md)

**Gameplay and level design** · Planned · Depends on [M1](m1-magician.md), [E](e-entrance-saves.md), [F](f-ui-and-accessibility.md), [G](g-restoration.md), [I](i-audio-lifecycle.md)

Deliver one complete region that demonstrates the game’s central promise. A recovered spell solves a puzzle and permanently changes the world.

## Implementation

1. Stage the opening with the leaf, broken sanctuary and scrambled book. Set the first entrance checkpoint. Give control back in the same place whether E skips or the sequence ends.
2. Assemble the irregular courtyard, statue, bench, workshop, garden and exit. Use F on the unfinished painting to acquire Chroma. Start with no sampled paint. Show a page in the book without opening it automatically.
3. Wire yellow at the bench, blue at the workshop and red in the garden. LMB samples then paints. Match crown, cloak and flower by their visible details. Keep targeting independent of color perception. Provide no automatic answer after a miss.
4. Integrate the actual deer patrol, warning, charge, stealth cover and collapse. Scatter the proposed two potions among valid slots once. Let the player return to the statue by either route.
5. On success restore color, resolve the deer and open the gate. Walk through the loading path into the forest entrance. Exercise a return through the test harness without granting premature player travel. Include all intended village casts, UI, animation, sound and effects.

## Acceptance checks

- [ ] Complete at zero mana with no kill. The living deer walks through the open gate toward the forest and grazes along the woodland road. The small mouse remains suspended.
- [ ] Kill the deer, finish and return. The body remains where it fell. Die before clearance in another run. Restart at the sanctuary without Chroma, without the intro and with the original deer.
- [ ] A failed color set resets only the seals. A miss keeps the sample. Repaint without consuming a combat resource.
- [ ] Check the first visible frame on return, potion identities and Continue after a process restart. Verify no duplicate reward and no raw missing-material flash.
- [ ] Quit before leaving the cleared courtyard and reopen at the sanctuary. Verify saved color, gate, deer and inventory. Die before clearance with a discovered swatch. Keep the swatch, lose Chroma and recover it at the canvas.

## Handoff

Return an independent Player build, peaceful and lethal saves, restoration captures and a short first-time playtest report. Record results for the [early fixtures](../../.design/next-steps.md#early-mechanical-tests). Resolve blockers and pass the village before building later regions. Feeds [M3](m3-spells-and-animals.md).
