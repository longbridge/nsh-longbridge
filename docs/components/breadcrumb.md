# Breadcrumb

Status: implemented (P3). Where the current page sits in the app's hierarchy, as a row of links to its ancestors
ending with the page itself: `Home › Components › Breadcrumb`. Each link goes up to that level; an ellipsis can stand
for levels left out, and open a menu of them.

## Usage

- Deep hierarchies: settings sections, a file's folders, a document inside a project, a product inside its
  categories, above the page's title.
- Search terms: breadcrumb, breadcrumbs, trail, path, location, hierarchy, "you are here".

## When not to use

| Need | Use instead |
|---|---|
| Switching between views of one page | [Tabs](tabs.md) |
| Pages of one list | [Pagination](pagination.md) |
| Steps of a flow (a wizard) | A stepper of the app's own |
| A flat app with one or two levels | The page's title alone |
| The way back in a navigation stack (phones) | The platform's back button (`nsh`'s `NavStack`) |

## Built on

`nsh/base` has no breadcrumb. The links are `nsh/base`'s `Link` (`crates/nsh-base/src/link.rs`), which owns the
behavior and has no look; the rest is views and texts of this library.

| Provided by `nsh/base`'s `Link` (not rewritten here) | |
|---|---|
| Presses | A press, a click, Return or Space activate it; `onOpen({ href })` reports where it goes, then `onPress` |
| Opening | `href` with a scheme (`https:`, `mailto:`) opens outside the app (the default `openWith="system"`); a path of the app's (`/settings/profile`) is only reported, the app routing in `onOpen` |
| Focus | A stop of the keyboard focus, the ring drawn by this library |
| Pointer | The pointing hand over a link (a link's, as the desktops have it); while the pointer rests on it a hint shows `href` |
| Web | An `<a href>`: the browser's own link handling (open in a new tab, copy the address) |
| Accessibility | The `link` role; `current` says it is the current page (ARIA's `aria-current="page"`) |

`Link`'s API, against `BreadcrumbLink`'s:

| `nsh/base` `Link` | Here | Why |
|---|---|---|
| `href` | `href`, as is | |
| `children` | `children`, as is | |
| `onOpen({ href })` | `onOpen({ href })`, as is (A1, E6) | How an app routes a path of its own |
| `onPress` | `onPress(e)` with a `PressEvent` | A new press event of this library carries E4's payload |
| `openWith` | Not exposed: always `"system"` | A path of the app's is only reported under `"system"` too, which is a breadcrumb's use; an external URL in a trail is rare. Added if an app needs it (V2) |
| `title` | Not exposed | The hint's title above `href`; a trail's words already say what each level is |
| `disabled` | Not exposed | A trail's levels are all reachable; the current page is `BreadcrumbPage` |
| `current` | Not exposed: `BreadcrumbPage` is the current page | One part for the current page, as the hand-composed breadcrumb has |
| `accessibilityLabel`, `accessibilityHint`, `hitSlop` | The host props of the root (R1) | `BreadcrumbLink`'s root is the `Link`; on a touch screen the library gives it a hit slop |

`BreadcrumbPage` is `nsh/base`'s `Link` too, with `current` and `disabled` set and no `href`: the link role, the current
page, and no press or focus (as a hand-composed breadcrumb's page: `role="link" aria-current="page"
aria-disabled="true"`).

This library adds the look (the muted trail, the link's hover color, the current page's color, the focus ring), the
landmark and its name, the chevron separator (mirrored right to left), the ellipsis and the hit slop on touch screens.

### Structure

```
Breadcrumb                (the navigation landmark)
└─ BreadcrumbList         (the row)
   ├─ BreadcrumbItem      (a level: its link, or its link and a menu)
   │  └─ BreadcrumbLink
   ├─ BreadcrumbSeparator (a chevron by default)
   ├─ BreadcrumbItem
   │  └─ BreadcrumbEllipsis (levels left out, alone or in a DropdownMenu's trigger)
   ├─ BreadcrumbSeparator
   └─ BreadcrumbItem
      └─ BreadcrumbPage   (the current page)
```

The parts are composed by hand: the app knows its levels and which to leave out. Collapsing to fit the width is the
app's (a narrow layout shows fewer items), not the component's.

### Implementation

- `Breadcrumb` is a view with the `navigation` role, named by `accessibilityLabel` ("Breadcrumb", `labels`, by
  default). It provides the text color (icons in it follow it) and the icon size `sm` (14), so a separator's chevron
  and an `Icon` in a link match the text.
- `BreadcrumbList` is a wrapping row: the trail's text color, size and line height and the gap, as classes generated
  from the tokens (so the app's `class` goes over them).
- `BreadcrumbItem` is a row with `breadcrumb-item-gap`: a link and its menu, an icon and its words.
- `BreadcrumbLink`'s root is `nsh_base::link()`. Its hover color and focus ring are generated classes, the app's
  `class` after them. It takes no color at rest: it shows the list's. A press's data is heard on its root
  (`foundation::press::Reports`) and reported with `nsh/base`'s `Press`, after its `onOpen`.
- `BreadcrumbPage` is `nsh_base::link()` with `current` and `disabled`, its text `breadcrumb-page-foreground`.
- `BreadcrumbSeparator` is a view hidden from accessibility, holding its children or a `chevron-right` icon
  (`chevron-left` in a right-to-left layout).
- `BreadcrumbEllipsis` is a square as tall as a line of the trail, holding the `ellipsis` icon (16), hidden from
  accessibility.

## API

### Components

| Component | TSX | Rust | Description |
|---|---|---|---|
| `Breadcrumb` | `<Breadcrumb>` | `breadcrumb()` | The navigation landmark around the trail |
| `BreadcrumbList` | `<BreadcrumbList>` | `breadcrumb_list()` | The row of items and separators; wraps when too long |
| `BreadcrumbItem` | `<BreadcrumbItem>` | `breadcrumb_item()` | One level: a link, the page, an ellipsis, or one of them with a menu |
| `BreadcrumbLink` | `<BreadcrumbLink>` | `breadcrumb_link()` | A link to an ancestor level |
| `BreadcrumbPage` | `<BreadcrumbPage>` | `breadcrumb_page()` | The current page: not a press target, announced as the current page |
| `BreadcrumbSeparator` | `<BreadcrumbSeparator>` | `breadcrumb_separator()` | Between two items: a chevron, or its children |
| `BreadcrumbEllipsis` | `<BreadcrumbEllipsis>` | `breadcrumb_ellipsis()` | Levels left out; inside a `Button` in a `DropdownMenu`'s trigger, a menu of them |

Every part takes `class` and `style` (its root, merged last). No variants, no sizes, no controlled values.

### `Breadcrumb` props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `accessibilityLabel` | `accessibility_label` | `string` | "Breadcrumb" (`labels`) | What screen readers call the navigation landmark (`aria-label` on the web) |
| `children` | `.child(..)` | elements | — | A `BreadcrumbList` |

### `BreadcrumbList`, `BreadcrumbItem` props

`class`, `style` and `children`: the list's are `BreadcrumbItem`s and `BreadcrumbSeparator`s, in order; an item's a
`BreadcrumbLink`, a `BreadcrumbPage`, a `BreadcrumbEllipsis`, a `DropdownMenu`, an icon.

### `BreadcrumbLink` props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `href` | `href` | `string` | — | Where it goes: a path of the app's (reported in `onOpen`, the app routing there) or a URL with a scheme (opened outside the app); shown in the hint while the pointer rests on it |
| `children` | `.child(..)` | string, elements | — | Its words, an icon (a home icon with `accessibilityLabel="Home"`) |

`accessibilityLabel`, `accessibilityHint`, `testID` and the other host props reach the link (R1).

### `BreadcrumbLink` events

| TSX | Rust (`BreadcrumbLinkEvent`) | Payload | When |
|---|---|---|---|
| `onOpen` | `Open(SharedString)` | `{ href }` | It opens its `href` (a press, a click, Return or Space): the app routes to a path of its own here. `nsh/base`'s, passed on; not without `href` |
| `onPress` | `Press(PressEvent)` | `PressEvent` (`{ position, pagePosition, modifiers, clickCount, pointerType }`) | It was pressed, after `onOpen` (also without `href`) |

### `BreadcrumbPage` props

`class`, `style` and `children`: the page's name. Not pressable, not a focus stop.

### `BreadcrumbSeparator` props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `children` | `.child(..)` | string, elements | A `chevron-right` (`chevron-left` right to left) | What separates two items: `"/"`, another icon |

`class` and `style` lay it out. Hidden from screen readers.

### `BreadcrumbEllipsis` props

`class` and `style`. Hidden from screen readers: a `Button` around it names what it opens.

### Parts

| Part | What | Customize with |
|---|---|---|
| `Breadcrumb` | The landmark | its `class` / `style` |
| `BreadcrumbList` | The wrapping row: text color, size, gap | its `class` / `style` |
| `BreadcrumbItem` | A level's row | its `class` / `style` |
| `BreadcrumbLink` | A link: hover color, focus ring | its `class` / `style` (states with `hover:`, `focus-visible:`) |
| `BreadcrumbPage` | The current page's text | its `class` / `style` |
| `BreadcrumbSeparator` | The separator's box | its `class` / `style`; its children |
| `BreadcrumbEllipsis` | The ellipsis's square | its `class` / `style` |

## Variants and sizes

No variants and no `size`: a trail is secondary text above a page. A larger trail sets `breadcrumb-font-size` in a
`ThemeScope`, or `class="text-base"` on the list.

### Look

| Part | In classes | This library |
|---|---|---|
| List | `flex flex-wrap items-center gap-1.5 break-words text-sm text-muted-foreground sm:gap-2.5` | A wrapping row, items centered; text `breadcrumb-font-size` (14) on its line height (20) in `breadcrumb-foreground`; `breadcrumb-gap` between items and separators (10 with a pointer, 6 on touch screens) |
| Item | `inline-flex items-center gap-1.5` | A row, centered, `breadcrumb-item-gap` (6) |
| Link | `transition-colors hover:text-foreground` | A row (an icon and its words `breadcrumb-item-gap` apart); the list's color; `breadcrumb-link-hover-foreground` under the pointer, over `duration` |
| Page | `font-normal text-foreground` | `breadcrumb-page-foreground`, regular weight |
| Separator | `[&>svg]:size-3.5`, `ChevronRight` | `chevron-right` at `icon-size-sm` (14), the list's color |
| Ellipsis | `flex size-9 items-center justify-center`, `MoreHorizontal size-4` | A square as tall as a line (20), the `ellipsis` icon at `icon-size-md` (16), the list's color: it keeps the row a line tall (Decisions 4) |

## States

| State | Look | Behavior |
|---|---|---|
| Link at rest | The trail's muted color | Pressable, a focus stop; the pointing hand |
| hover (pointer) | `breadcrumb-link-hover-foreground` | `nsh/base`'s hint with `href` after a rest |
| active (pressed) | As hover; no sink (a link, not a button) | — |
| focus-visible | A `ring-width` ring of `breadcrumb-link-ring` outside the link, corners `radius-sm` | Keyboard focus only; on touch screens an edge of `border-width` in `ring` inside it, taking no room |
| Page | `breadcrumb-page-foreground` | No press, no focus; announced as the current page |

Colors transition over `duration`, none with reduced motion.

## Pointer and touch

| | Desktops and desktop browsers | Phones and tablets |
|---|---|---|
| Gap | 10 | 6 (`breadcrumb-gap`'s touch value: more of a trail fits a phone's width) |
| Hit area | The link's text | A hit slop up to `touch-target` (44) around a line's height: 12 on each side |
| Focus | Ring | An edge inside the link |

## Accessibility

- `Breadcrumb` is a `navigation` landmark named "Breadcrumb" (translated with `setTranslator`), which screen readers
  list among the page's landmarks. Name it otherwise with `accessibilityLabel`.
- Links have the `link` role and their words as their names; a link that is an icon takes `accessibilityLabel`
  (`Home`).
- `BreadcrumbPage` has the `link` role, is announced as the current page (`current="page"`) and as dimmed, and is
  not a focus stop (as `aria-disabled`).
- Separators and the ellipsis are hidden; the chevron would be read as an image between every two links. A `Button`
  around the ellipsis (in a `DropdownMenu`'s trigger) carries the name: `accessibilityLabel="Show more levels"`.
- The list and the items have no role (NSH gaps 1).

## Tokens

The trail's own tokens. Generated (`<!-- tokens:breadcrumb -->`).

<!-- tokens:breadcrumb -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `breadcrumb-foreground` | color | `muted-foreground` |  |
| `breadcrumb-link-hover-foreground` | color | `foreground` |  |
| `breadcrumb-link-ring` | color | `ring × ring-opacity` |  |
| `breadcrumb-page-foreground` | color | `foreground` |  |
| `breadcrumb-font-size` | length | `text-sm` | 14 |
| `breadcrumb-gap` | length | `pointer_touch(spacing × 2.5, spacing × 1.5)` | 10 (touch 6) |
| `breadcrumb-item-gap` | length | `spacing × 1.5` | 6 |
<!-- /tokens -->

- Other tokens it reads: `icon-size-sm`, `icon-size-md`, `ring`, `ring-width`, `border-width`, `radius-sm`,
  `touch-target`, `duration`.

## Examples

TSX:

```tsx
import { Text } from "nsh";
import {
  Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
  BreadcrumbSeparator, Button, DropdownMenu, DropdownMenuItem,
} from "nsh-longbridge";

<Breadcrumb>
  <BreadcrumbList>
    <BreadcrumbItem>
      <BreadcrumbLink href="/" onOpen={({ href }) => router.go(href)}>Home</BreadcrumbLink>
    </BreadcrumbItem>
    <BreadcrumbSeparator />
    <BreadcrumbItem>
      <DropdownMenu
        trigger={
          <Button variant="ghost" size="xs" iconOnly accessibilityLabel="Show more levels">
            <BreadcrumbEllipsis />
          </Button>
        }
      >
        <DropdownMenuItem onSelect={() => router.go("/docs")}>Documentation</DropdownMenuItem>
        <DropdownMenuItem onSelect={() => router.go("/docs/themes")}>Themes</DropdownMenuItem>
      </DropdownMenu>
    </BreadcrumbItem>
    <BreadcrumbSeparator />
    <BreadcrumbItem>
      <BreadcrumbLink href="/docs/components" onOpen={({ href }) => router.go(href)}>Components</BreadcrumbLink>
    </BreadcrumbItem>
    <BreadcrumbSeparator />
    <BreadcrumbItem>
      <BreadcrumbPage>Breadcrumb</BreadcrumbPage>
    </BreadcrumbItem>
  </BreadcrumbList>
</Breadcrumb>

// Another separator.
<BreadcrumbSeparator><Text>/</Text></BreadcrumbSeparator>
```

With NSH 0.7.0, write a string child inside `<Text>` for now (see [button.md, NSH gaps](button.md#nsh-gaps), G0).

Rust:

```rust
use nsh_core::prelude::*;
use nsh_longbridge::{
    breadcrumb, breadcrumb_item, breadcrumb_link, breadcrumb_list, breadcrumb_page,
    breadcrumb_separator,
};

breadcrumb().child(
    breadcrumb_list()
        .child(breadcrumb_item().child(
            breadcrumb_link()
                .href("/")
                .on_open(move |href: &SharedString| router.go(href))
                .child("Home"),
        ))
        .child(breadcrumb_separator())
        .child(breadcrumb_item().child(breadcrumb_page().child("Settings"))),
)
```

## NSH gaps

1. **No list item role** (`nsh_core`'s roles have `list` but no `listitem`), so `BreadcrumbList` is no list and its
   items no items: a `list` whose children are no items is an error for the web's checkers, and screen readers would
   count nothing in it. The landmark and the links carry the meaning; "list, 4 items" is not said. A `listitem` role
   would let the list and its items take theirs.
2. **A `DropdownMenu`'s trigger gives its element no role**: `nsh/base`'s `Menu` binds its press, keys and
   `expanded` / `hasPopup` to whatever the app puts there. A bare `BreadcrumbEllipsis` there would be pressable but
   nameless and roleless, and drawn without focus or hover, so the ellipsis goes inside a library `Button` there,
   which has all of them (as an avatar that opens a menu does).

## Decisions

1. **Composed by hand, as the hand-composed breadcrumb is** (`Breadcrumb > BreadcrumbList > BreadcrumbItem >
   BreadcrumbLink`…): unlike `Pagination`, nothing is computed; the app knows its levels, and which to leave out.
   No `items` data prop.
2. **Links, not buttons**: each level is a place (`href`), with a link's role, hand and web behavior, and the routing
   in `onOpen`; `onPress` is there for an app that navigates by state.
3. **`BreadcrumbPage` is a disabled current `Link`**, not a text: the same role and state as the hand-composed one's
   `role="link" aria-current="page" aria-disabled="true"`, given by `nsh/base`'s link rather than rebuilt.
4. **The ellipsis is as tall as a line** (20), not the hand-composed 36 (`size-9`): 36 would make the row taller than
   its text wherever an ellipsis is, and a press target comes from the `Button` around it.
5. **The ellipsis is hidden and has no label** of its own: alone, it stands for levels the user cannot reach, and a
   "More" between the links would be noise; as a menu's trigger, the `Button` around it is named.
6. **The gap by pointer and touch** (10 / 6), not by window width (`sm:gap-2.5`): the library's sizes follow the
   input, and a phone is the narrow case.
7. **The library's word** "Breadcrumb" joins `labels` (`breadcrumb`).
