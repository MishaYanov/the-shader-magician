# Next design passes

[Design index](README.md)

## Before the asset inventory

- **Discovery playtest.** Check the [book and world clues](structure/spellbook.md#discovering-the-rules) with new players. Test confirming the carving at the tree. Keep clues available without prompting players after a delay or counting failed attempts.
- **Encounter placement.** Test the [proposed routes and potion locations](structure/encounters.md) with no kills. Check the deer, horse and goat revival sites on return. Verify the models and animations during the asset inventory.
- **Restoration and ending.** Review the [eight world changes](structure/world.md#what-changes-where) and the proposed [ancient tree shot](structure/finale.md#the-ancient-tree). Review [free travel after the ending](structure/finale.md#after-the-credits), including Lumina and an optional replay. Credits have an empty scene reserved. Content and presentation can wait.

## 1. Areas, layouts and puzzles

All eight regions have an initial design. Review each route from [Colorless Valley](structure/areas/01-colorless-valley.md) to the [Heart of Creation](structure/areas/08-heart-of-creation.md) and fill the remaining gaps.

- Entrances, sightlines, landmarks, elevation, shortcuts and return paths.
- First arrival with the previous levels’ spells, the exit path, loading screen and safe arrival on the next map.
- How the player finds the shader, learns its use and reads the puzzle's clues.
- The computer science idea behind each puzzle, the intended solution, a plausible wrong attempt, feedback and reset. Test mana recovery where casts cost mana. For [Terra](structure/areas/03-hollow-mountains.md#designer-walkthrough), check the free environmental casts, alternate orders and safe traversal after reset.
- Nullborn placement, a peaceful route and access to any bodies after clearance.
- The visible change, what opens next and how long the first visit and return should take.

## 2. Spells

Playtest the [spell and monster balance proposal](structure/balance.md) in unlock order. Check each puzzle with the abilities available on first arrival and with empty mana. Review the [remaining spell questions](structure/spells.md#next-spell-pass) on return visits.

## 3. Locomotion

Playtest the [movement model](structure/controls.md#working-movement-model) on the sanctuary road. Tune speeds, head bob, hand clearance and the landing response. Check the [sprint restriction](structure/controls.md#sprinting-and-casting) in every camera view. Test the [three full-body views](structure/third-person-views.md) with a shared set of poses, especially the Velora drop and the two different actions at the mirror.

## 4. Monster AI and locomotion

Choose the [creature families](structure/nullborn.md) and use each level’s killable encounters to determine [potion placement](structure/resources.md#potion-placement). Define detection, movement, attack tells, avoidance, loss of pursuit, death, animal behavior and revival.

## 5. Remaining design questions

- **Save and retry.** Compare [local puzzle resets](structure/world.md#failure-and-retry) with the [entrance reset on death](structure/world.md#saves-and-checkpoints), including potion pickups, spell recovery and the Velora exception. Try the [F prompt and automatic pickups](structure/interaction.md). Check quitting before and after a return trip to revive the deer.
- **Finale.** Check whether players can discover who they control from the first asymmetric obstacle. Tune the paired actions and retries. Try the [two proposed endings](structure/finale.md#working-ending-check). Check the last chance to return, the painting and Continue after the credits.
- **Narrative.** Test the [level introductions and book entries](structure/narrative.md) for orientation and pacing. Check when players recognize the hand in the glass. Verify safe skips, retries and revisits.
- **Interface and accessibility.** Test [Continue, Play, Exit and Settings](structure/menu.md) with keyboard and screen reader. Test the [Esc menu](structure/menu.md#pause-menu) and E skip without opening the wheel. Check the Grimoire, map, prompts, readable glyphs and cues that work without color or sound.
- **Playtests.** Check all seven transitions, local detours, teleport returns and level restarts. Time a first run and a complete revival run. Test the road to the village with no magic, the Chroma puzzle without a defensive spell and the kingdom with no dead animals.
- **Technical feasibility.** Confirm the agreed visual changes and gameplay can run in both Editor Play and the independent Player. Measure the [hardware targets](structure/performance.md) on a modest PC. Keep engine requests separate from the game’s design.

## 6. Assets, VFX and SFX

Save this pass for last. Compare the [art and audio requirements](structure/assets.md) with the existing collection. Mark what can be reused as is, what needs adapting and what is missing. Use the gaps to decide which assets, visual effects and sound effects to generate, including any variations needed before and after restoration.
