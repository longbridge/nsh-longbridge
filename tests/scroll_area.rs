//! `ScrollArea` in a headless engine: on a desktop its bars replace the
//! scroll views' indicators, sit over the edges that scroll (the end edge
//! in a right-to-left layout, each stopping before the corner with both),
//! draw a round thumb in the tokens' colors (a scope's, the app's
//! classes), show while the content scrolls and fade after, take the
//! pointer to scroll the content (the horizontal one too, inside a vertical
//! scroll view), and stay out of the accessibility tree; on a phone the
//! platform's indicator stays and no bar is made.

mod common;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use common::{css, light};
use nsh_core::{
    MountItem, NodeId, Size as Viewport,
    animation::{AnimationOp, AnimationProp, Driver},
    geometry::point,
    platform::{ColorScheme, Os},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_longbridge::{
    ScopeTokens, ScrollAreaOrientation, ScrollbarMode,
    foundation::scrollbar::{SCROLLBAR_THUMB, SCROLLBAR_THUMB_HOVER},
    scroll_area, theme_scope,
};
use nsh_testing::{DragOptions, Headless};

/// A 300 × 200 vertical area over 1000 points with a button at its edge
/// (under its bar), a 300-wide horizontal one over a 1200 × 50 row (no
/// height of its own), a 300 × 200 one over 900 × 900 both ways with its
/// bars always shown, one both ways over a row only wider than it, one
/// always shown with the app's classes, one in a scope, and one shown on
/// hover.
#[component]
fn Areas() -> impl IntoElement {
    let presses = signal(0);
    view()
        .child(
            scroll_area()
                .test_id("vertical")
                .app_class(Some("h-[200px] w-[300px]".into()))
                .child(
                    view().test_id("tall").w_full().h(px(1000.0)).child(
                        view()
                            .test_id("edge")
                            .absolute()
                            .right_0()
                            .top(px(50.0))
                            .w(px(10.0))
                            .h(px(20.0))
                            .on_press(move || presses.update(|n| *n += 1)),
                    ),
                ),
        )
        .child(text(move || format!("Presses {}", presses.get())))
        .child(
            scroll_area()
                .test_id("horizontal")
                .orientation(ScrollAreaOrientation::Horizontal)
                .app_class(Some("w-[300px]".into()))
                .child(view().test_id("row").w(px(1200.0)).h(px(50.0))),
        )
        .child(
            scroll_area()
                .test_id("both")
                .orientation(ScrollAreaOrientation::Both)
                .mode(ScrollbarMode::Always)
                .app_class(Some("h-[200px] w-[300px]".into()))
                .child(view().test_id("canvas").w(px(900.0)).h(px(900.0))),
        )
        .child(
            scroll_area()
                .test_id("wide")
                .orientation(ScrollAreaOrientation::Both)
                .mode(ScrollbarMode::Always)
                .app_class(Some("h-[200px] w-[300px]".into()))
                .child(view().w(px(900.0)).h(px(100.0))),
        )
        .child(
            scroll_area()
                .test_id("hovering")
                .mode(ScrollbarMode::Hover)
                .app_class(Some("h-[100px] w-[300px]".into()))
                .child(view().w_full().h(px(400.0))),
        )
        .child(
            scroll_area()
                .test_id("styled")
                .mode(ScrollbarMode::Always)
                .scrollbar_class(Some("w-[16px]".into()))
                .thumb_class(Some("bg-[#2563eb]".into()))
                .app_class(Some("h-[100px] w-[300px]".into()))
                .child(view().w_full().h(px(400.0))),
        )
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("scrollbar-thumb", "#16a34a"))
                .child(
                    scroll_area()
                        .test_id("scoped")
                        .mode(ScrollbarMode::Always)
                        .app_class(Some("h-[100px] w-[300px]".into()))
                        .child(view().w_full().h(px(400.0))),
                ),
        )
}

/// What the batches showed: each scroll view's indicator, each view's
/// bound opacity and the animated values' last targets.
#[derive(Default)]
struct Shown {
    indicators: HashMap<NodeId, bool>,
    /// The views hidden from accessibility with what they hold.
    hidden: HashMap<NodeId, bool>,
    /// What each view lets the pointer do, as last mounted.
    pointer: HashMap<NodeId, PointerEvents>,
    opacity: HashMap<NodeId, nsh_core::animation::NodeId>,
    values: HashMap<nsh_core::animation::NodeId, f32>,
}

