//! `Switch` in a headless engine: presses on the track and its label, the
//! keyboard, the disabled state, what screen readers get, pointer and
//! touch sizes, the keyboard focus reaching the track, a scope's tokens
//! reaching its look, and the thumb sliding while a press stretches it.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use nsh_core::{
    Bounds, Checked, Color, MountItem, NodeId, Size as Viewport, TransformKind, ViewStyle,
    platform::Os,
    prelude::*,
    tailwind::state,
    transition::{self, Live},
};
use nsh_engine::EngineConfig;
use nsh_longbridge::{
    ScopeTokens, Size, switch, table, table_body, table_cell, table_row, theme_scope,
};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>(desktop: bool) -> Headless {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = if desktop { Os::MacOs } else { Os::Ios };
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

/// The views directly in `of`, in order.
fn children(app: &Headless, of: NodeId) -> Vec<NodeId> {
    app.screen()
        .layout_nodes()
        .iter()
        .filter(|n| n.parent == of)
        .map(|n| n.id)
        .collect()
}

/// The track of the switch `selector` names: the root's second view, after
/// `nsh/base`'s own track, which it hides.
fn track(app: &Headless, selector: &str) -> NodeId {
    let root = app.screen().id(selector).unwrap();
    children(app, root)[1]
}

fn bounds(app: &Headless, id: NodeId) -> (f32, f32) {
    let layout = app.screen().layout(&format!("view:{id}")).unwrap().unwrap();
    (layout.bounds.size.width.0, layout.bounds.size.height.0)
}

fn fill(app: &Headless, id: NodeId) -> Option<u32> {
    app.screen()
        .view_style(&format!("view:{id}"))
        .unwrap()
        .unwrap()
        .background_color
}

/// A controlled switch, a disabled one that is on, and a track alone.
#[component]
fn Switches() -> impl IntoElement {
    let wifi = signal(false);
    let disabled = signal(0u32);
    view()
        .items_start()
        .child(
            switch()
                .checked(move || wifi.get())
                .on_change(move |checked: &bool| wifi.set(*checked))
                .child("Wi-Fi"),
        )
        .child(
            switch()
                .disabled(true)
                .checked(true)
                .on_change(move |_: &bool| disabled.update(|n| *n += 1))
                .child("Managed"),
        )
        .child(switch().accessibility_label("Airplane mode"))
        .child(text(move || {
            format!("wifi:{} disabled:{}", wifi.get(), disabled.get())
        }))
}

#[test]
fn a_press_on_the_label_reports_the_next_value() {
    let mut app = start::<Switches>(true);
    app.press("text:Wi-Fi").unwrap();
    app.wait_for("text:wifi:true disabled:0").unwrap();
    app.press("text:Wi-Fi").unwrap();
    app.wait_for("text:wifi:false disabled:0").unwrap();
}

#[test]
fn space_toggles_the_focused_switch() {
    let mut app = start::<Switches>(true);
    app.press_key("Tab").unwrap();
    app.press_key("Space").unwrap();
    app.wait_for("text:wifi:true disabled:0").unwrap();
}

#[test]
fn a_disabled_switch_does_not_change() {
    let mut app = start::<Switches>(true);
    assert!(!app.screen().enabled("role:switch[Managed]").unwrap());
    let _ = app.press("text:Managed");
    app.press("text:Wi-Fi").unwrap();
    app.wait_for("text:wifi:true disabled:0").unwrap();
    let style = app
        .screen()
        .view_style("role:switch[Managed]")
        .unwrap()
        .unwrap();
    assert_eq!(style.opacity, 0.5);
}

#[test]
fn screen_readers_get_the_role_and_states() {
    let mut app = start::<Switches>(true);
    let screen = app.screen();
    assert_eq!(
        screen
            .accessibility_state("role:switch[Wi-Fi]")
            .unwrap()
            .checked,
        Some(Checked::False)
    );
    let managed = screen.accessibility_state("role:switch[Managed]").unwrap();
    assert!(managed.disabled);
    assert_eq!(managed.checked, Some(Checked::True));
    assert!(screen.matches("role:switch[Airplane mode]").unwrap());
    app.press("text:Wi-Fi").unwrap();
    app.wait_for("text:wifi:true disabled:0").unwrap();
    assert_eq!(
        app.screen()
            .accessibility_state("role:switch[Wi-Fi]")
            .unwrap()
            .checked,
        Some(Checked::True)
    );
}

#[test]
fn the_track_follows_the_value_and_disabled_keeps_it() {
    let mut app = start::<Switches>(true);
    let off = fill(&app, track(&app, "role:switch[Wi-Fi]"));
    let on = fill(&app, track(&app, "role:switch[Managed]"));
    assert_ne!(off, on);
    app.press("text:Wi-Fi").unwrap();
    app.wait_for("text:wifi:true disabled:0").unwrap();
    assert_eq!(fill(&app, track(&app, "role:switch[Wi-Fi]")), on);
}

/// A medium switch and an extra small one.
#[component]
fn Sizes() -> impl IntoElement {
    view()
        .items_start()
        .child(switch().child("Medium"))
        .child(switch().size(Size::Xs).child("Small"))
}

#[test]
fn touch_screens_get_larger_tracks() {
    let desktop = start::<Sizes>(true);
    assert_eq!(
        bounds(&desktop, track(&desktop, "role:switch[Medium]")),
        (32.0, 18.0)
    );
    assert_eq!(
        bounds(&desktop, track(&desktop, "role:switch[Small]")),
        (24.0, 14.0)
    );
    let medium = track(&desktop, "role:switch[Medium]");
    assert_eq!(
        bounds(&desktop, children(&desktop, medium)[0]),
        (16.0, 16.0)
    );
    let touch = start::<Sizes>(false);
    assert_eq!(
        bounds(&touch, track(&touch, "role:switch[Medium]")),
        (40.0, 22.0)
    );
    assert_eq!(
        bounds(&touch, track(&touch, "role:switch[Small]")),
        (32.0, 18.0)
    );
}

/// A switch whose track turns blue while the switch's keyboard focus
/// shows, through the group the library names `nlb-switch`.
#[component]
fn Focus() -> impl IntoElement {
    view().child(
        switch()
            .track_style(|s| {
                s.group_focus_visible_named("nlb-switch", |s| {
                    s.bg(Color::parse("#2563eb").unwrap())
                })
            })
            .child("Focus me"),
    )
}

#[test]
fn the_keyboard_focus_reaches_the_track() {
    let mut app = start::<Focus>(true);
    let id = track(&app, "role:switch[Focus me]");
    let blue = Some(Color::parse("#2563eb").unwrap().0);
    assert_ne!(fill(&app, id), blue);
    app.press_key("Tab").unwrap();
    assert_eq!(fill(&app, id), blue);
}

/// The same switch, on, outside and inside a scope that changes
/// `switch-checked`.
#[component]
fn Scoped() -> impl IntoElement {
    view().child(switch().checked(true).child("Outside")).child(
        theme_scope()
            .tokens(ScopeTokens::new().set("switch-checked", "#2563eb"))
            .child(switch().checked(true).child("Inside")),
    )
}

#[test]
fn a_scope_token_reaches_the_track() {
    let app = start::<Scoped>(true);
    let blue = Some(Color::parse("#2563eb").unwrap().0);
    assert_eq!(fill(&app, track(&app, "role:switch[Inside]")), blue);
    assert_ne!(fill(&app, track(&app, "role:switch[Outside]")), blue);
}

/// A table row: a name, and a switch in a cell of its own width.
#[component]
fn InATable() -> impl IntoElement {
    view().w(px(400.0)).child(
        table().accessibility_label("Flags").child(
            table_body().child(
                table_row().child(table_cell().child("new-checkout")).child(
                    table_cell()
                        .test_id("cell")
                        .app_class(Some("flex-none".into()))
                        .child(switch().size(Size::Sm).accessibility_label("new-checkout")),
                ),
            ),
        ),
    )
}

/// A switch in a `TableCell` is centered on the row (in the cell's text it
/// stood on the baseline, 2.5 high), and the cell keeps its padding on both
/// sides.
#[test]
fn a_switch_in_a_table_cell_is_centered_on_the_row() {
    let app = start::<InATable>(true);
    let at = |selector: &str| app.screen().layout(selector).unwrap().unwrap().bounds;
    let cell = at("id:cell");
    let root = at("role:switch[new-checkout]");
    let middle = |b: nsh_core::geometry::Bounds<Points>| b.origin.y.0 + b.size.height.0 / 2.0;
    assert!(
        (middle(root) - middle(cell)).abs() <= 0.5,
        "centered: {:?} in {:?}",
        root,
        cell
    );
    let start_pad = root.origin.x.0 - cell.origin.x.0;
    let end_pad = cell.origin.x.0 + cell.size.width.0 - (root.origin.x.0 + root.size.width.0);
    assert!(start_pad > 0.0, "start padding kept");
    assert_eq!(start_pad, end_pad, "end padding kept");
}

/// A switch outside and inside a scope that gives its label its own text
/// size.
#[component]
fn Typed() -> impl IntoElement {
    view().child(switch().child("Plain")).child(
        theme_scope()
            .tokens(ScopeTokens::new().set("switch-label-font-size-md", "18px"))
            .child(switch().child("Large")),
    )
}

#[test]
fn a_scope_gives_the_label_its_own_text_size() {
    let app = start::<Typed>(true);
    let font = |label: &str| {
        app.screen()
            .span_style(&format!("text:{label}"))
            .unwrap()
            .font_size
            .0
    };
    assert_eq!(font("Plain"), 14.0);
    assert_eq!(font("Large"), 18.0);
}

/// The thumb of the switch `selector` names.
fn thumb(app: &Headless, selector: &str) -> NodeId {
    children(app, track(app, selector))[0]
}

type Styles = Arc<Mutex<HashMap<NodeId, ViewStyle>>>;

/// [`start`] on a desktop, keeping each view's last style as the platforms
/// get it.
fn start_watching<C: Component<Props = ()>>() -> (Headless, Styles) {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = Os::MacOs;
    let mut app = Headless::start(config).unwrap();
    let styles = Styles::default();
    let seen = styles.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::ViewStyle { id, style } = item {
                seen.lock().unwrap().insert(*id, (**style).clone());
            }
        }
    });
    app.first_render().unwrap();
    (app, styles)
}

