//! `Breadcrumb` and its parts: where the current page sits in the app's
//! hierarchy, a navigation landmark around a wrapping row of links to its
//! ancestors, separators, an ellipsis for levels left out, and the current
//! page. The links and the page are `nsh/base`'s `Link` (presses, keys,
//! focus, the link role, the current page for screen readers); the library
//! adds the look. API: `docs/components/breadcrumb.md`.

use std::{cell::Cell, rc::Rc};

use nsh_base::link as base_link;
use nsh_core::{element::layout_rtl, prelude::*};

use crate::{
    foundation::{
        class::Classes,
        icon::{IconName, icon_view, provide_icon_size, provide_text_color},
        labels::{self, Label},
        motion,
        press::{PressEvent, Reports},
        size::{Size, hit_slop, pointer},
        typography::line_height,
    },
    theme::{
        Theme,
        seeds::SPACING,
        semantic::{
            BORDER_WIDTH, FOREGROUND, ICON_SIZE_MD, ICON_SIZE_SM, MUTED_FOREGROUND, RADIUS_SM,
            RING, RING_OPACITY, RING_WIDTH, TEXT_SM,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// The trail's text: the links at rest, the separators, the ellipsis.
    BREADCRUMB_FOREGROUND: Color = "breadcrumb-foreground" => |t| t.color(MUTED_FOREGROUND),
    /// A link's text under the pointer.
    BREADCRUMB_LINK_HOVER_FOREGROUND: Color = "breadcrumb-link-hover-foreground" => |t| t.color(FOREGROUND),
    /// The focus ring around a link.
    BREADCRUMB_LINK_RING: Color = "breadcrumb-link-ring" => |t| t.color(RING).opacity(t.number(RING_OPACITY)),
    /// The current page's text.
    BREADCRUMB_PAGE_FOREGROUND: Color = "breadcrumb-page-foreground" => |t| t.color(FOREGROUND),
    /// The trail's text size: Tailwind's `text-sm`.
    BREADCRUMB_FONT_SIZE: Length = "breadcrumb-font-size" => |t| t.length(TEXT_SM),
    /// The space between the items and the separators: less on a touch
    /// screen, where more of a trail fits a phone's width.
    BREADCRUMB_GAP: Length = "breadcrumb-gap" => |t| t.pointer_touch(t.length(SPACING) * 2.5, t.length(SPACING) * 1.5),
    /// The space inside an item (a link and its menu) and inside a link
    /// (an icon and its words).
    BREADCRUMB_ITEM_GAP: Length = "breadcrumb-item-gap" => |t| t.length(SPACING) * 1.5,
}

/// The height of one line of the trail.
fn line(t: Theme) -> Points {
    line_height(t.length(BREADCRUMB_FONT_SIZE))
}

/// The props of [`Breadcrumb`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbProps {
    /// What screen readers call the navigation landmark ("Breadcrumb" by
    /// default).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// A `BreadcrumbList`.
    pub children: Prop<Children>,
}

/// A breadcrumb: where the current page sits in the app's hierarchy, a
/// navigation landmark around a `BreadcrumbList` of links to its ancestors
/// ending with the page itself.
#[component]
pub fn Breadcrumb(props: BreadcrumbProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_text_color();
    provide_icon_size(|| Size::Sm);
    view()
        .role(AccessibilityRole::Navigation)
        .label(move || {
            props
                .accessibility_label
                .get()
                .unwrap_or_else(|| labels::text(Label::Breadcrumb))
        })
        .child(props.children)
}

/// The props of [`BreadcrumbList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbListProps {
    /// `BreadcrumbItem`s and `BreadcrumbSeparator`s, in order.
    pub children: Prop<Children>,
}

/// A breadcrumb's row of items and separators, in the trail's muted text;
/// it wraps when too long for its width.
#[component]
pub fn BreadcrumbList(props: BreadcrumbListProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    view()
        .app_class(move || {
            let font_size = t.length(BREADCRUMB_FONT_SIZE);
            Some(
                Classes::new()
                    .push("flex-row flex-wrap items-center")
                    .length("", "gap", t.length(BREADCRUMB_GAP))
                    .color("", "text", t.color(BREADCRUMB_FOREGROUND))
                    .length("", "text", font_size)
                    .length("", "leading", line_height(font_size))
                    .build(),
            )
        })
        .child(props.children)
}

/// The props of [`BreadcrumbItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbItemProps {
    /// A `BreadcrumbLink`, a `BreadcrumbPage` or a `BreadcrumbEllipsis`,
    /// with a menu or an icon beside it.
    pub children: Prop<Children>,
}

/// One level of a breadcrumb: a row holding its link, the current page or
/// an ellipsis, and what goes with it.
#[component]
pub fn BreadcrumbItem(props: BreadcrumbItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    view()
        .app_class(move || {
            Some(
                Classes::new()
                    .push("flex-row items-center")
                    .length("", "gap", t.length(BREADCRUMB_ITEM_GAP))
                    .build(),
            )
        })
        .child(props.children)
}

