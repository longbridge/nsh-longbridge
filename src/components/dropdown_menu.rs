//! `DropdownMenu` and its parts: a dropdown menu on `nsh/base`'s
//! `Menu`, `MenuItem`, `MenuSeparator` and `Submenu` (the popup at the
//! trigger or a sheet on touch screens, the keys, typeahead, submenus,
//! dismissal, the menu roles and their states for screen readers). The
//! library adds the look (`foundation::popup`'s surface, `foundation::menu`'s
//! rows), the item kinds (checkbox, radio, label, shortcut, destructive,
//! inset) and the radio group's value. API:
//! `docs/components/dropdown-menu.md`.

use nsh_base::{
    MenuEvent as BaseMenuEvent, OpenChangeReason, SubmenuEvent as BaseSubmenuEvent,
    menu as base_menu, menu_item as base_item, menu_separator as base_separator,
    submenu as base_submenu, terminal::is_terminal,
};
use nsh_core::{
    PointerEvents,
    element::{ImageSrc, Slot, Style, StyleRefinement, TextPartStyle, safe_area},
    prelude::*,
};

use crate::{
    foundation::{
        icon::{IconName, icon_size_token, icon_view, provide_icon_size, provide_text_color},
        labels::{self, Label},
        menu::{
            MENU_ITEM_FOCUS_FOREGROUND, MENU_MIN_WIDTH, MENU_PADDING, MENU_SHEET_PADDING,
            MENU_SHEET_RADIUS, MENU_SUB_OFFSET, ROW_GROUP, end_lane, highlight, item_row,
            menu_as_sheet, menu_size, provide_menu_look, row_icon_color, separator, shortcut,
        },
        popup::{self, POPOVER_BORDER, POPOVER_MARGIN, POPOVER_OFFSET, set_popup_style},
        size::Size,
        trigger,
        typography::medium,
    },
    theme::{
        Theme,
        semantic::{BORDER_WIDTH, OPACITY_DISABLED, OVERLAY, POPOVER_FOREGROUND},
        theme,
    },
};

/// A radio item's dot: a filled circle in the text's color.
const DOT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"><circle cx="4" cy="4" r="4" fill="currentColor"/></svg>"#;

/// The props of [`DropdownMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuProps {
    /// What opens it: usually a `Button`. The menu sets its expanded and
    /// has-popup states, its press and keys, and places the popup against
    /// it.
    pub trigger: Prop<Option<Slot>>,
    /// Open (controlled): the app owns the value and changes it in
    /// `onOpenChange`. Left out, the menu keeps its own state.
    pub open: Prop<Option<bool>>,
    /// Open at first, while `open` is left out.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// The side of the trigger it goes on (`"bottom"` by default); the
    /// other side when only that one has room.
    #[prop(default)]
    pub placement: Prop<Placement>,
    /// How it lines up with the trigger along that side (`"start"` by
    /// default).
    #[prop(default = Align::Start)]
    pub align: Prop<Align>,
    /// The items' size (`xs`, `sm`, `md`, `lg`): their height, text, icon
    /// and padding.
    #[prop(default)]
    pub size: Prop<Size>,
    /// Tailwind classes of the popup (or sheet): they add to the library's
    /// look (`w-56`) but cannot override what it sets inline (fill, edge,
    /// corners, padding, shadow).
    pub content_class: Prop<Option<SharedString>>,
    /// The inline style of the popup (or sheet), over the library's look
    /// (`{ width: 224 }`).
    #[prop(default)]
    pub content_style: Prop<Style>,
    /// Tailwind classes the popup has in its first frame, in place of the
    /// library's entrance (faded, at 95 %, 8 points toward the trigger):
    /// the popup moves from them to its look over its transition. An empty
    /// string: no entrance. Not used by a sheet.
    pub content_starting_class: Prop<Option<SharedString>>,
    /// Tailwind classes the popup goes to as it closes, in place of the
    /// library's exit (faded, at 95 %). An empty string: no exit. Not used
    /// by a sheet.
    pub content_ending_class: Prop<Option<SharedString>>,
    /// The inline style the popup has in its first frame, with
    /// `contentStartingClass` (the library's entrance when that is left
    /// out). Not used by a sheet.
    #[prop(default)]
    pub content_starting_style: Prop<Style>,
    /// The inline style the popup goes to as it closes, with
    /// `contentEndingClass` (the library's exit when that is left out). Not
    /// used by a sheet.
    #[prop(default)]
    pub content_ending_style: Prop<Style>,
    /// Where the checkbox and radio items' check or dot sits: at the row's
    /// start (the default), or at its end, after a shortcut, which leaves
    /// the start to the items' icons. Read as the menu opens.
    #[prop(default)]
    pub indicator_placement: Prop<MenuIndicatorPlacement>,
    /// The items (any of this library's menu parts, and the app's own
    /// views), made on each opening.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// The events of a [`DropdownMenu`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuEvent {
    /// The user asks to open or close it (the trigger, a press outside,
    /// Escape or back, an item chosen), with why: set `open` to follow it.
    #[args(open, reason)]
    OpenChange(bool, OpenChangeReason),
    /// It is shown (a sheet once it came in).
    Open,
    /// It is gone, after its exit (whoever closed it).
    Close,
}