/// Where a view drawn with `old` and given `new` is `at` ms into the
/// change, as the platforms animate it (`nsh_core::transition`): its
/// transform's steps.
fn transform_at(old: &ViewStyle, new: &ViewStyle, at: f64) -> Vec<(TransformKind, f32)> {
    let mut style = Box::new(new.clone());
    let mut live = Live::default();
    if let Some(restyle) = transition::restyle(old, &mut style, false) {
        live.restyle(restyle);
    }
    let mut frame = Bounds::default();
    live.step(0.0, &mut frame, &mut style);
    live.step(at, &mut frame, &mut style);
    style
        .transform
        .ops()
        .iter()
        .map(|o| (o.kind, o.value))
        .collect()
}

fn step(steps: &[(TransformKind, f32)], kind: TransformKind) -> Option<f32> {
    steps.iter().find(|(k, _)| *k == kind).map(|(_, v)| *v)
}

/// A press reports the pressed state before the toggle and the release
/// after it, or, for a trackpad tap, both in the same change as the toggle:
/// the thumb slides through all of them, rather than jumping when its
/// stretch comes or goes in the same change as its travel.
#[test]
fn the_thumb_slides_when_its_stretch_changes_with_the_value() {
    let (mut app, styles) = start_watching::<Switches>();
    let root = app.screen().id("role:switch[Wi-Fi]").unwrap();
    let thumb = thumb(&app, "role:switch[Wi-Fi]");
    let style = || styles.lock().unwrap()[&thumb].clone();
    let travel = |s: &ViewStyle| step(&transform_at(s, s, 0.0), TransformKind::TranslateX);
    let off = style();
    assert_eq!(travel(&off), Some(0.0));

    // A tap: pressed and toggled in one change.
    app.engine().control().set_states(root, state::PRESSED);
    app.press("text:Wi-Fi").unwrap();
    app.wait_for("text:wifi:true disabled:0").unwrap();
    let held_on = style();
    let end = travel(&held_on).unwrap();
    assert!(end > 0.0, "on, the thumb rests at the end");
    let mid = transform_at(&off, &held_on, 75.0);
    let x = step(&mid, TransformKind::TranslateX).unwrap();
    assert!(
        x > 0.0 && x < end,
        "halfway, the thumb is on its way: {mid:?}"
    );
    let scale = step(&mid, TransformKind::ScaleX).unwrap();
    assert!(scale > 1.0 && scale < 1.25, "and stretching: {mid:?}");

    // The release: the stretch eases back, the thumb stays at the end.
    app.engine().control().set_states(root, 0);
    app.wait(Duration::from_millis(16)).unwrap();
    let on = style();
    assert_ne!(on.transform, held_on.transform);
    let mid = transform_at(&held_on, &on, 75.0);
    assert_eq!(step(&mid, TransformKind::TranslateX), Some(end));
    let scale = step(&mid, TransformKind::ScaleX).unwrap();
    assert!(
        scale > 1.0 && scale < 1.25,
        "the stretch eases back: {mid:?}"
    );

    // Held, then released with the toggle: the thumb slides back.
    app.engine().control().set_states(root, state::PRESSED);
    app.wait(Duration::from_millis(16)).unwrap();
    let held = style();
    app.engine().control().set_states(root, 0);
    app.press("text:Wi-Fi").unwrap();
    app.wait_for("text:wifi:false disabled:0").unwrap();
    let x = step(
        &transform_at(&held, &style(), 75.0),
        TransformKind::TranslateX,
    )
    .unwrap();
    assert!(x > 0.0 && x < end, "the thumb slides back: {x}");
}
