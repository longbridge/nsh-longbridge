//! `ResizablePanelGroup` and `ResizablePanel`: panels side by side (or
//! stacked) that the user resizes by dragging the line between them, on
//! `nsh/base`'s resizable panels (the layout, the handles on every
//! boundary, the drag followed in the core, what screen readers adjust).
//! The library adds the look: the line, its color while held, and the grip
//! (`withHandle`). API: `docs/components/resizable.md`.

use nsh_base::{
    ResizeHandleContext, resizable_panel as base_panel, resizable_panel_group as base_group,
};
use nsh_core::{
    element::{ImageSrc, Style},
    geometry::{Axis, radians},
    prelude::*,
};

use crate::{
    foundation::class::Classes,
    theme::{
        Theme,
        seeds::SPACING,
        semantic::{BORDER, BORDER_WIDTH, FOREGROUND, OPACITY_DISABLED, RADIUS_XS, RING},
        theme,
    },
    tokens,
};

tokens! {
    /// The line on each boundary between two panels.
    RESIZABLE_HANDLE: Color = "resizable-handle" => |t| t.color(BORDER),
    /// The line while it is pressed or dragged.
    RESIZABLE_HANDLE_ACTIVE: Color = "resizable-handle-active" => |t| t.color(RING),
    /// The line's thickness, across the boundary.
    RESIZABLE_HANDLE_THICKNESS: Length = "resizable-handle-thickness" => |t| t.length(BORDER_WIDTH),
    /// The grip's fill (`withHandle`).
    RESIZABLE_HANDLE_THUMB: Color = "resizable-handle-thumb" => |t| t.color(BORDER),
    /// The grip's dots.
    RESIZABLE_HANDLE_THUMB_FOREGROUND: Color = "resizable-handle-thumb-foreground" => |t| t.color(FOREGROUND),
    /// The grip's width, across the line (its height on a stacked group).
    RESIZABLE_HANDLE_THUMB_WIDTH: Length = "resizable-handle-thumb-width" => |t| t.length(SPACING) * 3.0,
    /// The grip's height, along the line.
    RESIZABLE_HANDLE_THUMB_HEIGHT: Length = "resizable-handle-thumb-height" => |t| t.length(SPACING) * 4.0,
    /// The grip's corner radius.
    RESIZABLE_HANDLE_THUMB_RADIUS: Length = "resizable-handle-thumb-radius" => |t| t.length(RADIUS_XS),
    /// The size of the grip's dots, as an icon.
    RESIZABLE_HANDLE_THUMB_ICON_SIZE: Length = "resizable-handle-thumb-icon-size" => |t| t.length(SPACING) * 2.5,
}

/// Lucide's `grip-vertical`: the grip's six dots.
const GRIP: &str = include_str!("../foundation/icons/grip-vertical.svg");

/// The props of [`ResizablePanelGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ResizablePanelGroupProps {
    /// The axis the panels are laid out and resized along: `"horizontal"`
    /// (the default) side by side, dragged left and right; `"vertical"`
    /// stacked, dragged up and down.
    #[prop(default = Axis::Horizontal)]
    pub axis: Prop<Axis>,
    /// No drags: the handles stay where they are (a locked layout); the
    /// default cursor, the grip dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// A grip on each handle's line, showing that it can be dragged.
    #[prop(default)]
    pub with_handle: Prop<bool>,
    /// What screen readers say for each handle: what it resizes ("Sidebar
    /// width").
    pub handle_accessibility_label: Prop<Option<SharedString>>,
    /// Tailwind classes of each handle's line (its thickness: `w-[3px]`,
    /// its color), after its look. `group-hover:` and `group-active:`
    /// restyle it while the pointer is over the handle and while it is
    /// pressed or dragged.
    pub handle_class: Prop<Option<SharedString>>,
    /// The inline style of each handle's line, merged last.
    #[prop(default)]
    pub handle_style: Prop<Style>,
    /// Tailwind classes of each grip (`withHandle`), after its look; it is
    /// drawn upright and turned a quarter on a vertical group, so one class
    /// fits both.
    pub handle_thumb_class: Prop<Option<SharedString>>,
    /// The inline style of each grip, merged last.
    #[prop(default)]
    pub handle_thumb_style: Prop<Style>,
    /// The panels: `ResizablePanel`s, its direct children.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// The events of a [`ResizablePanelGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ResizablePanelGroupEvent {
    /// A drag of a handle (or a screen reader's step) ended and moved it:
    /// every panel's size along the axis, in the order they are laid out
    /// (left to right, top to bottom).
    #[args(sizes)]
    Resize(Vec<Points>),
}