/// A dropdown menu: a list of commands and settings its
/// `trigger` opens, at the trigger on desktops (a sheet at the bottom on
/// phones). Its items are [`DropdownMenuItem`]s, checkbox and radio items,
/// labels, separators and submenus. The keys move between the items and
/// type ahead; choosing one, a press outside or Escape closes it.
#[component]
pub fn DropdownMenu(props: DropdownMenuProps, cx: Scope<DropdownMenuEvent>) -> impl IntoElement {
    let t = theme();
    provide_menu_look(move || props.size.get());
    provide_indicator_placement(move || props.indicator_placement.get());
    // The side the popup went on, for its entrance's slide.
    let side = signal(props.placement.get_untracked());
    let terminal = is_terminal();
    // The open state, the app's or its own: kept here (`nsh/base`'s menu
    // is controlled) so a library `Button` as the trigger, which takes the
    // press itself, can open it too.
    let own_open = signal(props.default_open.get_untracked());
    let is_open = move || props.open.get().unwrap_or_else(|| own_open.get());
    let one = trigger::OnePress::new();
    let change = move |open: bool, reason: OpenChangeReason| {
        if reason == OpenChangeReason::TriggerPress && !one.first() {
            return;
        }
        if props.open.get_untracked().is_none() {
            own_open.set(open);
        }
        cx.emit(DropdownMenuEvent::OpenChange(open, reason));
    };
    trigger::provide(
        move || change(!untracked(is_open), OpenChangeReason::TriggerPress),
        is_open,
    );
    let mut root = base_menu()
        .open(move || Some(is_open()))
        .placement(props.placement)
        .align(props.align)
        .offset(move || t.length(POPOVER_OFFSET))
        .margin(move || t.length(POPOVER_MARGIN))
        .trigger(props.trigger.place(|slot| slot))
        .on_open_change(move |e: &BaseMenuEvent| {
            if let BaseMenuEvent::OpenChange(open, reason) = e {
                change(*open, *reason);
            }
        })
        .on_open(move || cx.emit(DropdownMenuEvent::Open))
        .on_close(move || cx.emit(DropdownMenuEvent::Close))
        .on_position(move |e: &BaseMenuEvent| {
            if let BaseMenuEvent::Position(placement, ..) = e {
                side.set(*placement);
            }
        });
    if !terminal {
        root = root
            .popup_class(props.content_class)
            .popup_starting_class(move || {
                let app = props.content_starting_class.get();
                popup::starting_class_or(app, side.get(), popup::animate(t))
            })
            .popup_ending_class(move || {
                popup::ending_class_or(props.content_ending_class.get(), popup::animate(t))
            })
            .backdrop_style(move |s| s.bg(move || t.color(OVERLAY)));
        let content_style = props.content_style;
        popup::set_popup_motion_styles(
            &mut root,
            props.content_starting_style,
            props.content_ending_style,
            move || popup::animate(t),
        );
        set_popup_style(&mut root, move || {
            let look = if menu_as_sheet() {
                sheet_look(t)
            } else {
                popup_look(t, side.get())
            };
            Style::from(look).then(&content_style.get())
        });
    }
    // Made on each opening: counted among the open popups while it is
    // there, so the trigger's tooltip stays hidden over the menu.
    root.child(dynamic(move || {
        untracked(|| {
            popup::hold_open();
            dropdown_menu_items().child(props.children)
        })
    }))
}

/// The props of [`DropdownMenuItems`].
#[derive(Debug, Clone, PartialEq, Props)]
pub(crate) struct DropdownMenuItemsProps {
    /// The menu's items.
    pub(crate) children: Prop<Children>,
}

/// A menu's items: a component of their own so that they are not the
/// menu's trigger (`trigger::clear`), as they would be under `nsh/base`'s
/// menu alone (the trigger is under it too). `ContextMenu` makes its items
/// under it as well.
#[component]
pub(crate) fn DropdownMenuItems(
    props: DropdownMenuItemsProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    provide_text_color();
    trigger::clear();
    props.children
}

