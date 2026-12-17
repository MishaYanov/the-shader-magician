# M7 · Menus, Continue and restored-world travel

[Plan](README.md) · [Requirements](engine-requirements.md) · [Menu](../../.design/structure/menu.md) · [Post-game](../../.design/structure/finale.md)

**Game flow and UI** · Planned · Depends on [M6](m6-heart-and-endings.md)

Join the existing saves, menu and map into a complete player journey from first launch through the peaceful exploration.

## Implementation

1. Reuse the ancient tree for the menu. Apply restored features, motion and the saved flower when available. Present Continue, Play, Exit and Settings. Set the startup scene, validate Continue and confirm replacement with Cancel focused.
2. Persist sound, brightness, mouse sensitivity, reduced camera motion, larger text and UI and separate sprint and crouch preferences across games. Esc offers Resume, Reset Level, Settings and Exit to menu.
3. Test Continue during ordinary progress and an optional visit. Keep death local and campaign Continue at the furthest entrance. Check immediate saves after restoration and revival. Resume a pending painting at the safe canvas.
4. After the painting, return to the menu. Continue opens at the sanctuary first, then the latest visited entrance. Reach all eight regions by path or Atlas. Keep memories, peaceful painting, solved routes and movement. Recover unsafe footing without damage.
5. Show the illustrated final page with the route, glyphs, surviving animals, chosen flower and fixed journey duration. Verify the same flower at the sanctuary and in the menu. Leave Credits empty and disconnected.

## Acceptance checks

- [ ] Launch with no save, cancel a replacement, adjust settings and reload. Check keyboard order and screen-reader output.
- [ ] Pause mid-charge and during a slow handoff. Settings must not advance gameplay. Return with the previous rate and no leaked command.
- [ ] After each ending, travel through all eight regions without restarting the chase, bull, Echoes or final run. Verify the suspended wildlife can now move.
- [ ] After reunion, reject revival and boss replay. Preserve animal outcomes and the chosen color through travel, Reset and relaunch. A different ending requires a new game. Continue never targets Credits.

## Handoff

Return the menu flow, settings and save fixtures, plus results for post-game travel and both outcomes. Feeds [J](j-host-parity.md), [M8](m8-release.md).
