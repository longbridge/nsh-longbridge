//! `ScrollArea`: a region that scrolls its content vertically,
//! horizontally or both, over a core scroll view, with `nsh/base`'s
//! `Scrollbar` over each edge that scrolls (the thumb following the
//! content, the drag, the press on the track, when it shows and how it
//! fades). The library adds the look (thin, rounded bars from tokens),
//! their placement, and where they replace the platform's indicator: on
//! the desktops; touch screens and terminals keep their own. API:
//! `docs/components/scroll-area.md`.

pub use nsh_base::ScrollbarMode;
use nsh_base::{ScrollbarMotion, ScrollbarTarget, scrollbar, terminal::is_terminal};
use nsh_core::{
    element::{ElementRef, Style},
    geometry::Axis,
    prelude::*,
};

use crate::{
    foundation::class::Classes,
    theme::{
        TRANSPARENT, Theme,
        seeds::{DURATION, SPACING},
        semantic::{DURATION_SLOW, MUTED_FOREGROUND},
        theme,
    },
    tokens,
};

tokens! {
    /// The bar's track fill (none: the thumb alone shows).
    SCROLL_AREA_SCROLLBAR: Color = "scroll-area-scrollbar" => |_| TRANSPARENT,
    /// The bar's thickness across its axis, its padding included.
    SCROLL_AREA_SCROLLBAR_WIDTH: Length = "scroll-area-scrollbar-width" => |t| t.length(SPACING) * 2.5,
    /// The room between the bar's edges and its thumb.
    SCROLL_AREA_SCROLLBAR_PADDING: Length = "scroll-area-scrollbar-padding" => |t| t.length(SPACING) * 0.5,
    /// The thumb's fill.
    SCROLL_AREA_THUMB: Color = "scroll-area-thumb" => |t| t.color(MUTED_FOREGROUND).opacity(0.4),
    /// The thumb's fill under the pointer and while it is dragged.
    SCROLL_AREA_THUMB_HOVER: Color = "scroll-area-thumb-hover" => |t| t.color(MUTED_FOREGROUND).opacity(0.6),
    /// The thumb's corner radius: half its thickness, a round thumb.
    SCROLL_AREA_THUMB_RADIUS: Length = "scroll-area-thumb-radius" => |t| (t.length(SCROLL_AREA_SCROLLBAR_WIDTH) - t.length(SCROLL_AREA_SCROLLBAR_PADDING) * 2.0) * 0.5,
}

/// Which ways a [`ScrollArea`] scrolls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ScrollAreaOrientation {
    /// Up and down, with a bar over the end edge.
    #[default]
    Vertical,
    /// Sideways, with a bar over the bottom edge.
    Horizontal,
    /// Both ways, with both bars, each stopping before the corner.
    Both,
}

impl ScrollAreaOrientation {
    fn vertical(self) -> bool {
        self != Self::Horizontal
    }

    fn horizontal(self) -> bool {
        self != Self::Vertical
    }
}

/// The props of [`ScrollArea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrollAreaProps {
    /// Which ways the content scrolls (default `"vertical"`), each with its
    /// bar. Read when the area is made.
    #[prop(default)]
    pub orientation: Prop<ScrollAreaOrientation>,
    /// When the bars show (default `"hover"`): while the content scrolls
    /// (`"scrolling"`), also while the pointer is on a bar (`"hover"`), or
    /// always (`"always"`); never while the content fits. The desktops
    /// only: touch screens keep the platform's indicator.
    #[prop(default = ScrollbarMode::Hover)]
    pub mode: Prop<ScrollbarMode>,
    /// Tailwind classes of each bar, its track (its width: `w-4`; its
    /// fill), after its look.
    pub scrollbar_class: Prop<Option<SharedString>>,
    /// The inline style of each bar, its track.
    #[prop(default)]
    pub scrollbar_style: Prop<Style>,
    /// Tailwind classes of each bar's thumb (its fill: `bg-primary/40`),
    /// after its look.
    pub thumb_class: Prop<Option<SharedString>>,
    /// The inline style of each bar's thumb.
    #[prop(default)]
    pub thumb_style: Prop<Style>,
    /// The content that scrolls.
    pub children: Prop<Children>,
}