/// The menu's popup: the popup surface, `menu-padding` inside, at least
/// `menu-min-width` wide, zooming from the trigger's side.
fn popup_look(t: Theme, side: Placement) -> StyleRefinement {
    popup::origin(popup_surface(t), side)
}

/// A menu's popup without its scale origin: the popup surface,
/// `menu-padding` inside, at least `menu-min-width` wide.
pub(crate) fn popup_surface(t: Theme) -> StyleRefinement {
    popup::surface(StyleRefinement::default(), t)
        .p(move || t.length(MENU_PADDING))
        .min_w(move || t.length(MENU_MIN_WIDTH))
}

/// The menu's sheet: the popup surface's fill and text, its top corners
/// `menu-sheet-radius`, a top edge, `menu-sheet-padding` inside and the
/// bottom safe area below, no shadow (a drawer's look).
pub(crate) fn sheet_look(t: Theme) -> StyleRefinement {
    popup::surface(StyleRefinement::default(), t)
        .rounded(px(0.0))
        .rounded_t(move || t.length(MENU_SHEET_RADIUS))
        .border(px(0.0))
        .border_t(move || t.length(BORDER_WIDTH))
        .border_color(move || t.color(POPOVER_BORDER))
        .style_with(|s| s.shadow(Vec::<BoxShadow>::new()))
        .p(move || t.length(MENU_SHEET_PADDING))
        .pb(move || t.length(MENU_SHEET_PADDING) + safe_area().bottom)
}

/// A menu item's look.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MenuItemVariant {
    /// A command.
    #[default]
    Default,
    /// Deletes or leaves something: red text and highlight.
    Destructive,
}

nsh_core::static_reactive!(MenuItemVariant: MenuItemVariant);

/// Where a menu's checkbox and radio items show their check or dot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MenuIndicatorPlacement {
    /// At the row's start, before the label (the desktops' menus).
    #[default]
    Start,
    /// At the row's end, after a shortcut: the start is left to the
    /// items' icons, and the labels line up with the plain items'.
    End,
}

nsh_core::static_reactive!(MenuIndicatorPlacement: MenuIndicatorPlacement);

/// Where the checkable items of the menu around show their mark.
#[derive(Clone, Copy)]
struct IndicatorPlacement(Memo<MenuIndicatorPlacement>);

/// Gives the checkable items made inside the current component the place
/// of their mark (call it in the menu's body, before its items).
pub(crate) fn provide_indicator_placement(
    placement: impl Fn() -> MenuIndicatorPlacement + 'static,
) {
    provide_context(IndicatorPlacement(computed(placement)));
}

/// Whether the checkable items here show their mark at the row's end: the
/// menu's `indicatorPlacement` as the item is made (on each opening).
fn indicator_at_end() -> bool {
    use_context::<IndicatorPlacement>()
        .is_some_and(|p| p.0.get_untracked() == MenuIndicatorPlacement::End)
}

/// The row look on an item kind's root (`nsh/base`'s `MenuItem`): its
/// geometry, its text color at rest (`destructive` or the surface's), the
/// highlight while focused or pressed (and `expanded`, a submenu
/// trigger's), the disabled opacity, the group its icons follow.
fn row<B: ComponentBuilder + Styled>(
    el: B,
    t: Theme,
    size: Memo<Size>,
    destructive: impl Fn() -> bool + Copy + 'static,
) -> B {
    if is_terminal() {
        return el;
    }
    item_row(el, t, move || size.get())
        .text_color(move || {
            if destructive() {
                t.color(crate::foundation::menu::MENU_ITEM_DESTRUCTIVE_FOREGROUND)
            } else {
                t.color(POPOVER_FOREGROUND)
            }
        })
        .group_named(ROW_GROUP)
        .focus(move |s| highlight(s, t, destructive))
        .active(move |s| highlight(s, t, destructive))
        .expanded(move |s| highlight(s, t, destructive))
        .disabled_style(move |s| s.opacity(move || t.number(OPACITY_DISABLED)))
}

/// A row's leading part: its icon (`menu-item-icon-foreground`, the
/// highlight's text color while a `sub_trigger` row is lit), else a blank
/// of the icon's side for an `inset` row, else nothing.
#[allow(clippy::too_many_arguments)]
fn leading(
    t: Theme,
    size: Memo<Size>,
    icon: Prop<Option<IconName>>,
    inset: Prop<bool>,
    class: Prop<Option<SharedString>>,
    style: Prop<Style>,
    destructive: impl Fn() -> bool + Copy + 'static,
    sub_trigger: bool,
) -> AnyElement {
    let side = move || t.length(icon_size_token(size.get()));
    dynamic(move || match icon.get() {
        Some(name) => Some(
            row_icon_color(icon_view(t, move || name, side), t, destructive)
                .when(sub_trigger, |el| lit_by_sub(el, t))
                .app_class(class)
                .inline_style(move || style.get())
                .into_element(),
        ),
        None => inset.get().then(|| blank(t, size).into_element()),
    })
}

