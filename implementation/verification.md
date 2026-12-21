# Verification and playtesting

[Agent coordination](agent-coordination.md) · [Briefs](engine/README.md) · [Handoff format](progress/README.md#handoff-entry)

Use this guide to collect evidence for the current brief. The brief defines acceptance. Start with the smallest check that could expose the fault, then repeat the affected route on the integrated build. The cases below are test instructions. Record actual results in the assignment’s work log.

## Choose the check

| Question | Where to test | Evidence to keep |
| --- | --- | --- |
| Did the rule choose the right result? | Isolated rule test or deterministic replay | Starting state, input, world observations, tick and resulting values. Include one rejected action. |
| Does the authored scene work? | Editor Play, Stop, reopen | Scene and role IDs, key frames, observed behavior and any unexpected authored changes. |
| Does the player see, hear or control it correctly? | Native Editor Play and Player as required by the brief | Short capture or observation with settings. For focus and accessibility, record the input sequence, focus target and announced value. |
| Does it survive installation, travel and quitting? | Clean standalone package and isolated profile | Package identity, entry snapshot, action sequence, exit method and restored state after a new process starts. |
| Can a newcomer discover it? | First-time player, unfamiliar with the solution | [Discovery observations](#discovery-playtest) recorded separately from technical passes. |

Verify the exact revision, local changes, host, content set and starting save before comparing two results. Use disposable copies for broken references, damaged saves and interrupted writes. Keep personal profiles untouched. Use the [build and export workflow](build-and-export.md) and check [A](progress/dependencies.md#a) and [M0](progress/M0.md) for any gameplay-specific build requirements. If a host cannot run, report that gap.

## First integrated route

Use [M2](engine/m2-valley.md) as the first repeatable route. Start each branch from an isolated copy of the same sanctuary entrance. Record the initial potion slots and inventory. Keep the deer alive unless the branch calls for a death.

| Case | Action | Observe |
| --- | --- | --- |
| V1 · Acquisition | Watch the opening on one run and skip it on another. Reach the bench and press F once. | Both openings give control at the same entrance. The painting grants Chroma once. The world stays gray and the sample starts empty. |
| V2 · Miss and reset | Sample yellow, miss, then hit the crown. Finish a deliberately wrong set. | The miss keeps the sample. The crown consumes it once. The failed set resets the puzzle while retaining Chroma and inventory. |
| V3 · Peaceful | With zero mana, bypass the deer, solve the seals and walk into the forest. | Free actions succeed. The deer walks through the opened gate to the woodland road, the mouse stays suspended and the gate opens once. Compare the forest entry with the [example record](data-contracts.md#example-entrance-record) using actual IDs and inventory. |
| V4 · Casualty | Kill the deer, record where it fell, clear the village and enter the forest. | The revealed body stays at the recorded location on return. Compare the outcome with V3. |
| V5 · Death | Change inventory and die in the garden before clearance. | Restart at the sanctuary with the entry inventory, original pickups, live deer, no Chroma and no repeated opening. |
| V6 · Reopen | Restart the process after the forest entry on V3 and V4. Continue. Revisit the village through the M2 test harness. | Confirm the correct entrance, color on the first visible frame, stable pickup identities and the matching deer outcome. No second reward. |

Compare durable IDs, life states, positions, cleared areas, unlocks and resources across hosts. Ignore volatile handles and presentation timing. If the states first differ before the gate opens, reduce the test to that earlier action.

## Permanent changes

- Quit before leaving a newly cleared village. Expect the sanctuary spawn, Chroma, the same deer outcome, collected pickups, inventory and the unlocked path. On a fresh branch retry before clearing. Lose the uncommitted spell, retain discovered swatches and restore the original deer.
- Intercept a paint shot with an animal. Verify no damage. Recolor one shutter, exit and return. Expect the authored finish and saved pigments. Inspect the gray magician beside the colorful staff.
- Compare a first visit with a teleport. The first fills HP and mana. A later arrival grants neither a refill nor another recovery increase.
- Quit during the mirror, immediately after reunion, at the canvas and after selecting a mixed color for the flower. Expect stairs, painting, painting and restored sanctuary respectively. A missed shot cannot change the ending. Verify the exact flower in four places and a frozen journey time.
- Test the two endings, silent play, reduced motion, scaled text and keyboard focus. Confirm no resurrection, hostile AI, damage or boss replay in restored exploration.

## Checks to repeat as the game grows

| Change | Repeat |
| --- | --- |
| Controls, movement or view | [M1](engine/m1-magician.md) sprint and wall checks. Open the journal under threat, release the wheel and lose focus during a held action. Check for stuck casts and incorrect time scale. |
| Saved progress, spell costs or animal rules | V2–V6, then [M3](engine/m3-spells-and-animals.md) interrupted heal and [M4](engine/m4-forest-to-chapel.md) revival. Quit before and after leaving the revived animal’s map. Expect the animal alive in both cases under the [save policy](progress/decisions.md#d06). |
| Camera transitions or hazards | [M5](engine/m5-caverns-to-city.md) late capture, reflected bell behind the pillar and bull redirect. Verify the next area's camera, inputs and sound after each transition. |
| Ending, travel or menus | [M6](engine/m6-heart-and-endings.md) no-shot ascent, late failure, both animal outcomes and missed final shot. Repeat [M7](engine/m7-menus-and-postgame.md) Continue and settings checks on separate profiles. |
| Build, packaging or performance | Use [J](engine/j-host-parity.md) and [M8](engine/m8-release.md) on the exact candidate. Record hardware, timings, repeat-travel resource counts and missing coverage. |

## Discovery playtest

Give a new player the starting controls and let them explore. Keep the solution, animal consequences and ending reveal private. Observe without prompting after a delay. If the player asks for help, record the point of intervention and separate assisted results from unaided discoveries.

- Record elapsed time, the first action attempted, the cue the player noticed and the next action. Include retries and time spent reading the book.
- After a puzzle, ask “What made you try that?” At the forest tree, check whether the player recognized the Grimoire reference without being told where to look.
- Distinguish a missed clue from an input that failed despite the right idea. Replay the latter with the same aim and state. Link a reproducible failure to [known issues](progress/known-issues.md).
- For a full run, separate mandatory play, loading, retries and optional exploration. Compare with the [time budget](../.design/structure/world.md#working-time-budget). Preserve the [discovery approach](../.design/structure/spellbook.md#discovering-the-rules) when suggesting changes.

## Report the result

Use one row per check and host in the [existing handoff](progress/README.md#handoff-entry). Use **Pass** for an observed match, **Fail** for a reproduced mismatch and **Not run** for missing coverage. Explain any untested condition. Keep the failure record when adding a passing retest.

| Brief check or case | Host and starting state | Expected | Observed | Result | Evidence or issue |
| --- | --- | --- | --- | --- | --- |
| … | … | … | … | … | … |
