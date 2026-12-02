# Progress

Status: implemented (P3).

A horizontal bar showing how far a task is: the library's look on `nsh/base`'s `Progress`.

## Usage

- A task with a known extent: an upload, a download, an import, the steps of a setup, a quota used.
- With an unknown extent (connecting, preparing), the indeterminate form.
- Search terms: progress, progress bar, loading bar, upload progress, meter, quota bar.

## When not to use

| Need | Use instead |
|---|---|
| A short wait of unknown length in a control or a small place | [Spinner](spinner.md); a button's own wait is `Button`'s `loading` |
| Content still loading, in its shape | [Skeleton](skeleton.md) |
| A value the user sets | `Slider` |
| A level in a range that is not progress (disk use, a score) | Still `Progress` for a simple bar (screen readers say a percentage); a gauge of the app's own for more |
| Steps with their names | A stepper of the app's own; `Progress` shows only how far |

## Built on

`nsh/base`'s `Progress` (`crates/nsh-base/src/progress.rs`): it owns the value and what screen readers get, and has no
look.

| Provided by `nsh/base` (not rewritten here) | |
|---|---|
| Value | `value` from 0 to 100, clamped (NaN is 0); the indicator's width is that share of the track's while determinate |
| Indeterminate | `indeterminate`: no value for screen readers; the indicator's width is left to the app |
| Accessibility | One `progressbar` element, range 0 to 100, its value (none while indeterminate), named by `accessibilityLabel` or its children's text |
| Parts | A track and the indicator inside it, then the children (a label, the value as text); `trackClass` / `trackStyle`, `indicatorClass` / `indicatorStyle` |
| Terminal | A one-row bar of `━` and `─` in the indicator's color, a moving segment while indeterminate; this library's look does not apply there |

This library adds the look (the track and indicator from tokens), the indicator's motion as the value changes (a
move, not a width, so it can transition), and the indeterminate form's moving segment.

### Implementation

- `#[component] fn Progress` whose root is `nsh_base::progress()`, `value`, `indeterminate`, `accessibilityLabel` and
  `children` passed through.
- **The look is classes generated from the resolved tokens, before the app's `trackClass` / `indicatorClass`**
  (conventions, "Drawing": a part of an `nsh/base` component), so `trackClass="h-1"` wins over the library's height;
  the app's `trackStyle` / `indicatorStyle` win over both.
- **The track**: `w-full`, height `progress-height`, corners `progress-radius`, fill `progress`, clipped
  (`overflow: hidden`).