/// A blank the side of a row's icon: the indicator column of an `inset`
/// row.
fn blank(t: Theme, size: Memo<Size>) -> View {
    let side = move || t.length(icon_size_token(size.get()));
    view().w(side).h(side).flex_shrink_0()
}

/// A row's children, each in a `label` text; the first takes the room
/// left (cut with an ellipsis), so a `DropdownMenuShortcut` after it sits
/// at the row's end, in its lane ([`end_lane`]: the label of a child
/// after the first, as a margin inside a text has no effect).
fn labels_of<B: ParentElement>(
    el: B,
    children: Prop<Children>,
    class: Prop<Option<SharedString>>,
    style: Prop<TextPartStyle>,
) -> B {
    let theme = theme();
    el.children_each(children, move |child, at| {
        text("")
            .when(at.index() == 0, |t| t.flex_1().min_w(px(0.0)).truncate())
            .when(at.index() > 0, |t| end_lane(t, theme))
            .app_class(class)
            .inline_style(move || Style::from(style.get()))
            .child(child)
    })
}

/// The props of [`DropdownMenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuItemProps {
    /// Its look: `default`, or `destructive` (red text and highlight) for
    /// deleting or leaving.
    #[prop(default)]
    pub variant: Prop<MenuItemVariant>,
    /// An icon before the label.
    pub icon: Prop<Option<IconName>>,
    /// The label starts where an icon's or a check's label would.
    #[prop(default)]
    pub inset: Prop<bool>,
    /// Not chosen, skipped by the keys, at half opacity.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Choosing it closes the menu (the default).
    #[prop(default = true)]
    pub close_on_select: Prop<bool>,
    /// What screen readers say and typeahead matches, when the text is not
    /// enough.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// More about it, read after its name.
    pub accessibility_description: Prop<Option<SharedString>>,
    /// What it is for screen readers, when not a menu item (`"link"` for
    /// one that opens a page).
    pub role: Prop<Option<AccessibilityRole>>,
    /// Tailwind classes of the label: the part each child sits in.
    pub label_class: Prop<Option<SharedString>>,
    /// The inline style of the label part.
    #[prop(default)]
    pub label_style: Prop<TextPartStyle>,
    /// Tailwind classes of the icon.
    pub icon_class: Prop<Option<SharedString>>,
    /// The inline style of the icon.
    #[prop(default)]
    pub icon_style: Prop<Style>,
    /// Its label, then a `DropdownMenuShortcut` if any.
    pub children: Prop<Children>,
}

/// The events of a [`DropdownMenuItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuItemEvent {
    /// It was chosen (a press, Return or Space).
    Select,
}

/// A command of a [`DropdownMenu`]: choosing it reports `onSelect` and
/// closes the menu.
#[component]
pub fn DropdownMenuItem(
    props: DropdownMenuItemProps,
    cx: Scope<DropdownMenuItemEvent>,
) -> impl IntoElement {
    let t = theme();
    let size = menu_size();
    provide_icon_size(move || size.get());
    let destructive = move || props.variant.get() == MenuItemVariant::Destructive;
    let el = base_item()
        .disabled(props.disabled)
        .close_on_select(props.close_on_select)
        .accessibility_label(props.accessibility_label)
        .accessibility_description(props.accessibility_description)
        .role(props.role)
        .on_select(move || cx.emit(DropdownMenuItemEvent::Select));
    let el = row(el, t, size, destructive).child(leading(
        t,
        size,
        props.icon,
        props.inset,
        props.icon_class,
        props.icon_style,
        destructive,
        false,
    ));
    labels_of(el, props.children, props.label_class, props.label_style)
}

/// The box holding a checkable row's mark (`icon-size-<size>` square, kept
/// while unchecked so the rows line up), with the app's `indicatorClass` /
/// `indicatorStyle`.
fn indicator_box(
    t: Theme,
    size: Memo<Size>,
    class: Prop<Option<SharedString>>,
    style: Prop<Style>,
    mark: impl Fn() -> Option<AnyElement> + 'static,
) -> View {
    let side = move || t.length(icon_size_token(size.get()));
    view()
        .w(side)
        .h(side)
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .accessibility_elements_hidden(true)
        .app_class(class)
        .inline_style(move || style.get())
        .child(dynamic(mark))
}

/// The props of [`DropdownMenuCheckboxItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuCheckboxItemProps {
    /// Checked (controlled): the check shows the app's value; choosing the
    /// item asks for the other one with `onChange`.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Not chosen, skipped by the keys, at half opacity.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Choosing it closes the menu (the default).
    #[prop(default = true)]
    pub close_on_select: Prop<bool>,
    /// What screen readers say and typeahead matches, when the text is not
    /// enough.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// More about it, read after its name.
    pub accessibility_description: Prop<Option<SharedString>>,
    /// An icon before the label (after the check or dot when that is at
    /// the row's start).
    pub icon: Prop<Option<IconName>>,
    /// Tailwind classes of the icon.
    pub icon_class: Prop<Option<SharedString>>,
    /// The inline style of the icon.
    #[prop(default)]
    pub icon_style: Prop<Style>,
    /// Tailwind classes of the indicator: the box holding the check, at
    /// the row's start, or at its end when the menu puts it there.
    pub indicator_class: Prop<Option<SharedString>>,
    /// The inline style of the indicator.
    #[prop(default)]
    pub indicator_style: Prop<Style>,
    /// Tailwind classes of the label.
    pub label_class: Prop<Option<SharedString>>,
    /// The inline style of the label part.
    #[prop(default)]
    pub label_style: Prop<TextPartStyle>,
    /// Its label, then a `DropdownMenuShortcut` if any.
    pub children: Prop<Children>,
}

/// The events of a [`DropdownMenuCheckboxItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuCheckboxItemEvent {
    /// It was chosen: the value it asks for (the opposite of `checked`).
    #[args(checked)]
    Change(bool),
}

/// A setting on or off in a [`DropdownMenu`], a check before its label
/// while on (at the row's end when the menu's `indicatorPlacement` is
/// `end`).
#[component]
pub fn DropdownMenuCheckboxItem(
    props: DropdownMenuCheckboxItemProps,
    cx: Scope<DropdownMenuCheckboxItemEvent>,
) -> impl IntoElement {
    let t = theme();
    let size = menu_size();
    provide_icon_size(move || size.get());
    let checked = props.checked;
    let side = move || t.length(icon_size_token(size.get()));
    let el = base_item()
        .checked(move || Some(checked.get()))
        .disabled(props.disabled)
        .close_on_select(props.close_on_select)
        .accessibility_label(props.accessibility_label)
        .accessibility_description(props.accessibility_description)
        .on_select(move || {
            cx.emit(DropdownMenuCheckboxItemEvent::Change(
                !checked.get_untracked(),
            ))
        });
    let mark = move || {
        indicator_box(
            t,
            size,
            props.indicator_class,
            props.indicator_style,
            move || {
                checked
                    .get()
                    .then(|| icon_view(t, || IconName::Check, side).into_element())
            },
        )
    };
    checkable(
        el,
        t,
        size,
        mark,
        (props.icon, props.icon_class, props.icon_style),
        (props.children, props.label_class, props.label_style),
    )
}

/// A checkable row on `el` (`nsh/base`'s `MenuItem`): its `mark` box
/// before the row's content, or at the row's end, in the end lane, when
/// the menu asks for it there ([`MenuIndicatorPlacement::End`]); its icon,
/// then its children in their labels. The box is a child of the row, not
/// the content of `nsh/base`'s `indicator` slot, whose place in the row
/// is `nsh/base`'s. In a terminal no mark is made: `nsh/base` draws its
/// own.
fn checkable(
    el: nsh_base::MenuItemElement,
    t: Theme,
    size: Memo<Size>,
    mark: impl FnOnce() -> View,
    (icon, icon_class, icon_style): (
        Prop<Option<IconName>>,
        Prop<Option<SharedString>>,
        Prop<Style>,
    ),
    (children, label_class, label_style): (
        Prop<Children>,
        Prop<Option<SharedString>>,
        Prop<TextPartStyle>,
    ),
) -> nsh_base::MenuItemElement {
    let el = row(el, t, size, || false);
    let (el, at_end) = match (is_terminal(), indicator_at_end()) {
        (true, _) => (el, None),
        (false, true) => (el, Some(mark())),
        (false, false) => (el.child(mark()), None),
    };
    let el = el.child(leading(
        t,
        size,
        icon,
        Prop::from(false),
        icon_class,
        icon_style,
        || false,
        false,
    ));
    let el = labels_of(el, children, label_class, label_style);
    match at_end {
        Some(mark) => el.child(end_lane(mark, t)),
        None => el,
    }
}

