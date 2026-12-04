//! `ButtonGroup` in a headless engine: what screen readers get, the joined
//! shape of a row (corners, one line per boundary: an edged item steps back
//! over the one before it), mixed variants, a split button's menu trigger
//! joined by its measured place (whole until measured) and opening its
//! menu, a field filling what the buttons leave, a select and a text item,
//! a column, a right-to-left row, the place following an item that comes
//! and goes, the Tab order through the items and their rings drawn inside
//! their edges, the hit slop on touch screens, a scope reaching the look,
//! and a popover (its trigger and its content) not joining.

mod common;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use common::{Styles, css, light, size, watch_styles};
use nsh_core::{NodeId, Size as Viewport, ViewStyle, geometry::Axis, platform::Os, prelude::*};
use nsh_engine::EngineConfig;
use nsh_longbridge::{
    ButtonVariant, ScopeTokens, SelectItem, button, button_group, button_group_separator,
    button_group_text, components::button_group::BUTTON_GROUP_SEPARATOR, dropdown_menu,
    dropdown_menu_item, input, popover, select, theme_scope,
};
use nsh_testing::Headless;

fn outline(name: &'static str) -> nsh_longbridge::ButtonElement {
    button()
        .variant(ButtonVariant::Outline)
        .accessibility_label(name)
        .child(text(name))
}

/// Every kind of item, and what the split button's menu reports.
#[component]
fn Groups() -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    let extra = signal(false);
    view()
        .flex_col()
        .items_start()
        .gap(px(8.0))
        .p(px(20.0))
        .child(
            button_group()
                .accessibility_label("Actions")
                .child(outline("Undo"))
                .child(outline("Redo"))
                .child(outline("Copy")),
        )
        .child(
            button_group()
                .accessibility_label("Save")
                .child(
                    button()
                        .accessibility_label("Save")
                        .on_press(move |_: &_| log.update(|l| l.push("save".into())))
                        .child(text("Save")),
                )
                .child(button_group_separator().test_id("split-line"))
                .child(
                    dropdown_menu()
                        .trigger(button().icon_only(true).accessibility_label("More"))
                        .child(
                            dropdown_menu_item()
                                .on_select(move || log.update(|l| l.push("save-as".into())))
                                .child("Save as"),
                        ),
                )
                .child(dynamic(move || extra.get().then(|| outline("Extra")))),
        )
        .child(
            button_group()
                .accessibility_label("Search")
                .app_class(Some("w-[320px]".into()))
                .child(input().accessibility_label("Query"))
                .child(outline("Go")),
        )
        .child(
            button_group()
                .accessibility_label("Sort")
                .child(
                    button_group_text()
                        .test_id("sort-by")
                        .child(text("Sort by")),
                )
                .child(
                    select()
                        .items(vec![
                            SelectItem::new("new", "Newest"),
                            SelectItem::new("old", "Oldest"),
                        ])
                        .default_value(Some(SharedString::from("new")))
                        .accessibility_label("Order"),
                )
                .child(outline("Apply")),
        )
        .child(
            button_group()
                .accessibility_label("Mixed")
                .child(outline("Draft"))
                .child(
                    button()
                        .accessibility_label("Publish")
                        .child(text("Publish")),
                )
                .child(outline("Preview")),
        )
        .child(
            button_group()
                .orientation(Axis::Vertical)
                .accessibility_label("Zoom")
                .child(outline("Zoom in"))
                .child(outline("Out")),
        )
        .child(
            button()
                .accessibility_label("Toggle extra")
                .on_press(move |_: &_| extra.update(|on| *on = !*on))
                .child(text("Toggle extra")),
        )
        .child(text(move || format!("log:{}", log.get().join(","))))
}

/// A running app and every style it sent, by node.
struct Shown {
    app: Headless,
    styles: Styles,
}