- **The indicator** is the full width of the track (`w-full`, which wins over `nsh/base`'s width by value: its rule,
  a `w-*` in `indicatorClass` is the app's), with the track's corners (`progress-radius`), fill `progress-indicator`.
  It is moved back along x by what the value leaves (`translateX(value − 100 %)`, mirrored in a right-to-left layout)
  and the track clips the rest. A width changes at once in NSH; a move transitions. The indicator sits in the track
  with no gap, so its corners are the track's (concentric: `max(0, outer − gap)`): the track's clip rounds its start,
  its own corners its end, which a scale would flatten.
- The move is the one inline style the library writes (`indicatorStyle`, bound to `value`; the app's
  `indicatorStyle` merged after), and transitions over `duration`, none with reduced motion. The look that ends the
  indeterminate form shows the value at once, with no transition: the move would start where the segment was and
  read as a sweep backwards.
- **Indeterminate**: the indicator is a segment of `progress-indeterminate-width` (40%) of the track that moves from
  beyond the start to beyond the end (right to left in a right-to-left layout, where it sits at the right), again and again, each pass taking `progress-indeterminate-duration` (1500 ms),
  with the standard easing. With reduced motion it stays still across the whole track at 50% opacity (a full bar
  would read as done; an empty one as not started). A timer drives the loop (NSH gaps 1): each pass moves the segment
  with a transition, then puts it back at the start without one; it runs only while indeterminate and shown. While
  the app is out of sight (`lifecycle()` is `background`) or pauses the library's loops
  (`foundation::motion::set_loops_paused`, [Skeleton](skeleton.md)'s "Pausing"), the timer stops and the bar takes
  its still look, and the passes start again after. So it does while `progress-animate` is 0: a `ThemeScope` stills
  the bars of a part of the screen nobody can see (a collapsed sidebar, a pane behind another), which the app's
  pause would still for the whole app.
- `children` go under the track (`nsh/base` places them after it): the root is a column with `progress-gap` (8)
  between the track and them when there are any.

## API

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `value` | `value` | `number` | `0` | How far, from 0 to 100 (clamped) |
| `indeterminate` | `indeterminate` | `boolean` | `false` | The extent is unknown: the moving segment, no value for screen readers |
| `accessibilityLabel` | `accessibility_label` | `string` | — | What is in progress ("Uploading report.pdf"), when the children do not say it |
| `trackClass` / `trackStyle` | `track_class` / `track_style` | | — | The track: height (`h-1`), radius, fill; after its look |
| `indicatorClass` / `indicatorStyle` | `indicator_class` / `indicator_style` | | — | The indicator: its fill (`bg-success`); after its look |
| `class` / `style` | `class` / `style` | | — | The root: width (`w-[60%]`), margins; merged last |
| `children` | `.child(..)` | string, elements | — | Under the track: a label, the value as text; screen readers read them as the name |

No events: the app owns the value. No `size` and no variants: one 8-point bar, its height a token or `trackClass`.
Coming from a web progress bar whose root is its track: `<Progress value={33} className="w-[60%]" />` is the same
here; a class that styles the track (`h-1`) is `trackClass="h-1"` here, and `w-[60%]` is `class`.

### Parts

| Part | What | Customize with |
|---|---|---|
| root | A column: the track, then the children | `class` / `style` |
| track | The bar's background, clipping the indicator | `trackClass` / `trackStyle` |
| indicator | The filled share, or the moving segment | `indicatorClass` / `indicatorStyle` |

## Variants and sizes

### Look

| Part | In classes | This library |
|---|---|---|
| track | `relative h-2 w-full overflow-hidden rounded-full bg-primary/20` | Height `progress-height` (8), `w-full`, corners `progress-radius` (half the height), fill `progress` (`primary` at 20%), clipped |
| indicator | `h-full w-full flex-1 bg-primary transition-all`, `translateX(-(100 − value)%)` | Full size, fill `progress-indicator` (`primary`), corners `progress-radius`, moved back by `100 − value` % from the start, transitioning over `duration` |

The same in dark: `primary` is light there, its 20% a dark track.

### Indeterminate

An indicator slid fully out (`translateX(-100%)`) would draw an empty track while indeterminate. `nsh/base` has the
state, and its terminal form moves a segment along the bar; this library does the same:

| | Look |
|---|---|
| Segment | `progress-indeterminate-width` (40%) of the track, fill `progress-indicator` |
| Motion | From fully before the track's start to fully past its end (the right to the left in a right-to-left layout), `progress-indeterminate-duration` (1500 ms) a pass, ease in-out, repeating |
| Reduced motion, the loops paused, or `progress-animate` 0 | No motion, no timer: the whole track at `progress-indicator`, 50% opacity |

## States

| State | Look |
|---|---|
| 0 | The track only |
| 1–99 | The indicator's share of the track |
| 100 | The full track in `progress-indicator` |
| Value changing | The indicator's move transitions over `duration` (none with reduced motion) |
| Indeterminate to a value | The value at once, no transition from the segment's place |
| Indeterminate | The moving segment (above) |

No hover, focus, press or disabled: a progress bar is not interactive.

## Pointer and touch

The same on both: not a press target. Its height does not change on touch screens (`h-2` everywhere).

## Accessibility

`nsh/base`'s: one `progressbar` element, the range 0 to 100 and the value (screen readers say "33%"), none while
indeterminate (they say it is busy); named by `accessibilityLabel`, else the children's text. The library adds
nothing; the moving segment is drawn only.

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
Values are those of `nsh/base`'s default theme.

<!-- tokens:progress -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `progress` | color | `primary × 20%` |  |
| `progress-indicator` | color | `primary` |  |
| `progress-height` | length | `spacing × 2` | 8 |
| `progress-radius` | length | `progress-height × 0.5` | 4 |
| `progress-gap` | length | `spacing × 2` | 8 |
| `progress-indeterminate-width` | number | `0.4` | 0.4 |
| `progress-indeterminate-duration` | number | `duration × 10` | 1500 |
| `progress-animate` | number | `1` | 1 |
<!-- /tokens -->

- `progress` is the track (the control itself has the bare name, tokens.md); it is `primary` at 20%, not
  `progress-indicator` at 20%: an app that recolors the indicator recolors the track too (`trackClass`).
- `progress-radius` is drawn at most half the track's height, so a `trackClass="h-1"` keeps round ends.
- `progress-indeterminate-duration` is a pass in milliseconds; `progress-indeterminate-width` a share of the track.
- `progress-animate` (1) is the loop's switch, as `spinner-animate` and `skeleton-animate` are (conventions.md,
  "Drawing"): 0 stills the indeterminate segment.
- Other tokens it reads: `duration`, `spacing`.

## Examples

TSX:

```tsx
import { signal, Text } from "nsh";
import { Progress } from "nsh-longbridge";

const uploaded = signal(13);

<Progress value={uploaded()} class="w-[60%]" accessibilityLabel="Uploading report.pdf" />

// With its value under it: read as the name.
<Progress value={66}>
  <Text class="text-sm text-muted-foreground">66% · 2 of 3 files</Text>
</Progress>

// Unknown extent.
<Progress indeterminate accessibilityLabel="Connecting" />

// Thinner, another color.
<Progress value={90} trackClass="h-1" indicatorClass="bg-destructive" accessibilityLabel="Storage used" />
```

Rust:

```rust
use nsh_core::prelude::*;
use nsh_longbridge::progress;

let uploaded = signal(13.0_f32);

progress()
    .value(move || uploaded.get())
    .accessibility_label("Uploading report.pdf")

progress().indeterminate(true).accessibility_label("Connecting")
```

## NSH gaps

1. ★ **A repeating motion.** NSH runs Tailwind's `spin`, `ping`, `pulse` and `bounce` keyframes only: a library cannot
   name keyframes of its own (a slide across). **The fallback is taken**: the library drives the segment with a timer
   (`set_interval`, as `nsh/base`'s terminal bar): every pass sets it back to the start without a transition, then to
   past the end with one. The motion runs only while indeterminate and shown, not with reduced motion, and not
   while the app is out of sight or pauses the library's loops (a timer, unlike frames, would keep firing in a hidden
   window). Headless
   test: the segment is 40% of the track and keeps it through passes; with reduced motion it is the whole track at
   50%.
2. ★ **A width does not transition** (NSH animates transforms, not layout): the indicator moves instead (see
   Implementation; a scale would also flatten its round end). Headless test: `value` 30 → 60 moves the indicator
   from 70% to 40% back from its start, and the track's clip rounds its start. **Verified**: the indicator keeps the
   track's width through a change of `value` (it is moved). If a later NSH animates widths, nothing changes in the API.
3. **The track and the indicator are `nsh/base`'s parts** (conventions, "Drawing"): generated classes, and the
   indicator's move as a bound `indicatorStyle` with the app's merged after.
4. **No motion under reduced motion on a part.** With reduced motion NSH drops every transition and keyframe
   animation of a view, and a part of `nsh/base`'s takes classes and a style, not a motion the library plays
   ignoring reduced motion (as `Spinner`'s own view does). So the indeterminate bar cannot keep a quiet sign of
   activity there (a slow fade in and out, which moves nothing): a timer changing its opacity in steps would blink.
   A motion slot on `nsh/base`'s parts (or an indicator the library draws) would allow it (Decisions 4).

## Decisions

Settled in review.

1. **The indeterminate form moves** (`nsh/base` has the state, and its terminal bar moves a segment; an empty track
   would read as "not started").
2. **No `size`**: one height is enough for a bar that is no control; `progress-height` and `trackClass` cover the
   rest.
3. **`children` under the track**: `nsh/base` puts them after it; a label beside the bar is the app's row around a
   `Progress` without children.
4. **Still under reduced motion, where `Spinner` keeps turning.** The indeterminate segment travels across the track,
   the kind of movement reduced motion asks to remove; a spinner turns in place, and its turn is the only sign that
   it is alive (a still spinner looks frozen). The still bar keeps a sign of its own: the whole track at 50%, which
   reads as neither done (a full bar) nor not started (an empty one), and screen readers still hear it busy. A slow
   fade in and out, which moves nothing, would be closer to the spinner; NSH does not allow it on `nsh/base`'s part
   (NSH gaps 4).