#[derive(Clone, Default)]
struct Seen(Arc<Mutex<Shown>>, common::Styles);

impl Seen {
    /// Whether the bar `track` is shown (or on its way).
    fn shown(&self, track: NodeId) -> bool {
        let seen = self.0.lock().unwrap();
        let node = seen
            .opacity
            .get(&track)
            .expect("the bar's opacity is bound");
        seen.values.get(node).copied().unwrap_or(0.0) > 0.0
    }

    /// What the view `node` lets the pointer do.
    fn pointer(&self, node: NodeId) -> PointerEvents {
        self.0.lock().unwrap().pointer[&node]
    }

    /// Whether the scroll view `node` shows the platform's indicator.
    fn indicator(&self, node: NodeId) -> bool {
        self.0.lock().unwrap().indicators[&node]
    }
}

fn start_on(os: Os, rtl: bool) -> (Headless, Seen) {
    start_in(os, rtl, ColorScheme::Light)
}

fn start_in(os: Os, rtl: bool, scheme: ColorScheme) -> (Headless, Seen) {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(1200.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<Areas>())
    };
    config.environment.os = os;
    config.environment.rtl = rtl;
    config.environment.color_scheme = scheme;
    let mut app = Headless::start(config).unwrap();
    // One observer for all of it: a later one takes the place of the
    // earlier.
    let seen = Seen::default();
    let record = seen.clone();
    app.observe(move |_, batch| {
        let mut seen = record.0.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::ScrollConfig {
                    id,
                    scrollbar_visible,
                    ..
                } => {
                    seen.indicators.insert(*id, *scrollbar_visible);
                }
                MountItem::ViewStyle { id, style } => {
                    record.1.lock().unwrap().insert(*id, (**style).clone());
                }
                MountItem::ViewProps { id, props } => {
                    seen.hidden.insert(*id, props.accessibility.hidden);
                    seen.pointer.insert(*id, props.pointer_events);
                }
                MountItem::AnimationBindings { id, bindings } => {
                    for (prop, node) in bindings {
                        if *prop == AnimationProp::Opacity {
                            seen.opacity.insert(*id, *node);
                        }
                    }
                }
                MountItem::Animation(AnimationOp::Set { node, value }) => {
                    seen.values.insert(*node, *value);
                }
                MountItem::Animation(AnimationOp::Start {
                    node,
                    driver: Driver::Timing { to, .. },
                    ..
                }) => {
                    seen.values.insert(*node, *to);
                }
                _ => {}
            }
        }
    });
    app.first_render().unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    (app, seen)
}

fn start(desktop: bool) -> (Headless, Seen) {
    start_on(if desktop { Os::MacOs } else { Os::Ios }, false)
}

/// The views in `of`, in order.
fn children(app: &Headless, of: NodeId) -> Vec<NodeId> {
    app.screen()
        .layout_nodes()
        .iter()
        .filter(|n| n.parent == of)
        .map(|n| n.id)
        .collect()
}

/// The area `id`'s scroll views (outermost first) and its bars' tracks.
fn parts(app: &Headless, id: &str) -> (Vec<NodeId>, Vec<NodeId>) {
    let root = app.screen().id(&format!("id:{id}")).unwrap();
    let nodes = app.screen().layout_nodes();
    let is_scroll = |node: NodeId| nodes.iter().any(|n| n.id == node && n.scroll.is_some());
    let mut kids = children(app, root).into_iter();
    let first = kids.next().expect("a scroll view");
    let mut scrolls = vec![first];
    scrolls.extend(children(app, first).into_iter().filter(|&n| is_scroll(n)));
    // Each bar sits in a holder over the whole area.
    let bars = kids.map(|holder| children(app, holder)[0]).collect();
    (scrolls, bars)
}

/// The thumb in the bar `track`: in its rail, in the view that places it.
fn thumb(app: &Headless, track: NodeId) -> NodeId {
    let rail = children(app, track)[0];
    let holder = children(app, rail)[0];
    children(app, holder)[0]
}

/// `node`'s bounds relative to the area `id`: x, y, width, height.
fn frame(app: &Headless, id: &str, node: NodeId) -> (f32, f32, f32, f32) {
    let area = common::bounds(app, &format!("id:{id}"));
    let b = common::bounds(app, &format!("view:{node}"));
    (
        b.origin.x.0 - area.origin.x.0,
        b.origin.y.0 - area.origin.y.0,
        b.size.width.0,
        b.size.height.0,
    )
}

