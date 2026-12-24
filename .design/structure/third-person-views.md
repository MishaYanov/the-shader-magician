# Camera and animation design

[Design index](../README.md) · [Controls](controls.md) · [Grimoire](spellbook.md) · [Spells](spells.md)

The caverns show the next landing. The city shows the space around the magician. The mirror shows what each magician is about to do. Use the same low-poly character in all three views.

**Confirmed.** The closed book floats with its circular health and mana sigil facing the player. The staff stays in the right hand. [Velora](controls.md#velora-on-shift) lifts the magician slightly above supported ground. Sprinting blocks active casts.

**Working design.** The staging, pose counts and timing below are proposals for playtesting. Keep one floating Grimoire in a clear lower corner. Keep the staff crystal and shaft readable against the robe. Use body recoil for a hit or cast so a small camera response never shifts a landing or conceals a warning.

## Crystal Caverns

Use a 2D side view of the [3D cavern](areas/05-crystal-caverns.md). A and D move along a single line. Space jumps, C ducks and Shift activates Velora. Turn the character to face the direction of travel. The chase can be completed with movement alone.

- **Look ahead.** Ease the camera forward as the magician starts walking. Give Velora more space ahead. When he slows or stops, ease back to the resting frame. Keep the giant visible at the edge and the next landing in view. Follow changes in floor height smoothly and let small jumps happen inside the frame.
- **Teach the silhouette on basalt.** Walking shows separated feet and a swinging staff. Shift brings the feet together, lifts the heels and angles the staff back. Releasing Shift settles the boots onto the rock. The player can learn this before the giant appears.
- **Show both floors.** Before the final drop, ease the view down until the blue floor and purple shelf fit together. On Shift, the magician falls through blue with his feet trailing. On contact with purple, the fall ends and the low hover returns. Preserve the side view on capture and restart from the entrance.

### Horizontal look-ahead

**First playtest.** For the rightward chase, measure the magician's position from the left edge of the screen. Keep the zoom fixed so the player can judge the same gap at any speed.

| State | Position | Camera response |
| --- | ---: | --- |
| At rest | 45% | Leave a little more space ahead than behind. |
| Walking | 40% | Ease into a short lead over about 0.2 seconds. |
| Sprinting with Velora | 33% | Extend the lead smoothly as speed builds. |
| Stopping | Back to 45% | Let the view settle over about 0.35 seconds without bouncing. |

Drive the lead from actual horizontal speed. Releasing Shift while still moving returns to the walking frame. Pressing against a wall or changing crystal state while stationary should leave the camera still. Ease from the current offset on every change. For sustained travel to the left, mirror the framing. Ignore brief direction taps so the camera stays calm at platform edges.

Keep the landing visible through a jump. At the final drop, prioritize framing both floors over returning to the resting position. Reset the lead on capture. Test a walk, sprint, sudden stop and turn on the same basalt ledge at 30 and 60 FPS.

## Eternal City

Use a fixed overhead view of the [streets](areas/07-eternal-city.md), tilted slightly to reveal the staff and the height of a jump. Keep screen directions fixed. Follow the ground position so a jump never pulls the camera upward.

- **Move and aim separately.** WASD moves relative to the screen. The mouse aims the staff at the paving, a sign or a furnace. Turn the shoulders toward the target and turn the feet with them for a large change of direction. Try one walk cycle with short sideways steps under the robe.
- **Show the landing.** Keep the shadow attached to the paving. Velora holds a small, constant separation from it. A jump opens and closes a much larger gap. Hovering across an active flame still hurts.
- **Test one escape.** Sprint past a cooling grate. Release Shift, step sideways and click an iron sign. The staff points at it while the bull winds up. Get behind the fountain as the bull charges the sign. Frame the charge and the next grate together. Fade a roof if it hides either warning.

## Heart of Creation

Approach the [dark mirror](areas/08-heart-of-creation.md) in first person. As the view passes through the glass, keep the player's staff in sight until its owner is clearly on the lower, nearer path. Let the book drift into its usual corner. The original magician occupies the upper, farther path. These positions stay fixed until the reunion. Keep the names out of the gameplay HUD so the player can discover the truth.

**Working camera.** Show the runners in profile with enough elevation to separate the paths. Keep the next obstacles visible together. Keep the horizon fixed while the two parallel wheels rotate underfoot. Clear the foreground spokes from the far runner and hide the near axle in the gameplay shot. Keep corresponding obstacles at matching angles. Neither runner should cross the other's silhouette during a decision.

**Continuous runner.** Both paths carry the magicians forward from the mirror to the reunion. Space jumps and C triggers a [forward slide](controls.md#dark-mirror-camera). Keep the camera moving with their shared progress, steady through the height change. Casting and reaching never break stride.

**Working controls.** Shift is unnecessary here. Scripted running leaves casting available. During opposition let the player choose by timing which target to erase. Use the gesture and inward ring to indicate the current target. Rebuilding a wrongly erased span demonstrates the rule. Restore normal attack input after the sequence. Erasure is a story action for Null and takes no spell slot. Keep the required sequence possible with empty mana.

## The mirror sequence

Reuse one skeleton for the gray, bent-hat player and the full-color original. Keep a scripted partner timeline. Include the [seven shader demonstrations and opposition beat](areas/08-heart-of-creation.md#working-obstacle-sequence) among the following animation tests.

| Moment | Original on the upper path | Player on the lower path |
| --- | --- | --- |
| Jump together | Jumps the first gap in time with Null. | Press Space to jump the matching gap. Both robes lift together. |
| Slide together | Slides beneath the upper arch. | Tap C to slide beneath the lower arch. |
| Split | Jumps the next gap on his own. | Tap C to slide feet first beneath the arch. Only Null slides. |
| Reverse | Slides beneath the next arch. | Press Space to jump the lower gap. Only Null jumps. |
| Raise the prism | Sweeps the staff upward with Terra. A dark clamp stops the prism halfway up. | Press LMB to erase the clamp. The prism rises the rest of the way. |
| Open the way | Casts Ignis toward the raised prism. The fireball approaches a second barrier. | Click again to erase the barrier before impact. The fireball reaches the prism and opens both paths. |
| Reunite | Runs alongside Null and reaches toward the Heart as the paths merge. | Match the reach with LMB while running past the Heart. The reunion triggers Aeternum automatically. |

**Read the partner.** Keep Null on the lower track as the obstacles reverse. Give him a few clear strides after the slide so the player can see the next gap, judge the landing and jump. Both magicians use the same jump animation. Only the player decides when Null takes off. Make the first split forgiving. If the player copies the original and jumps into the arch, let it brush the hat and repeat the split before reversing the obstacles.

**Timing to try.** Slow the paired casts to 0.25×. Show the first target before it matters. Allow about 1.5 real seconds to clear the clamp and another 1.5 seconds from the Ignis release to impact. Require a fresh click for each target. Give the final reach a generous shared window. Use the other magician's gesture as the cue.

**Recovery to try.** A blocked fireball shatters against the barrier. Let the pair circle past the same obstacle and try again in motion. On a mistimed reach, keep running and offer the same cue on the next turn. A fatal fall still returns the player to the [level entrance](world.md#saves-and-checkpoints). No new checkpoint is created.

**Book and wheel.** Keep Q available. It captures input while the encounter continues. E cannot compound the scripted slowdown. Keep a single quarter-speed effect while either is active. Releasing E during the handoff leaves the encounter at quarter speed. Neither a page click nor releasing E should trigger a paired action. Keep the player's equipped pair unchanged by the scripted gestures.

## Shared animation set

Use one skeleton for both magicians. Let the path or movement controller move the body. Play the legs and torso independently so a cast can happen during a stride. Let foot contact, the actual jump arc and collision determine timing. Try five shared movement poses or cycles, one short slide for the mirror run and three staff gestures.

| Movement | Reuse |
| --- | --- |
| Walk | Cavern exploration and city movement. Settle into a standing pose at rest. |
| Run | Both mirror runners. Adjust stride length for the two radii. |
| Jump | One takeoff, airborne pose and landing. Hold the airborne pose for a fall and blend out on contact. |
| Crouch | Bend low under a cavern ledge with the staff tucked along the body. |
| Slide | From a running stride, drop onto one hip, extend the leading boot and sweep the staff back parallel to the track. Push off the bent leg straight into the next step. Both magicians use the same motion. |
| Hover | A held pose with feet trailing and robe lifted. Blend from walk or into a fall. |

| Gesture | Spell variations |
| --- | --- |
| Point | Chroma uses a small wrist flick. Ignis uses a longer extension and recoil. Null points and draws the staff back to erase. |
| Lift | Terra sweeps up from below. Lumina turns inward for healing or extends toward a target for revival and rods. |
| Brace | Hold the staff across the body for Textura. Turn the same pose to direct Specula. |

Use a small shoulder recoil for damage. For the reunion, blend a shared upper-body reach over the running legs. Both extend their free hands toward the Heart as they pass it. Let the camera follow the contact through the end of the run. Only after they reunite can the magician come to rest.

## First playtest

- Can a player identify walk, hover, fall and jump from the silhouette alone, then land on purple without a second input?
- Can a player tell a safe landing from the Velora hover while aiming at a sign and watching the bull?
- Can a player identify the figure they control after the arch without a label, then explain why they waited for Ignis?
- Does the path keep advancing through a slide, a cast, the quarter-speed handoff and the reach? Check for a pause on entering or leaving each animation.
- At 30 and 60 FPS, check the same cast windows, path alignment and book placement with camera motion reduced. Verify that no spell needs its own running animation.