/// What a radio group gives its items.
#[derive(Clone, Copy)]
struct RadioContext {
    value: Prop<Option<SharedString>>,
    cx: Scope<DropdownMenuRadioGroupEvent>,
}

/// The props of [`DropdownMenuRadioGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuRadioGroupProps {
    /// The value of the checked item (controlled): the app sets it in
    /// `onChange`.
    pub value: Prop<Option<SharedString>>,
    /// Its radio items, and labels or separators between them.
    pub children: Prop<Children>,
}

/// The events of a [`DropdownMenuRadioGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuRadioGroupEvent {
    /// An item other than the checked one was chosen: its value.
    #[args(value)]
    Change(SharedString),
}

/// The value of the [`DropdownMenuRadioItem`]s inside it: one of a set
/// (a sort order, a position).
#[component]
pub fn DropdownMenuRadioGroup(
    props: DropdownMenuRadioGroupProps,
    cx: Scope<DropdownMenuRadioGroupEvent>,
) -> impl IntoElement {
    provide_context(RadioContext {
        value: props.value,
        cx,
    });
    view().flex_col().child(props.children)
}

/// The props of [`DropdownMenuRadioItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuRadioItemProps {
    /// What choosing it sets its group's value to.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Not chosen, skipped by the keys, at half opacity.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Choosing it closes the menu (the default).
    #[prop(default = true)]
    pub close_on_select: Prop<bool>,
    /// What screen readers say and typeahead matches, when the text is not
    /// enough.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// More about it, read after its name.
    pub accessibility_description: Prop<Option<SharedString>>,
    /// An icon before the label (after the check or dot when that is at
    /// the row's start).
    pub icon: Prop<Option<IconName>>,
    /// Tailwind classes of the icon.
    pub icon_class: Prop<Option<SharedString>>,
    /// The inline style of the icon.
    #[prop(default)]
    pub icon_style: Prop<Style>,
    /// Tailwind classes of the indicator: the box holding the dot, at the
    /// row's start, or at its end when the menu puts it there.
    pub indicator_class: Prop<Option<SharedString>>,
    /// The inline style of the indicator.
    #[prop(default)]
    pub indicator_style: Prop<Style>,
    /// Tailwind classes of the label.
    pub label_class: Prop<Option<SharedString>>,
    /// The inline style of the label part.
    #[prop(default)]
    pub label_style: Prop<TextPartStyle>,
    /// Its label.
    pub children: Prop<Children>,
}

/// One choice of a [`DropdownMenuRadioGroup`], a dot before its label
/// while it is the group's value (at the row's end when the menu's
/// `indicatorPlacement` is `end`). Outside a group it is never checked.
#[component]
pub fn DropdownMenuRadioItem(
    props: DropdownMenuRadioItemProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = theme();
    let size = menu_size();
    provide_icon_size(move || size.get());
    let group = use_context::<RadioContext>();
    if group.is_none() {
        #[cfg(debug_assertions)]
        log::warn!(
            "a `DropdownMenuRadioItem` is outside a `DropdownMenuRadioGroup`: it is never checked"
        );
    }
    let checked =
        move || group.is_some_and(|g| g.value.with(|v| v.as_ref() == Some(&props.value.get())));
    let el = base_item()
        .role(Some(AccessibilityRole::MenuItemRadio))
        .checked(move || Some(checked()))
        .disabled(props.disabled)
        .close_on_select(props.close_on_select)
        .accessibility_label(props.accessibility_label)
        .accessibility_description(props.accessibility_description)
        .on_select(move || {
            if let Some(g) = group
                && !checked()
            {
                g.cx.emit(DropdownMenuRadioGroupEvent::Change(
                    props.value.get_untracked(),
                ));
            }
        });
    let dot = move || t.length(icon_size_token(size.get())) / 2.0;
    let mark = move || {
        indicator_box(
            t,
            size,
            props.indicator_class,
            props.indicator_style,
            move || {
                checked().then(|| {
                    svg(|| ImageSrc::svg_markup(DOT))
                        .w(dot)
                        .h(dot)
                        .into_element()
                })
            },
        )
    };
    checkable(
        el,
        t,
        size,
        mark,
        (props.icon, props.icon_class, props.icon_style),
        (props.children, props.label_class, props.label_style),
    )
}

/// The props of [`DropdownMenuLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuLabelProps {
    /// It starts where an icon's or a check's label would.
    #[prop(default)]
    pub inset: Prop<bool>,
    /// Its text.
    pub children: Prop<Children>,
}