/// Panels in a row (or a column) that the user resizes by dragging the
/// line between two of them: a handle on every boundary, a thin line in
/// the `border` color that marks the boundary held while it is dragged, a
/// grip on it with `withHandle`. Fills its parent; its panels are
/// `ResizablePanel`s. Groups nest: a vertical group in a panel of a
/// horizontal one.
#[component]
pub fn ResizablePanelGroup(
    props: ResizablePanelGroupProps,
    cx: Scope<ResizablePanelGroupEvent>,
) -> impl IntoElement {
    let t = theme();
    let axis = props.axis;
    let disabled = props.disabled;
    let with_handle = props.with_handle;
    let thumb_class = props.handle_thumb_class;
    let thumb_style = props.handle_thumb_style;
    let mut root = base_group()
        .axis(axis)
        .disabled(disabled)
        .handle_accessibility_label(props.handle_accessibility_label)
        .handle_class(move || Some(line_class(t, axis.get()).then(props.handle_class.get())))
        .on_resize(move |sizes: &Vec<Points>| {
            cx.emit(ResizablePanelGroupEvent::Resize(sizes.clone()))
        })
        .child(props.children);
    let parts = root.__element().__props_mut();
    parts.handle_style = props.handle_style;
    parts.render_handle = Prop::from(Some(Renderer::new(
        move |handle: &ResizeHandleContext| -> AnyElement {
            let axis = handle.axis;
            when(
                move || with_handle.get(),
                move || grip(t, axis, disabled, thumb_class, thumb_style),
            )
            .into_element()
        },
    )));
    root
}

/// The line's classes: its thickness across the boundary on `axis` (it
/// spans the boundary along it), its fill, and its fill while the handle
/// is pressed or dragged (`nsh/base`'s band is the group).
fn line_class(t: Theme, axis: Axis) -> Classes {
    // The line puts what it holds (the renderer's box, with the grip) in
    // its middle along it, the box stretched across it: a column on a
    // horizontal group's vertical line, a row on a vertical one's.
    let (across, flow) = match axis {
        Axis::Horizontal => ("w", "justify-center"),
        Axis::Vertical => ("h", "flex-row justify-center"),
    };
    Classes::new()
        .push(flow)
        .length("", across, t.length(RESIZABLE_HANDLE_THICKNESS))
        .color("", "bg", t.color(RESIZABLE_HANDLE))
        .color("group-active", "bg", t.color(RESIZABLE_HANDLE_ACTIVE))
}

