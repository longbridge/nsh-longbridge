//! `Progress` in a headless engine: what screen readers get, the track's
//! size, the indicator's width (moved, not resized), the moving segment
//! and its still form with reduced motion, the indicator's corners, the
//! app's classes and a scope's tokens reaching the look, the segment's
//! direction right to left, and the value shown at once as the bar stops
//! being indeterminate.

mod common;

use std::time::Duration;

use common::{bounds, light, radius, start, start_styled};
use nsh_core::{
    NodeId, Size as Viewport, TransformKind,
    platform::{ColorScheme, Os},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_longbridge::{
    ScopeTokens, components::progress::PROGRESS_INDICATOR, progress, theme_scope,
};
use nsh_testing::Headless;

/// The bar's track and indicator: its first child and that one's.
fn parts(app: &Headless, label: &str) -> (NodeId, NodeId) {
    let screen = app.screen();
    let root = screen.id(&format!("role:progressbar[{label}]")).unwrap();
    let nodes = screen.layout_nodes();
    let child = |of: NodeId| {
        nodes
            .iter()
            .find(|n| n.parent == of)
            .unwrap_or_else(|| panic!("nothing in {of:?}"))
            .id
    };
    let track = child(root);
    (track, child(track))
}

fn width_height(app: &Headless, node: NodeId) -> (f32, f32) {
    let b = bounds(app, &format!("view:{node}"));
    (b.size.width.0, b.size.height.0)
}

/// Bars: one at 30 (60 after a press), one indeterminate, a thin one in
/// the app's color, one in a scope.
#[component]
fn Bars() -> impl IntoElement {
    let value = signal(30.0_f32);
    view()
        .w(px(400.0))
        .child(progress().value(value).accessibility_label("Upload"))
        .child(
            progress()
                .indeterminate(true)
                .accessibility_label("Connecting"),
        )
        .child(
            progress()
                .value(90.0)
                .track_class(Some("h-1".into()))
                .indicator_class(Some("bg-[#16a34a]".into()))
                .accessibility_label("Storage"),
        )
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("progress-indicator", "#2563eb"))
                .child(progress().value(50.0).accessibility_label("Scoped")),
        )
        .child(
            view()
                .test_id("more")
                .w(px(40.0))
                .h(px(40.0))
                .on_press(move || value.set(60.0)),
        )
}

#[test]
fn screen_readers_get_one_named_progress_bar() {
    let app = start::<Bars>(true);
    let screen = app.screen();
    // The range and value are `nsh/base`'s (its own tests): the bar is one
    // element, named.
    let upload = screen
        .accessibility(Some("role:progressbar[Upload]"))
        .unwrap()
        .unwrap();
    assert!(upload.children.is_empty());
    assert!(screen.matches("role:progressbar[Connecting]").unwrap());
}

/// ★ NSH gaps 2: the indicator spans the track whatever the value (it is
/// moved back by what it leaves, which transitions; a width would change at
/// once), and a new value leaves its width as it is.
#[test]
fn the_indicator_spans_the_track_and_is_moved() {
    let mut app = start::<Bars>(true);
    let (track, indicator) = parts(&app, "Upload");
    assert_eq!(width_height(&app, track), (400.0, 8.0));
    assert_eq!(width_height(&app, indicator), (400.0, 8.0));
    app.press("id:more").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(width_height(&app, indicator), (400.0, 8.0));
}

/// The indicator sits in the track with no gap, so its end is as round as
/// the track's: the same corner radius, the moving segment's too.
#[test]
fn the_indicators_corners_are_the_tracks() {
    let (app, styles) = start_styled::<Bars>(true);
    for label in ["Upload", "Connecting"] {
        let (track, indicator) = parts(&app, label);
        let track = radius(&app, &styles, &format!("view:{track}"));
        assert_eq!(track, 4.0, "{label}: half the track's height");
        let indicator = radius(&app, &styles, &format!("view:{indicator}"));
        assert_eq!(indicator, track, "{label}");
    }
}

#[test]
fn the_apps_classes_and_a_scope_reach_the_look() {
    let app = start::<Bars>(true);
    let (track, indicator) = parts(&app, "Storage");
    assert_eq!(width_height(&app, track).1, 4.0);
    let fill = |node: NodeId| {
        app.screen()
            .view_style(&format!("view:{node}"))
            .unwrap()
            .unwrap()
            .background_color
    };
    assert_eq!(fill(indicator), common::css("#16a34a"));
    assert_eq!(fill(parts(&app, "Scoped").1), common::css("#2563eb"));
    assert_eq!(fill(parts(&app, "Upload").1), light(PROGRESS_INDICATOR));
}