/// A heading over a group of items: plain text, not an item (the keys and
/// typeahead pass it over).
#[component]
pub fn DropdownMenuLabel(props: DropdownMenuLabelProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let size = menu_size();
    let el = if is_terminal() {
        view().flex_row()
    } else {
        item_row(view(), t, move || size.get())
            .text_color(move || t.color(POPOVER_FOREGROUND))
            .font_weight(medium(t))
    };
    el.child(dynamic(move || props.inset.get().then(|| blank(t, size))))
        .children_each(props.children, |child, _| {
            text("").flex_1().min_w(px(0.0)).truncate().child(child)
        })
}

/// The props of [`DropdownMenuSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuSeparatorProps {}

/// A line between groups of items.
#[component]
pub fn DropdownMenuSeparator(
    _props: DropdownMenuSeparatorProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = theme();
    let el = base_separator();
    if is_terminal() { el } else { separator(el, t) }
}

/// The props of [`DropdownMenuShortcut`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuShortcutProps {
    /// The shortcut: its text (`keymap.label("mod+s")`), or `Kbd`s.
    pub children: Prop<Children>,
}

/// The shortcut at the end of an item, muted and spaced out; screen
/// readers read it with the item.
#[component]
pub fn DropdownMenuShortcut(
    props: DropdownMenuShortcutProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = theme();
    // A text, so the row's label reads on into it (a view inside a text
    // would be an attachment there).
    shortcut(text(""), t).child(props.children)
}

/// The props of [`DropdownMenuGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuGroupProps {
    /// Its items.
    pub children: Prop<Children>,
}

/// A plain column around items, for structure: no look, no role.
#[component]
pub fn DropdownMenuGroup(props: DropdownMenuGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view().flex_col().child(props.children)
}

/// The props of [`DropdownMenuSub`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuSubProps {
    /// The item that opens it: a `DropdownMenuSubTrigger`.
    pub trigger: Prop<Option<Slot>>,
    /// Open (controlled), as the app has it; left out, it keeps its own
    /// state.
    pub open: Prop<Option<bool>>,
    /// It does not open; its trigger is dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// In a sheet: the text of the row that goes back up ("Back" by
    /// default, translated with the library's words).
    pub back_label: Prop<Option<SharedString>>,
    /// Tailwind classes of the box around its items inside its popup: its
    /// width (`w-56`), which the popup takes. Not used in a sheet.
    pub content_class: Prop<Option<SharedString>>,
    /// The inline style of that box (`{ width: 224 }`). Not used in a
    /// sheet.
    #[prop(default)]
    pub content_style: Prop<Style>,
    /// Its items, made as it opens.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// The events of a [`DropdownMenuSub`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuSubEvent {
    /// The user asks to open or close it, with why.
    #[args(open, reason)]
    OpenChange(bool, OpenChangeReason),
}

/// A menu inside a [`DropdownMenu`]: beside its trigger item in a popup,
/// in place of the items in a sheet (a back row first).
#[component]
pub fn DropdownMenuSub(
    props: DropdownMenuSubProps,
    cx: Scope<DropdownMenuSubEvent>,
) -> impl IntoElement {
    let t = theme();
    let size = menu_size();
    let back_label = props.back_label;
    let side = move || t.length(icon_size_token(size.get()));
    let back = item_row(view(), t, move || size.get())
        .text_color(move || t.color(POPOVER_FOREGROUND))
        .active(move |s| highlight(s, t, || false))
        .child(row_icon_color(
            icon_view(t, || IconName::ChevronLeft, side),
            t,
            || false,
        ))
        .child(
            text(move || {
                back_label
                    .get()
                    .unwrap_or_else(|| labels::text(Label::Back))
            })
            .flex_1()
            .truncate(),
        );
    // Its trigger item is lit while the focus is on it or inside the
    // submenu, and while the submenu is open, never while disabled.
    // `nsh/base` gives the focus and the expanded state to the slot around
    // the item, which the item's own `focus:` and `expanded:` looks do not
    // see, and the item is the app's slot content, which no context of
    // this component reaches. So the slot shows the item hovered while lit
    // (a projected state, which goes to the app's element in the slot), and
    // the item lights while hovered. A layer over the item takes the
    // pointer, as a data table's over its rows: a real hover never reaches
    // the item (a disabled one would light), and the pointer's presses and
    // moves reach the view `nsh/base` opens the submenu from (an item's
    // press would stop at the item). That view also says whether it is
    // disabled; the item is dimmed.
    let own_open = signal(false);
    let within = signal(false);
    let root = element_ref();
    root.on_focus_in(move || within.set(true));
    root.on_focus_out(move || within.set(false));
    let (open, disabled) = (props.open, props.disabled);
    let lit = computed(move || {
        !disabled.get() && (within.get() || open.get().unwrap_or_else(|| own_open.get()))
    });
    let item = props.trigger.place(move |slot| {
        slot.pointer_events(PointerEvents::None)
            .project_hovered(lit)
            .disabled(disabled)
    });
    let trigger = if is_terminal() {
        item
    } else {
        view()
            .relative()
            .disabled(disabled)
            .child(item)
            .child(
                view()
                    .absolute()
                    .top(px(0.0))
                    .right(px(0.0))
                    .bottom(px(0.0))
                    .left(px(0.0))
                    .accessibility_elements_hidden(true),
            )
            .into_element()
    };
    base_submenu()
        .element_ref(&root)
        .open(props.open)
        .disabled(props.disabled)
        .offset(move || t.length(MENU_SUB_OFFSET))
        .trigger(trigger)
        .back(back)
        .on_open_change(move |e: &BaseSubmenuEvent| {
            let BaseSubmenuEvent::OpenChange(open, reason) = e;
            if props.open.get_untracked().is_none() {
                own_open.set(*open);
            }
            cx.emit(DropdownMenuSubEvent::OpenChange(*open, *reason));
        })
        .child(sub_content(
            props.content_class,
            props.content_style,
            props.children,
        ))
}

