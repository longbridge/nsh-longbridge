# ScrollArea

Status: implemented (P3, under review). A region that scrolls its content, vertically, horizontally or both, with
thin, rounded scroll bars in this library's look on the desktops, shown while it scrolls or under the pointer.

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
| `mode` (`ScrollbarMode`) | Taken as is (`mode`), `"hover"` by default (Decisions 2) |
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
platform's look and motion, so the area keeps it: `mode`, `scrollbarClass` and `thumbClass` do nothing there.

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
  `scrollbarClass`: a vertical bar `absolute top-0 bottom-0 end-0` (the end side: the left in a right-to-left layout),
  `scroll-area-scrollbar-width` wide; a horizontal one `absolute start-0 end-0 bottom-0`, as tall. Its padding
  `scroll-area-scrollbar-padding` holds the thumb off the edges; its fill is `scroll-area-scrollbar`. With
  `orientation="both"` each bar stops `scroll-area-scrollbar-width` before the corner, so the two never cross.
- The thumb's classes: across the whole track's content box, corners `scroll-area-thumb-radius`, fill
  `scroll-area-thumb`, `hover:` and `active:` (dragged) `scroll-area-thumb-hover`, the color transitioning over
  `duration`; the app's `thumbClass` after them.
- The bars fade in over `duration` and out over `duration-slow`, `nsh/base`'s fades; none with reduced motion, and
  none in the `always` mode (`nsh/base`'s rules).
- Where the platform keeps its indicator (touch screens, a terminal), the scroll views keep `scrollbar` and no bar is
  made.

## API

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `orientation` | `orientation` | `"vertical"` \| `"horizontal"` \| `"both"` (`ScrollAreaOrientation`) | `"vertical"` | Which ways the content scrolls, each with its bar; read when the area is made |
| `mode` | `mode` | `"scrolling"` \| `"hover"` \| `"always"` (`nsh/base`'s `ScrollbarMode`) | `"hover"` | When the bars show: while scrolling; also while the pointer is on a bar; always. Never while the content fits |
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
| scrollbar (vertical) | `flex h-full w-2.5 border-l border-l-transparent p-px touch-none select-none transition-colors` | `scroll-area-scrollbar-width` (10) wide, over the end edge, `scroll-area-scrollbar-padding` (2) around the thumb, fill `scroll-area-scrollbar` (none) |
| scrollbar (horizontal) | `flex h-2.5 flex-col border-t border-t-transparent p-px` | The same, as tall, over the bottom edge |
| thumb | `relative flex-1 rounded-full bg-border` | 6 thick, corners `scroll-area-thumb-radius` (3, round), fill `scroll-area-thumb`, `scroll-area-thumb-hover` under the pointer and while dragged |

In dark the thumb is `muted-foreground` at 40% (a mid gray on the dark page), as in light: `border` (shadcn's thumb)
is white at 10% there and nearly disappears (Decisions 3).

### Orientation

| `orientation` | Scroll views | Bars |
|---|---|---|
| `"vertical"` | One, vertical | Over the end edge |
| `"horizontal"` | One, horizontal | Over the bottom edge |
| `"both"` | A vertical one holding a horizontal one | Both, each stopping before the corner |

## States

| State | Look |
|---|---|
| Content fits | No bar (`nsh/base`'s), and none takes the pointer |
| At rest (`scrolling`, `hover`) | Hidden; in `hover`, the pointer on a bar's place shows it |
| Scrolling | Shown, then fading out 2000 ms after the last scroll, unless the pointer is on it |
| Thumb under the pointer, dragged | `scroll-area-thumb-hover` |
| `always` | Shown whenever the content overflows, without fades |

No focus or disabled: the bars are not focusable, and the area is not a control.

## Pointer and touch

- Pointer: a drag of the thumb scrolls with it, a press on the track centers the thumb there and a drag goes on
  (`nsh/base`'s). A shown bar (and a hidden one in the `hover` mode) takes the pointer over its strip.
- Touch screens: the platform's indicator, no library bar (above).

## Accessibility

The scroll view is what assistive technologies scroll (their scroll gestures, VoiceOver's three-finger swipe), as
with any scroll view. The library's bars repeat it for the pointer only: they are hidden from accessibility
(`accessible(false)`, `accessibility_elements_hidden(true)`), so a screen reader does not stop on two unlabelled
views. Host props (`accessibilityLabel`, `testID`, `role`) go to the root.

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
Values are those of `nsh/base`'s default theme.

<!-- tokens:scroll-area -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `scroll-area-scrollbar` | color | `transparent` |  |
| `scroll-area-scrollbar-width` | length | `spacing × 2.5` | 10 |
| `scroll-area-scrollbar-padding` | length | `spacing × 0.5` | 2 |
| `scroll-area-thumb` | color | `muted-foreground × 40%` |  |
| `scroll-area-thumb-hover` | color | `muted-foreground × 60%` |  |
| `scroll-area-thumb-radius` | length | `(scroll-area-scrollbar-width − scroll-area-scrollbar-padding × 2) × 0.5` | 3 |
<!-- /tokens -->

- `scroll-area-scrollbar` is the bar's track (the bar is the part, so its fill has the part's bare name); none by
  default, as the platforms' overlay bars.
- `scroll-area-scrollbar-width` is the bar's whole thickness, its padding included (CSS's `scrollbar-width`); the
  thumb is `scroll-area-scrollbar-width − 2 × scroll-area-scrollbar-padding` thick.
- `scroll-area-thumb-radius` is half the thumb's thickness: a round thumb at any width.
- `scroll-area-thumb-hover` is also the dragged thumb's fill (no `-active` token: the two are one look).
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
   the library cannot tell an overlay-scroller Mac from a legacy one, so its default is `hover`, which shows the bar
   both while scrolling and where a legacy scroller would sit under the pointer.

## Decisions

1. **The platform's indicator stays on touch screens and in a terminal**, the library's bars replace it on the
   desktops (Built on). The touch indicators are already thin, overlay and transient, follow the system's look, and
   move with the content on the main thread; a library bar there could only be a look, with nothing to press.
2. **`mode` defaults to `"hover"`, not `nsh/base`'s `"scrolling"`.** A desktop user with a mouse finds a hidden bar
   by moving to the edge, as macOS's legacy scrollers and Windows' bars show; scrolling shows it in both. `"scrolling"`
   and `"always"` are the app's choice.
3. **The thumb is `muted-foreground` at 40%, not `border`.** shadcn's `bg-border` thumb is white at 10% in dark,
   which hardly shows on the dark page; a share of `muted-foreground` reads in both appearances, and 60% under the
   pointer says it can be dragged.
4. **No events, no ref and no scroll-view props.** The common uses (a fixed-height list, a sideways row) need
   none; an app that reads or sets the offset uses a scroll view and `nsh/base`'s `Scrollbar` with these tokens'
   look, until a use asks for `onScroll` or a `scrollTo` method here.
5. **No `ScrollBar` part.** A bar the app writes as a child would be inside the scrolling content (an NSH child
   component cannot fill its parent's slot or place itself outside it), so the bars come from `orientation`.