/// The app's class goes over the indicator's fill in the dark appearance
/// too, and as the appearance changes; the library's own fill follows it.
#[test]
fn the_apps_class_goes_over_the_fill_in_both_appearances() {
    let check = |app: &Headless, appearance: &str| {
        let fill = |node: NodeId| {
            app.screen()
                .view_style(&format!("view:{node}"))
                .unwrap()
                .unwrap()
                .background_color
        };
        let dark = appearance.starts_with("dark");
        let own = if dark {
            Some(common::dark(PROGRESS_INDICATOR).0)
        } else {
            light(PROGRESS_INDICATOR)
        };
        assert_eq!(
            fill(parts(app, "Storage").1),
            common::css("#16a34a"),
            "{appearance}"
        );
        assert_eq!(fill(parts(app, "Upload").1), own, "{appearance}");
    };
    let mut app = start::<Bars>(true);
    check(&app, "light");
    app.set_environment("dark", |e| e.color_scheme = ColorScheme::Dark)
        .unwrap();
    check(&app, "dark, switched");
    app.set_environment("light", |e| e.color_scheme = ColorScheme::Light)
        .unwrap();
    check(&app, "light, switched back");
    let (app, _) = common::start_dark::<Bars>();
    check(&app, "dark, from the start");
}

/// ★ NSH gaps 1: the indeterminate segment is 40 % of the track and runs
/// on a timer while shown.
#[test]
fn the_indeterminate_segment_is_a_share_of_the_track() {
    let mut app = start::<Bars>(true);
    let (_, segment) = parts(&app, "Connecting");
    assert_eq!(width_height(&app, segment), (160.0, 8.0));
    app.run_for(Duration::from_millis(3200)).unwrap();
    assert_eq!(width_height(&app, segment), (160.0, 8.0));
}

/// With reduced motion the indeterminate bar is still: the whole track at
/// half opacity.
#[test]
fn with_reduced_motion_the_indeterminate_bar_is_still() {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<Bars>())
    };
    config.environment.os = Os::MacOs;
    config.environment.reduce_motion = true;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    let (_, segment) = parts(&app, "Connecting");
    assert_eq!(width_height(&app, segment), (400.0, 8.0));
    let opacity = app
        .screen()
        .view_style(&format!("view:{segment}"))
        .unwrap()
        .unwrap()
        .opacity;
    assert_eq!(opacity, 0.5);
}

/// While the app is out of sight the indeterminate bar takes its still
/// look and its timer stops; it moves again when the app shows.
#[test]
fn the_indeterminate_bar_is_still_while_the_app_is_out_of_sight() {
    let mut app = start::<Bars>(true);
    let (_, segment) = parts(&app, "Connecting");
    assert_eq!(width_height(&app, segment), (160.0, 8.0));
    app.set_environment("hidden", |e| {
        e.lifecycle = nsh_core::platform::Lifecycle::Background;
    })
    .unwrap();
    let (_, segment) = parts(&app, "Connecting");
    assert_eq!(width_height(&app, segment), (400.0, 8.0));
    app.set_environment("shown", |e| {
        e.lifecycle = nsh_core::platform::Lifecycle::Active;
    })
    .unwrap();
    let (_, segment) = parts(&app, "Connecting");
    assert_eq!(width_height(&app, segment), (160.0, 8.0));
}

/// An indeterminate bar in a scope whose `progress-animate` a press turns
/// off and on, and one outside it.
#[component]
fn Stilled() -> impl IntoElement {
    let hidden = signal(true);
    view()
        .w(px(400.0))
        .child(
            theme_scope()
                .tokens(move || {
                    ScopeTokens::new().set("progress-animate", if hidden.get() { 0 } else { 1 })
                })
                .child(progress().indeterminate(true).accessibility_label("Behind")),
        )
        .child(progress().indeterminate(true).accessibility_label("Shown"))
        .child(
            view()
                .test_id("show")
                .w(px(40.0))
                .h(px(40.0))
                .on_press(move || hidden.update(|h| *h = !*h)),
        )
}

