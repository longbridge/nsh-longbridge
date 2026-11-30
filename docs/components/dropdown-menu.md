# DropdownMenu

Status: implemented (P2). A menu of commands and settings that a trigger (usually a `Button`) opens: items,
checkbox and radio items, labels, separators, shortcuts, submenus and destructive items.

This spec also owns the **menu look** (`foundation::menu`, the `menu-*` tokens under [Tokens](#tokens)): the popup
list's surface and its rows, which [ContextMenu](context-menu.md) and [Select](select.md)'s and Combobox's lists
share and the later Command will share, as `foundation::field` is shared by every field. A change to the menu look is made here and
applies to all of them.

## Usage

- The actions of an object behind a "More" (`…`) button, an account menu, a "New" button with kinds to create, view
  options (checkbox items), a sort order (radio items), a short list of commands with their shortcuts.
- Search terms: dropdown menu, menu button, overflow menu, more menu, actions menu, kebab menu, popup menu, pull-down
  menu.

## When not to use

| Need | Use instead |
|---|---|
| Choosing a value a form submits, shown in the trigger | [Select](select.md) (its trigger shows the value; the menu's does not) |
| Searching many commands | Command (later) or Combobox (P3) |
| A menu opened by the secondary button or a held finger | [ContextMenu](context-menu.md), with these items |
| Content that is not a list of commands (a form, a preview) | Popover (P2) |
| The system's own menu (native look, drawn by the OS) | `nsh/base`'s `MenuButton` (iOS and Android draw the system menu; desktops the platform's context menu) |
| The app's menu bar | `nsh/desktop`'s menus |
| Switching views of one page | [Tabs](tabs.md) |

## Built on

`nsh/base`'s `Menu`, `MenuItem`, `MenuSeparator` and `Submenu` (`crates/nsh-base/src/menu.rs`). This library adds the
look, the item kinds (checkbox, radio, label, shortcut, destructive, inset) and the radio group's value; all behavior
is `nsh/base`'s:

| Provided by `nsh/base` (not rewritten here) | |
|---|---|
| Presentation | Desktops and an iPad in a regular width: a popup at the trigger (`placement`, `align`), on the side where it fits whole, never taller than the room on its side (its items scroll, without a scroll bar). Phones, other tablets, an iPad in a compact width: a sheet at the bottom over a backdrop, below the status bar at most |
| Opening | A press on the trigger opens it with no item focused; Return, Space or Down on the focused trigger opens it on its first enabled item, Up on its last (WAI-ARIA's menu button) |
| Keys | Up / Down (around the ends), Home / End, Page Up / Page Down a view at a time, the item reached scrolled into view; letters and digits by typeahead on the items' text (or `accessibilityLabel`); Return / Space choose; Escape closes |
| Pointer | Moving over an item gives it the keyboard focus (`focus:` is the highlight), so the keys go on from it |
| Choosing | An item's press reports `onSelect` and closes the menu (`"select"`) unless `closeOnSelect` is false |
| Submenus | Desktop popups cascade beside their trigger item, its first item level with it, on hover, press, Right / Return / Space; Left or Escape go back with the focus on the trigger. In a sheet a submenu replaces its menu's items, with a back row first; Escape and back go up a level |
| Dismissal | A press outside (desktops: it goes on to what is under the pointer; touch screens: a transparent overlay takes it), Escape, Android's back; the focus goes back to the trigger as it closes (not after a press outside) |
| Control | `open` / `defaultOpen` / `onOpenChange({ open, reason })`, `onOpen`, `onClose` (`popup.rs`'s `OpenState`, shared by every popup) |
| Entrance and exit | The popup's starting and ending looks (`popupStartingClass` / `popupEndingClass`), skipped under reduced motion; the sheet's own motion (`SheetMotion`) |
| Toolbars and menu bars | A trigger in a `Toolbar` is one of its items; the pointer moving to another menu's trigger in the bar moves the open menu there |
| Accessibility | The trigger's `expanded` and `hasPopup`; the popup's `menu` role; items `menuitem`, `menuitemcheckbox`, `menuitemradio` with `checked` |
| Terminal | Rows of text; a checkable item's mark (`✓`, `●`) at the row's end, a submenu's ` ›`, separators as `─`. This library's look does not apply there |

### Why the trigger is a slot

Some libraries spell a menu as parts: `DropdownMenu > DropdownMenuTrigger + DropdownMenuContent > items`. In NSH the
menu's trigger is a **slot of `Menu`** (`trigger`), which the menu binds (its press, keys, `expanded`, the anchor its
popup is placed against), and its children are the items; a component cannot route a child component into its parent's
slot. So:

- No `DropdownMenuTrigger`: the trigger is the `trigger` prop, any element (`trigger={<Button>Open</Button>}`). A
  library `Button` there takes the press itself and opens the menu through the library (NSH gaps 8).
- No `DropdownMenuContent`: its props are `DropdownMenu`'s (`placement`, `align`, `contentClass`, `contentStyle`), and
  `DropdownMenu`'s children are the items.
- No `DropdownMenuPortal`: NSH's overlays are above everything already.
- `DropdownMenuSub`'s trigger is its `trigger` prop as well (`trigger={<DropdownMenuSubTrigger>…}`), and its children
  are its items (no `DropdownMenuSubContent`).

Every other part is a child component in its place: `DropdownMenuItem`, `DropdownMenuCheckboxItem`,
`DropdownMenuRadioGroup`, `DropdownMenuRadioItem`, `DropdownMenuLabel`, `DropdownMenuSeparator`,
`DropdownMenuShortcut`, `DropdownMenuGroup`, `DropdownMenuSub`, `DropdownMenuSubTrigger`.

### Implementation

- **Structure**: `DropdownMenu` is a `#[component]` whose root is `nsh_base::menu()` with `open`, `defaultOpen`,
  `placement`, `align`, `trigger` and the children passed through; `offset` is `popover-offset`, `margin`
  `popover-margin` (4) from the safe area's edges, as Popover's (submenus: [NSH gaps](#nsh-gaps) 9). It provides a `MenuLook` context (the `size`, the presentation) that every part reads (a `DropdownMenuSubTrigger` a Rust app makes: from the nsh release after 0.7.2, [NSH gaps](#nsh-gaps) 12). Each item kind is
  a component whose root is `nsh_base::menu_item()` (`menu_separator()`, `submenu()`), styled on its root element with
  bindings, the app's `class` / `style` merged last (as Checkbox's root).
- **The popup surface** is `foundation::popup::surface(t)`, the one every popup shares (fill, edge, corners, shadow
  and the text-style reset, on the `popover-*` tokens; defined in [Popover](popover.md), "The popup surface"). The
  menu adds its padding (`menu-padding`) and minimum width (`menu-min-width`). Both go on `nsh/base`'s `popupClass` /
  `popupStyle`, because the items' scroll view is inside the popup and the surface must stay put around it (a view of
  this library's inside would scroll with the items and clip the shadow). The library sets `popupStyle` as a bound
  prop (see [NSH gaps](#nsh-gaps) 1), so the surface follows the tokens while the menu is open and the app's
  `contentStyle` is merged after it.
- **Popup or sheet**: `nsh/base` takes one `popupClass` / `popupStyle` for both. The library builds them for the
  presentation, computed as `menu.rs`'s private `as_sheet()` (`!is_desktop()`, except an iPad, not Catalyst, whose
  `horizontal_size_class()` is regular), from public functions (NSH gaps 2).
- **Text styles**: the popup is placed among the menu's own children, so it inherits the text styles around the
  `DropdownMenu` (as Tooltip's gap 7). The surface resets them: regular weight, normal wrapping, no underline, no case
  change, no letter spacing; its text color is `popover-foreground` and its size the items'.
- **Scope**: the popup and the items are made under the `DropdownMenu`, so they read the `ThemeScope` around it: a
  menu whose trigger is in a dark scope is dark. Guarded by a headless test, as Tooltip's.
- **Terminal**: in a terminal (`nsh_base::terminal::is_terminal()`) the library passes no indicators, draws no look
  and sets no popup classes: `nsh/base`'s terminal rows apply.

## API

Coming from a part-based API: `<DropdownMenuTrigger asChild>{x}</DropdownMenuTrigger>` is `trigger={x}`;
`<DropdownMenuContent side align className>` is `DropdownMenu`'s `placement`, `align` and `contentClass`, its children
`DropdownMenu`'s; `<DropdownMenuSubTrigger>` goes in `DropdownMenuSub`'s `trigger`, and `<DropdownMenuSubContent>`'s
children are `DropdownMenuSub`'s; `onCheckedChange` / `onValueChange` are `onChange`. Every other part is written as a
child.

### Components

| Component | TSX | Rust | What it is |
|---|---|---|---|
| `DropdownMenu` | `<DropdownMenu>` | `dropdown_menu()` | The menu: its trigger, its popup, its items |
| `DropdownMenuItem` | `<DropdownMenuItem>` | `dropdown_menu_item()` | A command |
| `DropdownMenuCheckboxItem` | `<DropdownMenuCheckboxItem>` | `dropdown_menu_checkbox_item()` | A setting on or off, with a check |
| `DropdownMenuRadioGroup` | `<DropdownMenuRadioGroup>` | `dropdown_menu_radio_group()` | Holds the value of the radio items inside it |
| `DropdownMenuRadioItem` | `<DropdownMenuRadioItem>` | `dropdown_menu_radio_item()` | One choice of its group, with a dot |
| `DropdownMenuLabel` | `<DropdownMenuLabel>` | `dropdown_menu_label()` | A heading over a group of items; not an item |
| `DropdownMenuSeparator` | `<DropdownMenuSeparator>` | `dropdown_menu_separator()` | A line between groups |
| `DropdownMenuShortcut` | `<DropdownMenuShortcut>` | `dropdown_menu_shortcut()` | The shortcut at the end of an item: text or `Kbd`s |
| `DropdownMenuGroup` | `<DropdownMenuGroup>` | `dropdown_menu_group()` | A plain view around items, for structure |
| `DropdownMenuSub` | `<DropdownMenuSub>` | `dropdown_menu_sub()` | A submenu: its trigger and its items |
| `DropdownMenuSubTrigger` | `<DropdownMenuSubTrigger>` | `dropdown_menu_sub_trigger()` | The item that opens a submenu, with a chevron |

Every component takes `class` and `style` on its root, merged last.

### `DropdownMenu`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `trigger` | `trigger` | element (slot) | — | What opens it: usually a `Button`. The menu sets its `expanded` / `hasPopup` states, its press and keys, and places the popup against it |
| `children` | `.child(..)` | items | — | The items (any of the parts above, and the app's own views); made on each opening |
| `open` | `open` | `boolean` / `Prop<Option<bool>>` | Uncontrolled | Controlled: the app owns it and changes it in `onOpenChange` |
| `defaultOpen` | `default_open` | `boolean` | `false` | Open at first while uncontrolled |
| `placement` | `placement` | `"top"` \| `"bottom"` \| `"left"` \| `"right"` (`Placement`) | `"bottom"` | The side of the trigger; the other side when only that one has room |
| `align` | `align` | `"start"` \| `"center"` \| `"end"` (`Align`) | `"start"` | Alignment along that side (`nsh/base`'s default; the desktops' pull-down menus start at the trigger's edge) |
| `size` | `size` | `Size` | `"md"` | The items' height, type, icon and padding; see [Variants and sizes](#variants-and-sizes) |
| `contentClass` / `contentStyle` | `content_class` / `content_style` | | | The popup (or sheet) surface. `contentStyle` is merged after the library's look and wins (a width, `{ width: 224 }`); `contentClass` is applied before the library's inline look, so it can add (`w-56`) but not override what the look sets (fill, edge, corners, padding, shadow): change those with tokens or `contentStyle` (NSH gaps 1) |
| `contentStartingClass` / `contentEndingClass` | `content_starting_class` / `content_ending_class` | `string` | The library's | The popup's entrance and exit, in place of the library's: the classes the popup has in its first frame and the ones it goes to as it closes (`""`: none). See [Motion](#motion) |
| `contentStartingStyle` / `contentEndingStyle` | `content_starting_style` / `content_ending_style` | `Style` | | The popup's inline style in its first frame and as it closes, with `contentStartingClass` / `contentEndingClass` (the library's when those are left out); where both set one property, the class wins, as in `nsh/base`. Not used by a sheet. See [Motion](#motion) |
| `indicatorPlacement` | `indicator_placement` | `"start"` \| `"end"` (`MenuIndicatorPlacement`) | `"start"` | Where checkbox and radio items show their check or dot: before the label, or at the row's end. Read as the menu opens |
| `class` / `style` | `class` / `style` | | | The root (`nsh/base`'s wrapper around the trigger): layout only |

The distance to the trigger is the `popover-offset` token, not a prop, as Tooltip's.

### `DropdownMenu` events

| TSX | Rust (`DropdownMenuEvent`) | Payload | When |
|---|---|---|---|
| `onOpenChange` | `OpenChange(open, reason)` | `{ open, reason }` (`nsh/base`'s `OpenChangeReason`: `"triggerPress"`, `"pressOutside"`, `"backdropPress"`, `"cancel"`, `"select"`, `"hover"`) | The user asks to open or close it |
| `onOpen` | `Open` | — | It is shown (a sheet once it came in) |
| `onClose` | `Close` | — | It is gone (after its exit), whoever closed it |

Passed through from `nsh/base`'s `Menu`. `onCancel` and `onPosition` are not exposed in P2 (no need yet); they
are added under these names when a need comes.

### `DropdownMenuItem`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `children` | `.child(..)` | text, elements | — | Its label (in a `label` part), then a `DropdownMenuShortcut` if any |
| `variant` | `variant` | `"default"` \| `"destructive"` (`MenuItemVariant`) | `"default"` | `destructive`: red text and highlight, for deleting or leaving |
| `icon` | `icon` | `IconName` | — | An icon before the label, in `menu-item-icon-foreground` (`destructive` in the destructive variant) |
| `inset` | `inset` | `boolean` | `false` | The label starts where an icon's or a check's label would, lining up with such items |
| `disabled` | `disabled` | `boolean` | `false` | Not chosen, skipped by the keys, dimmed |
| `closeOnSelect` | `close_on_select` | `boolean` | `true` | Choosing it closes the menu; `false` keeps it open |
| `accessibilityLabel` | `accessibility_label` | `string` | — | What screen readers say and typeahead matches, when the text is not enough |
| `accessibilityDescription` | `accessibility_description` | `string` | — | Read after the name |
| `role` | `role` | `AccessibilityRole` | `"menuitem"` | What it is for screen readers when not a menu item (`nsh/base`'s): `"link"` for one that opens a page |
| `labelClass` / `labelStyle`, `iconClass` / `iconStyle` | `label_class` …, `icon_class` … | | | The `label` and `icon` parts |

Event: `onSelect` (`DropdownMenuItemEvent::Select`, `.on_select(..)`), `nsh/base`'s, when it is chosen (a press,
Return or Space).

An `Icon` given as a child takes the item's text color (turning every uncolored icon muted would need a `[&_svg]`
descendant selector, which NSH does not have). Use `icon` for the leading icon; an `Icon` child with its own class
otherwise.

### `DropdownMenuCheckboxItem`

As `DropdownMenuItem` without `variant` and `inset`, plus:

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `checked` | `checked` | `boolean` | `false` | Controlled: the check shows the app's value |
| `icon` | `icon` | `IconName` | — | An icon before the label: after the check when that is at the row's start, the row's first part when the menu's `indicatorPlacement` is `"end"` |
| `indicatorClass` / `indicatorStyle` | `indicator_class` / `indicator_style` | | | The box that holds the check (at the start, or at the end with `indicatorPlacement="end"`) |

Event: `onChange({ checked })` (`DropdownMenuCheckboxItemEvent::Change(bool)`, `#[args(checked)]`), the value it asks
for (the opposite of `checked`), as the library's `Checkbox`. `nsh/base` reports `onSelect`; the library turns it into
the requested value. Choosing it closes the menu unless `closeOnSelect={false}`.

### `DropdownMenuRadioGroup` and `DropdownMenuRadioItem`

| Component | TSX | Rust | Type | Description |
|---|---|---|---|---|
| Group | `value` | `value` | `string` | The value of the checked item (controlled) |
| Group | `children` | `.child(..)` | radio items, labels, separators | |
| Item | `value` | `value` | `string` | What choosing it sets the group's value to |
| Item | `disabled`, `closeOnSelect`, `accessibilityLabel`, `icon`, `iconClass` / `iconStyle`, `indicatorClass` / `indicatorStyle` | | | As the checkbox item's |

Event: the group's `onChange({ value })` (`DropdownMenuRadioGroupEvent::Change(SharedString)`), when an item other than
the checked one is chosen. The group provides its value and change through context; each item is `nsh/base`'s
`MenuItem` with `role="menuitemradio"` and `checked = value == group.value`. A radio item outside a group is drawn
unchecked and logs a warning in development builds.

### `DropdownMenuLabel`, `DropdownMenuSeparator`, `DropdownMenuShortcut`, `DropdownMenuGroup`

| Component | Props | Description |
|---|---|---|
| `DropdownMenuLabel` | `children`, `inset` | A text, not an item: not focusable, passed over by the keys and typeahead |
| `DropdownMenuSeparator` | — | `nsh/base`'s `MenuSeparator`, styled: shown with its level's items |
| `DropdownMenuShortcut` | `children` | A text at the end of its item; its children may be `Kbd`s instead (see Examples) |
| `DropdownMenuGroup` | `children` | A view in a column, no look, no role |

### `DropdownMenuSub` and `DropdownMenuSubTrigger`

| Component | TSX | Rust | Type | Default | Description |
|---|---|---|---|---|---|
| Sub | `trigger` | `trigger` | element (slot) | — | A `DropdownMenuSubTrigger` |
| Sub | `children` | `.child(..)` | items | — | Its items, made as it opens |
| Sub | `open` | `open` | `boolean` | Uncontrolled | Controlled, as `nsh/base`'s `Submenu` |
| Sub | `disabled` | `disabled` | `boolean` | `false` | It does not open; its trigger is dimmed |
| Sub | `backLabel` | `back_label` | `string` | "Back" (`labels`) | In a sheet: the text of the row that goes back up |
| Sub | `contentClass` / `contentStyle` | `content_class` / `content_style` | | | The box around its items inside its popup: a width of its own (`w-56`, `{ width: 224 }`), which the popup takes. The surface's look stays the menu's (NSH gaps 3). Not used in a sheet |
| SubTrigger | `children`, `icon`, `inset` | | | | As an item's; a `chevron-right` is drawn at its end |

Event: the sub's `onOpenChange({ open, reason })` (`DropdownMenuSubEvent::OpenChange`), `nsh/base`'s.

In a sheet the library fills `nsh/base`'s `back` slot with a row of the item look: `chevron-left` and `backLabel`.
"Back" is a new word in `labels` (`Label::Back`, key `"back"`), translated as "Loading" is.

### Parts

| Part | On | Customize with |
|---|---|---|
| content | The popup or sheet (`nsh/base`'s popup part) | `contentClass` / `contentStyle` on `DropdownMenu`; its entrance and exit with `contentStartingClass` / `contentStartingStyle` / `contentEndingClass` / `contentEndingStyle` |
| sub content | The column of a submenu's items inside its popup | `contentClass` / `contentStyle` on `DropdownMenuSub` |
| item root | Each item kind, the label, the separator | `class` / `style` |
| `label` | The text wrapping an item's children | `labelClass` / `labelStyle` |
| `icon` | An item's or a sub trigger's leading icon | `iconClass` / `iconStyle` |
| `indicator` | The check or dot box of a checkbox or radio item | `indicatorClass` / `indicatorStyle` |

The indicator is a view of this library's among the row's children (its first, or its last with
`indicatorPlacement="end"`), not `nsh/base`'s indicator view (whose Rust style setter takes a fixed style; Checkbox's
gap 3) nor the content of its `indicator` slot (whose place in the row is `nsh/base`'s: NSH gaps 13).

## Variants and sizes

### The menu look

In classes:

- Content: `min-w-[8rem] overflow-y-auto rounded-md border bg-popover p-1 text-popover-foreground shadow-md`, 4
  from the trigger. Sub content: the same.
- Item: `flex items-center gap-2 rounded-sm px-2 py-1 text-sm focus:bg-accent focus:text-accent-foreground
  data-[disabled]:opacity-50 data-[inset]:pl-8`, icons `size-4 text-muted-foreground`; destructive
  `text-destructive focus:bg-destructive/10 dark:focus:bg-destructive/20`, its icons `text-destructive`.
- Checkbox and radio items: `pl-8`, the indicator `absolute left-2 size-3.5`, a `CheckIcon size-4` or a
  `CircleIcon size-2 fill-current`.
- Label: `px-2 py-1 text-sm font-medium`, `pl-8` inset. Separator: `-mx-1 my-1 h-px bg-border`. Shortcut: `ml-auto
  text-xs tracking-widest text-muted-foreground`. Sub trigger: an item, `data-[state=open]:bg-accent`, a
  `ChevronRightIcon ml-auto size-4`.

| Part | This library |
|---|---|
| Surface | `foundation::popup::surface(t)`: fill `popover`, text `popover-foreground`, edge `border-width` × `popover-border`, corners `popover-radius` (8), shadow tier `popover-shadow` (3, `md`; submenus too, NSH gaps 3); plus padding `menu-padding` (4), at least `menu-min-width` (128) wide, as wide as its widest item |
| Item | A row, items centered: the icon or indicator `menu-item-gap` (4) from the label, parts of one control (the Design Guides' menu icon / label); what sits at the end (a shortcut, a submenu's chevron) `menu-item-end-gap` (8) from it, another lane; height `menu-item-height-<size>`, its content centered; padding `menu-item-padding-x` (8) at the sides; corners `menu-item-radius` (3); text `menu-item-font-size-<size>`, regular weight, one line (`truncate`); full width of the surface's inner box |
| Icon | `icon-size-<size>` (16 at `md`), `menu-item-icon-foreground` |
| Indicator at the end | With the menu's `indicatorPlacement="end"`: the same box is the row's last part, in the end lane (`menu-item-end-gap` from the label, after a shortcut), kept while unchecked so the marks and the shortcuts before them line up; the label starts where a plain item's does, after the item's `icon` if it has one |
| Indicator column | Checkbox and radio items, and `inset`, start their label at `menu-item-padding-x` + `icon-size-<size>` + `menu-item-gap` (28 at `md`): the indicator is a box `icon-size-<size>` square before the label, the check `icon-size-<size>`, the dot `icon-size-<size>` / 2 (8) round, in the item's text color |
| Label | As an item's geometry, `font-weight-medium`, `popover-foreground`; not highlighted |
| Separator | `border-width` high, `menu-separator`, across the surface's padding (`-mx` `menu-padding`), `menu-padding` above and below |
| Shortcut | At the row's end (the item's first child takes the room left), `menu-shortcut-font-size` (12), letter spacing 0.1 em (`tracking-widest`), `menu-shortcut-foreground` |
| Sub trigger | An item, with `chevron-right` at its end (`icon-size-<size>`, `menu-item-icon-foreground`) |

Decisions on the look:

- **Item heights follow `size`** (as Button's): `md` is 28 (`py-1` around a 20 line), the desktop's medium density;
  gpui-kit's menu rows are 26, its Design Guides' "compact list and menu rows: 4 px vertical, 8–12 px horizontal".
  For 32 use `size="lg"`.
- **Concentric item corners**: `menu-item-radius` is `popover-radius − menu-padding − border-width` (3), not a fixed
  `rounded-sm` (6): the highlight sits inside the surface's edge and padding, 5 from its outer silhouette, and follows
  its corner (conventions, gpui-kit's concentric radii: inner = outer − gap). Leaving out the edge (4) drew the
  highlight's corner a point rounder than the surface's.
- **Indicator in the row, not absolutely placed**: the label starts at the same 32 at `md` and lines up with other
  sizes too (the column grows with `icon-size-<size>`).
- **The trigger shows that its menu is open**: see [States](#states) (Decisions 3).

### Sizes

| `size` | Item height (pointer / touch) | Text (pointer / touch) | Icon | Label start, checkbox / radio / inset |
|---|---|---|---|---|
| `xs` | 20 / 44 | 12 / 14 | 12 | 8 + 12 + 8 = 28 |
| `sm` | 24 / 44 | 13 / 14 | 14 | 30 |
| `md` | 28 / 44 | 14 / 16 | 16 | 32 |
| `lg` | 32 / 48 | 14 / 16 | 16 | 32 |

Pointer heights are `control-height-<size> − 4`; touch heights are `touch-target` (44), `lg` `control-height-touch-lg`
(48): rows of a sheet touch each other, so a hit slop cannot make them reachable, the rows themselves are. Touch text
is 16 at `md` / `lg` (iOS's and Android's menus use 16–17), 14 at `xs` / `sm`.

### Variants

`DropdownMenuItem`'s `variant`: `default` and `destructive`. The other kinds have none.

### Motion

| | |
|---|---|
| Entrance | Popover's: from opacity 0, scale 0.95 and 8 toward the trigger to its look over `duration` (150 ms), the scale origin on the trigger's side, through `nsh/base`'s `popupStartingClass` / `Style`; submenus the same (they take the menu's looks) |
| Exit | To opacity 0 and scale 0.95 (no slide) through `popupEndingClass` / `Style`, then unmounted |
| Side | The side `onPosition` reports, the requested `placement` until the first report. If that report comes after the first frame (★ NSH gaps 4), the slide is dropped and only fade and zoom stay |
| Reduced motion | No transition (`nsh/base` skips the state looks) |
| Sheet | `nsh/base`'s sheet motion; the backdrop fades with it |
| Switch | `popover-animate` 0: no state looks, shown and gone in one frame (every popup at once) |
| The app's own | `contentStartingClass` / `contentEndingClass` replace the library's starting and ending looks (not added to them): the popup moves from the first to its look and from its look to the second, over the surface's transition (`duration`, every property) and around its scale origin, both of which `contentStyle` overrides (`transitionDuration`, `transformOrigin`). `""` gives no entrance or no exit. `contentStartingStyle` / `contentEndingStyle` add an inline style to them (or to the library's). Submenus take them with the menu's looks; `popover-animate` 0 and reduced motion still turn them off; a sheet keeps its own motion |

The motion is [Popover](popover.md)'s, shared by every popup; the menu defines none of its own.

## States

| State | Look | Classes |
|---|---|---|
| Item highlighted (`focus:`: the keys or the pointer are on it) | Fill `menu-item-focus` (`accent`), text and icon `menu-item-focus-foreground` | `focus:bg-accent focus:text-accent-foreground` |
| Item pressed on touch (`active:`) | As highlighted: touch moves no focus | — |
| Destructive item | Text and icon `menu-item-destructive-foreground`; highlighted fill `menu-item-destructive-focus`, text unchanged | `text-destructive focus:bg-destructive/10 dark:…/20` |
| Disabled item | `opacity-disabled`, no highlight; cursor stays the arrow | `data-[disabled]:opacity-50` |
| Checked (checkbox, radio) | The check or dot shown; the row as at rest | — |
| Sub trigger, focused or submenu open | As highlighted, while the focus is on it or in its submenu and while the submenu is open: `nsh/base` gives the focus and `expanded` to the slot around the item, so `DropdownMenuSub` tracks them (its focus-within and open state) and shows the item hovered while lit, through the slot (NSH gaps 11); the item lights while hovered, its icons with it | `data-[state=open]:bg-accent` |
| Trigger, menu open (`expanded:`) | The library's `Button` keeps its hover fill while its popup is open ([Button](button.md)'s States; Decisions 3) | none |

No focus ring on items: the highlight is the focus (`outline-hidden`). The cursor is the arrow everywhere
(`cursor-default`). The highlight changes at once (no transition: a menu swept by the pointer should not trail).

## Pointer and touch

| | Desktops and desktop browsers (an iPad in a regular width too) | Phones, other tablets, an iPad in a compact width |
|---|---|---|
| Form | The popup at the trigger: the surface above | A sheet at the bottom, full width: fill `popover`, top corners `menu-sheet-radius` (10), a top edge in `popover-border`, padding `menu-sheet-padding` (8) and the bottom safe area, no shadow; the backdrop `overlay` (a drawer's look: `rounded-t-lg border-t bg-background`, `bg-black/50`) |
| Item height | `control-height-<size> − 4` (20 / 24 / 28 / 32) | 44 / 44 / 44 / 48, full width; an iPad's popup uses these too |
| Highlight | `focus:` from the pointer and the keys | `active:` while pressed |
| Submenus | Cascade beside their item | Replace the items, a back row first (`chevron-left` and `backLabel`) |
| Shortcuts | Shown | Shown if the app gives them; whether to show them on touch is the app's call (as Kbd says) |

macOS draws the same popup as the web (the library's look, not `NSMenu`'s), so an app looks the same on every desktop.
An app that wants the system's menu uses `MenuButton`.

## Accessibility

All of it is `nsh/base`'s:

- The trigger is `expanded` while open and `hasPopup`; the popup is a `menu`; items are `menuitem`, checkbox items
  `menuitemcheckbox` and radio items `menuitemradio` with `checked`; disabled items are dimmed and skipped.
- A disabled submenu does not open and its trigger is skipped (`nsh/base`'s); the library dims the trigger
  (`opacity-disabled`) and makes it `disabled` for screen readers, which `nsh/base` does not.
- The keys and focus return are under [Built on](#built-on). Typeahead matches each item's `accessibilityLabel`, else
  its text.
- The shortcut is part of the item's text for screen readers. Icons and indicators are hidden from them.
- A label is plain text; a separator is not focusable.

## Tokens

The menu look's tokens are declared once, in `foundation::menu` (`tokens!`), and read by DropdownMenu, ContextMenu, Select and
Combobox (later Command); a theme that changes `menu-item-focus` changes them all. The surface's tokens are
Popover's (`popover-border`, `popover-radius`, `popover-shadow`, `popover-offset`, `popover-animate`), read directly: a
theme that changes `popover-radius` changes popovers, menus and Select's list together. Values are those of
`nsh/base`'s default theme. Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`);
a test keeps it current.

<!-- tokens:menu -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `menu-padding` | length | `spacing` | 4 |
| `menu-min-width` | length | `128` | 128 |
| `menu-sub-offset` | length | `−(menu-padding + border-width)` | -5 |
| `menu-item-height-xs` | length | `pointer_touch(control-height-xs − 4, touch-target)` | 20 (touch 44) |
| `menu-item-height-sm` | length | `pointer_touch(control-height-sm − 4, touch-target)` | 24 (touch 44) |
| `menu-item-height-md` | length | `pointer_touch(control-height-md − 4, touch-target)` | 28 (touch 44) |
| `menu-item-height-lg` | length | `pointer_touch(control-height-lg − 4, control-height-touch-lg)` | 32 (touch 48) |
| `menu-item-font-size-xs` | length | `pointer_touch(font-size-xs, 14)` | 12 (touch 14) |
| `menu-item-font-size-sm` | length | `pointer_touch(font-size-sm, 14)` | 13 (touch 14) |
| `menu-item-font-size-md` | length | `pointer_touch(font-size-md, 16)` | 14 (touch 16) |
| `menu-item-font-size-lg` | length | `pointer_touch(font-size-lg, 16)` | 14 (touch 16) |
| `menu-item-padding-x` | length | `spacing × 2` | 8 |
| `menu-item-gap` | length | `spacing` | 4 |
| `menu-item-end-gap` | length | `spacing × 2` | 8 |
| `menu-item-radius` | length | `popover-radius − menu-padding − border-width` | 3 |
| `menu-item-focus` | color | `accent` |  |
| `menu-item-focus-foreground` | color | `accent-foreground` |  |
| `menu-item-icon-foreground` | color | `muted-foreground` |  |
| `menu-item-destructive-foreground` | color | `destructive` |  |
| `menu-item-destructive-focus` | color | `light_dark(destructive × 10%, destructive × 20%)` |  |
| `menu-separator` | color | `border` |  |
| `menu-shortcut-foreground` | color | `muted-foreground` |  |
| `menu-shortcut-font-size` | length | `12` | 12 |
| `menu-sheet-radius` | length | `radius-lg` | 10 |
| `menu-sheet-padding` | length | `spacing × 2` | 8 |
| `menu-label-foreground` | color | `muted-foreground` |  |
| `menu-label-font-size` | length | `12` | 12 |
| `menu-item-match-font-weight` | number | `font-weight-semibold` | 600 |
<!-- /tokens -->

- The fill and text are the semantic `popover` / `popover-foreground`, which the menu uses directly and declares no
  token for (as Card's `card`).
- `menu-item-radius` is drawn between 0 and half the item's height, so `radius: 0` gives square highlights rather than
  a negative radius.
- `menu-shortcut-font-size` is Tailwind's fixed 12, as `tooltip-font-size`: explanatory text, not a control.
- `menu-sub-offset` is negative because a submenu should sit against its trigger item, which sits inside the
  surface's padding and edge, while `nsh/base` measures the gap from the menu's edge.
- An app that changes a touch value alone writes `<name>-touch` (tokens.md).
- `menu-label-foreground` and `menu-label-font-size` are the group headings of a list of values (`Select`'s,
  `Combobox`'s, drawn by `foundation::menu`'s list look): muted 12-point text. `DropdownMenuLabel` keeps its own look
  (medium weight, `popover-foreground`).
- `menu-item-match-font-weight` is the weight of the part of a list row's title a query matches (`Combobox`'s rows,
  drawn by the list look): semibold over the rows' regular weight, the row's color kept. 400 draws no emphasis.

Other tokens it reads: `popover`, `popover-foreground`, `popover-border`, `popover-radius`, `popover-shadow`,
`popover-offset`, `popover-animate`, `overlay`, `icon-size-*`, `font-weight-medium`, `font-weight-semibold`,
`border-width`, `opacity-disabled`, `touch-target`, `shadow`, `duration`.

## Examples

```tsx
import { keymap, signal } from "nsh";
import {
  Button, DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuGroup, DropdownMenuItem, DropdownMenuLabel,
  DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuSub,
  DropdownMenuSubTrigger, Kbd,
} from "nsh-longbridge";

const showStatusBar = signal(true);
const position = signal("bottom");

<DropdownMenu
  trigger={<Button variant="outline">Open</Button>}
  contentClass="w-56"
>
  <DropdownMenuLabel>My Account</DropdownMenuLabel>
  <DropdownMenuGroup>
    <DropdownMenuItem onSelect={openProfile}>
      Profile
      <DropdownMenuShortcut>{keymap.label("shift+mod+p")}</DropdownMenuShortcut>
    </DropdownMenuItem>
    <DropdownMenuItem icon="settings" onSelect={openSettings}>
      Settings
      <DropdownMenuShortcut><Kbd>{keymap.label("mod+,")}</Kbd></DropdownMenuShortcut>
    </DropdownMenuItem>
  </DropdownMenuGroup>
  <DropdownMenuSeparator />
  <DropdownMenuSub trigger={<DropdownMenuSubTrigger>Invite users</DropdownMenuSubTrigger>}>
    <DropdownMenuItem onSelect={inviteByEmail}>Email</DropdownMenuItem>
    <DropdownMenuItem onSelect={inviteByMessage}>Message</DropdownMenuItem>
  </DropdownMenuSub>
  <DropdownMenuSeparator />
  <DropdownMenuCheckboxItem checked={showStatusBar()} onChange={({ checked }) => showStatusBar.set(checked)}>
    Status Bar
  </DropdownMenuCheckboxItem>
  <DropdownMenuSeparator />
  <DropdownMenuLabel>Panel Position</DropdownMenuLabel>
  <DropdownMenuRadioGroup value={position()} onChange={({ value }) => position.set(value)}>
    <DropdownMenuRadioItem value="top">Top</DropdownMenuRadioItem>
    <DropdownMenuRadioItem value="bottom">Bottom</DropdownMenuRadioItem>
  </DropdownMenuRadioGroup>
  <DropdownMenuSeparator />
  <DropdownMenuItem variant="destructive" icon="log-out" onSelect={logOut}>Log out</DropdownMenuItem>
</DropdownMenu>

// An icon button's overflow menu, aligned to its end, kept open on a toggle.
<DropdownMenu
  align="end"
  trigger={<Button variant="ghost" iconOnly icon="ellipsis" accessibilityLabel="More actions" />}
>
  <DropdownMenuItem onSelect={rename}>Rename</DropdownMenuItem>
  <DropdownMenuCheckboxItem closeOnSelect={false} checked={pinned()} onChange={({ checked }) => pinned.set(checked)}>
    Pinned
  </DropdownMenuCheckboxItem>
  <DropdownMenuItem variant="destructive" disabled={!canDelete()} onSelect={remove}>Delete</DropdownMenuItem>
</DropdownMenu>

// A list of the current choice: icons at the rows' start, the dot at their end; a wider submenu.
<DropdownMenu indicatorPlacement="end" trigger={<Button variant="outline">Speed</Button>}>
  <DropdownMenuRadioGroup value={speed()} onChange={({ value }) => speed.set(value)}>
    <DropdownMenuRadioItem icon="activity" value="fast">Fast</DropdownMenuRadioItem>
    <DropdownMenuRadioItem icon="search" value="thorough">Thorough</DropdownMenuRadioItem>
  </DropdownMenuRadioGroup>
  <DropdownMenuSeparator />
  <DropdownMenuSub contentClass="w-64" trigger={<DropdownMenuSubTrigger>More options</DropdownMenuSubTrigger>}>
    <DropdownMenuItem onSelect={openSettings}>Settings</DropdownMenuItem>
  </DropdownMenuSub>
</DropdownMenu>

// An entrance of the app's: the popup grows out of its top start corner, over 300 ms.
<DropdownMenu
  contentStartingClass="opacity-0 scale-50"
  contentEndingClass="opacity-0"
  contentStyle={{ transformOrigin: "top left", transitionDuration: 300 }}
  trigger={<Button>New</Button>}
>
  <DropdownMenuItem onSelect={newFile}>File</DropdownMenuItem>
</DropdownMenu>
```

With NSH 0.7.0, write a string child inside `<Text>` for now (Button's G0). The icons named here (`settings`,
`log-out`, `ellipsis`) are lucide names the library adds to `IconName` with this component.

```rust
use nsh_core::{element::key_label, prelude::*};
use nsh_longbridge::{
    button, dropdown_menu, dropdown_menu_checkbox_item, dropdown_menu_item, dropdown_menu_separator,
    dropdown_menu_shortcut, dropdown_menu_sub, dropdown_menu_sub_trigger, ButtonVariant, MenuItemVariant,
};

let status_bar = signal(true);

dropdown_menu()
    .trigger(button().variant(ButtonVariant::Outline).child("Open"))
    .content_class("w-56")
    .child(
        dropdown_menu_item()
            .on_select(move || open_profile())
            .child("Profile")
            .child(dropdown_menu_shortcut().child(key_label("shift+mod+p"))),
    )
    .child(dropdown_menu_separator())
    .child(
        dropdown_menu_sub()
            .trigger(dropdown_menu_sub_trigger().child("Invite users"))
            .child(dropdown_menu_item().child("Email"))
            .child(dropdown_menu_item().child("Message")),
    )
    .child(
        dropdown_menu_checkbox_item()
            .checked(move || status_bar.get())
            .on_change(move |checked: &bool| status_bar.set(*checked))
            .child("Status Bar"),
    )
    .child(dropdown_menu_item().variant(MenuItemVariant::Destructive).child("Log out"))
```

## NSH gaps

1. **The popup surface is `nsh/base`'s part, styled through `popupClass` / `popupStyle`** (accepted limits, shared with
   Popover). The items' scroll view is inside the popup, so the surface cannot be a view of this library's
   (conventions' rule for parts the app restyles). `popupStyle`'s Rust setter takes only a style built once, which
   could neither follow the tokens nor merge the app's `contentStyle`, a prop. Workaround: the library writes the
   `popupStyle` prop itself, bound, through the component element's props (what the generated setter writes, a
   hidden but public part of `nsh-core`'s builder API). The library's look is an inline style, which wins over the
   app's `contentClass`: an app changes the surface with tokens or `contentStyle` (merged after the look). ★ Checked:
   the shadow (two layers of tier 3) reaches the popup and nothing around it clips it. A public setter for a bound
   `Style` prop, or a surface slot around the scroll view, would remove the workaround.
2. **Whether a menu is a sheet is private** (`menu.rs`'s `as_sheet()`), and `popupClass` serves both forms.
   Workaround: the library computes the same condition from public functions (`is_desktop`, `os`, `idiom`,
   `is_catalyst`, `horizontal_size_class`) in the bound popup style, so it follows an iPad window resized across its
   size class. `nsh/base` exporting it, or taking separate `sheetClass` / `sheetStyle`, would remove the copy (asked of
   NSH).
3. **Submenus take their menu's popup class and style**, so a submenu cannot have a `shadow-lg` while the menu
   has `shadow-md`: both use `popover-shadow` (3). A per-level popup look in `nsh/base` would allow the `lg` tier.
   What a submenu most often needs of its own, its width, goes on a column the library puts around its items
   (`DropdownMenuSub`'s `contentClass` / `contentStyle`): the popup is as wide as its content. The surface (fill,
   edge, corners, shadow, padding) and the motion stay the menu's.
4. ★ **The slide follows the side only if `onPosition` comes before the first frame.** `Menu` reports its placement,
   but the starting look is applied as the popup is made. Checked with Popover's headless test: it comes before the
   first frame, so the slide is kept. Submenus take the menu's starting look, so they slide from the menu's side,
   not from their own (NSH gaps 3).
5. ★ **The popup reads the `ThemeScope` around the `DropdownMenu`**: it is made under the menu, so the context reaches
   it. Checked by a headless test: a menu in a dark scope that changes `menu-item-focus` has a dark popup and the
   scope's highlight.
6. **No descendant selectors** (CSS's `[&_svg]:size-4 text-muted-foreground`): an `Icon` child gets its size from the
   item's context (`provide_icon_size`) but the item's text color. Workaround: the `icon` prop.
7. **String children** (Button's G0): until NSH releases its fix, the gallery wraps them in `<Text>`.
8. **A pressable in the trigger slot takes the press** (Popover's NSH gap 7): the library keeps the open state
   (`nsh/base`'s menu is controlled) and a library `Button` as the trigger opens it through `foundation::trigger`;
   the items are drawn under a component of their own that ends the context. A TSX test guards it.
9. **A submenu keeps no margin from the window's edges**: `nsh/base`'s `Submenu` takes no `margin` (its popup is placed
   beside its row with `offset` only), so a submenu flipped or shifted at an edge can touch it, where the menu keeps
   `popover-margin`. A `margin` on `Submenu` (or the menu's passed down) would close it.
10. **A menu outlives its trigger scrolling away** (Popover's NSH gap 8): an open menu whose trigger scrolls out of
    the window stays clamped at the window's edge; only submenus are hidden.
11. **A submenu's trigger item cannot see its submenu's state.** `nsh/base` gives the focus and `expanded` to the
    slot around the item, so the item's own `focus:` and `expanded:` never match; the item is slot content the app
    makes, so no context of `DropdownMenuSub` reaches it from Rust ([conventions](../conventions.md)); and the typed
    styles have no `group-aria-expanded`. Workaround: `DropdownMenuSub` projects a hover onto the slot while the item
    is lit and enabled (the projected states go to the app's element in the slot), and `DropdownMenuSubTrigger`
    lights on `hover:`, its icons on the row's `group-hover`. So that a real hover never lights it (a group's hover
    is not cleared by its `disabled`), the submenu lays a layer over the item that takes the pointer, as a data
    table's hit layer does, and the item takes none: the pointer's presses and moves go to the view `nsh/base`
    opens the submenu from. Headless tests guard it from Rust and from TSX. A context that reaches slot content, or
    a typed `group_expanded`, would remove the workaround.
12. **A `DropdownMenuSubTrigger` a Rust app makes takes `md` sizes, with nsh 0.7.2 and earlier.** Slot content a
    Rust app passed was made under the app's component, so the menu's `MenuLook` (its `size`) never reached it, while
    the items (children) and a TSX app's trigger got it: in a `sm` menu its row, text, icon and chevron stayed `md`.
    nsh now makes Rust slot content read the context where the component places it, as children and TSX slot
    content do; an app gets that with the release after 0.7.2. This repository's tests run against that nsh already
    (`[patch.crates-io]` in `Cargo.toml`) and check the trigger's size from Rust. Once the release is out, the
    minimum moves to it, and gap 11's workaround can go as well.

13. **The `indicator` slot's place in the row is `nsh/base`'s.** `MenuItem` lays its `indicator` slot's content out
    in a view of its own beside the children; with the nsh this repository tests against that view came after the
    children, so a check meant for the row's start was drawn at its end. The library places the indicator box itself,
    as a child of the row, at the side the menu asks for; a headless test checks both sides.

## Decisions

1. **`trigger` is a prop and `DropdownMenu` takes the content's props**, not `DropdownMenuTrigger` /
   `DropdownMenuContent` children: NSH's `Menu` binds its trigger as a slot (see "Why the trigger is a slot").
   The same for every overlay of the library (Dialog, Popover).
2. **Item heights follow the control density** (28 at `md`, 32 at `lg`), as every control here. Item
   corners concentric (4).
3. **A trigger stays visibly open**: gpui-kit's Design Guides ask that "a Button that owns a dropdown remain visibly
   pressed or open until the popup closes". `Menu` sets
 the trigger's `expanded` state,
   so the library's `Button` draws its hover fill under `expanded:`, a public change to Button's look recorded in
   [Button](button.md)'s States and made with Popover's implementation; Select's trigger keeps its focus edge while
   open.
4. **Checkable items report `onChange({ checked })`**, as the library's `Checkbox`, rather than `nsh/base`'s bare
   `onSelect`; radio groups report `onChange({ value })`.
5. **The menu look is shared** (`foundation::menu`, `menu-*`: the rows, separators, shortcuts, the sheet), owned by
   this spec: ContextMenu and Select's and Combobox's lists use it; Command will. The surface is Popover's
   (`foundation::popup::surface`, `popover-*`).
6. **Close reasons are `nsh/base`'s** (`"select"`, `"cancel"`, …); none is added.
7. **The indicator's place is the menu's choice** (`indicatorPlacement`), not each item's: the marks of a menu line
   up in one column, at the start (the desktops' menus) or at the end (lists of a current choice, whose rows start
   with an icon). At the end the box is kept on unchecked rows, as at the start. `Select`'s list already checks at
   the end.
8. **The app's entrance and exit replace the library's**, they are not merged with it: a class list has no way to
   take one transform out of another's. An app that only wants to turn the motion off for one menu passes `""`.