/// The props of [`BreadcrumbLink`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbLinkProps {
    /// Where it goes: a path of the app's (reported in `onOpen`, the app
    /// routing there) or a URL with a scheme (opened outside the app).
    /// Shown in a hint while the pointer rests on the link.
    pub href: Prop<Option<SharedString>>,
    /// Its words, or an icon.
    pub children: Prop<Children>,
}

/// The events of a [`BreadcrumbLink`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BreadcrumbLinkEvent {
    /// It opens its `href` (a press, a click, Return or Space): the app
    /// routes to a path of its own here. Not without `href`.
    #[args(href)]
    Open(SharedString),
    /// It was pressed, after `onOpen` (also without `href`): where, with
    /// which modifier keys, how many clicks and by which pointer (`null`
    /// from the keyboard).
    #[args(event)]
    Press(PressEvent),
}

/// A link to an ancestor level of a breadcrumb: in the trail's color,
/// turning `foreground` under the pointer, with a focus ring. On touch
/// screens presses count up to 44 points around it.
#[component]
pub fn BreadcrumbLink(
    props: BreadcrumbLinkProps,
    cx: Scope<BreadcrumbLinkEvent>,
) -> impl IntoElement {
    let t = theme();
    // The press's data, heard on the root before `nsh/base`'s link handles
    // the press, and reported after its `onOpen`, with its `Press`.
    let heard = Rc::new(Cell::new(None::<PressEvent>));
    let keep = heard.clone();
    let root = base_link()
        .href(props.href)
        .on_open(move |href: &SharedString| cx.emit(BreadcrumbLinkEvent::Open(href.clone())))
        .on_press(move || {
            let e = heard.take().unwrap_or_default();
            cx.emit(BreadcrumbLinkEvent::Press(e))
        })
        .hit_slop(move || hit_slop(t, line(t)))
        .app_class(move || Some(link_class(t)))
        .child(props.children);
    Reports::press(move |e| keep.set(Some(e))).listen(root, || false)
}

/// A link's look as classes, so the app's `class` goes over it: the hover
/// color, the focus ring (an edge inside it on a touch screen), the color
/// transition.
fn link_class(t: Theme) -> SharedString {
    let hover = t.color(BREADCRUMB_LINK_HOVER_FOREGROUND);
    let c = Classes::new()
        .push("flex-row items-center")
        .length("", "gap", t.length(BREADCRUMB_ITEM_GAP))
        .length("", "rounded", t.length(RADIUS_SM))
        .color("hover", "text", hover)
        .color("active", "text", hover);
    let c = if pointer() {
        c.length("focus-visible", "ring", t.length(RING_WIDTH))
            .color("focus-visible", "ring", t.color(BREADCRUMB_LINK_RING))
    } else {
        c.length("focus-visible", "inset-ring", t.length(BORDER_WIDTH))
            .color("focus-visible", "inset-ring", t.color(RING))
    };
    c.push("transition-all ease-in-out")
        .push(&format!("duration-[{}ms]", motion::duration(t).round()))
        .build()
}

/// The props of [`BreadcrumbPage`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbPageProps {
    /// The page's name.
    pub children: Prop<Children>,
}

/// The current page, the last level of a breadcrumb: in `foreground`, not
/// pressed or focused, announced as the current page.
#[component]
pub fn BreadcrumbPage(props: BreadcrumbPageProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    base_link()
        .current(true)
        .disabled(true)
        .app_class(move || {
            Some(
                Classes::new()
                    .push("flex-row items-center")
                    .color("", "text", t.color(BREADCRUMB_PAGE_FOREGROUND))
                    .build(),
            )
        })
        .child(props.children)
}

/// The props of [`BreadcrumbSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbSeparatorProps {
    /// What separates two items (`"/"`, another icon); a chevron when left
    /// out.
    pub children: Prop<Children>,
}

/// What separates two items of a breadcrumb: a chevron pointing along the
/// trail (`chevron-right`, `chevron-left` right to left), or its children.
/// Hidden from screen readers.
#[component]
pub fn BreadcrumbSeparator(
    props: BreadcrumbSeparatorProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = theme();
    let root = view()
        .accessible(false)
        .accessibility_elements_hidden(true)
        .app_class(Some("flex-row items-center".into()));
    if props.children.get_untracked().is_empty() {
        let name = move || {
            if layout_rtl() {
                IconName::ChevronLeft
            } else {
                IconName::ChevronRight
            }
        };
        root.child(icon_view(t, name, move || t.length(ICON_SIZE_SM)))
    } else {
        root.child(props.children)
    }
}

/// The props of [`BreadcrumbEllipsis`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbEllipsisProps {}

/// Levels of a breadcrumb left out: an ellipsis, a square as tall as a
/// line of the trail. Hidden from screen readers; inside a `Button` in a
/// `DropdownMenu`'s trigger, it opens a menu of them, the button naming
/// it.
#[component]
pub fn BreadcrumbEllipsis(
    _props: BreadcrumbEllipsisProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = theme();
    view()
        .accessible(false)
        .accessibility_elements_hidden(true)
        .app_class(move || {
            Some(
                Classes::new()
                    .push("flex-row items-center justify-center flex-shrink-0")
                    .length("", "size", line(t))
                    .build(),
            )
        })
        .child(icon_view(
            t,
            || IconName::Ellipsis,
            move || t.length(ICON_SIZE_MD),
        ))
}
