# F · Live UI and accessible controls

[Plan](README.md) · [Requirements](engine-requirements.md) · [Grimoire](../../.design/structure/spellbook.md) · [Menu](../../.design/structure/menu.md)

**UI and host integration** · Planned · Depends on [A](a-gameplay-integration.md), [B](b-input-and-clocks.md)

Give project screens a way to show arbitrary game data, send validated commands and accept keyboard input while the world is running or paused.

## Implementation

1. Inspect `crates/engine-core/src/ui_document.rs`, `crates/runtime/src/game_ui.rs` and `apps/game/src/game_ui.rs`. Test data and action bindings beyond the existing health, grounded, speed and pause actions. Reject invalid bindings during validation.
2. Demonstrate two independent values on the closed book, a live page with selectable entries, an Atlas destination and a wheel selection. Prefer existing images and parameters for radial fills. Verify the same data source drives the floating book.
3. Implement or demonstrate focus traversal, confirm and cancel, disabled state, focus restoration and range controls. Expose readable names, roles, values and state to the native accessibility layer. Test the application with a screen reader.
4. Keep journal, wheel and pause ownership consistent with B. Handle an invalid or currently locked travel command without leaving the screen in a pending state.

## Acceptance checks

- [ ] Change mana alone. Only its arc changes. Test critical HP without color. The floating book never hides a required landing.
- [ ] Turn pages under threat. The player cannot cast. Esc closes the book before opening pause. Verify mouse and keyboard navigation.
- [ ] Start without a save, then with a save. Check Continue focus, disabled feedback, slider values and cancellation of destructive actions.
- [ ] Verify keyboard-only input and screen-reader announcements in the Player. Report any gap even when Editor controls work.
- [ ] Navigate all five ribbons, wheel and confirmations without losing focus. Verify sensitivity, interface scaling and hold or toggle movement controls. Pair audible warnings with visible cues.

## Handoff

Return the typed field and action definitions, sample screens, focus trace and native accessibility results. Feeds [M2](m2-valley.md).
