# Controls and locomotion

[Design index](../README.md) · [Spellbook and wheel](spellbook.md) · [Spells](spells.md)

First person is the default. The Crystal Caverns use a side-scrolling view and the Eternal City uses a top-down view. The last staircase stays in first person until the player approaches the dark mirror. The table describes first-person controls. See the sections below for regional controls and the [camera and animation design](third-person-views.md) for how to stage them.

| Input | Action |
| --- | --- |
| W A S D | Move |
| Mouse | Look and aim |
| Space | Jump |
| C | Crouch. [Slide during the mirror run](#dark-mirror-camera). |
| Shift | Sprint, upgraded by Velora. [Casting is blocked during either sprint](#sprinting-and-casting). |
| LMB | Cast equipped attack |
| RMB | Cast equipped defense, including Lumina |
| F | Proposed [interaction](interaction.md) when a prompt appears |
| Q | Open the Grimoire and enter journal mode |
| Esc | Open the [pause menu](menu.md#pause-menu) during play |
| E during a cutscene | Skip to the next playable moment |
| Hold E during play | Show the spell wheel at 0.25× game speed |
| Release E | Equip the selected spell and resume normal speed |
| 1 | Drink a health potion with the book closed. Restore up to 50 HP. |
| 2 | Drink a mana potion with the book closed. Restore up to 50 mana. |

During a cutscene, one fresh E press skips the sequence. Consume the release and require a new press to open the wheel. A held E from gameplay cannot skip the next scene. Keep the stair and mirror runs playable throughout. Test skipping the opening, a regional introduction and the ending without losing the chosen outcome.

## Sprinting and casting

**No casting during a sprint.** This covers LMB and RMB, including puzzle casts, defensive holds, healing and revival. It applies to ordinary sprint and Velora in every playable camera view. Velora is a passive change to movement and stays active while sprinting.

**Working input rules**

- Let the player walk, strafe or crouch while casting. Starting a sprint ends a held spell. If sprint and cast start together, sprint wins.
- Ignore cast presses during a sprint. Spend no mana, consume no paint sample and queue no spell. Releasing Shift makes a fresh cast available immediately, even while the hands are still coming up. A button held through the release must be pressed again.
- A sprint jump keeps momentum. A fresh cast is possible in the air after sprint ends. Keep the [cavern crystal state](#velora-on-shift) independent of attempts to cast.
- Treat the proposed [stair ascent](areas/08-heart-of-creation.md#the-three-lane-ascent) and the mirror's automatic forward movement as scripted running. Their casts are available because the player has not entered a Shift sprint.

## Journal mode

Press Q to open the [Grimoire](spellbook.md#grimoire-and-staff). End any spell wheel slowdown before the book takes exclusive keyboard and mouse input. Reading keeps the world at normal speed outside scripted slowdowns. Hostile creatures can still attack and hazards remain active. Suspend player movement inputs, camera look, aiming, casting, world interactions, the spell wheel and potion shortcuts. During the mirror run both magicians keep advancing, including through any scripted slowdown. A click or scroll used to read a page cannot also cast a spell or adjust Terra.

Press Q again to close the book immediately and return to the current gameplay view. Discard input used to open, browse or close the journal. Require a fresh press for any key or mouse button held across the transition. Test closing the book while holding a movement key, a cast button or E. Nothing should move, fire or equip from those held inputs.

**Working navigation.** Try A/D or the left and right arrow keys to turn pages, clicking or scrolling to browse, and Esc as an alternative to Q for closing.

## Terra on a crossing

Equip Terra at an unfinished crossing and release Shift. A and D move the [highlighted trio](areas/03-hollow-mountains.md#level-the-crossing) left and right on the diagram. Mouse aim can also select a trio. LMB raises the group one step and RMB lowers it one step. Leave the landing or level the crossing to resume strafing and defense. Release RMB before raising a ward.

While E is held, the spell selector has exclusive input. Neither mouse button moves stones. Release E to return to aiming.

## First walk

The [road from the ruined sanctuary to the village](areas/01-colorless-valley.md#road-to-the-village) teaches looking, walking, jumping, crouching and running before the player finds Chroma. Test this route with ordinary Shift movement and no spells. The exact obstacles are open.

## Velora on Shift

After recovering Velora, hold Shift to sprint just above the ground. Footsteps and head bob stop. Release Shift to settle back into a walk. The [sprint casting restriction](#sprinting-and-casting) still applies.

**Working hover.** Try an 8 cm lift over 0.12 seconds. In first person, raise the viewpoint gently where there is headroom and let the hands settle. In the [other views](third-person-views.md), lift the robe and feet slightly and leave the shadow on the floor. Keep normal collision, jump height and gravity. A gap still requires a jump. A grate still requires a jump or a safe interval. Suppress the cosmetic lift under a low ceiling.

Apply the [crystal rules](areas/05-crystal-caverns.md#two-movement-states) immediately when sprint changes, even while the pose is blending. Once support disappears, fall immediately. Keep Shift held to land on purple and resume hovering. The changing pose must never delay the drop or move the contact point. Velora is silent. Opening the journal preserves the support mode through reading and closing until fresh movement input. Gravity and threats still apply. Prevent switching inside a wall from trapping the player.

## Crystal Caverns camera

Use a side-scrolling view throughout the [Crystal Caverns](areas/05-crystal-caverns.md), from the entrance through the practice stretch and chase. Keep the side view on capture and retry. Return to first person when leaving the caves.

**Working controls.** Constrain movement to one plane. Use A and D for left and right, Space to jump, C to crouch and Shift to sprint. Hold Shift through the deliberate drop to land on purple. Aim along the same plane with the mouse if casting. Keep the spell wheel, book and potion keys. W and S do not move the player into the background.

**Camera.** Use [smooth horizontal look-ahead](third-person-views.md#horizontal-look-ahead) that grows from walking to sprinting and eases back when the magician stops. Show the next crystal surface before the last safe basalt step. Keep the giant visible at the left edge as it closes in. Frame the blue floor and purple shelf together before the drop. Avoid following each small jump vertically. Try the route in reverse after restoration and provide a way back up from the shelf if needed.

## Eternal City camera

Use a top-down view throughout the [Eternal City](areas/07-eternal-city.md), including visits after restoration. Arrive from Mirror Lake. Return to first person at the entrance to the Heart of Creation.

**Working controls.** Keep the overhead camera facing the same direction. WASD moves relative to the screen. Aim with the mouse cursor. Sprint clear of a grate, release Shift, then strafe at walking speed while casting Ignis at an iron sign. Give the player time to resume sprinting before the bull reaches the sign. Keep Space for jumps, Shift for running and the usual spell and inventory controls. Show the landing position with a shadow on the paving. Fade any roof that covers the magician or a hazard.

**Working transitions.** Walk off the lake causeway, follow the [path through the loading screen](world.md#travel-between-levels) and arrive at the city gate with time to get oriented before the first flame burst. On the way out, let the path lead to the bottom of the Heart’s stairs. Check that entering a map by teleport or Continue uses its usual camera.

**Movement checks.** Try a single grate before the bull can charge. Then try two grates firing in turn with a safe stone landing between them. Allow a safe wait between bursts. Test both routes with Velora and compare the timing against ordinary running speed. Show the bull winding up and the next grate warning in the same view.

## Dark mirror camera

Approach the mirror in first person. On the proposed three-lane stairs, A and D jump one lane left or right and LMB fires down the selected lane. End lane control before crossing the glass. Follow the two magicians side by side in a [2.5D run](areas/08-heart-of-creation.md#parallel-paths) around the Heart. The camera changes at the mirror. The player has controlled the same magician since the sanctuary.

**Continuous runner.** From the camera change until the reunion, both magicians advance automatically. Press Space to make Null jump a gap and C to slide him forward under a low obstacle. The original takes his own actions on the upper path. Casting, sliding and reaching for the Heart all happen in motion. Quarter speed slows both runners equally.

**Working slide.** Tap C on the ground to drop into a feet-first slide. Keep forward speed and lower the collision shape as soon as the slide begins. Try 0.6 seconds of game time. Return directly to a running stride once the slide ends and there is headroom. Holding C cannot chain slides. After the first split, leave enough clear track for Null to regain his stride and jump the next gap while the original slides.

**Timing.** Keep both runners at the same angle around the Heart. The outer runner covers more ground in the same time. Test the [paired actions](third-person-views.md#the-mirror-sequence) at quarter speed, with one contextual LMB action and no need to open the wheel. The camera follows the shared turn.

## Working movement model

Keep mouse look immediate. Ease the magician into a stride and let the hands carry a little momentum when the feet stop. The following speeds and timings are starting points for playtesting.

| State | Speed | First-person feel |
| --- | ---: | --- |
| Idle | 0 | A little breathing in the hands. The view settles. |
| Crouch | 1.6 m/s | Lower the eyes smoothly. Keep steps quiet and the book close. |
| Walk | 3.2 m/s | A small rise and fall with each footfall. The hands swing a little farther than the camera. |
| Sprint | 4.8 m/s | Faster, firmer footfalls. Angle the staff back and tuck the book in, keeping the sigil visible. |
| Velora | 7.2 m/s | Hover with no head bob or footsteps. Let the staff trail slightly behind turns. |

Try 0.12 seconds to reach walking speed and 0.08 seconds to stop. Keep diagonal speed equal to straight movement. Let the player slide along an angled wall and step over a low curb without a camera jolt. In first person, hold C to crouch. Check headroom before standing, even if C has been released. Try giving crouch priority over sprint on land. Check the crystal state before allowing a transition inside a cavern wall.

### Jump and landing

Try a 1 m jump with about 0.64 seconds in the air on level ground. Carry takeoff speed, allow small corrections in the air and keep full control of where the player looks. Allow a jump up to 0.1 seconds after leaving a ledge and remember a jump pressed up to 0.1 seconds before landing. Require a fresh press for each jump.

Pause footstep bob in the air. Let the hands lag on takeoff and dip once on landing, scaled to the fall. When the player looks down on a long jump, let the hem of the robe lift briefly into the bottom of the view. Keep the landing spot visible. Tie the glimpse to pitch and airtime so it happens naturally.

### Hands near walls

**Design direction.** Nearby surfaces change how the magician holds the staff and book. A jump can reveal the robe hem. Keep the number of authored poses small.

**Working approach.** Use a ready pose, a tucked pose and small offsets for stride, turning, casting and landing. Blend each hand toward the tucked pose according to its clearance. Test the staff tip as well as the hand. Start easing back about 45 cm before a surface and tuck farther as the gap closes.

- Brush a wall on the right and the magician draws the staff upright beside his shoulder. On the left he folds the book against his chest while keeping its health and mana sigil readable.
- Run straight into a wall and both hands draw back with one soft settling motion. Holding forward against the wall produces no repeated impacts. Ease the hands out when space opens, even while turning around a corner.
- Test at the artist's bench. The staff can pull back over a bucket while the player samples paint at arm's length. Keep the aim point stable, respect the first solid obstruction and prevent casts through walls.
- In the open journal, keep the pages readable near walls. The [journal input rules](#journal-mode) still apply.

### Camera motion

**Design direction.** The head bob reflects the movement state. Magic and incoming damage each have a distinct shake.

**Working approach.** Drive head bob from distance actually walked on the ground. Reduce it during careful aiming and held spells. Let it fade when blocked. Keep the horizon level and the Grimoire steady enough to read.

| Event | Working camera response |
| --- | --- |
| Chroma | A small, quick pulse on release. Let the staff carry most of it. |
| Terra or Ignis | One heavier, short kick that settles before the next cast. |
| Held defense or healing | One gentle pulse when the spell engages. Keep the view steady while comparing markings or aiming a reflection. |
| Taking damage | A brief jolt away from the hit. Let the hands flinch and the health sigil drop even with shake off. Cap overlapping jolts. |

Apply motion only to the presentation. Keep movement, collision, aim direction, spell trajectories and puzzle targeting stable. Clear the offsets on a retry or camera change. Keep the side, overhead and mirror cameras steady enough to read hazards. Try a single [Reduce camera motion](menu.md#basic-accessibility) switch.

### Movement checks

1. Test the [sanctuary road](areas/01-colorless-valley.md#road-to-the-village) at 30 and 60 FPS. Check curbs, stairs, low arches, slopes, braking at an edge and forgiving jump timing.
2. Strafe beside both walls, turn in a tight corner, sprint into a wall and sample all three buckets close up. Test jumping under a ceiling and landing on a moving Terra column.
3. Try starting a sprint while holding Textura, holding a cast through the end of sprint and pressing both buttons during a Velora drop. Check for stuck spells, lost samples and unintended casts.
4. Test the bull decoy after sprinting and both magicians' paired actions. Repeat the precision puzzles with camera motion reduced.

## Edge cases to verify

- Test ordinary and airborne casts, including a fresh cast after sprint release. Hold Textura during an attack. Lumina and Specula block simultaneous attacks.
- Cancel healing on damage, sprint, book or wheel without a mana debit. Esc cancels the wheel and a centered release preserves both slots.
- Test Q above purple, inside blue and during the forced drop. Preserve support through the first two cases until a new movement input. Keep gravity during the drop.
- Recover puzzle falls safely without HP loss. Fatal chase and runner failures use the entrance. In free exploration return to safe ground without damage.
- Offer hold and toggle modes for crouch and sprint. The mirror slide always uses a deliberate C action.
