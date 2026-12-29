# 08 · Heart of Creation

[Design index](../../README.md) · [World map](../world.md#working-map) · [Aeternum](../spells.md#aeternum)

**Aeternum** · Passive · environmental time · Working visit budget of 20 minutes including the ending

## Approach

The tower opens the path out of the Eternal City. After loading, arrive at the foot of the steps, the only [checkpoint](../world.md#saves-and-checkpoints) in this level. Climb in first person toward a giant dark mirror. The environment is still. The eighth recovery comes at the end of the encounter.

## The three-lane ascent

**Target · 24 seconds.** After the [last chance to revisit earlier levels](../finale.md#working-ending-check), press F at the first step to begin an automatic first-person run. Keep the dark mirror centered above three parallel flights of stairs. The magician has all seven earlier shaders. Aeternum still belongs to the reunion.

### Fragments

The mirror casts the magician back down the steps one spell at a time. Each figure has the familiar hat, robe, staff and book. The edges pull apart as it arrives. The body stops uphill. Its spell reaches the marked stair. In a pair, the one nearest the magician at release dives first. The other hangs back. Neither follows a late dodge.

Read the seven waves by the staff and gesture. Chroma comes down the center, Textura holds the left, Terra splits the middle, Lumina lights two lanes, Velora drops on the outsides, Specula cuts back across the right pair and Ignis closes both outside lanes. The space between two adjacent live spells is dangerous. A narrow stone or air strike can be grazed from an open lane.

| Time | What the player sees and does |
| --- | --- |
| 0–6 s | Start in the middle. A [Fragment](../nullborn.md#pure-null-creatures) dives down the center. One click of Ignis breaks it apart. Leave both outer lanes open. |
| 6–16 s | A missing section forces a sideways leap. Land with a second Fragment ahead. Alternate broken steps and single attackers so the player can learn to jump and shoot in rhythm. |
| 16–24 s | Send pairs of Fragments down adjacent lanes. Keep a reachable route around every pair. Let the player blast straight through a line of attackers or weave past. End with clear steps up to the glass. |

**Controls.** Tap A or D to leap one lane. LMB fires Ignis straight up the current lane. On a leap, aim down the landing lane immediately. Use [scripted running](../controls.md#dark-mirror-camera) so casting stays available without Shift. Keep the horizon steady and show the next landing over the stair lip. Store the equipped pair on entry and restore it on the landing at the top. Use the [stair timing proposal](../balance.md#pure-null-encounters) to test the waves.

**Example route to test.** The three marks show left, middle and right as seen by the player. E is a committed Fragment spell, X is a missing section and a dot is open. The times mark when each obstacle reaches the player. Reveal the row two seconds earlier.

| Time in seconds | 3 | 7 | 9 | 11 | 13 | 16 | 18 | 20 | 22 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Stairs | `.E.` | `.X.` | `E..` | `.EX` | `X..` | `EE.` | `E.E` | `.EE` | `E.E` |
| No shots | Left | Left | Middle | Left | Middle | Right | Middle | Left | Middle |

From the middle lane, the player can also shoot the first Fragment, jump left at the missing step, shoot the Fragment there and move back to the middle before the next broken section. Keep the last two seconds clear for the mirror.

**At the top.** End the lane controls on a safe landing. One last silhouette raises its hand when the player raises theirs. There is no ring and no projectile. Take one step back and the figure takes one more step forward. Let the player approach the mirror to start the existing side view. The reflection cannot be harmed. The scene also works if the player never fired a shot.

**Retry.** Use the same entrance checkpoint for both runs. Test the ascent again after a late failed mirror jump. If repeating it drags, shorten the waves. Keep the player in motion through a missed shot or a glancing hit.

*Designer spoilers below. See [the split](../story.md#the-split) for the two magicians' shared history.*

## Parallel paths

### The Original

The last figure makes no attack. Step toward it. The cold tint and ember light leave the robe, the Grimoire keeps its color and an open palm answers yours. In profile the fully restored magician leads on the upper track. You still control gray Null below. The upper staff shows the shader in use. Watch the shoulder turn before the stroke.

The playable sequence lasts 48 seconds. Chroma and Textura teach the shared rhythm, then the two bodies need different moves. Space clears spikes and gaps. C slides under an arch. At each exchange time slows to one quarter for a 1.5 second window. Give each stroke a fresh LMB press.

| Beat | What to read | The answer |
| --- | --- | --- |
| 17 s | Terra forces a prism against its clamp. | Erase the clamp. Specula returns solid footing. |
| 34 s | Velora lifts the Original clear and Lumina reveals a film. | Strip the film so Ignis can cross. |
| 46 s | The staff is lowered. Both runners turn in. | Meet the open hand. |

A missed exchange repeats its approach. An arch hit costs a little ground. A fall restarts at the stairs. The two paths meet in one shared stride. The ending still belongs to the animals the player left alive.

### Earlier staging studies

The wheel sketches and longer scores below document the initial concept. The [current score](../../../gameplay/areas/heart-of-creation/duet_score.rs) and [stair chart](../../../gameplay/areas/heart-of-creation/fragment_score.rs) govern the playable timing.

[Early framing reference](08-heart-of-creation.png) · Use the two paths and the arch placement. The slide below supersedes the earlier pose and input caption.

At the mirror, switch to a [continuous 2.5D runner](../controls.md#dark-mirror-camera). Two equal upright wheels turn in parallel on one axle. Null runs inside the near wheel and the original inside the far wheel. The Heart hangs between the hubs. Each slatted floor rolls under its runner. Use one turn angle for the drums and keep the camera upright.

[Wheel overview](../../../authoring/heart-of-creation/Wheels.png) · [Profile view](../../../authoring/heart-of-creation/WheelRun.png)

Open wide enough to read both wheels. Then frame their lower arcs in profile, with Null below. Cut away the near hub and obstructing spokes. Hide slats for gaps and mount low arches on the inward side. Only hazards advance with the wheel. A jump follows gravity, and a slide lowers the player under the arch. Continue wheel motion during jumps. On the final pass, draw the wheels toward the center and bring the Heart down between the runners' hands. Keep both visible and show the next obstacle on each path before the player must act. The player continues to control Null.

1. **Match.** Have both magicians jump matching gaps and then slide beneath matching arches. The other magician seems to be a hostile reflection.
2. **Diverge.** Give each runner a different obstacle. The original jumps a gap while the player presses C to slide Null beneath an arch. At the next pair of obstacles, the player presses Space to jump the gap on the lower path while the original slides beneath the upper arch. Keep the runners on their own paths and frame both moves together.
3. **Cooperate.** Slow the action for complementary moves. Each magician must create an opening the other can use. Some actions have to happen in order, others together. This is the [synchronization puzzle](../puzzle-concepts.md).

## Working obstacle sequence

*Earlier timing study. See [the Original](#the-original) for the current version.*

Target two to three minutes for a successful mirror run. Use the same character rig and a scripted partner. After synchronization and divergence, enter opposition. Erasing the original's bridge makes him rebuild it. Players must recognize their ability and erase what blocks him instead.

Show all seven earlier shaders within these phases. Chroma paints the shared mark, Textura reveals a hidden obstruction, Terra raises the prism, Lumina lights the route, Velora glides across crystal, Specula turns the light and Ignis opens the passage. These are suggested beats, timed to the partner's gestures. Keep the player's actions to jump, slide, contextual erasure and the shared reach.

Use a shader glyph at the original's staff, the familiar fracture on a removable obstacle and an inward particle ring for timing. No input banners. Give distinct targets to the erase actions.

Try slowing the run to 0.25× for the handoff. The original raises a prism with Terra while Null clears the obstruction in its path. Once the prism is aligned, the original casts Ignis. Null must erase the barrier before the fireball hits it. Show the fireball and the barrier in the same view so the player can judge when to act.

This slowdown gives the player time to react. The world's environmental motion remains frozen. Both runners keep moving throughout the casts, even at quarter speed.

See the [mirror sequence](../third-person-views.md#the-mirror-sequence) for a proposed input and animation pass. Keep Null on the lower path through the reveal. Test a single contextual action for clearing the two obstacles and a final, simultaneous reach for the Heart.

## Encounter score for review

*Earlier wheel study. See [the Original](#the-original) for the playable tracks.*

Use the existing [24-second ascent](#the-three-lane-ascent) and a **two-minute mirror run** on a clean attempt. These timings are tuning targets in real seconds, including the slowdowns. The puzzle is deciding **what to leave intact**. From the stairs onward the player sees the same outstretched hand three times. At the landing it seems threatening. At the bridge it rebuilds what Null took. At the Heart it waits for the player.

### From the city to the glass

Frame the mirror between two halves of the clock tower. The split dial still reads 11:59. A strip of gold inlay runs up each stair lane. Missing stone interrupts the inlay well before the lip. Echoes cast a moving shadow on intact gold. These different silhouettes let the player distinguish a mandatory leap from an optional shot. At the foot, leave the spare wheel on the left and keep the last Atlas warning visible even if the arrival shot was skipped. F starts the existing lane chart.

On the landing, return free movement and the stored spell pair. Let the gold strips meet on the mirror. The original takes one extra step after the player stops. Crossing the seam swings the camera toward the side. Follow the familiar colored book all the way onto the lower track. Never cut across the two actors or swap control.

### Two parallel wheels

| Elapsed | What happens | What the player discovers |
| --- | --- | --- |
| 0–18 s | Chroma draws a single line across the glass. Both tracks share a gap at 6 s and an arch at 13 s. Leave the first few strides clear. | Space and C move the lower runner. The upper figure seems to copy each gesture. |
| 18–38 s | Textura reveals a low lintel below and a gap above. The original jumps while Null slides. After several clear strides, reverse the shapes. A first glancing hit knocks the hat askew and repeats the pair. | The gray runner responds to the player even when the other magician does the opposite. |
| 38–60 s | Terra builds a bridge for the original. Give its leading edge the familiar fracture. A click pulls the stones back into Null’s staff. The original patiently rebuilds, then uses Velora to cross. Without a click, let him cross immediately and spend the spare beats on the view ahead. | Erasing the other magician’s work gets them nowhere. The bridge is safe to experiment with. |
| 60–80 s | Lumina lights a strand between the two staffs. Specula bends it around the Heart onto a dark clamp. Terra lifts a prism until it jams against that clamp. Keep the prism gold and unbroken. Only the clamp carries a fracture. | Follow the light to find what is stopping the other runner. |
| 80–100 s | Give the first two handoffs separate quarter-speed windows. LMB removes the clamp. The prism seats with a stone click. Ignis launches across the gap. A fresh LMB erases the screen in front of the fireball. | Deleting the right thing lets the other magician finish a spell. The fireball passes through the prism and lights both paths. |
| 100–120 s | Draw the two lit rims together along the axle. The original puts the staff away and extends a bare hand. As the two palms align, a fresh LMB matches the reach. Keep both legs running until contact. | The same gesture that erased stone now completes the missing half of the opening. |

### Timing, failure and the reveal

- Drive both characters from one angular position. A quarter-speed interval lasting 1.5 real seconds advances the tracks by 0.375 seconds of ordinary running. Match both strides to the surface speed of the equal wheels. Hold the whole prism, projectile and barrier in frame during the exchange.
- Close the particle ring on each valid beat. Open the clamp window when the prism catches, the barrier window on projectile release and the reach window when the palms turn inward. Give each 1.5 real seconds. Require release between clicks. A held button cannot solve the next beat. Avoid any text naming Null.
- An early click sheds a few black grains. A missed clamp leaves the prism low. A missed barrier splashes fire against stone. A missed reach sends the hands past each other. Loop a short curved section back to the missed beat, keeping previous successes for this run. The world clock stays frozen throughout. Only a fatal fall or restart sends the player back to the stairs.
- On contact, save the [animal outcome and Aeternum](../finale.md#working-ending-check) before any skip can run. Color reaches the gray hand. Cut to the original framing of the ancient tree. The swallow completes its suspended wingbeat before the wind arrives. Both endings share this shot. The player chooses the flower color at the bench.

### First playable test

Reuse a straight stair module, a curved track, an arch and a gap. Reuse the character rig for both runners, the city clock and the earlier spell effects. Script the partner. No new opponent AI or boss health bar. Test one full no-shot approach, one missed handoff of each kind, and a late fall. Ask a first-time player which figure they controlled and when they realized it. If they only understood at the final color change, lengthen the split before adding any explanation.

## The first moving second

The paths converge. Both magicians reach for the Heart together in mid-stride. Their [reunion](../finale.md#the-reunion) unlocks Aeternum automatically. Water, plants and flames begin moving. This is the climax. Leave the player free to take in the result. Both endings share this moment. Try showing the wind through the [ancient tree](../finale.md#the-ancient-tree) before the [playable epilogue](../finale.md#one-last-cast) at the artist’s bench.

## Recovery checks

Missed spell timing returns on another rotation without stopping. Fatal errors return to the stairs and reopen travel. Verify a no-shot ascent, an incorrect erasure and recognition of the lower runner without labels. Save at reunion even when the next shot is skipped. Resume the flower directly after quitting.