/// `C` on a Mac (`Os::MacOs`) or an iPhone, right to left or not, with
/// every style it sends kept, its measured places settled.
fn show<C: Component<Props = ()>>(os: Os, rtl: bool) -> Shown {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = os;
    config.environment.rtl = rtl;
    let mut app = Headless::start(config).unwrap();
    let styles = watch_styles(&mut app);
    app.first_render().unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    Shown { app, styles }
}

fn shown() -> Shown {
    show::<Groups>(Os::MacOs, false)
}

impl Shown {
    fn style(&self, selector: &str) -> ViewStyle {
        common::style(&self.app, &self.styles, selector)
    }

    /// Top left, bottom left, top right, bottom right.
    fn corners(&self, selector: &str) -> (f32, f32, f32, f32) {
        let r = self.style(selector).radii();
        (
            r.top_left.0,
            r.bottom_left.0,
            r.top_right.0,
            r.bottom_right.0,
        )
    }

    /// Left, top, right and bottom edges.
    fn edges(&self, selector: &str) -> (f32, f32, f32, f32) {
        let w = self.style(selector).borders.widths;
        (w.left.0, w.top.0, w.right.0, w.bottom.0)
    }
}

const START: (f32, f32, f32, f32) = (8.0, 8.0, 0.0, 0.0);
const MIDDLE: (f32, f32, f32, f32) = (0.0, 0.0, 0.0, 0.0);
const END: (f32, f32, f32, f32) = (0.0, 0.0, 8.0, 8.0);
const WHOLE: (f32, f32, f32, f32) = (8.0, 8.0, 8.0, 8.0);
const ALL: (f32, f32, f32, f32) = (1.0, 1.0, 1.0, 1.0);

#[test]
fn screen_readers_get_a_named_group_of_their_own_controls() {
    let s = shown();
    let app = &s.app;
    let screen = app.screen();
    for name in ["Actions", "Save", "Search", "Sort", "Zoom"] {
        assert!(
            screen.matches(&format!("role:group[{name}]")).unwrap(),
            "{name}"
        );
    }
    // The items keep their own roles; the text is read as text.
    assert!(screen.matches("role:button[Redo]").unwrap());
    assert!(screen.matches("role:combobox[Order]").unwrap());
    assert!(screen.matches("text:Sort by").unwrap());
    // A menu's trigger still says it opens one.
    let more = screen.accessibility_state("role:button[More]").unwrap();
    assert!(more.has_popup);
    assert_eq!(more.expanded, Some(false));
}

#[test]
fn a_row_is_one_shape_with_one_line_per_boundary() {
    let s = shown();
    let app = &s.app;
    assert_eq!(s.corners("role:button[Undo]"), START);
    assert_eq!(s.corners("role:button[Redo]"), MIDDLE);
    assert_eq!(s.corners("role:button[Copy]"), END);
    for item in ["Undo", "Redo", "Copy"] {
        assert_eq!(s.edges(&format!("role:button[{item}]")), ALL, "{item}");
    }
    // Each item but the first steps back over the one before it by its
    // edge: the two edges at a boundary are one line.
    let undo = common::bounds(app, "role:button[Undo]");
    let redo = common::bounds(app, "role:button[Redo]");
    assert_eq!(undo.origin.x + undo.size.width - px(1.0), redo.origin.x);
}

#[test]
fn a_split_buttons_trigger_joins_by_its_place_and_opens_its_menu() {
    let mut s = shown();
    assert_eq!(s.corners("role:button[Save]"), START);
    assert_eq!(s.corners("role:button[More]"), END);
    let app = &mut s.app;
    // The line between the two fills: as tall as the group, the
    // `button-group-separator` color.
    assert_eq!(size(app, "id:split-line"), (1.0, 32.0));
    assert_eq!(
        common::fill(app, "id:split-line"),
        light(BUTTON_GROUP_SEPARATOR)
    );
    let save = common::bounds(app, "role:button[Save]");
    let more = common::bounds(app, "role:button[More]");
    assert_eq!(save.origin.x + save.size.width + px(1.0), more.origin.x);
    // The trigger opens its menu.
    app.press("role:button[More]").unwrap();
    app.wait_for("role:menuitem[Save as]").unwrap();
    app.press("role:menuitem[Save as]").unwrap();
    app.wait_for("text:log:save-as").unwrap();
}