fn fill(app: &Headless, node: NodeId) -> Option<u32> {
    common::fill(app, &format!("view:{node}"))
}

#[test]
fn on_a_desktop_the_bars_replace_the_indicators() {
    let (app, seen) = start(true);
    for (id, views, bars) in [("vertical", 1, 1), ("horizontal", 1, 1), ("both", 2, 2)] {
        let (scrolls, tracks) = parts(&app, id);
        assert_eq!((scrolls.len(), tracks.len()), (views, bars), "{id}");
        for s in scrolls {
            assert!(!seen.indicator(s), "{id}: the platform's indicator is off");
        }
    }
}

#[test]
fn on_a_phone_the_platforms_indicator_stays() {
    let (app, seen) = start(false);
    for (id, views) in [("vertical", 1), ("horizontal", 1), ("both", 2)] {
        let (scrolls, tracks) = parts(&app, id);
        assert_eq!(scrolls.len(), views, "{id}");
        assert!(tracks.is_empty(), "{id}: no bar of the library's");
        for s in scrolls {
            assert!(seen.indicator(s), "{id}: the platform's indicator shows");
        }
    }
}

#[test]
fn the_bars_sit_over_the_edges_that_scroll() {
    let (app, _) = start(true);
    // The area takes the class's size; without a height, its content's.
    assert_eq!(common::size(&app, "id:vertical"), (300.0, 200.0));
    assert_eq!(common::size(&app, "id:horizontal"), (300.0, 50.0));
    let (_, bars) = parts(&app, "vertical");
    assert_eq!(frame(&app, "vertical", bars[0]), (290.0, 0.0, 10.0, 200.0));
    let (_, bars) = parts(&app, "horizontal");
    assert_eq!(frame(&app, "horizontal", bars[0]), (0.0, 40.0, 300.0, 10.0));
    // Both: each stops before the corner.
    let (_, bars) = parts(&app, "both");
    assert_eq!(frame(&app, "both", bars[0]), (290.0, 0.0, 10.0, 190.0));
    assert_eq!(frame(&app, "both", bars[1]), (0.0, 190.0, 290.0, 10.0));
    // Both ways, but only wider than the area: the lone bar that can show
    // runs to the corner.
    let (_, bars) = parts(&app, "wide");
    assert_eq!(frame(&app, "wide", bars[1]), (0.0, 190.0, 300.0, 10.0));
}

/// `scrolling`, the default: a hidden bar takes no pointer (the headless
/// press goes to the view it names, so the bar's own `pointerEvents` is
/// what a pointer at its strip meets), so a press there reaches what the
/// content has under it, and scrolls nothing. A hidden `hover` bar takes
/// the pointer there to show itself.
#[test]
fn at_rest_a_press_on_the_bars_strip_reaches_the_content() {
    let (mut app, seen) = start(true);
    let (_, bars) = parts(&app, "vertical");
    assert!(!seen.shown(bars[0]));
    assert_eq!(seen.pointer(bars[0]), PointerEvents::None);
    let (_, hovering) = parts(&app, "hovering");
    assert_eq!(seen.pointer(hovering[0]), PointerEvents::Auto);
    // The edge's button is under the vertical bar's strip.
    let (edge, bar) = (
        common::bounds(&app, "id:edge"),
        common::bounds(&app, &format!("view:{}", bars[0])),
    );
    assert!(edge.origin.x >= bar.origin.x, "{edge:?} under {bar:?}");
    let tall = common::bounds(&app, "id:tall").origin;
    app.press("id:edge").unwrap();
    app.wait_for("text:Presses 1").unwrap();
    assert_eq!(common::bounds(&app, "id:tall").origin, tall, "not scrolled");
}

#[test]
fn in_a_right_to_left_layout_the_vertical_bar_is_on_the_left() {
    let (app, _) = start_on(Os::MacOs, true);
    let (_, bars) = parts(&app, "vertical");
    assert_eq!(frame(&app, "vertical", bars[0]), (0.0, 0.0, 10.0, 200.0));
}