/// A region that scrolls its content: sized by its `class` (`h-72 w-48
/// rounded-md border`), clipping the content to its corners. On the
/// desktops, thin rounded bars in the theme's look over the edges that
/// scroll, shown while it scrolls and under the pointer, replace the
/// platform's indicator; touch screens and terminals keep their own.
#[component]
pub fn ScrollArea(props: ScrollAreaProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let orientation = props.orientation.get_untracked();
    // The library's bars only where a bar is a target and NSH draws the
    // indicator itself (the desktops, the web on one); touch screens keep
    // the system's indicator, a terminal its own bars.
    let drawn = is_desktop() && !is_terminal();
    let vertical = element_ref();
    let horizontal = element_ref();
    let content = match orientation {
        ScrollAreaOrientation::Vertical => grow(scroll())
            .element_ref(&vertical)
            .scrollbar(!drawn)
            .child(props.children)
            .into_element(),
        ScrollAreaOrientation::Horizontal => grow(scroll().horizontal())
            .element_ref(&horizontal)
            .scrollbar(!drawn)
            .child(props.children)
            .into_element(),
        // A horizontal scroll view as wide as the vertical one's viewport,
        // as `nsh/base`'s `DataTable` nests them: the bars are placed by the
        // area, so the horizontal one stays at its bottom edge.
        ScrollAreaOrientation::Both => grow(scroll())
            .element_ref(&vertical)
            .scrollbar(!drawn)
            .child(
                scroll()
                    .horizontal()
                    .element_ref(&horizontal)
                    .scrollbar(!drawn)
                    .child(props.children),
            )
            .into_element(),
    };
    view()
        .relative()
        .flex_col()
        .overflow_hidden()
        .child(content)
        .when(drawn && orientation.vertical(), |v| {
            v.child(bar(t, &props, Axis::Vertical, vertical, orientation))
        })
        .when(drawn && orientation.horizontal(), |v| {
            v.child(bar(t, &props, Axis::Horizontal, horizontal, orientation))
        })
}

/// A scroll view that grows and shrinks with the area: the root's class
/// sizes it (`h-72`, `max-h-72`), and a root without a height is as tall
/// as the content.
fn grow(s: Scroll) -> Scroll {
    s.flex_auto().min_h(px(0.0)).min_w(px(0.0))
}

/// The bar of `axis` over the area's edge, following `target`.
fn bar(
    t: Theme,
    props: &ScrollAreaProps,
    axis: Axis,
    target: ElementRef,
    orientation: ScrollAreaOrientation,
) -> impl IntoElement {
    let both = orientation == ScrollAreaOrientation::Both;
    let app_bar = props.scrollbar_class;
    let app_thumb = props.thumb_class;
    let mut bar = scrollbar()
        .scroll(ScrollbarTarget::Ref(target))
        .axis(axis)
        .mode(props.mode)
        .motion(move || motion(t))
        .thumb_class(move || Some(thumb_class(t, axis).then(app_thumb.get())))
        .app_class(move || Some(bar_class(t, axis, both).then(app_bar.get())))
        .inline_style(props.scrollbar_style);
    bar.__element().__props_mut().thumb_style = props.thumb_style;
    // Over the whole area, the pointer going through to the content but
    // where the bar takes it (as `nsh/base`'s built-in bars are placed).
    // The scroll view is what assistive technologies scroll: the bar
    // repeats it for the pointer, out of their sight.
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::BoxNone)
        .accessible(false)
        .accessibility_elements_hidden(true)
        .child(bar)
}

/// The bar's placement over the area's edge (the end side for a vertical
/// one), its thickness, the padding around its thumb and its fill; with
/// both bars, each stops before the corner.
fn bar_class(t: Theme, axis: Axis, both: bool) -> Classes {
    let width = t.length(SCROLL_AREA_SCROLLBAR_WIDTH);
    let c = Classes::new().push("absolute");
    let c = match axis {
        Axis::Vertical => c.push("top-0 end-0").length("", "w", width).length(
            "",
            "bottom",
            if both { width } else { px(0.0) },
        ),
        Axis::Horizontal => c.push("start-0 bottom-0").length("", "h", width).length(
            "",
            "end",
            if both { width } else { px(0.0) },
        ),
    };
    c.length("", "p", t.length(SCROLL_AREA_SCROLLBAR_PADDING))
        .color("", "bg", t.color(SCROLL_AREA_SCROLLBAR))
}

/// The thumb: across the track's content box, round, its fill darker under
/// the pointer and while dragged, the color transitioning.
fn thumb_class(t: Theme, axis: Axis) -> Classes {
    let hover = t.color(SCROLL_AREA_THUMB_HOVER);
    Classes::new()
        .push(match axis {
            Axis::Vertical => "w-full",
            Axis::Horizontal => "h-full",
        })
        .length("", "rounded", t.length(SCROLL_AREA_THUMB_RADIUS))
        .color("", "bg", t.color(SCROLL_AREA_THUMB))
        .color("hover", "bg", hover)
        .color("active", "bg", hover)
        .push("transition-colors")
        .number("", "duration", t.number(DURATION))
}

/// The bars' fades: in over `duration`, out over `duration-slow`
/// (`nsh/base` drops them with reduced motion and in the `always` mode).
fn motion(t: Theme) -> ScrollbarMotion {
    let mut m = ScrollbarMotion::default();
    m.enter = f64::from(t.number(DURATION));
    m.exit = f64::from(t.number(DURATION_SLOW));
    m
}