#[test]
fn a_measured_place_follows_an_item_that_comes_and_goes() {
    let mut s = shown();
    assert_eq!(s.corners("role:button[More]"), END);
    s.app.press("role:button[Toggle extra]").unwrap();
    s.app.wait_for("role:button[Extra]").unwrap();
    s.app.run_for(Duration::from_millis(50)).unwrap();
    assert_eq!(s.corners("role:button[More]"), MIDDLE);
    assert_eq!(s.corners("role:button[Extra]"), END);
    s.app.press("role:button[Toggle extra]").unwrap();
    s.app.run_for(Duration::from_millis(50)).unwrap();
    assert!(!s.app.screen().matches("role:button[Extra]").unwrap());
    assert_eq!(s.corners("role:button[More]"), END);
}

#[test]
fn a_field_fills_what_the_buttons_leave() {
    let s = shown();
    let app = &s.app;
    assert_eq!(s.corners("label:Query"), START);
    assert_eq!(s.corners("role:button[Go]"), END);
    assert_eq!(s.edges("label:Query"), ALL);
    assert_eq!(s.edges("role:button[Go]"), ALL);
    let query = common::bounds(app, "label:Query");
    let go = common::bounds(app, "role:button[Go]");
    assert_eq!(query.origin.x + query.size.width - px(1.0), go.origin.x);
    // 320 wide: the button's 1 point back over the field.
    assert_eq!((query.size.width + go.size.width).0, 321.0);
    assert_eq!(query.size.height, go.size.height);
}

#[test]
fn a_text_and_a_select_join_the_row() {
    let s = shown();
    let app = &s.app;
    assert_eq!(s.corners("id:sort-by"), START);
    assert_eq!(s.corners("role:combobox[Order]"), MIDDLE);
    assert_eq!(s.corners("role:button[Apply]"), END);
    assert_eq!(s.edges("id:sort-by"), ALL);
    assert_eq!(s.edges("role:combobox[Order]"), ALL);
    // The select's trigger steps back over the text, by its measured place.
    let by = common::bounds(app, "id:sort-by");
    let order = common::bounds(app, "role:combobox[Order]");
    assert_eq!(by.origin.x + by.size.width - px(1.0), order.origin.x);
    // One height: a text, a select and a button of one size.
    for item in ["id:sort-by", "role:combobox[Order]", "role:button[Apply]"] {
        assert_eq!(size(app, item).1, 32.0, "{item}");
    }
}

#[test]
fn a_column_rounds_its_top_and_bottom_and_is_as_wide_as_its_widest_item() {
    let s = shown();
    let app = &s.app;
    // Top left, bottom left, top right, bottom right.
    assert_eq!(s.corners("role:button[Zoom in]"), (8.0, 0.0, 8.0, 0.0));
    assert_eq!(s.corners("role:button[Out]"), (0.0, 8.0, 0.0, 8.0));
    assert_eq!(s.edges("role:button[Zoom in]"), ALL);
    assert_eq!(s.edges("role:button[Out]"), ALL);
    let zoom_in = common::bounds(app, "role:button[Zoom in]");
    let out = common::bounds(app, "role:button[Out]");
    assert_eq!(zoom_in.size.width, out.size.width);
    assert_eq!(
        zoom_in.origin.y + zoom_in.size.height - px(1.0),
        out.origin.y
    );
}

#[test]
fn a_right_to_left_row_starts_at_the_right() {
    let s = show::<Groups>(Os::MacOs, true);
    assert_eq!(s.corners("role:button[Undo]"), END);
    assert_eq!(s.corners("role:button[Copy]"), START);
    // The measured trigger too: last, on the left.
    assert_eq!(s.corners("role:button[Save]"), END);
    assert_eq!(s.corners("role:button[More]"), START);
    // The second item steps back over the first from the left.
    let app = &s.app;
    let undo = common::bounds(app, "role:button[Undo]");
    let redo = common::bounds(app, "role:button[Redo]");
    assert_eq!(redo.origin.x + redo.size.width - px(1.0), undo.origin.x);
}

