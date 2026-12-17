# M1 · Movement, camera, staff and book

[Plan](README.md) · [Requirements](engine-requirements.md) · [Controls](../../.design/structure/controls.md) · [Village](../../.design/structure/areas/01-colorless-valley.md)

**Player systems** · Planned · Depends on [M0](m0-foundation.md), [B](b-input-and-clocks.md), [C](c-target-queries.md), [D](d-movement-and-camera.md)

Put the player in the ruined sanctuary with the closed Grimoire in the left hand and the staff in the right. Reach the artist’s bench without magic.

## Implementation

1. Assemble the sanctuary arch, broken paving, low beam, clear sprint lane and village approach. Integrate the supplied robe, hand poses, wooden staff and closed book. Place the suspended leaf and leave the road free of enemies.
2. Set up WASD, look, Space, C and Shift. Give walking, crouching, jumping and sprinting distinct stride and hand motion. Keep the staff clear of nearby walls and occasionally reveal the robe hem on a downward look during a jump.
3. Bind the held pair to the first-person camera. Keep the sigil legible and the uncharged shaft bare. Drive a temporary resource change through a test action to prove the cover can show independent health and mana.
4. Test F inspection at the toy horse. Let the terrain invite movement. Use simple action labels for nearby objects. Do not reveal a route or a solution after a delay.
5. Integrate footsteps, cloth, jump and landing cues. Test reduced motion and keep aim stable before adding damage and spell effects.

## Acceptance checks

- [ ] Complete the route using only movement. A missed jump gives a recoverable route and the low beam prevents standing too soon.
- [ ] Hold a mouse button through a sprint. Release Shift. No cast occurs until a fresh press.
- [ ] Brush both sides of a doorway, stop against the wall, back away and repeat at 30 and 60 FPS. No clipping into the center of view or cumulative drift.
- [ ] Read the optional memory, ignore it on the second run and reach the same bench without any objective prompt.
- [ ] Keep exposed hands and sleeves gray independently of the book and staff. Test separate hold and toggle settings, a fresh cast after sprint release in the air and Q over a crystal in a fixture.

## Handoff

Return a playable sanctuary route, input profile and paired captures with camera motion enabled and reduced. Feeds [M2](m2-valley.md).
