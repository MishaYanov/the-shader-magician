# 01 · Colorless Valley

[Design index](../../README.md) · [World map](../world.md#working-map) · [Chroma](../spells.md#chroma)

**Chroma** · Attack · LMB · Working visit budget of 15 minutes

## Role in the journey

The magician wakes in the ruined sanctuary with a scrambled book. The gray valley introduces movement, the first spell, an animal-shaped attacker and the first restoration.

Teach casting without a defensive spell. Let the player solve the color puzzle without killing. The first encounter must read differently after the [animal reveal](../story.md#the-first-reveal).

## Road to the village

The journey from the ruined sanctuary to the village teaches [movement](../controls.md). The player learns to look with the mouse, walk with WASD, jump with Space, crouch with C and run with Shift. This is the ordinary run available before Velora. The whole route works without magic. The sanctuary, road, arrival in the square and first interaction at the bench are safe.

**Working route.** Turn through a narrow broken doorway, step up a shallow stair, jump a gap in the paving and crouch beneath a fallen beam. A missed jump lands on a lower path that rejoins the road. Give the player a clear stretch to sprint toward the village and room to slow down at the bench. Test the [movement model](../controls.md#working-movement-model) before fixing distances.

## Village courtyard

[Courtyard plan](01-courtyard.svg)

![The artist’s courtyard](01-courtyard.png)

The road enters from the lower edge of the plan. Long building fronts, angled corners and a couple of shallow recesses give the village square an uneven outline. A painted statue stands in the middle. The sealed exit gate and its three shaped seals face the entrance from across the square.

In front of the statue, the artist's bench holds an unfinished painting and one yellow paint bucket. **The magician finds Chroma in the unfinished painting.** Keep the bench visible from the approach and the statue's crown, cloak and flower visible above it from the player's point of view.

**Working placement.** The workshop opens onto the left side of the square and the garden meets it on the right. Let the player walk all the way around the statue. Stepping to either side should bring the gate and seals into view.

## Paint buckets and seals

An artist painted a statue and left paint buckets behind. [Chroma](../spells.md#chroma) doubles as a color picker. Both steps use the attack button.

1. Shoot into a paint bucket with LMB to sample its color.
2. Aim at a seal and fire the next shot with LMB to paint the seal that color.

## Reading the statue

Match each painted detail on the statue to the same shape on a seal. The detail's color tells the player which bucket to sample.

| Statue detail | Seal shape | Paint color | Working bucket location |
| --- | --- | --- | --- |
| Crown | Crown | Gold (yellow) | On the artist's bench |
| Cloak | Cloak | Blue | At the workshop on the left |
| Flower | Flower | Red | In the garden on the right |

The bench holds a single bucket. Its yellow paint supplies the gold of the crown. Sample the buckets in any order. Match all three seals to open the gate.

See the [valley asset list](../assets.md#colorless-valley).

## Deer in the garden

After recovering Chroma, the player meets the first hostile Nullborn, a deer-shaped mass near the garden's red bucket. Fight it with Chroma or press C to crouch and sneak past it. Either way, sample the red paint and shoot the flower seal. Clearing the valley never requires a kill.

![Garden encounter and suggested sneak route](01-garden-encounter.png)

[Garden plan](01-garden-encounter.svg)

**Working route.** Crouch around the southern end of a planted bed to reach the bucket, then step beside the statue for a clear shot at the seal. Test the cover and detection rules before fixing the path.

**Working playtest.** Give the player a chance to change their mind after one Chroma hit. Try letting a few fragments fall away to expose a crooked antler. Check that the magician can break sight behind the planted bed, reach the red bucket and finish the puzzle without firing at the deer again.

The hostile deer follows a wider loop along the garden apron while guarding the red bucket. After restoration, a living deer walks through the northern gate toward the forest and remains outside the village on return visits. A killed deer remains where it fell until revived.

## Village acceptance

Mark gold with diagonal strokes, blue with waves and red with dots. Repeat them on paint, statue details and the crystal drop. Keep pigments distinct before global color. Evaluate only the full set. A wrong set drips off together. Intercepted paint is harmless and a miss preserves the sample.

When the last seal matches, send color out from the gate, unfold the road, reveal the deer outcome and save immediately. Color the book and equipment while the magician's sleeves stay gray. Enable [free painting](../spells.md#painting-the-world) and allow a quiet visit to the restored garden. The final visit uses the player's chosen flower color.