/// A filled item has no edge to share: an edged one after it draws its
/// own start edge (over the fill's last point), and one before it its end
/// edge, so no side of an edged item is left open.
#[test]
fn an_edged_item_beside_a_filled_one_keeps_every_side() {
    let s = shown();
    let app = &s.app;
    assert_eq!(s.edges("role:button[Draft]"), ALL);
    assert_eq!(s.edges("role:button[Preview]"), ALL);
    assert_eq!(s.edges("role:button[Publish]"), (0.0, 0.0, 0.0, 0.0));
    let draft = common::bounds(app, "role:button[Draft]");
    let publish = common::bounds(app, "role:button[Publish]");
    let preview = common::bounds(app, "role:button[Preview]");
    // The filled one starts where the edged one ends; the next edged one
    // steps back over it.
    assert_eq!(draft.origin.x + draft.size.width, publish.origin.x);
    assert_eq!(
        publish.origin.x + publish.size.width - px(1.0),
        preview.origin.x
    );
}

/// The split button's trigger, whose place is measured: the first style
/// the host gets for it is already joined. The engine lays the frame out
/// and runs `onLayout` before it sends the frame, so no frame shows the
/// trigger unmeasured.
#[test]
fn a_measured_item_is_joined_from_the_first_frame() {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<Groups>())
    };
    config.environment.os = Os::MacOs;
    let mut app = Headless::start(config).unwrap();
    // The host's observer is one: keep the first style of each node beside
    // the last.
    let first = Arc::new(Mutex::new(HashMap::<NodeId, ViewStyle>::new()));
    let styles = Styles::default();
    let (seen, last) = (first.clone(), styles.clone());
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let nsh_core::MountItem::ViewStyle { id, style } = item {
                seen.lock().unwrap().entry(*id).or_insert((**style).clone());
                last.lock().unwrap().insert(*id, (**style).clone());
            }
        }
    });
    app.first_render().unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    let more = app.screen().id("role:button[More]").unwrap();
    let r = first.lock().unwrap()[&more].radii();
    let corners = (
        r.top_left.0,
        r.bottom_left.0,
        r.top_right.0,
        r.bottom_right.0,
    );
    assert_eq!(corners, END);
    let s = Shown { app, styles };
    assert_eq!(s.corners("role:button[More]"), END);
}

/// In a group the focus ring is drawn inside the item's edge, so the item
/// after it (drawn over it) covers none of it: a child's and a measured
/// trigger's alike.
#[test]
fn a_focused_items_ring_is_inside_its_edge() {
    let mut s = shown();
    for name in ["Undo", "Redo", "Copy", "Save", "More"] {
        common::tab(&mut s.app);
        let id = s.app.screen().id(&format!("role:button[{name}]")).unwrap();
        let ring = common::focus_ring(&s.styles, id).expect(name);
        assert!(ring.inset, "{name}: {ring:?}");
    }
}

/// Tab goes through the items in the order they are written, each its own
/// stop (the group adds none and moves none).
#[test]
fn tab_goes_through_every_item_in_order() {
    let mut s = shown();
    let mut order = Vec::new();
    for _ in 0..5 {
        common::tab(&mut s.app);
        for name in ["Undo", "Redo", "Copy", "Save", "More"] {
            let id = s.app.screen().id(&format!("role:button[{name}]")).unwrap();
            if common::focus_ring(&s.styles, id).is_some() {
                order.push(name);
            }
        }
    }
    assert_eq!(order, ["Undo", "Redo", "Copy", "Save", "More"]);
}

/// Left, top, right and bottom.
type Sides = (f32, f32, f32, f32);

