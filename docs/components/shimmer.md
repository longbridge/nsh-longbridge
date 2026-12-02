# Shimmer

Status: implemented (P3). Shimmering text: while the app waits for what the words name ("Thinking…",
"Generating…"), a highlight sweeps across them, again and again.

## Usage

- A status line for a wait of unknown length whose words say what is going on: an assistant thinking, a reply being
  generated, sources being searched, a file being read.
- Search terms: shimmer, text shimmer, shimmering text, shiny text, loading text, thinking indicator.

## When not to use

- Content of a known shape is loading: use `Skeleton`, which holds its place.
- A small area or a control is busy and there is nothing to say: use `Spinner` (a button's own `loading` has one).
- The progress is known: use `Progress`.
- Text the user must read carefully or act on: it is muted and moves, which draws the eye without being easy to read.

## Built on

`nsh/base` has no counterpart; this library draws it. It has no behavior.

The root is a view, as wide as the words (`w-fit`); it holds the words, a text in `shimmer-foreground`, and over them
the highlight: a band `shimmer-highlight-width` wide whose edges fade out, showing a copy of the words in
`shimmer-highlight-foreground` that lies exactly over them. The band moves across the words while the copy inside it
moves back by as much, so the copy stays over the words and only the band moves (NSH has no `background-clip: text`,
and a mask cannot be animated: see "NSH gaps"). Both moves are one animated value, run by NSH's animation graph with
no app code per frame.

The copy is laid out one point wider than the words' frame, the point at their end: a frame is rounded to device
pixels, which can leave it a little narrower than the words, and a copy laid out in exactly that width could wrap a
word the words keep on their line. Text aligned to its start (the natural alignment) lies exactly over the words;
centered text is off by at most half a point.

Because the words are drawn twice, they are one string, not elements: a `string` prop named `children`, which NSH
fills with the JSX child (`<Shimmer>Thinking…</Shimmer>`, `<Shimmer>{status()}</Shimmer>`). Words mixed with
expressions are one template string: `` <Shimmer>{`Searching ${n} sources…`}</Shimmer> ``, since
`<Shimmer>Searching {n} sources…</Shimmer>` passes several children, which a `string` does not take.

## API

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `children` | `children` | `string` | Required | The words: one string (`<Shimmer>Thinking…</Shimmer>`, `.children("Thinking…")`; words and values as one template string), which may change |
| `class` / `style` | `class` / `style` | | | The root: the type (`text-sm font-medium`), which both the words and the highlight take; the words' color (`text-…`, over `shimmer-foreground`); layout |

No events, no parts, no slots, no ref methods.

Each name is checked against [api-design.md](../api-design.md):

- `Shimmer`: X1, X2 (`Shimmer`, `ShimmerElement`, `shimmer()`, `ShimmerProps`, no events: `NoEvent`). A3: the name
  of the same component in shadcn/ui's AI elements.
- `children`: D1 (required: the component means nothing without its words). **Deviates from L3 (A4)**: L3 makes
  `children` a `Prop<Children>` and wraps a string child in a `label` part (conventions.md "API"); here it is a
  `string` and there is no `label` part, because the words are drawn twice and NSH places an app's child elements
  once (see "Built on" and "Decisions"). The name stays `children`, so TSX writes the words as a child.
- `class` / `style`: P1 (NSH's host props on the root, not declared).
- Tokens: K1 (`shimmer-*`).

## Variants and sizes

- No `variant`.
- No `size`: it is text, and takes the type around it or its `class`'s, as a `Text` does.

### Look

In classes: `w-fit text-muted-foreground`, with the highlight over the words. The words' color is one class for the
appearance shown (not a light class and a `dark:` one, which would go over an app's plain `text-…` in the dark
appearance), made again when the appearance changes.

| | Value |
|---|---|
| The words | `shimmer-foreground` (`muted-foreground`); a `text-…` class on the root goes over it. Type from around it or from `class` |
| The highlight | The words in `shimmer-highlight-foreground` (`foreground`), seen through a band `shimmer-highlight-width` (64) wide, opaque in its middle and fading out to both edges |
| Motion | The band goes from fully before the words to fully past them, in the reading direction (right to left in a right-to-left app; the app's direction, not a `direction` set on a part of the screen), at a constant speed, in `shimmer-duration` (2000 ms), then again at once, endlessly |
| On Windows | NSH draws no masks there, so the band's edges cannot fade: the highlight covers the whole text instead and pulses, its opacity 0 → 1 → 0 over `shimmer-duration` on `cubic-bezier(0.4, 0, 0.6, 1)` (Tailwind's `animate-pulse` curve) |

The band's width is a length, not a share of the words: a long line keeps a narrow highlight. A sweep takes
`shimmer-duration` however wide the words are, so the band moves faster across longer ones.

A multi-line text shimmers on every line at once: the band is as tall as the words.

## States

- **Reduced motion**: still, the words in `shimmer-foreground`, with no highlight. The words already say the app is
  waiting, so the motion is decoration (unlike a spinner's turning, which is what a spinner says). It follows the
  setting as it changes.
- **Out of sight**: still while the app is not visible (`lifecycle()` is `background`), and while the app pauses the
  library's loops (`foundation::motion::set_loops_paused`, Rust); it sweeps again, from the start, when that ends.
  [Skeleton](skeleton.md)'s "Pausing" has the whole table.
- **`shimmer-animate` 0**: still, for the app or for a `ThemeScope`.
- **Nothing to sweep across**: no loop while the words are empty (`""`) or, where it sweeps, `shimmer-highlight-width`
  is 0; an app can keep `<Shimmer>{status()}</Shimmer>` in place with an empty status at no cost.
- **The words change** (`Thinking…` → `Searching…`): the highlight follows their new width and starts its sweep
  again.
- No hover / active / focus / disabled.

## Pointer and touch

No difference. The highlight takes no presses (`pointer-events: none`); the words are as a `Text`'s.

## Accessibility

- Screen readers read the words once, as text: the highlight's copy is out of the accessibility tree.
- No role or state of its own. The container says what is busy (`accessibilityState={{ busy: true }}`) where that
  matters; NSH has no `status` role (see [Spinner](spinner.md)'s "Accessibility").
- No Tab stop.

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
Values are those of `nsh/base`'s default theme.

<!-- tokens:shimmer -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `shimmer-foreground` | color | `muted-foreground` |  |
| `shimmer-highlight-foreground` | color | `foreground` |  |
| `shimmer-highlight-width` | length | `spacing × 16` | 64 |
| `shimmer-duration` | number | `duration-slow × 8` | 2000 |
| `shimmer-animate` | number | `1` | 1 |
<!-- /tokens -->

`shimmer-foreground` follows `muted-foreground` and `shimmer-highlight-foreground` follows `foreground`, so the
highlight is the page's text color in both appearances. `shimmer-duration` is `duration-slow` (250) × 8. The sweep's
curve is fixed (constant speed): NSH tokens cannot hold a curve.

## Examples

```tsx
import { Shimmer } from "nsh-longbridge";

<Shimmer class="text-sm">Thinking…</Shimmer>

<Shimmer class="text-sm font-medium">{status()}</Shimmer>

<ThemeScope tokens={{ "shimmer-duration": 3000 }}>
  <Shimmer>Generating…</Shimmer>
</ThemeScope>
```

```rust
use nsh_longbridge::shimmer;

shimmer()
    .children("Thinking…")
    .app_class(Some("text-sm".into()))
```

## NSH gaps

1. **No `background-clip: text`.** CSS draws a shimmer as a moving gradient clipped to the text's glyphs; NSH cannot
   clip a fill to text. Workaround: the words drawn twice, the highlight's copy seen through a band (see "Built on").
2. **A mask cannot be animated.** `maskImage` changes only through a style transition (from one gradient to another),
   not through an animated value or keyframes, so a mask cannot slide across a still view endlessly. Workaround: the
   band, which carries the mask, moves (a transform bound to an animated value), and the copy inside it moves back by
   the same value.
3. **No masks on Windows and GPUI.** `maskImage` is not drawn there. Workaround on Windows: the highlight pulses over
   the whole text (see "Look"). The GPUI backend reports the OS it runs on (macOS, Windows or Linux), so the library
   cannot tell it from that OS's own backend: there the band shows with hard edges (it is clipped, so it is still a
   band, not the whole copy). The terminal backend reports macOS too, and draws the band in its cells the same way.
   A way to ask whether masks are drawn would let it pulse there too.
4. **A direction set on a part of the screen is not read.** The sweep follows the app's layout direction
   (`layout_rtl()`), as `Switch`'s thumb and `Progress`'s indicator do; a component cannot read a `direction` an
   ancestor view sets. In right-to-left words inside a left-to-right app, the band goes left to right.
5. **A view scrolled out of sight keeps animating**: as [Skeleton](skeleton.md)'s NSH gaps. Workaround: the app
   says so (`motion::set_loops_paused`, or `shimmer-animate: 0` in a scope).

## Decisions

- The words are a string, not elements, and there is no `label` part: they are drawn twice (NSH places an app's
  child elements once). This deviates from api-design.md L3 and conventions.md's `label` rule (A4).
- The words' string child needs NSH's typed `children` prop, which NSH has had since 0.7.0; the TSX test
  (`tests/tsx/shimmer.tsx`) checks a literal child and a signal's value.
- Still with reduced motion, unlike `Spinner`: the words say the app is waiting; the motion adds nothing to that.
- No `size` and no `variant`: it is text, and takes its type from where it is.
- A constant speed and no rest between sweeps: a light passing over the words, not a gesture.
- The band's width is a length token (`shimmer-highlight-width`), not a share of the words, so a long line keeps a
  narrow highlight.

## Open questions

1. **Parts.** No `labelClass` / `labelStyle` (the words) or `highlightClass` / `highlightStyle` (the highlight's
   copy): the root's `class` gives the type and the words' color, and the highlight's color is a token (a
   `ThemeScope` per instance). Parts can be added later without breaking anything (V2); a `labelClass` that changed
   the type would have to reach the copy too, or the two would no longer line up.
2. **Timing as props.** shadcn/ui's AI elements take `duration` and `spread` props; here they are tokens
   (`shimmer-duration`, `shimmer-highlight-width`), per instance through a `ThemeScope` (P5: a look for one screen is
   a class, a style or a scope). Props could be added later (V2).
3. **Windows.** A pulse rather than a hard-edged band (what GPUI shows): a soft pulse reads as waiting, a hard band as
   a glitch. The alternative is the same band everywhere, accepting hard edges where masks are not drawn.
