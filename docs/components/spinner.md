# Spinner

Status: implemented (P1). A spinning loading indicator: something is in progress and how long it takes is unknown.

## Usage

- A small area, a row or a panel is loading or submitting.
- Search terms: spinner, loading indicator, activity indicator, loader.

## When not to use

- A button is submitting: use `Button`'s `loading` (it uses this spinner and also blocks presses).
- First load of a block whose shape is known: use `Skeleton`.
- The progress is known (a percentage): use a progress bar (`nsh/base`'s `Progress`; this library's `Progress` comes
  later), not a spinner.

## Built on

`nsh/base` has no counterpart; this library draws an arc on a `canvas`, as lucide's `loader-circle` draws it, whose two
ends are animated values: it stretches and shrinks while the whole turns at a constant speed (an indeterminate circular
progress, as Material's; see "Look"). The turn is `foundation`'s spin, an NSH motion that ignores reduced motion; the
ends' keyframes run regardless of it too (see "States" and "NSH gaps"). It has no behavior. `Button`'s `loading` and a
loading toast draw the same arc, so what stops a spinner stops them.

## API

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `size` | `size` | `Size`: `"xs"` \| `"sm"` \| `"md"` \| `"lg"` | From context, else `"md"` | The icon's edge; see below |
| `accessibilityLabel` | `accessibility_label` | `string` | `"Loading"` (translated with `setTranslator` in TSX, `labels::set_translator` in Rust) | Screen reader label |
| `class` / `style` | `class` / `style` | | | The root, which is the arc's canvas; `class="size-8"` goes beyond the four sizes |

No events, no children, no parts.

## Variants and sizes

- No `variant`. The color follows the text (see "Look").
- `size`:

| `size` | Edge | Class |
|---|---|---|
| `xs` | 12 | `size-3`, the icon in an xs button |
| `sm` | 14 | `size-3.5` |
| `md` | 16 | `size-4`, the default |
| `lg` | 16 | `size-4`, same as `md`; for larger use `class="size-5"` or change the `icon-size-lg` token |

The edge is the foundation's icon edge for that `Size`; the spinner declares no token of its own. Without `size` it takes
the default from context as icons do, so in a `size="sm"` button it is 14.

The spinner has the four `size`s of the conventions, so a spinner in a control of the same `size` matches its icons.
Larger ones (32 in the middle of a page) use `class="size-8"`. Not enlarged on touch screens: it is not a control.

### Look

In classes: `size-4`, color `currentColor` (the surrounding text); no class draws the arc.

| | Value |
|---|---|
| Shape | An arc as `loader-circle` draws it: radius 9 and stroke 2 in a 24 box, round caps, scaled to the box it is laid out in (a `size-8` spinner draws in the middle of its 32 box) |
| Color | Inside a library part that colors its text (a `Button`, a `Card`, a menu row, a `Badge`…), that text color (`currentColor`): the button's text color in a button. Elsewhere `foreground`, so it shows in both appearances. Another color: `class="text-…"`, which goes over both |
| Animation | Endless. The arc stretches from 20° to 280° as its head runs ahead, then shrinks back as its tail catches up, each half on `cubic-bezier(0.4, 0, 0.2, 1)`, 1333 ms a cycle; both ends finish a full turn on, so cycles join without a jump. Beneath, the whole turns at a constant speed, once every 1568 ms, so while one end eases to a stop the arc still moves |

No color token: following the text keeps it right in every button variant; to change it everywhere, change the text
color where it sits.

Outside the library's parts NSH hands an svg black as its text color whatever the appearance, and a component cannot
tell that default from a color an app set (see "NSH gaps"). So the parts that color their text say so through the
foundation's text color context, and a spinner outside them takes `foreground`, as the library's `Icon` does. A spinner inside an app's own colored
`View` (`class="text-muted-foreground"`) therefore also takes `foreground`: give the spinner the class itself.

## States

- **Reduced motion**: keeps spinning (decided), the arc stretching and shrinking as it turns. The spin is the "still in
  progress" information; a still icon looks frozen. macOS and iOS system spinners keep spinning under reduced motion, and WCAG 2.3.3 exempts animation that is
  essential to the information. This is an exception to conventions.md's "transitions go to zero under reduced motion":
  it is not a transition. NSH's core starts no keyframe animation (`animate-spin` included) under reduced motion, so the
  spinner turns through an NSH motion played with `play_ignoring_reduce_motion` instead, and its ends are animated
  values, whose keyframes reduced motion does not stop.
- **Out of sight**: it stops where it is while the app is not visible (`lifecycle()` is `background`: its windows
  minimized, covered or hidden, a hidden browser tab), and while the app pauses the library's loops
  (`foundation::motion::set_loops_paused`, Rust); it turns again, from the top, when that ends. The arc's ends stop
  with the turn and stay still as they are, and start again from the top of their cycle with it. Nobody sees a hidden
  spinner, and an endless animation keeps the display's clock running. [Skeleton](skeleton.md)'s "Pausing" has the
  whole table; an app that wants spinners still with reduced motion passes
  `set_loops_paused(|| reduce_motion())`.
- **`spinner-animate` 0**: it does not turn and its arc keeps its length, for the app or for a `ThemeScope` (a part of
  the screen the app knows is hidden; a screenshot test).
- No hover / active / focus / disabled.

## Pointer and touch

No difference.

## Accessibility

- No Tab stop, no pointer events.
- Role `progressbar` (indeterminate), label `accessibilityLabel` (default "Loading"), state `busy`. The web would use
  `role="status"`; NSH has no `status` role, and an indeterminate `progressbar` is the role macOS and iOS give their own
  spinners (`NSProgressIndicator`, `UIActivityIndicatorView`).
- Inside `Button`'s `loading`, the button removes the spinner's own accessibility node and reports busy on itself, so it
  is not read twice (P0 Button's job; noted here).

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.

<!-- tokens:spinner -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `spinner-animate` | number | `1` | 1 |
<!-- /tokens -->

`spinner-animate` is read by everything that draws the spinner's arc: `Spinner`, `Button`'s `loading`, a loading
toast. It stops both the turn and the arc's stretching.

No tokens for the look: the edge is the foundation's icon edge (`icon-size-xs/sm/md/lg`, 12 / 14 / 16 / 16), the color
follows the text (`foreground` outside the library's parts), and the animation's timing is fixed (NSH tokens cannot hold a curve). To change size or color
everywhere, change the `size` or the text color where it sits.

## Examples

```tsx
import { Spinner, Button } from "nsh-longbridge";

<View class="flex-row items-center gap-2">
  <Spinner size="sm" />
  <Text class="text-sm text-muted-foreground">Syncing…</Text>
</View>

<Spinner class="size-8 text-primary" accessibilityLabel="Loading orders" />
```

```rust
use nsh_longbridge::{spinner, Size};

view().flex_row().items_center().gap_2()
    .child(spinner().size(Size::Sm))
    .child(text("Syncing…").app_class(Some("text-sm text-muted-foreground".into())))

spinner().app_class(Some("size-8 text-primary".into())).accessibility_label("Loading orders")
```

## NSH gaps

- **No `status` accessibility role.** Workaround: an indeterminate `progressbar` with `busy` (see "Accessibility").
- **`animate-spin` stops under reduced motion.** NSH's core drops every keyframe animation then, with no way for a view
  to opt out. Workaround: `foundation`'s spin (a `motion()` bound to the canvas, played ignoring reduced motion), and the
  arc's ends are animated values whose keyframes reduced motion does not stop.
- **A drawing does not scale to its canvas's box.** A `Painter` cannot map a view box onto the box (only an `svg` can),
  so a class that resizes the spinner would leave the arc at the size `size` gives, off center. Workaround: the canvas
  keeps its laid-out size (`on_layout`) and draws again for it.
- **The default text color is black, and an unset color cannot be told from a set one.** Outside any `text-…` class an
  svg's `currentColor` is black, also in the dark appearance, so a bare spinner (or `Icon`) was black on black.
  Workaround: the library's parts that color their text provide the foundation's text color context, and the spinner
  and `Icon` take `foreground` where none does. A theme-aware default text color (or a way to ask whether one is inherited) would let it follow the
  text everywhere.

## Decisions

- Keeps spinning under reduced motion (review outcome).
- Stops while nobody can see it (the app out of sight, or paused by the app): that is not a state it reports, and it
  resumes by itself.
- An arc that stretches and shrinks while it turns, not an icon turning at a constant speed: it reads as alive rather
  than mechanical. Varying only the turning speed of a fixed arc was tried (an eased turn with a rest, then a speed
  that swings once a turn); both looked abrupt or off. `Button`'s and `Toast`'s loading spinners draw the same arc.
- Outside the library's parts it is `foreground`, not the inherited (black) text color, so it shows in the dark
  appearance; a class color goes over it.
- A busy indeterminate `progressbar`, not a status region (evaluated against the web's `role="status"`). NSH has no
  `status` role; macOS and iOS name their own spinners so; and a polite live region (the other half of `status`,
  NSH's `accessibilityLiveRegion`) is not set by default: a region that appears with its words is not announced on
  every platform, and a page with a spinner per row would speak for each. An app whose loading must be heard
  announces it (`announceForAccessibility("Loading orders")`), or sets `accessibilityLiveRegion="polite"` (a host
  prop) on the one spinner that stands for the page.
