# ScrollArea

Status: implemented (P3). A region that scrolls its content, vertically, horizontally or both, with thin, rounded
scroll bars in this library's look on the desktops, shown while it scrolls.

## Usage

- A fixed-height list or text inside a card, a popover, a side panel: tags, release notes, a log, a file list.
- A row wider than its container (cards, thumbnails, a long code line) that scrolls sideways.
- A large canvas or grid that scrolls both ways.
- Search terms: scroll area, scroll view, scroll container, scrollable, overflow, scroll bar, custom scrollbar.

## When not to use

| Need | Use instead |
|---|---|
| Thousands of rows | NSH's `List` (virtualized), or [DataTable](data-table.md) for a grid |
| The whole page or screen scrolling | The screen's own scroll view (`Scroll`): its bar is the platform's |
| A bar beside a fixed header, along two panes, or over a list | `nsh/base`'s `Scrollbar` placed by the app over the view it names |
| Every scroll view of the app in one look | `nsh/base`'s `Scrollbar.setTheme` (TS) / `set_scrollbar_theme` (Rust) |

## Built on

A core scroll view (TSX `Scroll`, Rust `scroll()`), with its own indicator turned off on the desktops, and `nsh/base`'s
`Scrollbar` (`crates/nsh-base/src/scrollbar.rs`) over each edge that scrolls. `Scrollbar` owns the behavior and has no
look; this library adds the look, the placement and the choice of when its bars replace the platform's.

| `nsh/base`'s `Scrollbar` | Here |
|---|---|
| `scroll` (the target) | Not exposed: each bar follows the area's own scroll view |
| `axis` | From `orientation`: one bar per axis that scrolls |
| `mode` (`ScrollbarMode`) | Taken as is (`mode`), with its default `"scrolling"` (Decisions 2) |
| `motion` (`ScrollbarMotion`) | Not exposed: fades of `duration` in and `duration-slow` out, `nsh/base`'s 2000 ms idle |
| `minThumbLength` | Not exposed: `nsh/base`'s 48 |
| `class` / `style` (the bar, its track) | `scrollbarClass` / `scrollbarStyle`, after the library's placement and look |
| `thumbClass` / `thumbStyle` | Taken as is, after the library's look |
| `accessibilityLabel` | Not exposed: the bars are hidden from accessibility (below) |
| Behavior: the thumb follows the content, a drag of it or a press on the track scrolls, fades, touches passing through a hidden bar, the terminal's own bars | Used as is |

| Core scroll view | Here |
|---|---|
| `horizontal` | From `orientation` |
| `scrollbar` | `false` where this library draws the bars, `true` elsewhere |
| Its events, `ref`, `bounces`, snapping, insets | Not exposed (Decisions 4) |

### Where the library's bars replace the platform's

What the platforms draw for a scroll view's own indicator today:

| Platform | Its own indicator | Here |
|---|---|---|
| macOS | NSH draws a thin gray thumb over the content: while scrolling with overlay scrollers (a trackpad, "Show scroll bars: When scrolling"), also under the pointer with legacy ones | The library's bars |
| Windows, Linux | NSH's thin gray thumb over the content | The library's bars |
| The web on a desktop | NSH hides the browser's bar (which would take room and, on Windows, show arrow buttons) and draws its own thin gray thumb | The library's bars |
| iOS, Android, the web on a touch screen | The system's indicator (the browser's thin one), shown while scrolling, moving with the content on the main thread | **Left to the platform** |
| A terminal | The terminal's own scroll bar | **Left to the terminal** |

