# Changelog

Changes to the public API, newest first. Within `0.1.x` the API only grows ([docs/api-design.md](docs/api-design.md),
"Versions"); a breaking change is listed here with its migration, and in that document's "Exceptions".

## Unreleased

### Breaking: press events carry a `PressEvent`

Every press event of the library passes the press, as NSH's elements pass theirs to `onPress`: `onPress(e)` with
`{ position, pagePosition, modifiers, clickCount, pointerType }`. `clickCount` is 0 when no pointer made the press
(Enter or Space while focused, an assistive technology's activation); `pointerType` is `"mouse"`, `"pen"` or
`"touch"`, `null` without a pointer. This is the one exception to "the API only grows" within `0.1.x`
([docs/api-design.md](docs/api-design.md), E4, E5 and "Exceptions").

Changed: `Button`, `AlertDialogAction`, `AlertDialogCancel`, `DialogClose` (`ButtonEvent::Press`),
`SelectionBarAction` (`SelectionBarActionEvent::Press`) and `InputGroupButton` (`InputGroupButtonEvent::Press`) now
have `Press(PressEvent)`.

Migration:

- **TSX**: nothing to change; `onPress={() => save()}` still type-checks, and `onPress={(e) => …}` reads the press.
- **Rust**: a listener takes the event.

  ```rust
  // Before
  button().on_press(move || save())
  // After
  button().on_press(move |_: &_| save())
  // Reading the press: a menu opened from the keyboard takes the focus.
  button().on_press(move |e: &PressEvent| open_menu(e.pointer_type.is_none()))
  ```

  `move |_| ..` does not compile (the argument must be a reference to be general over its lifetime): write
  `move |_: &_| ..`. A function passed as the listener (`.on_press(save)`) becomes a closure that calls it.
  NSH's prelude also exports a `PressEvent` (its elements' own); with both `use nsh_core::prelude::*` and
  `use nsh_longbridge::*`, name this one `nsh_longbridge::PressEvent` or rename it on import.
- A Rust `match` on `ButtonEvent::Press`, `SelectionBarActionEvent::Press` or `InputGroupButtonEvent::Press` binds
  the payload: `ButtonEvent::Press(e)` (or `Press(_)`).

### Added

- `PressEvent` and `PointerType` (`"mouse" | "pen" | "touch"`), at the crate root.
- `Toggle`: `onPress(e)`, after each `onChange({ pressed })`; `onFocus`, `onBlur`.
- `TabsTrigger`: `onPress(e)` (also for the selected tab; not when the arrows reach it), `onFocus`, `onBlur`,
  `hitSlop`; its events are `TabsTriggerEvent`.
- `Button` (and `AlertDialogAction`): `selected`, `expanded`, `role`, `hitSlop`; with `AlertDialogCancel` and
  `DialogClose`, `onFocus` and `onBlur`.
- `DropdownMenuItem`: `role`.
