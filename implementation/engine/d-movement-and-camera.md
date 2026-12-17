# D · Movement and first-person presentation

[Plan](README.md) · [Requirements](engine-requirements.md) · [Movement](../../.design/structure/controls.md)

**Controller and camera** · Planned · Depends on [C](c-target-queries.md)

Walk from the sanctuary to the village, crouch beneath a beam and brush past a wall while holding the book and staff.

## Implementation

1. Build the route using the supplied road, beam, wall corner, robe, staff and book. Use the existing root controller, eye smoothing, jump buffering and camera child placement. Inspect `crates/engine-core/src/character_controller.rs` and `crates/engine-core/src/simulation_session/camera_objects/held.rs`.
2. Support walk, sprint and a reduced-height stance with fixed foot contact. Validate headroom before standing. Reuse the stance for a timed forward slide with continuous movement.
3. Test one held group with independent child offsets. Probe each side and the staff tip. Blend the obstructed hand inward and back without accumulating position changes. Keep presentation shake separate from the aim ray.
4. Let game rules request silent hover, reduced bob, and wall response. Apply a crystal collision change before support is evaluated on the same input tick.

## Acceptance checks

- [ ] Crouch under the beam, release C, then walk clear. The player stands only with headroom and never tunnels through the roof.
- [ ] Run toward a wall and strafe along it. Hands tuck independently, aiming stays stable and there is no repeated impact.
- [ ] Jump beside a low ceiling and slide under an arch. The collision shape remains valid while the robe animates.
- [ ] Compare at 30 and 60 FPS. A Shift drop clears blue and lands on purple. Reduce camera motion removes bob and shake without changing the hit.
- [ ] Check the side camera easing back to rest, overhead movement independent of aim and both runners jumping and sliding on parallel paths.

## Handoff

Return a recorded movement route and collider, camera and hit traces for the clearance and crystal cases. Feeds [M1](m1-magician.md).
