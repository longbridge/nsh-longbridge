//! `ResizablePanelGroup` and `ResizablePanel` in a headless engine: the
//! props reaching `nsh/base`'s layout, a drag reported by the group and
//! the panel, the handles' names, the line's look (thickness, fill, the
//! app's class and a scope's token over it), the grip (`handleThumb`):
//! its size, its place on the line, turned on a stacked group, dimmed and
//! not dragged while disabled; nested groups, and the same from TSX.

mod common;

use common::{bounds, css, light, start, start_styled, start_tsx, style};
use nsh_core::{
    Bounds, NodeId, TransformKind,
    geometry::{Along, Axis, point},
    prelude::*,
};
use nsh_longbridge::{
    ScopeTokens,
    components::resizable::{RESIZABLE_HANDLE, RESIZABLE_HANDLE_ACTIVE, RESIZABLE_HANDLE_THUMB},
    resizable_panel, resizable_panel_group, theme_scope,
};
use nsh_testing::{DragOptions, Headless};

/// The sizes, rounded, as the app shows them.
fn shown(sizes: &[Points]) -> String {
    sizes
        .iter()
        .map(|s| format!("{}", s.0.round()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// A panel's content, filling it, telling `length` how long it is laid
/// out along `axis`.
fn content(length: Signal<f32>, axis: Axis) -> View {
    view()
        .flex_1()
        .on_layout(move |frame: &Bounds<Points>| length.set(frame.size.along(axis).0.round()))
}

/// A sidebar of 150 (100 to 200) beside the rest in a group 400 wide,
/// with grips; what the group and the sidebar report.
#[component]
fn Columns() -> impl IntoElement {
    let (a, b) = (signal(0.0_f32), signal(0.0_f32));
    let reported = signal(String::from("none"));
    let sidebar = signal(String::from("none"));
    view()
        .child(
            view().w(px(400.0)).h(px(100.0)).child(
                resizable_panel_group()
                    .handle_thumb(true)
                    .handle_accessibility_label("Sidebar width")
                    .on_resize(move |sizes: &Vec<Points>| reported.set(shown(sizes)))
                    .child(
                        resizable_panel()
                            .preferred_size(Some(px(150.0)))
                            .min_size(px(100.0))
                            .max_size(Some(px(200.0)))
                            .on_resize(move |size: &Points| sidebar.set(shown(&[*size])))
                            .child(content(a, Axis::Horizontal)),
                    )
                    .child(resizable_panel().child(content(b, Axis::Horizontal))),
            ),
        )
        .child(text(move || format!("Widths {} {}", a.get(), b.get())))
        .child(text(move || format!("Reported {}", reported.get())))
        .child(text(move || format!("Sidebar {}", sidebar.get())))
}

/// The handle's line (the band's first child) and the grip's box in it,
/// when there is one.
fn line_and_grip(app: &Headless, handle: &str) -> (NodeId, Option<NodeId>) {
    let screen = app.screen();
    let band = screen.id(handle).unwrap();
    let nodes = screen.layout_nodes();
    let children = |of: NodeId| {
        nodes
            .iter()
            .filter(|n| n.parent == of)
            .map(|n| n.id)
            .collect::<Vec<_>>()
    };
    let line = children(band)[0];
    // The line holds `nsh/base`'s thumb (while it has a class or a style):
    // its anchor, which holds the turning box, which holds the thumb.
    let grip = children(line)
        .first()
        .and_then(|&anchor| children(anchor).first().copied())
        .and_then(|turn| children(turn).first().copied());
    (line, grip)
}

fn center(b: Bounds<Points>) -> (f32, f32) {
    (
        b.origin.x.0 + b.size.width.0 / 2.0,
        b.origin.y.0 + b.size.height.0 / 2.0,
    )
}

#[test]
fn the_panels_take_their_sizes_and_a_drag_is_reported_by_both() {
    let mut app = start::<Columns>(true);
    // The handle's line takes 1 point between the panels (`nsh/base`'s,
    // on the desktop): the rest of 400 is 249.
    app.wait_for("Widths 150 249").unwrap();
    assert!(app.shows("Reported none"));

    app.drag(
        "role:adjustable[Sidebar width]",
        point(px(30.0), px(5.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("Widths 180 219").unwrap();
    app.wait_for("Reported 180, 219").unwrap();
    app.wait_for("Sidebar 180").unwrap();

    // Past its maximum, it stops there.
    app.drag(
        "role:adjustable[Sidebar width]",
        point(px(80.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("Widths 200 199").unwrap();
    // Below its minimum, too.
    app.drag(
        "role:adjustable[Sidebar width]",
        point(px(-200.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("Widths 100 299").unwrap();
    app.wait_for("Sidebar 100").unwrap();
}

/// One `adjustable` per boundary, named by `handleAccessibilityLabel`;
/// the line and the grip are not in the accessibility tree.
#[test]
fn each_boundary_has_one_named_handle() {
    let app = start::<Columns>(true);
    let screen = app.screen();
    assert_eq!(screen.count("role:adjustable").unwrap(), 1);
    let handle = screen
        .accessibility(Some("role:adjustable[Sidebar width]"))
        .unwrap()
        .unwrap();
    assert!(handle.children.is_empty(), "{handle:?}");
}

/// The line: 1 point across the boundary, the whole boundary along it,
/// centered on it, in `resizable-handle`.
#[test]
fn the_line_spans_the_boundary() {
    let app = start::<Columns>(true);
    let (line, _) = line_and_grip(&app, "role:adjustable[Sidebar width]");
    let b = bounds(&app, &format!("view:{line}"));
    assert_eq!((b.size.width.0, b.size.height.0), (1.0, 100.0));
    assert_eq!(
        center(b).0,
        150.5,
        "on the boundary's pixel, as nsh/base centers it"
    );
    assert_eq!(
        common::fill(&app, &format!("view:{line}")),
        light(RESIZABLE_HANDLE)
    );
}

/// The transforms of node `id`'s style: what moves it after layout.
fn moves(styles: &common::Styles, id: NodeId) -> Vec<(TransformKind, f32)> {
    styles.lock().unwrap()[&id]
        .transform
        .ops()
        .iter()
        .map(|op| (op.kind, op.value))
        .collect()
}

/// Where node `id` is laid out.
fn frame(app: &Headless, id: NodeId) -> Bounds<Points> {
    app.screen()
        .layout_nodes()
        .iter()
        .find(|n| n.id == id)
        .unwrap()
        .bounds
}

/// `handleThumb`: a 12 × 16 grip on `nsh/base`'s thumb, centered on the
/// line (its anchor half way along the line, half a point into it; the
/// grip moved back by half its own size), in `resizable-handle-thumb`,
/// its six dots drawn over the fill.
#[test]
fn the_grip_sits_on_the_middle_of_the_line() {
    let (app, styles) = start_styled::<Columns>(true);
    let (line, grip) = line_and_grip(&app, "role:adjustable[Sidebar width]");
    let grip = grip.expect("a grip");
    let selector = format!("view:{grip}");
    let g = bounds(&app, &selector);
    assert_eq!((g.size.width.0, g.size.height.0), (12.0, 16.0));
    let l = bounds(&app, &format!("view:{line}"));
    let turn = common::parent_of(&app, &selector);
    let anchor = app
        .screen()
        .layout_nodes()
        .iter()
        .find(|n| n.id == turn)
        .unwrap()
        .parent;
    let a = frame(&app, anchor);
    assert_eq!((a.origin.x.0, a.origin.y.0), (l.origin.x.0, center(l).1));
    assert_eq!(moves(&styles, anchor), [(TransformKind::TranslateX, 0.5)]);
    let back = moves(&styles, turn);
    assert_eq!(
        back.len(),
        2,
        "moved back by half its size, not turned: {back:?}"
    );
    assert_eq!(
        common::fill(&app, &format!("view:{grip}")),
        light(RESIZABLE_HANDLE_THUMB)
    );
    assert_eq!(dots(&styles, grip), 6);
}

/// How many gradients node `id` draws over its fill.
fn dots(styles: &common::Styles, id: NodeId) -> usize {
    styles.lock().unwrap()[&id]
        .effects
        .as_ref()
        .map_or(0, |e| e.background_images.len())
}

/// The grip is one view for the handle's life: pressing and dragging the
/// handle restyle it, never make it again.
#[test]
fn the_grip_stays_as_the_handle_is_dragged() {
    let mut app = start::<Columns>(true);
    let (_, before) = line_and_grip(&app, "role:adjustable[Sidebar width]");
    app.drag_and_hold(
        "role:adjustable[Sidebar width]",
        point(px(20.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    let (_, held) = line_and_grip(&app, "role:adjustable[Sidebar width]");
    app.drop_held().unwrap();
    let (_, after) = line_and_grip(&app, "role:adjustable[Sidebar width]");
    assert!(before.is_some());
    assert_eq!((held, after), (before, before));
}

/// While a handle is held and dragged its line is in
/// `resizable-handle-active`, and back in `resizable-handle` once it is
/// let go.
#[test]
fn the_line_marks_the_handle_held() {
    let mut app = start::<Columns>(true);
    let (line, _) = line_and_grip(&app, "role:adjustable[Sidebar width]");
    let selector = format!("view:{line}");
    app.drag_and_hold(
        "role:adjustable[Sidebar width]",
        point(px(20.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    assert_eq!(
        common::fill(&app, &selector),
        light(RESIZABLE_HANDLE_ACTIVE)
    );
    app.drop_held().unwrap();
    assert_eq!(common::fill(&app, &selector), light(RESIZABLE_HANDLE));
}

/// Two stacked panels, without grips, then with them, the app's classes
/// on the line and the grip; a group in a scope; a disabled one.
#[component]
fn Looks() -> impl IntoElement {
    let grips = signal(false);
    view()
        .w(px(400.0))
        .gap(px(10.0))
        .child(
            view().h(px(200.0)).child(
                resizable_panel_group()
                    .axis(Axis::Vertical)
                    .handle_thumb(grips)
                    .handle_accessibility_label("Stacked")
                    .handle_class(Some("h-[3px] bg-[#16a34a]".into()))
                    .handle_thumb_class(move || grips.get().then(|| "bg-[#2563eb]".into()))
                    .child(resizable_panel())
                    .child(resizable_panel()),
            ),
        )
        .child(
            view().h(px(100.0)).child(
                resizable_panel_group()
                    .handle_accessibility_label("Own thumb")
                    .handle_thumb_class(Some("w-[3px] h-5 rounded-full bg-[#2563eb]".into()))
                    .child(resizable_panel())
                    .child(resizable_panel()),
            ),
        )
        .child(
            view().h(px(100.0)).child(
                theme_scope()
                    .tokens(ScopeTokens::new().set("resizable-handle", "#dc2626"))
                    .child(
                        resizable_panel_group()
                            .handle_accessibility_label("Scoped")
                            .child(resizable_panel())
                            .child(resizable_panel()),
                    ),
            ),
        )
        .child(
            view().h(px(100.0)).child(
                resizable_panel_group()
                    .disabled(true)
                    .handle_thumb(true)
                    .handle_accessibility_label("Locked")
                    .child(resizable_panel().preferred_size(Some(px(150.0))))
                    .child(resizable_panel()),
            ),
        )
        .child(
            view()
                .test_id("grips")
                .h(px(20.0))
                .on_press(move || grips.set(!grips.get_untracked())),
        )
}

/// Stacked: the line is across the group's width, the app's class over
/// its thickness and fill; the grip comes with `handleThumb`, laid out
/// upright and turned a quarter, the app's `handleThumbClass` over its
/// fill, on the line's top point as `nsh/base` centers a thumb.
#[test]
fn a_stacked_groups_line_and_grip_follow_the_apps_classes() {
    let (mut app, styles) = start_styled::<Looks>(true);
    let (line, grip) = line_and_grip(&app, "role:adjustable[Stacked]");
    assert!(grip.is_none(), "no grip without handleThumb");
    let l = bounds(&app, &format!("view:{line}"));
    assert_eq!((l.size.width.0, l.size.height.0), (400.0, 3.0));
    assert_eq!(common::fill(&app, &format!("view:{line}")), css("#16a34a"));

    app.press("id:grips").unwrap();
    let (line, grip) = line_and_grip(&app, "role:adjustable[Stacked]");
    let grip = grip.expect("a grip with handleThumb");
    let selector = format!("view:{grip}");
    assert_eq!(common::fill(&app, &selector), css("#2563eb"));
    // Laid out upright, turned by a transform.
    let g = bounds(&app, &selector);
    assert_eq!((g.size.width.0, g.size.height.0), (12.0, 16.0));
    let turn = common::parent_of(&app, &selector);
    let turned = style(&app, &styles, &format!("view:{turn}"));
    assert!(
        turned
            .transform
            .ops()
            .iter()
            .any(|t| matches!(t.kind, TransformKind::Rotate)),
        "{:?}",
        turned.transform
    );
    // Its anchor half way along the line, half a point into it (where
    // `nsh/base` centers a thumb, on a 1-point line's middle).
    let anchor = common::parent_of(&app, &format!("view:{turn}"));
    let a = frame(&app, anchor);
    let l = bounds(&app, &format!("view:{line}"));
    assert_eq!((a.origin.x.0, a.origin.y.0), (center(l).0, l.origin.y.0));
    assert_eq!(moves(&styles, anchor), [(TransformKind::TranslateY, 0.5)]);
}

/// `handleThumbClass` means what it means in `nsh/base`: given alone, a
/// thumb of the app's shows (no library look on it).
#[test]
fn the_apps_thumb_class_alone_shows_a_thumb() {
    let (app, styles) = start_styled::<Looks>(true);
    let (_, grip) = line_and_grip(&app, "role:adjustable[Own thumb]");
    let grip = grip.expect("the app's thumb");
    let g = bounds(&app, &format!("view:{grip}"));
    assert_eq!((g.size.width.0, g.size.height.0), (3.0, 20.0));
    assert_eq!(common::fill(&app, &format!("view:{grip}")), css("#2563eb"));
    assert_eq!(dots(&styles, grip), 0, "no library dots");
}

/// A scope's `resizable-handle` reaches the line.
#[test]
fn a_scope_reaches_the_line() {
    let app = start::<Looks>(true);
    let (line, _) = line_and_grip(&app, "role:adjustable[Scoped]");
    assert_eq!(common::fill(&app, &format!("view:{line}")), css("#dc2626"));
}

/// Disabled: a drag moves nothing and the grip is dimmed.
#[test]
fn a_disabled_group_keeps_its_sizes_and_dims_the_grip() {
    let (mut app, styles) = start_styled::<Looks>(true);
    let before = bounds(&app, "role:adjustable[Locked]");
    app.drag(
        "role:adjustable[Locked]",
        point(px(40.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    assert_eq!(bounds(&app, "role:adjustable[Locked]"), before);
    let (_, grip) = line_and_grip(&app, "role:adjustable[Locked]");
    let grip = style(&app, &styles, &format!("view:{}", grip.unwrap()));
    assert_eq!(grip.opacity, 0.5);
}

/// Nested groups from TSX: each has its handle, the panels (made where
/// `nsh/base`'s group places them) take their sizes, and a drag of the
/// outer one reaches the app as the group's sizes and the sidebar's.
#[test]
fn nested_groups_from_tsx() {
    let mut app = start_tsx("tests/tsx/resizable.tsx", true);
    app.wait_for("text:Sidebar 150").unwrap();
    let screen = app.screen();
    assert!(screen.matches("role:adjustable[Width]").unwrap());
    assert!(screen.matches("role:adjustable[Height]").unwrap());
    let output = bounds(&app, "text:Output");
    // The output panel starts 80 above the group's bottom (200).
    assert_eq!(output.origin.y.0.round(), 120.0);

    app.drag(
        "role:adjustable[Width]",
        point(px(20.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    // The handle's line takes the point between the panels: the editor
    // starts after it.
    app.wait_for("text:Reported 170, 229").unwrap();
    app.wait_for("text:Sidebar 170").unwrap();
    assert_eq!(bounds(&app, "text:Editor").origin.x.0.round(), 171.0);
}