On the desktops the platform's indicator is a fixed gray that no token reaches; the library's bars take the theme's
colors and sizes and are the same on the four. On touch screens a bar is no target (a tap near the edge must not jump
the content: `nsh/base`'s `Scrollbar` lets touches through there too), and the system's indicator already follows the
platform's look and motion, so the area keeps it: `mode`, `scrollbarClass` and `thumbClass` do nothing there. Which of
the two an area takes is decided when it is made (`is_desktop()`, and not in a terminal), as `nsh/base`'s own
desktop-or-touch choices are: an area does not switch while it is shown.

### Why not a scroll view's own themed bar

A core scroll view can draw a built-in bar of its own theme (`scroll().scrollbar(ScrollbarTheme)`, TSX
`scrollbar={theme}`), which the core keeps over its viewport. The area does not use it, even for one axis:

- **One structure for the three orientations.** In `"both"` the horizontal scroll view is inside the vertical one and
  as tall as its content, so its own bar would sit at the content's bottom, not the area's; the area places both bars
  itself, and so places the single-axis bars the same way.
- **A look that follows the tokens.** A theme's looks are class strings fixed in its value: a token, scope or
  appearance change would hand the view a new theme, which the core answers by releasing the bar and making a new one.
  A `Scrollbar` the area makes takes its classes as bindings and restyles in place, and takes the app's
  `scrollbarStyle` / `thumbStyle` as they are.
- **Hidden from accessibility, at the end side**: the area wraps each bar in a view it controls (below).

### Implementation

- `#[component] fn ScrollArea`: a root view (`relative`, a column, clipping what overflows it, so a rounded `class`
  clips the content) holding the scroll views, then one `Scrollbar` per axis that scrolls, drawn over them.
- `orientation="vertical"`: one vertical scroll view; `"horizontal"`: one horizontal scroll view; `"both"`: a
  vertical scroll view holding a horizontal one as wide as its viewport (as `nsh/base`'s `DataTable` nests them),
  the vertical bar following the outer view and the horizontal bar the inner one. The scroll view grows with the
  root (`flex-auto`, `min-h-0`): the root's `class` sizes the area (`h-72`, `max-h-72`, `w-96`), and a root without
  a height is as tall as its content.
- The children are the scroll view's content, as they are.
- Each bar is a `Scrollbar` of the area's scroll view, placed by classes generated from the tokens, before the app's
  `scrollbarClass` (`foundation::scrollbar`, which the library's later scroll bars share): a vertical bar
  `absolute top-0 bottom-0 end-0` (the end side: the left in a right-to-left layout), `scrollbar-width` wide; a
  horizontal one `absolute start-0 end-0 bottom-0`, as tall. Its padding `scrollbar-padding` holds the thumb off the
  edges; its fill is `scrollbar`. With `orientation="both"` a bar stops `scrollbar-width` before the corner while the
  other axis overflows (the area watches both scroll views, as the bars do), so the two never cross and a lone bar
  runs to the corner.
- The thumb's classes: across the whole track's content box, corners `scrollbar-thumb-radius`, fill
  `scrollbar-thumb`, `hover:` and `active:` (dragged) `scrollbar-thumb-hover`, the color transitioning over
  `duration` (none with reduced motion); the app's `thumbClass` after them.
- The bars fade in over `duration` and out over `duration-slow`, `nsh/base`'s fades; none with reduced motion, and
  none in the `always` mode (`nsh/base`'s rules).
- Where the platform keeps its indicator (touch screens, a terminal), the scroll views keep `scrollbar` and no bar is
  made.

## API

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `orientation` | `orientation` | `"vertical"` \| `"horizontal"` \| `"both"` (`ScrollAreaOrientation`) | `"vertical"` | Which ways the content scrolls, each with its bar; read when the area is made |
| `mode` | `mode` | `"scrolling"` \| `"hover"` \| `"always"` (`nsh/base`'s `ScrollbarMode`) | `"scrolling"` | When the bars show: while scrolling; also while the pointer is on a bar (a hidden bar then takes the pointer over its strip); always. Never while the content fits |
| `scrollbarClass` / `scrollbarStyle` | `scrollbar_class` / `scrollbar_style` | | — | Each bar, its track: width (`w-4`), fill, padding; after its look |
| `thumbClass` / `thumbStyle` | `thumb_class` / `thumb_style` | | — | Each thumb: fill (`bg-primary/40`), corners; after its look |
| `class` / `style` | `class` / `style` | | — | The root: its size (`h-72 w-48`), edge (`rounded-md border`); merged last |
| `children` | `.child(..)` | elements | — | The content that scrolls |

No events and no ref methods (Decisions 4). No `size` and no variants: the bars' sizes are tokens.

Coming from a web scroll area (`<ScrollArea className="h-72 w-48 rounded-md border">`): the same here with
`class`. Its `<ScrollBar orientation="horizontal" />` child is `orientation="horizontal"` (or `"both"`) here: an NSH
child component cannot place itself outside the scrolling content, nor find the area's scroll view.

### Parts

| Part | What | Customize with |
|---|---|---|
| root | The area: sizes it, clips the content to its corners | `class` / `style` |
| scrollbar | Each bar, its track: placed over the area's edge, takes presses where it shows | `scrollbarClass` / `scrollbarStyle` |
| thumb | Each bar's thumb, sized and placed along the track by `nsh/base` | `thumbClass` / `thumbStyle` |

## Variants and sizes

### Look

| Part | In classes | This library |
|---|---|---|
| scrollbar (vertical) | `flex h-full w-2.5 border-l border-l-transparent p-px touch-none select-none transition-colors` | `scrollbar-width` (10) wide, over the end edge, `scrollbar-padding` (2) around the thumb, fill `scrollbar` (none) |
| scrollbar (horizontal) | `flex h-2.5 flex-col border-t border-t-transparent p-px` | The same, as tall, over the bottom edge |
| thumb | `relative flex-1 rounded-full bg-border` | 6 thick, corners `scrollbar-thumb-radius` (3, round), fill `scrollbar-thumb`, `scrollbar-thumb-hover` under the pointer and while dragged |

In dark the thumb is `muted-foreground` at 40% (a mid gray on the dark page), as in light: `border` (shadcn's thumb)
is white at 10% there and nearly disappears (Decisions 3).

### Orientation

| `orientation` | Scroll views | Bars |
|---|---|---|
| `"vertical"` | One, vertical | Over the end edge |
| `"horizontal"` | One, horizontal | Over the bottom edge |
| `"both"` | A vertical one holding a horizontal one | Both, each stopping before the corner while the other shows |

## States

| State | Look |
|---|---|
| Content fits | No bar (`nsh/base`'s), and none takes the pointer |
| At rest (`scrolling`, `hover`) | Hidden; `scrolling`'s takes no pointer, so a press there reaches the content; in `hover`, the pointer on a bar's place shows it |
| Scrolling | Shown, then fading out 2000 ms after the last scroll, unless the pointer is on it |
| Thumb under the pointer, dragged | `scrollbar-thumb-hover` |
| `always` | Shown whenever the content overflows, without fades |

No focus or disabled: the bars are not focusable, and the area is not a control.

## Pointer and touch

- Pointer: a drag of the thumb scrolls with it, a press on the track centers the thumb there and a drag goes on
  (`nsh/base`'s). A shown bar takes the pointer over its strip; a hidden one lets it through to the content, except
  in the `hover` mode, where it takes it to show itself (a press there scrolls instead of reaching a row's button).
- Touch screens: the platform's indicator, no library bar (above).

## Accessibility

The scroll view is what assistive technologies scroll (their scroll gestures, VoiceOver's three-finger swipe), as
with any scroll view. The library's bars repeat it for the pointer only: they are hidden from accessibility
(`accessible(false)`, `accessibility_elements_hidden(true)`), so a screen reader does not stop on two unlabelled
views. Host props (`accessibilityLabel`, `testID`, `role`) go to the root.

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
Values are those of `nsh/base`'s default theme.

<!-- tokens:scrollbar -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `scrollbar` | color | `transparent` |  |
| `scrollbar-width` | length | `spacing × 2.5` | 10 |
| `scrollbar-padding` | length | `spacing × 0.5` | 2 |
| `scrollbar-thumb` | color | `muted-foreground × 40%` |  |
| `scrollbar-thumb-hover` | color | `muted-foreground × 60%` |  |
| `scrollbar-thumb-radius` | length | `(scrollbar-width − scrollbar-padding × 2) × 0.5` | 3 |
<!-- /tokens -->

- The `scrollbar-*` tokens are a family (tokens.md, "Families"), declared by `foundation::scrollbar` and owned by this
  spec: the library's later scroll bars (a list's, a table's) read the same ones, so a theme restyles every bar.
- `scrollbar` is the bar's track (the bar is the part, so its fill has the part's bare name); none by default, as
  the platforms' overlay bars.
- `scrollbar-width` is the bar's whole thickness, its padding included (CSS's `scrollbar-width`); the thumb is
  `scrollbar-width − 2 × scrollbar-padding` thick.
- `scrollbar-thumb-radius` is half the thumb's thickness: a round thumb at any width.
- `scrollbar-thumb-hover` is also the dragged thumb's fill (no `-active` token: the two are one look).
- Other tokens it reads: `duration`, `duration-slow`.

## Examples

TSX:

```tsx
import { Text, View } from "nsh";
import { ScrollArea, Separator } from "nsh-longbridge";

const tags = Array.from({ length: 50 }, (_, i) => `v1.2.0-beta.${50 - i}`);

<ScrollArea class="h-72 w-48 rounded-md border">
  <View class="p-4">
    <Text class="mb-4 text-sm font-medium">Tags</Text>
    {tags.map((tag) => (
      <View>
        <Text class="text-sm">{tag}</Text>
        <Separator class="my-2" />
      </View>
    ))}
  </View>
</ScrollArea>

// Sideways.
<ScrollArea orientation="horizontal" class="w-96 rounded-md border">
  <View class="flex-row gap-4 p-4">{/* … */}</View>
</ScrollArea>

// Both ways, bars always shown.
<ScrollArea orientation="both" mode="always" class="h-64 w-80 rounded-md border">
  <View class="w-[800px] p-4">{/* … */}</View>
</ScrollArea>
```

Rust:

```rust
use nsh_core::prelude::*;
use nsh_longbridge::{ScrollAreaOrientation, scroll_area};

scroll_area()
    .app_class(Some("h-72 w-48 rounded-md border".into()))
    .child(view().p_4().child(text("Tags")))

scroll_area()
    .orientation(ScrollAreaOrientation::Horizontal)
    .app_class(Some("w-96 rounded-md border".into()))
    .child(view().flex_row().gap_4().p_4())
```

## NSH gaps

1. **A scroll view scrolls one way.** NSH's scroll view is vertical or horizontal; `"both"` nests a horizontal one
   in a vertical one (as `nsh/base`'s `DataTable` does). A diagonal trackpad swipe scrolls the view the platform gives
   it to; the bars are placed by the area, not by the views, so the horizontal one stays at the area's bottom edge
   however tall the content.
2. **A horizontal bar in a right-to-left layout** follows `nsh/base`'s `Scrollbar`, whose thumb is placed from the
   track's left by the offset; the vertical bar moves to the left edge (`end-0`).
3. **The platform's indicator style is not readable.** NSH reads macOS's scroller style for its own indicator only;
   the library cannot tell an overlay-scroller Mac (bars while scrolling) from a legacy one (bars also under the
   pointer), so it keeps `nsh/base`'s `"scrolling"` for both. `"hover"` would come closer to a legacy scroller, but
   `nsh/base`'s hidden `hover` bar takes the pointer over its strip to show itself, so the content's last 10 points
   (a row's button, a checkbox) would lose their presses to the track.

## Decisions

1. **The platform's indicator stays on touch screens and in a terminal**, the library's bars replace it on the
   desktops (Built on). The touch indicators are already thin, overlay and transient, follow the system's look, and
   move with the content on the main thread; a library bar there could only be a look, with nothing to press.
2. **`mode` defaults to `nsh/base`'s `"scrolling"`** (A1). A hidden bar then takes no pointer, so what the content
   has at its edge stays pressable; `"hover"` (the bar shown when the pointer reaches the edge, as legacy scrollers
   are) would take the pointer over that strip at rest (NSH gaps 3). `"hover"` and `"always"` are the app's choice,
   for content with nothing to press at its edge.
3. **The thumb is `muted-foreground` at 40%, not `border`.** shadcn's `bg-border` thumb is white at 10% in dark,
   which hardly shows on the dark page; a share of `muted-foreground` reads in both appearances, and 60% under the
   pointer says it can be dragged.
4. **No events, no ref and no scroll-view props.** The common uses (a fixed-height list, a sideways row) need
   none; an app that reads or sets the offset uses a scroll view and `nsh/base`'s `Scrollbar` with the
   `scrollbar-*` tokens' look, until a use asks for `onScroll` or a `scrollTo` method here.
5. **No `ScrollBar` part.** A bar the app writes as a child would be inside the scrolling content (an NSH child
   component cannot fill its parent's slot or place itself outside it), so the bars come from `orientation`.