#[test]
fn the_thumb_is_thin_round_and_in_the_tokens_color() {
    let (app, seen) = start(true);
    let (_, bars) = parts(&app, "both");
    let vertical = thumb(&app, bars[0]);
    let horizontal = thumb(&app, bars[1]);
    // 10 wide, 2 of padding each side: 6 across.
    assert_eq!(frame(&app, "both", vertical).2, 6.0);
    assert_eq!(frame(&app, "both", horizontal).3, 6.0);
    // 200 × 190 / 900 of the track, longer than the 48 at least.
    assert!(frame(&app, "both", vertical).3 >= 48.0);
    assert_eq!(fill(&app, vertical), light(SCROLLBAR_THUMB));
    let radius = common::radius(&app, &seen.1, &format!("view:{vertical}"));
    assert_eq!(radius, 3.0, "half its thickness");
}

#[test]
fn the_thumb_takes_the_dark_value_in_the_dark() {
    let (app, _) = start_in(Os::MacOs, false, ColorScheme::Dark);
    let (_, bars) = parts(&app, "both");
    let dark = common::dark(SCROLLBAR_THUMB);
    assert_eq!(fill(&app, thumb(&app, bars[0])), Some(dark.0));
}

#[test]
fn the_apps_classes_and_a_scope_reach_the_look() {
    let (app, _) = start(true);
    let (_, bars) = parts(&app, "styled");
    assert_eq!(frame(&app, "styled", bars[0]).2, 16.0, "`w-[16px]`");
    assert_eq!(fill(&app, thumb(&app, bars[0])), css("#2563eb"));
    let (_, bars) = parts(&app, "scoped");
    assert_eq!(fill(&app, thumb(&app, bars[0])), css("#16a34a"));
}

#[test]
fn the_thumb_darkens_under_the_pointer() {
    let (mut app, _) = start(true);
    let (_, bars) = parts(&app, "both");
    let t = thumb(&app, bars[0]);
    app.hover(&format!("view:{t}")).unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(fill(&app, t), light(SCROLLBAR_THUMB_HOVER));
}

#[test]
fn the_bar_shows_while_scrolling_and_fades_after() {
    let (mut app, seen) = start(true);
    let (scrolls, bars) = parts(&app, "vertical");
    assert!(!seen.shown(bars[0]), "hidden at rest");
    app.scroll(&format!("view:{}", scrolls[0]), px(100.0))
        .unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(seen.shown(bars[0]));
    app.fast_forward(Duration::from_millis(2500)).unwrap();
    assert!(!seen.shown(bars[0]));
    // `hover`: the pointer on the bar's place shows it.
    let (_, bars) = parts(&app, "hovering");
    assert!(!seen.shown(bars[0]));
    app.hover(&format!("view:{}", bars[0])).unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(seen.shown(bars[0]));
    // `always`: shown without scrolling.
    let (_, bars) = parts(&app, "both");
    assert!(seen.shown(bars[0]) && seen.shown(bars[1]));
}

#[test]
fn a_drag_of_a_thumb_scrolls_its_way() {
    let (mut app, _) = start(true);
    let (_, bars) = parts(&app, "both");
    let top = common::bounds(&app, "id:canvas").origin;
    let down = thumb(&app, bars[0]);
    app.drag(
        &format!("view:{down}"),
        point(px(0.0), px(40.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    let after = common::bounds(&app, "id:canvas").origin;
    assert!(after.y < top.y, "the content moved up: {top:?} → {after:?}");
    assert_eq!(after.x, top.x);
    // The horizontal bar moves the scroll view inside the vertical one.
    let across = thumb(&app, bars[1]);
    app.drag(
        &format!("view:{across}"),
        point(px(40.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    let last = common::bounds(&app, "id:canvas").origin;
    assert!(
        last.x < after.x,
        "the content moved left: {after:?} → {last:?}"
    );
    assert_eq!(last.y, after.y);
}

#[test]
fn the_bars_are_out_of_the_accessibility_tree() {
    let (app, seen) = start(true);
    for id in ["vertical", "both"] {
        let (_, bars) = parts(&app, id);
        for track in bars {
            // The view holding the bar hides it and what it holds.
            let holder = app
                .screen()
                .layout_nodes()
                .iter()
                .find(|n| n.id == track)
                .unwrap()
                .parent;
            assert_eq!(
                seen.0.lock().unwrap().hidden.get(&holder),
                Some(&true),
                "{id}"
            );
        }
    }
}