/// A submenu's items in a column that takes the app's `contentClass` /
/// `contentStyle` while the submenu is a popup: `nsh/base` gives a
/// submenu's popup its menu's class and style, so what a submenu alone
/// has (its width) goes on the box inside, which the popup is as wide as.
/// In a sheet the items span it as the menu's do.
fn sub_content(
    class: Prop<Option<SharedString>>,
    style: Prop<Style>,
    children: Prop<Children>,
) -> View {
    view()
        .flex_col()
        .app_class(move || if menu_as_sheet() { None } else { class.get() })
        .inline_style(move || {
            if menu_as_sheet() {
                Style::default()
            } else {
                style.get()
            }
        })
        .child(children)
}

/// A part of a submenu's trigger item on `el` in the highlight's text
/// color while the item is hovered: the submenu shows it hovered while it
/// is lit (the focus on it or in the submenu, or the submenu open).
fn lit_by_sub<E: Styled>(el: E, t: Theme) -> E {
    el.group_hover_named(ROW_GROUP, move |s| {
        s.text_color(move || t.color(MENU_ITEM_FOCUS_FOREGROUND))
    })
}

/// The props of [`DropdownMenuSubTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuSubTriggerProps {
    /// An icon before the label.
    pub icon: Prop<Option<IconName>>,
    /// The label starts where an icon's or a check's label would.
    #[prop(default)]
    pub inset: Prop<bool>,
    /// What screen readers say and typeahead matches, when the text is not
    /// enough.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Tailwind classes of the label.
    pub label_class: Prop<Option<SharedString>>,
    /// The inline style of the label part.
    #[prop(default)]
    pub label_style: Prop<TextPartStyle>,
    /// Tailwind classes of the icon.
    pub icon_class: Prop<Option<SharedString>>,
    /// The inline style of the icon.
    #[prop(default)]
    pub icon_style: Prop<Style>,
    /// Its label.
    pub children: Prop<Children>,
}

/// The item that opens a [`DropdownMenuSub`] (its `trigger`), a chevron at
/// its end; highlighted while its submenu is open.
#[component]
pub fn DropdownMenuSubTrigger(
    props: DropdownMenuSubTriggerProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = theme();
    let size = menu_size();
    provide_icon_size(move || size.get());
    let side = move || t.length(icon_size_token(size.get()));
    // Lit while hovered: its `DropdownMenuSub` shows it hovered while the
    // focus is on it or in the submenu, and while the submenu is open (a
    // layer the submenu lays over it takes the pointer, so a real hover
    // never does).
    let el = base_item()
        .close_on_select(false)
        .accessibility_label(props.accessibility_label);
    let el = row(el, t, size, || false)
        .hover(move |s| highlight(s, t, || false))
        .child(leading(
            t,
            size,
            props.icon,
            props.inset,
            props.icon_class,
            props.icon_style,
            || false,
            true,
        ));
    let el = labels_of(el, props.children, props.label_class, props.label_style);
    if is_terminal() {
        return el;
    }
    // At the end: the label before it takes the room left.
    el.child(end_lane(
        lit_by_sub(
            row_icon_color(icon_view(t, || IconName::ChevronRight, side), t, || false),
            t,
        ),
        t,
    ))
}
