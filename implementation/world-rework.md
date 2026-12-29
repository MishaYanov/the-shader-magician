# First Light · World and encounter rework

**Review date** 27 December 2026 · [Campaign design](../.design/structure/world.md) · [Encounters](../.design/structure/encounter-revision.md) · [Milestones](progress/README.md)

**The player is the part of a magician that can take things away.** Start with the pleasure of adding paint. Let the Lake introduce a second hand that gives something back. In the City make space by letting a fire die. At the Heart, make it possible to save something by choosing what to erase. The final flower belongs to the player.

This is a revision plan for the eight existing maps. **Playable** describes the local First-Light build. **Next** describes proposed work. The proposals keep the short campaign, no villagers, existing bindings, no mandatory kills and the final restoration of time. They are separate from milestone acceptance and the published build.

## Local implementation review

### Wildwood · Two notes

The [Forest crossing](progress/M4.md#2026-12-27-wildwood) asks whether something inside the dark still recognizes a sound. At the cabin the player hears two notes and a horse answers. At the first fork its hoofprints appear under Textura. At the next, the animal blocks the path. Answering the horse makes it turn aside. At the last fork the trail leads to a horse outlined in light. The call gives the magician a few seconds to choose mercy. It leaves healing and the fate of the animal in the player's hands.

The [Lake doubles](progress/M5.md#2026-12-28-mirrorfall) borrow the magician's silhouette. A second footfall gives the first away. The pair can pass the charge between them. In the City the [Afterimages](progress/M5.md#2026-12-28-palimpsest) walk through the player's own footprints. On the [last climb](progress/M6.md#2026-12-28-palimpsest) the mirror throws back eleven incomplete magicians. The last one keeps walking and offers a hand. Watch for whether a player sees that invitation after seven waves of attacks.


[Brushwork](progress/M4.md#2026-12-27-brushwork) brings the first five proposals into the local campaign. For the gate hinge see [the Valley](progress/M2.md#2026-12-27-brushwork). For the chase see [the Caverns](progress/M5.md#2026-12-27-brushwork). The observations below still refer to the earlier baseline.

The [Reciprocity build](progress/M6.md#2026-12-27-reciprocity) implements the shorter duet and the [Lake and City lead-in](progress/M5.md#2026-12-27-reciprocity). It keeps the two moving tracks, including the jump and slide cues. The bridge response, the fire passing through the opened flower and the delayed hand contact can now be tested together. The eight sections below preserve the observations and proposals from First Light. The outstanding review is whether someone unfamiliar with the sequence can explain those actions after one run.

## Order of work

1. **Prove the mirror handoff first.** Prototype a 12-second exchange on the existing two tracks, with both approaches to the glass. Do this before any more wheel or skyline modelling. The decisive test is whether a new player can explain who helped whom without reading a prompt.
2. **Build the lead-in.** Stage the offered page at the Lake, then the two-fire mistake and recovery in the City. Reuse the hand, a silver ripple and a split circle across those three maps. Test them together.
3. **Repair the most exposed art.** Work at the playable camera scale. Replace the square goat silhouette, the rigid bull and the mountain guardian’s eye slots before adding more distant props. Check each in a neutral light, a Null state when applicable, the restored world and at the camera's closest legal position. Keep original pack meshes, material masks, LODs, origin and collision paired in the authoring source.
4. **Tune the whole journey.** Replay with sound muted, then with audio, Low and reduced motion. Walk the wrong way, sprint into each encounter and try to finish without killing. Record where someone stops because they are thinking and where they stop because the input or target is unclear.

## How encounters should work

The player needs to see an intention, make a decision and live with the result. Keep sensing, steering, commitment and recovery separate. The animal owns its feet, a warning belongs to a real collision path, and the camera never decides whether an attack lands.

| Encounter | Decision in this build | Player's counter | Check before accepting the next pass |
| --- | --- | --- | --- |
| Deer | Searches around beds and follows a threat out of its patrol | Crouch past a break in sight or draw it away from red | An attack from outside the route causes pursuit. Cover breaks sight. No pushing through the flowerbed. |
| Horse | Leads the crossing player and commits to the predicted line | Change direction after the tell or use Textura | Compare identical input until lock, then hold or reverse. The horse must finish on its chosen line. |
| Goat | Changes approach when a rock blocks it | Step past the shoulder or use Terra | Record a blocked flank, a miss and a recovery from the player's side of the rock. |
| Cavern beasts | Pursuit, a marked high strike and an eruption underfoot | Change speed on the safe landings and leave the marked ground | Frame every warning together with the escape lane. No attack may require both speeds on one landing. |
| Lake Echo | Tracks, commits, fires and leaves a recovery window | Return the shot, dodge late or interrupt during the windup | Compare a stationary target and a last-moment sidestep. The pillar must shelter both aiming and movement. |
| Bull and City Afterimage | The bull takes a flank around cover. The copy follows the last turn and fires at the remembered cast | Draw the rush past the hearth, ring the sign or break sight | Ensure a safe route exists around the fountain when a grate fires. A straight sprint into the same charge should fail. |
| Stair pair | Takes adjacent lanes with a separate projectile lane for each shot | Leap into the open lane or shoot before changing lanes | Prove both the nonviolent route and the seven-shot ascent. Never retarget in midair. |

**Animation debt.** Replace rigid turns with a planted outside foot, head leading the shoulders, then a short recovery after each miss. Start with the bull from the actual overhead camera. Avoid adding a new behaviour until a player can distinguish the existing windup, commitment and recovery with effects disabled. Keep steering and collision in the fixed-tick scripts. Read the same timers in animation and sound. No second damage clock.

## 1 · Colorless Valley

[Design](../.design/structure/areas/01-colorless-valley.md) · [Spell and animal work](engine/m3-spells-and-animals.md)

**Playable.** The original Wildwood leaves were showing as opaque cards beside the ruined sanctuary and the workshop. Their cutouts are back. The deer can negotiate the beds. The third seal restores color, leaving time frozen. Completed paint targets stop taking the player's aim.

**Next.** The door fills the view and still reads as flat boards with metal dots. Keep the crown, cloak and flower legible. Sink each disk into a carved recess in the timber. On the final hit, travel back down the last brush stroke to the statue. Let the returning ring catch the front bed, the workshop roof and the gate at their actual distances. Separate the two halves of the seam last. Make one flower beside the bench match the final flower's silhouette. No animated townspeople or wind.

**Test.** Try a wrong color, shoot through the reopened gate, return with Lumina and confirm the deer can still be revived. Check the bed at arm's length while gray and in full color.

## 2 · Forgotten Forest

[Design](../.design/structure/areas/02-forgotten-forest.md) · [Regional checks](engine/m4-forest-to-chapel.md)

**Playable.** The horse commits to its charge. Removing, seating, rejecting and finishing the carving have different sounds. The wrong arrangement still leaves the player to deduce the correction.

**Next.** The large flat panel on OldOak reads as a screen. Cut the three sockets into the wood grain. Use the silhouettes of CarvedPair, Bough1–3 and the original Grimoire rubbing. A loose branch should have a pale raw edge. When the grain joins, let sap follow the entire corrected shape in a single motion, into the roots that open the mountain pass. Keep the existing short route and number of decisions.

**Test.** A newcomer should locate the original mark, remove a branch, repair a mistake and identify the new path without a new text box. Keep the horse out of the reading pocket.

## 3 · Hollow Mountains

[Design](../.design/structure/areas/03-hollow-mountains.md)

**Playable.** The repaired ridge and bridge meshes remove the triangular projections, floating gravel and raised foreground that hid the crossing. The first-person grip retracts near the bank. A and D shift the group. LMB raises and RMB lowers it.

**Next.** The face in the mountain is still a stack of planes with bright eye slots. Sculpt a continuous brow from the same weathered cliff, recess the eyes and expose one seam that follows Terra's active group. Set the bridge rails into the stone. As the third slab seats, let the face open its eyes in the mist. Keep the far bank visible while raising and lowering.

**Test.** Scrape both edges at a sprint, reverse a movement, reset from the bank and cross on foot. Check for daylight under rocks, hidden hands, jump bypasses and misleading decorative collision. Keep the bridge clear of the goat.

## 4 · Chapel of Light

[Design](../.design/structure/areas/04-sunless-kingdom.md)

**Playable.** The hill, kneeling figure and rod network provide the quiet interval. A successful beam blooms at the door. The exposed rectangular stair sides and straight light strips still look temporary.

**Next.** Inset bronze channels into the stair edges and anchor the rods to real cracked stone bases. Show a small pool of light draining at every relay. A long path should fade into the stone before the door. A short one should close the seal, turn its latch and put a warm line through the door gap. Let the figure's empty hands frame the distant sanctuary on the way down.

**Test.** View the shortest and a losing path from the same spot with the HUD covered. A player should be able to point to where the light ran out. Losing the light resets the puzzle locally.

## 5 · Crystal Caverns

[Design](../.design/structure/areas/05-crystal-caverns.md) · [Caverns through City](engine/m5-caverns-to-city.md)

**Playable.** All 15 wall crossings now enforce the mode through the teeth. Hold Shift through a blue wall and release it on a blue floor. Purple reverses that rule. A short tap followed by walking cannot bypass the blue wall. Hunters apply different pressure over the minute-long pursuit.

**Next.** Replace the straight saw profiles and giant's stiff body with layered geode faces, an articulated heel strike and a shoulder that reaches through mist. A wall should peel open along a cleavage plane while its matching floor loses that same structure. Teach the overhead hook by itself and the ground crack by itself. Overlap them only across wide basalt. At the last landing let the beasts settle into the rock silhouettes that framed the first shot.

**Test.** Hold walk, hold sprint, tap Shift, swap halfway through and take the intended route. Make the stripes and diamonds distinct in grayscale. Every forced speed change needs visible solid ground on both sides.

## 6 · Mirror Lake — a gift from the wrong side of the water

[Design](../.design/structure/areas/06-mirror-lake.md) · [Reflection contract](engine/h-reflected-targets.md)

**Playable.** The first crossing is quiet until the first bell. The page comes out of the water. The Echo now commits to its shot and can be interrupted. A late sidestep that previously cost 15 HP kept all 100 HP in the encounter test. The reflective ray now ends at the mirror instead of crossing the camera.

**What still fails on screen.** The pickup prompt arrives with the offering below the frame. The page can flash white at the near edge. The Echo, an island lamp and the mirror ring can stack on one sightline. The causeway reads as a row of flat stones. The player can clear this area while missing the first clue to the ending.

**Next, in three shots.**

1. **Give before you ask.** Place the final two pier boards just above the surface. Put a loose brass clasp at their tip. Its reflection closes around a missing leaf while the real clasp stays empty. The reflected wrist lifts before the player does. Angle the vellum toward the eye, hold the ink upright for half a second, then guide that same leaf along a short arc to the Grimoire. Keep movement free. Show the take prompt when the hand is framed. Reuse the hand animation on the Heart landing.
2. **A bell builds the ground.** Let the first ring disturb the reflected bell only. Its circular wake reaches the first broken joint of span-1, then lifts the causeway stone by stone. Show the wet edge darkening as it seats. Enable the walking surface at the matching contact. Leave the island's pillar silhouetted against moonlit water so the player can discover why they have to move. Make a second hand appear beside the first before the hostile ring opens.
3. **Turn around.** Shift the island lamp off the Echo's sightline. Use a tight violet iris closing for the shot and a silver widening arc for the return. Leave silence between the last two attacks. The final chime comes from the pier behind the player. Its reflection has an empty hand. On the last span, a ripple reflected from that hand draws half a clock face.

**Asset work.** Separate the hand, cuff and both page faces in `lake/mage.glb`. Use dark ink on both sides. Split `lake/echo.glb` at the ring and sleeve, expose inner and outer faces and animate the sleeve before the ring opens. Vary the waterline on `span-1.glb` through `span-3.glb`. Reuse the hut and ruins. Leave enough empty water to see both skies.

**Test.** From a level gaze and a downward gaze, watch a player recover Specula and demonstrate what the reflection did first. Try a reflected hit, an interrupted charge and walking past. Let a shot arrive at the pillar. Miss a bell, fall, retry and verify there is only one set of Echoes. Watch the entire return beam at ultrawide and 16∶9, with no light crossing the camera.

## 7 · Eternal City — make the bull part of the puzzle

[Design](../.design/structure/areas/07-eternal-city.md)

**Playable.** The bull can cut around the fountain and commit to a charge past a moving player. The successful route crosses the coal hearth after lighting Lamp. A straight run through the charge is caught. The shooter locks its line before firing. A blue-white pulse now leaves the restored clock and marks the iron sign while the workshops stay gold.

**What still fails on screen.** Overhead, a stiff bull body slides at a bright target. The old and new fires are easier to read from the HUD than from the streets. Lots of gold tells the player that things are connected. It does very little to show which link will be lost.

**Next.** Keep the two-fire rule, the six buildings, the unkillable bull and top-down camera. Turn a correct prediction about the bull into time to think.

- **Learn with coal.** On the first ignition let an orange tongue of fire climb the flue. The closest shutter lifts, reveals a brass workshop emblem and stays open. The newest source burns high and steady. The older one has a low ember and a half-closed shutter. On the third accepted cast, the oldest shutter shuts with a clack. A rejected cast rattles the cold prerequisite's shutter and consumes neither fire. Keep the sequence discoverable.
- **Set a trap that hurts nobody.** A hit on the iron sign swings it on its bracket. The bull turns its head, stamps, lowers its horns and commits. The sign folds clear. The bull skids into a stack of empty bellows and exhales a cloud of soot. This gives one safe interval for the difficult Lamp → Clockmaker crossing. No free ignition, stun attack or required detour. The player can still dodge it, use cover or jump a jet.
- **Pay off the clock.** Let workshop light chase along recessed copper drains, past the protective fountain curb, into the two empty hands of the tower dial. When both hands illuminate, one folds out toward the iron sign, carrying the existing blue-white pulse. Leave the clock at one minute to midnight. The sound of one unfinished tick follows the player to the stairs.

**Asset work.** Use `city/market.glb` and `outer-streets.glb` as the set. Rebuild the silhouette of `city/bull.glb` around independent horn, shoulder, foreleg and hoof motion. Drive the stride from actual distance. A hoof stays fixed when planted. Use a full-body lean only at the point of commitment. Recess the gold dots into `drains.glb`, give grates a heat distortion confined to the iron and desaturate roofs near attack lines. Keep danger red with pointed edges, active work amber with round edges, the way out blue-white with a moving tip.

**Test.** Read the old fire with the HUD hidden. Try Coal → Foundry → Glass → Lamp and recover when Clockmaker refuses. Solve via Coal → Glass → Foundry → Lamp → Clockmaker → Tower. Cross east during a grate cycle and west after a sign diversion. In a freeze frame before contact, identify one safe escape. A newcomer should follow the exit without mistaking it for another ignition.

## 8 · Heart of Creation — finish the same drawing

[Design](../.design/structure/areas/08-heart-of-creation.md) · [Ending rules](../.design/structure/finale.md) · [Implementation](engine/m6-heart-and-endings.md)

**Playable.** The ascent has paired dives and shots that stay in the lane where they were fired. The counterpart moves and raises a hand at the glass. The simultaneous run still has six handoffs over one minute. The closing shot uses the actual oak grove and surviving animal models at separate depths. The painted flower holds its chosen pigment. A and D cycle through three pages. F returns to the menu.

**The problem.** The landing currently looks like a second magician running towards you across more floor. In the duet the green trails can be brighter than the faces. Two smooth tracks and timed button presses do not, on their own, explain why these two people belong together. The end screen arrives before the player has really understood what Null contributed.

### First prototype

Make a single 12-second playable loop from the middle of the duet. On the lower path the player can erase a dark clamp. Above, the original is trying to raise a Terra prism. Show the prism strike the clamp and fall, with one low stone knock. Keep both on screen. Erasing the clamp lets the prism rise. A reflected stroke returns from the prism and draws the missing section of the player's own path immediately ahead. Repeat only this exchange on a miss. Turn particles off for the first review. If a player cannot say “I freed his prism and he made my bridge,” the shot still needs work.

### Cut the final run around three decisions

| Proposed timing | Visible action | Choice and consequence |
| --- | --- | --- |
| Stairs, 24 s | Three old seams of gold rise to the split clock. Dives cast shadows across intact steps. Missing steps break the gold. | Shoot or cross an open lane. Both routes lead to two final quiet steps. |
| Glass, player paced | A silver seam cuts all three strips. The two crystal posts repeat on the opposite side. The figure copies your stride and takes one step too many when you stop. | The raised hand from the Lake waits. Approach until palms meet. The ripple rotates the view into the side shot. |
| Duet, 0–12 s | Jump and slide together, then the original sketches a span where the lower track is broken. | Trust the moving ink and land on it. Each landing leaves one half of the flower outline. |
| Duet, 12–28 s | Run the clamp and prism exchange. Split the black links into two trails. Keep the gold prism intact. | Clear what restrains the partner. The first path you save is your own. |
| Duet, 28–42 s | Ignis comes straight at the player. Its light exposes a thin black film across the unfinished flower. Slow to quarter speed while both keep running. | Clear the film and let the fire through. A miscast reforms only the film. The two paths meet as the partner opens his hand. |
| Release, 42–48 s | The player reaches back. The outlines complete one flower. A single tick. The camera crosses the finished circle into the pool beneath the oak. | The same gesture that removed the obstruction now joins the two halves. Let silence hold for a beat before birds or leaves return. |

The 48-second cut is a proposal. Keep the existing minute until the prototype reads clearly. Remove repeated gates before accelerating a single animation. Maintain momentum through quarter speed. A player should always see what has blocked the upper path and what the lower caster can do about it.

**Asset work.** Keep the two paths, remove competing scenery behind the joint action and reduce bloom on the original's face and robe. Rework `heart/mirror.glb`, `threshold.glb`, `clamp.glb` and `prism.glb` as one composition. Use a split clock inset in the existing arch. An open palm must have a thumb and visible fingers at final camera size. Match the actual goat to the deer and horse through carved horns, a tapered muzzle and jointed legs. Keep it in the distant clearing until its silhouette can support a close shot.

**Ending test.** Run with all three animals saved and again with an animal missing. Show absence through the empty path. Do not refill it with a generic silhouette. Verify that the last flower keeps its chosen pigment, that the page retains it on reload and that revival is closed after time returns. Test D, D, A, A, wrap in each direction, F and the postgame Grimoire. Verify the half-circle from the Lake is recognizable in the last image without explanatory copy.

## Sound, scope and evidence

The local build has one 48-second original score loop plus authored effects. A short loop is a risk over a whole campaign. Reserve future variations for the Lake offering, the City cadence and the reunion. Try the first bell in silence and keep the unanswered clock tick loud enough to identify with music off. Check keyboard focus, pause, user volume and ducking before recording a reference mix.

Review recordings prove inputs and timing. They cannot establish whether a first-time player understands the reveal. For the next review, watch one person who has never played, without prompting them. Ask what the reflection gave them, which fire went out and which magician made the bridge. Use the first wrong answer to choose the next revision.