/// The grip, centered on the line. Its anchor spans the line across (the
/// renderer's box is in the line's middle along it, stretched across it:
/// `line_class`), moved by half its own size across it, a point on the
/// line's middle whatever its thickness (the app's `handleClass` may change
/// it), by a transform, which layout does not round (so a 1-point line's
/// middle is not rounded off); the grip is moved back by half its own size
/// around it, and turned a quarter on a vertical group. It takes no
/// touches: the handle's band does.
fn grip(
    t: Theme,
    axis: Axis,
    disabled: Prop<bool>,
    class: Prop<Option<SharedString>>,
    style: Prop<Style>,
) -> View {
    let icon = move || t.length(RESIZABLE_HANDLE_THUMB_ICON_SIZE);
    view()
        .absolute()
        .left(px(0.0))
        .top(px(0.0))
        .pointer_events(PointerEvents::None)
        .accessible(false)
        .accessibility_elements_hidden(true)
        .map(|v| match axis {
            Axis::Horizontal => v.w(relative(1.0)).h(px(0.0)).translate_x(relative(0.5)),
            Axis::Vertical => v.h(relative(1.0)).w(px(0.0)).translate_y(relative(0.5)),
        })
        .child(
            view()
                .absolute()
                .left(px(0.0))
                .top(px(0.0))
                .translate_x(relative(-0.5))
                .translate_y(relative(-0.5))
                .map(|v| match axis {
                    Axis::Horizontal => v,
                    Axis::Vertical => v.rotate(radians(std::f32::consts::FRAC_PI_2)),
                })
                .child(
                    view()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .app_class(move || Some(thumb_class(t, disabled.get()).then(class.get())))
                        .inline_style(style)
                        .child(
                            svg(ImageSrc::svg_markup(GRIP))
                                .w(icon)
                                .h(icon)
                                .flex_shrink_0(),
                        ),
                ),
        )
}

/// The grip's classes: its size, corners, fill and the dots' color,
/// dimmed while the group is disabled.
fn thumb_class(t: Theme, disabled: bool) -> Classes {
    let c = Classes::new()
        .length("", "w", t.length(RESIZABLE_HANDLE_THUMB_WIDTH))
        .length("", "h", t.length(RESIZABLE_HANDLE_THUMB_HEIGHT))
        .length("", "rounded", t.length(RESIZABLE_HANDLE_THUMB_RADIUS))
        .color("", "bg", t.color(RESIZABLE_HANDLE_THUMB))
        .color("", "text", t.color(RESIZABLE_HANDLE_THUMB_FOREGROUND));
    if disabled {
        c.number("", "opacity", t.number(OPACITY_DISABLED))
    } else {
        c
    }
}

/// The props of [`ResizablePanel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ResizablePanelProps {
    /// The size it wants along the group's axis, in points, within its
    /// range: it shrinks while the group is too small and comes back to it
    /// when there is room. Left out, it shares what the panels with a size
    /// leave. A drag gives it the size the user chose until the app passes
    /// a new value; pass back what `onResize` reports to keep it when the
    /// group is made again.
    pub preferred_size: Prop<Option<Points>>,
    /// The smallest it gets (default 100). In a group too short for its
    /// panels' minimums together, they share it in proportion to them.
    #[prop(default = nsh_base::PANEL_MIN_SIZE)]
    pub min_size: Prop<Points>,
    /// The largest it gets (default: no limit).
    pub max_size: Prop<Option<Points>>,
    /// It keeps its size when the group grows or shrinks (a sidebar, an
    /// inspector); the other panels share the difference, and its own
    /// handle still resizes it. It takes a `preferredSize`, and one panel
    /// of the group should not be fixed.
    #[prop(default)]
    pub fixed: Prop<bool>,
    /// The content; a nested `ResizablePanelGroup` fills it.
    pub children: Prop<Children>,
}

/// The events of a [`ResizablePanel`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ResizablePanelEvent {
    /// A drag of one of the group's handles ended and changed its size:
    /// the new one, to pass back as `preferredSize`.
    #[args(size)]
    Resize(Points),
}

/// A panel of a [`ResizablePanelGroup`], one of its direct children: the
/// group sizes it along its axis from its `preferredSize`, within
/// `minSize` and `maxSize`, and stretches it across. Its look and content
/// are the app's (`class`, `style`, children).
#[component]
pub fn ResizablePanel(
    props: ResizablePanelProps,
    cx: Scope<ResizablePanelEvent>,
) -> impl IntoElement {
    base_panel()
        .size(props.preferred_size)
        .min_size(props.min_size)
        .max_size(props.max_size)
        .fixed(props.fixed)
        .on_resize(move |size: &Points| cx.emit(ResizablePanelEvent::Resize(*size)))
        .child(props.children)
}
