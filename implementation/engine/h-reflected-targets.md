# H · Reflected targets

[Plan](README.md) · [Requirements](engine-requirements.md) · [Mirror Lake](../../.design/structure/areas/06-mirror-lake.md)

**Rendering and gameplay** · Planned · Depends on [C](c-target-queries.md)

Prove a lake bell can be visible only in reflection while gameplay independently checks the moonlight path.

## Implementation

1. Use the lake surface, pier, one bell, pillar and a single horizontal planar reflection. Inspect `crates/renderer/src/window_renderer/reflection.rs`. Establish the sightlines in the design before adding renderer features.
2. Test the existing reflection pass. Try a reflected-space proxy or authored image for the bell if clipping rules exclude it. Project gameplay rays to a matching virtual target. Keep the bell hidden in direct view from all playable positions.
3. Test the pillar and alternate aiming position with C. Ordinary attack bolts never ring bells. Verify the same geometry with particles, an Echo and water effects present.
4. Recommend a pass visibility mask only if the simpler method fails. Keep the finale independent by using a second animated magician for the upright glass.

## Acceptance checks

- [ ] At the pier the player sees one reflected bell, no direct duplicate, and can hit it with moonlight at zero mana.
- [ ] From the blocked position, changing aim alone cannot pass through stone. Stepping around the pillar allows the shot.
- [ ] Check wide and narrow windows, both ends of the crossing and a restored revisit. No target drifts from its image or flickers.
- [ ] Compare actual GPU frame cost with the effect enabled and disabled on the same view. Record resolution and hardware.

## Handoff

Return the selected technique, comparison shots and target coordinates. Document any remaining visibility or frame-cost problem. Feeds [M5](m5-caverns-to-city.md).