/// `C` on an iPhone, and the hit slop of the node a selector names (left,
/// top, right, bottom).
fn on_touch<C: Component<Props = ()>>() -> (Headless, impl Fn(&Headless, &str) -> Sides) {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = Os::Ios;
    let mut app = Headless::start(config).unwrap();
    let slops = Arc::new(Mutex::new(HashMap::<NodeId, EdgeInsets>::new()));
    let seen = slops.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let nsh_core::MountItem::ViewProps { id, props } = item {
                seen.lock().unwrap().insert(*id, props.hit_slop);
            }
        }
    });
    app.first_render().unwrap();
    let slop = move |app: &Headless, selector: &str| {
        let id = app.screen().id(selector).unwrap();
        let s = slops.lock().unwrap().get(&id).copied().unwrap_or_default();
        (s.left.0, s.top.0, s.right.0, s.bottom.0)
    };
    (app, slop)
}

#[test]
fn on_touch_screens_the_slop_does_not_reach_along_the_group() {
    let (app, slop) = on_touch::<Groups>();
    // 40 tall, 44 to press: 2 above and below a row's item, none at its
    // sides; at the sides of a column's.
    assert_eq!(slop(&app, "role:button[Redo]"), (0.0, 2.0, 0.0, 2.0));
    assert_eq!(slop(&app, "role:button[Out]"), (2.0, 0.0, 2.0, 0.0));
}

/// A split button in a scope that rounds less and colors the line.
#[component]
fn Scoped() -> impl IntoElement {
    view().p(px(20.0)).items_start().child(
        theme_scope()
            .tokens(
                ScopeTokens::new()
                    .set("button-radius", "4px")
                    .set("button-group-separator", "#2563eb"),
            )
            .child(
                button_group()
                    .accessibility_label("Save")
                    .child(button().accessibility_label("Save").child(text("Save")))
                    .child(button_group_separator().test_id("line"))
                    .child(
                        dropdown_menu()
                            .trigger(button().icon_only(true).accessibility_label("More"))
                            .child(dropdown_menu_item().child("Save as")),
                    ),
            ),
    )
}

#[test]
fn a_scope_reaches_the_corners_and_the_line() {
    let s = show::<Scoped>(Os::MacOs, false);
    let app = &s.app;
    assert_eq!(s.corners("role:button[Save]"), (4.0, 4.0, 0.0, 0.0));
    assert_eq!(s.corners("role:button[More]"), (0.0, 0.0, 4.0, 4.0));
    assert_eq!(common::fill(app, "id:line"), css("#2563eb"));
}

/// A popover in a group, a button in its content.
#[component]
fn WithPopover() -> impl IntoElement {
    view().p(px(20.0)).items_start().child(
        button_group()
            .accessibility_label("Filters")
            .child(outline("Reset"))
            .child(
                popover()
                    .trigger(outline("Filter"))
                    .child(outline("Inside")),
            ),
    )
}

/// A popover is not an item: neither its trigger nor its content joins
/// the group it is in. Its trigger keeps its corners, and on a touch
/// screen its whole hit slop.
#[test]
fn a_popover_in_a_group_does_not_join() {
    let mut s = show::<WithPopover>(Os::MacOs, false);
    // The item before it is the group's first, and keeps its end corners
    // for the popover's.
    assert_eq!(s.corners("role:button[Reset]"), START);
    assert_eq!(s.corners("role:button[Filter]"), WHOLE);
    assert_eq!(s.edges("role:button[Filter]"), ALL);
    s.app.press("role:button[Filter]").unwrap();
    s.app.wait_for("role:button[Inside]").unwrap();
    assert_eq!(s.corners("role:button[Inside]"), WHOLE);
    assert_eq!(s.edges("role:button[Inside]"), ALL);
    let (app, slop) = on_touch::<WithPopover>();
    assert_eq!(slop(&app, "role:button[Filter]"), (2.0, 2.0, 2.0, 2.0));
}