/// `progress-animate` 0 stills the bars of a scope (a pane nobody can
/// see) and leaves the others moving; 1 moves them again.
#[test]
fn a_scope_stills_its_indeterminate_bars() {
    let mut app = start::<Stilled>(true);
    let segment = |app: &Headless, label: &str| width_height(app, parts(app, label).1);
    assert_eq!(segment(&app, "Behind"), (400.0, 8.0));
    assert_eq!(segment(&app, "Shown"), (160.0, 8.0));
    app.press("id:show").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert_eq!(segment(&app, "Behind"), (160.0, 8.0));
    app.press("id:show").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert_eq!(segment(&app, "Behind"), (400.0, 8.0));
}

/// `Bars` on a desktop, left to right or right to left, with every style
/// the host gets kept.
fn start_bars(rtl: bool) -> (Headless, common::Styles) {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<Bars>())
    };
    config.environment.os = Os::MacOs;
    config.environment.rtl = rtl;
    let mut app = Headless::start(config).unwrap();
    let styles = common::watch_styles(&mut app);
    app.first_render().unwrap();
    (app, styles)
}

/// The translation along x the host last got for `node`.
fn shift(styles: &common::Styles, node: NodeId) -> f32 {
    let style = styles.lock().unwrap()[&node].clone();
    style
        .transform
        .ops()
        .iter()
        .find(|o| o.kind == TransformKind::TranslateX)
        .map_or(0.0, |o| o.value)
}

/// The segment runs from the track's start to its end: left to right, and
/// right to left in a right-to-left layout, where it sits at the right.
#[test]
fn the_indeterminate_segment_runs_from_the_start_in_rtl() {
    for rtl in [false, true] {
        let (mut app, styles) = start_bars(rtl);
        let (track, segment) = parts(&app, "Connecting");
        let track = bounds(&app, &format!("view:{track}"));
        let at = bounds(&app, &format!("view:{segment}"));
        // Before its first pass: back past the start.
        assert_eq!(shift(&styles, segment), if rtl { 160.0 } else { -160.0 });
        if rtl {
            assert_eq!(
                at.origin.x.0 + at.size.width.0,
                track.origin.x.0 + track.size.width.0
            );
        } else {
            assert_eq!(at.origin.x, track.origin.x);
        }
        // Crossing: out past the end.
        app.run_for(Duration::from_millis(300)).unwrap();
        assert_eq!(shift(&styles, segment), if rtl { -400.0 } else { 400.0 });
    }
}

/// A bar that a press takes from indeterminate to 50, and another to 80.
#[component]
fn Settling() -> impl IntoElement {
    let indeterminate = signal(true);
    let value = signal(50.0_f32);
    view()
        .w(px(400.0))
        .child(
            progress()
                .indeterminate(indeterminate)
                .value(value)
                .accessibility_label("Import"),
        )
        .child(
            view()
                .test_id("known")
                .w(px(40.0))
                .h(px(40.0))
                .on_press(move || indeterminate.set(false)),
        )
        .child(
            view()
                .test_id("more")
                .w(px(40.0))
                .h(px(40.0))
                .on_press(move || value.set(80.0)),
        )
}

/// The transition's length the host last got for `node`.
fn transition_ms(styles: &common::Styles, node: NodeId) -> f32 {
    let style = styles.lock().unwrap()[&node].clone();
    style.transition.map_or(0.0, |t| t.duration)
}

/// Once the size is known the bar shows the value at once, not sliding
/// back from where the segment was; the next value moves as usual.
#[test]
fn the_value_shows_at_once_when_the_bar_stops_being_indeterminate() {
    let (mut app, styles) = start_styled::<Settling>(true);
    app.run_for(Duration::from_millis(300)).unwrap();
    let (_, indicator) = parts(&app, "Import");
    assert_eq!(shift(&styles, indicator), 400.0, "the segment crossing");
    app.press("id:known").unwrap();
    app.run_for(Duration::from_millis(16)).unwrap();
    assert_eq!(shift(&styles, indicator), -200.0);
    assert_eq!(transition_ms(&styles, indicator), 0.0);
    app.press("id:more").unwrap();
    app.run_for(Duration::from_millis(16)).unwrap();
    assert!((shift(&styles, indicator) + 80.0).abs() < 0.01);
    assert!(transition_ms(&styles, indicator) > 0.0);
}
