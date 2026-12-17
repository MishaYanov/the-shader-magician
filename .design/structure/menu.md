# Main menu and settings

[Design index](../README.md) · [Saves and checkpoints](world.md#saves-and-checkpoints) · [Gameplay controls](controls.md)

## Main menu

Keep three primary actions in this order.

| Button | Action |
| --- | --- |
| Continue | Load the saved [level entrance](world.md#saves-and-checkpoints). After completion, try [The restored world](finale.md#after-the-credits). |
| Play | Begin a new journey at the ruined sanctuary. |
| Exit | Close the game. |

**Working layout.** Put a small, labeled Settings button beside the main choices. With a save, show the saved level name under Continue and focus Continue first. Without one, show Continue disabled with “No saved game” and focus Play. If Play would replace a save, ask “Start over and replace your saved game?” Focus Cancel first. Cancel preserves the save.

## Pause menu

Press Esc during play to pause the world and show **Resume**, **Reset Level**, **Settings** and **Exit**. Resume or Esc returns to play. Reuse the two sliders and accessibility options. The Grimoire still leaves the game running.

**Working behavior.** Focus Resume first. Confirm Reset Level and Exit with Cancel selected, explaining that progress since entering the level will be lost. Reset Level restores the [entrance checkpoint](world.md#saves-and-checkpoints) without the introduction. Try Exit returning to the main menu, where Exit closes the game. Pausing creates no save.

Check a pause during a charge, a cavern jump, the stairs and the paired cast. Freeze gameplay timers and restore the previous game speed on resume. The journal or wheel consumes the first Esc to close or cancel. Clear held inputs before handing back control.

## Settings

Two horizontal sliders with visible names and values.

| Slider | Effect |
| --- | --- |
| Sound | Adjust all game audio together. The lowest setting mutes the game. |
| Brightness | Preview the change in the menu. Keep the controls readable at both extremes. |

**Working behavior.** Try 0–100% in steps of 5%. Keep 50% brightness as the original picture. Apply changes immediately and remember both values across restarts and new games, independently of campaign progress. Back closes Settings.

## Basic accessibility

**Working idea.** Add one Reduce camera motion toggle beside the two sliders. Turn off head bob and camera shake while keeping the hands responsive, the health sigil readable and the crouch height change intact. Check that damage and [spell feedback](controls.md#camera-motion) still register through the hands and book.

- Give every control a readable label and a visible focus indicator. Include Settings and Back in keyboard navigation.
- Tab and Shift+Tab move through controls in order. Enter or Space activates a button. Arrow keys change a focused slider. Home and End select its limits. Esc closes a panel or cancels a confirmation and returns focus to the opening button.
- While a panel is open, keep focus inside it. Keep the same controls usable with a mouse.
- Expose each control's name, role, focus and disabled state to assistive technology. Expose slider minimum, maximum and current percentage. A screen reader should be able to announce “Sound, slider, 65 percent” and report changes.
- For a web interface, use labeled buttons and range inputs with ARIA where needed. For the native Player, verify equivalent accessibility support through the operating system. Screen-reader support in the Player still needs testing.

## Checks

Start once without a save and once with a save. Reach every action by keyboard, cancel starting over, adjust both sliders and relaunch. Verify that the settings persist, Continue loads the expected entrance, and the screen reader announces the disabled state, focus and changed values.
