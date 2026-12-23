//! Theme scopes in a headless engine: `provide_theme_scope` giving a
//! component's subtree other tokens without a view of its own, one shared
//! table reaching every instance, nesting with `ThemeScope`, a forced
//! appearance, and a change of the table reaching what read it.

mod common;

use std::sync::LazyLock;

use common::{css, fill, light, start};
use nsh_core::{NodeId, prelude::*};
use nsh_longbridge::{
    BadgeVariant, ScopeTokens, ThemeAppearance, badge, button,
    components::badge::{BADGE_DEFAULT, BADGE_SECONDARY},
    provide_theme_scope, provide_theme_scope_with, theme_scope,
};
use nsh_testing::Headless;

const BLUE: &str = "#2563eb";
const ROSE: &str = "#e11d48";
const GREEN: &str = "#16a34a";

/// The table every [`Wrapped`] badge of the first test reads.
static SHARED: LazyLock<ScopeTokens> = LazyLock::new(|| ScopeTokens::new().set("primary", BLUE));

#[derive(Debug, Clone, PartialEq, Props)]
struct WrappedProps {
    #[prop(default)]
    variant: Prop<BadgeVariant>,
    #[prop(default)]
    tokens: Prop<ScopeTokens>,
    appearance: Prop<Option<ThemeAppearance>>,
}

/// Another library's badge: this library's `Badge` with a scope of its own,
/// passed on from its props, and no view around it.
#[component]
fn Wrapped(props: WrappedProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_theme_scope_with(props.tokens, props.appearance);
    badge().variant(props.variant).child("Wrapped")
}

/// Another library's badge that always reads [`SHARED`].
#[component]
fn SharedBadge() -> impl IntoElement {
    provide_theme_scope(SHARED.clone());
    badge().child("Shared")
}

/// Another library's badge that is always dark.
#[component]
fn DarkBadge() -> impl IntoElement {
    provide_theme_scope_with(ScopeTokens::new(), ThemeAppearance::Dark);
    badge().child("Dark")
}

/// Badges reading one shared table, in a row, beside a plain one.
#[component]
fn Shared() -> impl IntoElement {
    view()
        .test_id("row")
        .flex_row()
        .child(shared_badge().test_id("a"))
        .child(shared_badge().test_id("b"))
        .child(wrapped().test_id("c").tokens(SHARED.clone()))
        .child(badge().test_id("plain").child("Plain"))
}

/// The view `selector`'s layout sits in.
fn parent(app: &Headless, selector: &str) -> NodeId {
    let id = app.screen().id(selector).unwrap();
    app.screen()
        .layout_nodes()
        .into_iter()
        .find(|n| n.id == id)
        .unwrap_or_else(|| panic!("no layout for {selector}"))
        .parent
}

#[test]
fn a_shared_table_reaches_every_instance_without_a_view() {
    let app = start::<Shared>(true);
    let row = app.screen().id("row").unwrap();
    for id in ["a", "b", "c"] {
        assert_eq!(fill(&app, id), css(BLUE), "{id}");
        // The badge is the row's child: the scope added no layout node.
        assert_eq!(parent(&app, id), row, "{id}");
    }
    assert_eq!(fill(&app, "plain"), light(BADGE_DEFAULT));
    assert_ne!(light(BADGE_DEFAULT), css(BLUE));
}

/// Wrapped badges inside a `ThemeScope` that sets `primary` and
/// `badge-secondary`.
#[component]
fn Nested() -> impl IntoElement {
    theme_scope()
        .tokens(
            ScopeTokens::new()
                .set("primary", ROSE)
                .set("badge-secondary", GREEN),
        )
        .child(
            view()
                .child(badge().test_id("outer").child("Outer"))
                .child(
                    wrapped()
                        .test_id("inner")
                        .tokens(ScopeTokens::new().set("primary", BLUE)),
                )
                .child(
                    wrapped()
                        .test_id("inner-secondary")
                        .variant(BadgeVariant::Secondary)
                        .tokens(ScopeTokens::new().set("primary", BLUE)),
                )
                .child(wrapped().test_id("inner-empty")),
        )
}

#[test]
fn it_nests_with_theme_scope_the_inner_one_winning() {
    let app = start::<Nested>(true);
    assert_eq!(fill(&app, "outer"), css(ROSE));
    // The inner scope's `primary` wins, and reaches the derived
    // `badge-default`.
    assert_eq!(fill(&app, "inner"), css(BLUE));
    // The outer scope's other values stay.
    assert_eq!(fill(&app, "inner-secondary"), css(GREEN));
    // An empty inner scope is the outer one.
    assert_eq!(fill(&app, "inner-empty"), css(ROSE));
}

/// A `ThemeScope` with a fallback (a preset's `badge-secondary`), a badge
/// under it, one in a scope inside that sets the token, and one in a scope
/// inside with a fallback of its own.
#[component]
fn Preset() -> impl IntoElement {
    let secondary = |id: &'static str| {
        badge()
            .test_id(id)
            .variant(BadgeVariant::Secondary)
            .child(id)
    };
    theme_scope()
        .fallback(ScopeTokens::new().set("badge-secondary", GREEN))
        .child(
            view()
                .child(secondary("preset"))
                .child(
                    theme_scope()
                        .tokens(ScopeTokens::new().set("badge-secondary", ROSE))
                        .child(secondary("set")),
                )
                .child(
                    theme_scope()
                        .fallback(ScopeTokens::new().set("badge-secondary", BLUE))
                        .child(secondary("inner-preset")),
                ),
        )
}

#[test]
fn a_fallback_reaches_what_no_scope_and_no_app_theme_sets() {
    let app = start::<Preset>(true);
    assert_eq!(fill(&app, "preset"), css(GREEN));
    assert_eq!(fill(&app, "set"), css(ROSE));
    assert_eq!(fill(&app, "inner-preset"), css(BLUE));
}

/// Wrapped badges forcing the dark appearance, and one inside a dark
/// `ThemeScope` that forces none.
#[component]
fn Forced() -> impl IntoElement {
    view()
        .child(dark_badge().test_id("dark"))
        .child(
            wrapped()
                .test_id("dark-prop")
                .appearance(ThemeAppearance::Dark),
        )
        .child(
            theme_scope()
                .appearance(Some(ThemeAppearance::Dark))
                .child(
                    wrapped()
                        .test_id("kept")
                        .variant(BadgeVariant::Secondary)
                        .tokens(ScopeTokens::new().set("radius", 0)),
                )
                .child(
                    wrapped()
                        .test_id("light")
                        .variant(BadgeVariant::Secondary)
                        .appearance(Some(ThemeAppearance::Light)),
                ),
        )
}

#[test]
fn it_forces_an_appearance_or_keeps_the_one_around_it() {
    let app = start::<Forced>(true);
    let dark = |token| {
        let tokens = nsh_base::Theme::default().into_tokens();
        let c = nsh_longbridge::theme::resolve_color_in(&tokens, &[], true, token);
        Some(nsh_core::Color::from(c.dark).0)
    };
    assert_eq!(fill(&app, "dark"), dark(BADGE_DEFAULT));
    assert_eq!(fill(&app, "dark-prop"), dark(BADGE_DEFAULT));
    assert_ne!(dark(BADGE_DEFAULT), light(BADGE_DEFAULT));
    assert_eq!(fill(&app, "kept"), dark(BADGE_SECONDARY));
    assert_ne!(dark(BADGE_SECONDARY), light(BADGE_SECONDARY));
    assert_eq!(fill(&app, "light"), light(BADGE_SECONDARY));
}

/// A wrapped badge whose table is a signal, and a button changing it.
#[component]
fn Changing() -> impl IntoElement {
    let tokens = signal(ScopeTokens::new().set("primary", BLUE));
    view()
        .child(wrapped().test_id("badge").tokens(tokens))
        .child(
            button()
                .on_press(move |_: &_| tokens.set(ScopeTokens::new().set("primary", ROSE)))
                .child("Rose"),
        )
}

#[test]
fn a_changed_table_reaches_what_read_it() {
    let mut app = start::<Changing>(true);
    assert_eq!(fill(&app, "badge"), css(BLUE));
    app.press("role:button[Rose]").unwrap();
    assert_eq!(fill(&app, "badge"), css(ROSE));
}

thread_local! {
    /// The theme [`Kept`] provided, kept past its subtree (on the engine's
    /// thread).
    static KEPT: std::cell::Cell<Option<nsh_longbridge::theme::Theme>> = const { std::cell::Cell::new(None) };
}

/// What [`TakenDown`]'s "Read" button read from the kept theme: `radius`,
/// `duration`, `primary` and the forced appearance.
type Reading = (Points, f32, AdaptiveColor, Option<ThemeAppearance>);

static READINGS: std::sync::Mutex<Vec<Reading>> = std::sync::Mutex::new(Vec::new());

/// A dark scope with other tokens, whose theme is kept outside it, as work
/// that outlives a subtree (a binding run as a page is taken down, a timer)
/// holds one.
#[component]
fn Kept() -> impl IntoElement {
    let t = provide_theme_scope_with(
        ScopeTokens::new()
            .set("radius", 0)
            .set("duration", 0)
            .set("primary", ROSE),
        ThemeAppearance::Dark,
    );
    KEPT.with(|k| k.set(Some(t)));
    badge().child("Kept")
}

/// [`Kept`], a button taking it down, and one reading the kept theme.
#[component]
fn TakenDown() -> impl IntoElement {
    use nsh_longbridge::theme::{
        seeds::{DURATION, RADIUS},
        semantic::PRIMARY,
    };
    let shown = signal(true);
    let read = move |_: &_| {
        let t = KEPT.with(|k| k.get()).expect("the scope's theme");
        let reading = (
            t.length(RADIUS),
            t.number(DURATION),
            t.color(PRIMARY),
            t.forced_appearance(),
        );
        READINGS.lock().unwrap().push(reading);
    };
    view()
        .child(
            button()
                .on_press(move |_: &_| shown.set(false))
                .child("Take down"),
        )
        .child(button().on_press(read).child("Read"))
        .child(dynamic(move || shown.get().then(kept)))
}

/// A theme kept past its scope (the scope's owner disposed) reads the
/// app's tokens: no panic, which on the web stops the app.
#[test]
fn a_theme_read_after_its_scope_is_gone_reads_the_app_tokens() {
    use std::sync::atomic::Ordering;

    use nsh_longbridge::theme::{
        seeds::{DURATION, RADIUS},
        semantic::PRIMARY,
    };
    let disposed = common::disposed_reads();
    let mut app = start::<TakenDown>(true);
    app.press("role:button[Read]").unwrap();
    app.press("role:button[Take down]").unwrap();
    assert!(!app.screen().matches("text:Kept").unwrap());
    app.press("role:button[Read]").unwrap();
    let readings = READINGS.lock().unwrap().clone();
    assert_eq!(disposed.load(Ordering::SeqCst), 0);
    assert_eq!(readings.len(), 2, "both reads ran: {readings:?}");

    // In the scope: its values and its appearance.
    let (radius, duration, primary, forced) = readings[0];
    assert_eq!(radius, px(0.0));
    assert_eq!(duration, 0.0);
    assert_eq!(Some(nsh_core::Color::from(primary.dark).0), css(ROSE));
    assert_eq!(forced, Some(ThemeAppearance::Dark));

    // The scope gone: the app's tokens.
    let tokens = nsh_base::Theme::default().into_tokens();
    let (radius, duration, primary, forced) = readings[1];
    assert_eq!(radius, px(common::length(RADIUS)));
    assert_eq!(
        duration,
        nsh_longbridge::theme::resolve_number_in(&tokens, &[], true, DURATION)
    );
    assert_eq!(
        primary,
        nsh_longbridge::theme::resolve_color_in(&tokens, &[], true, PRIMARY)
    );
    assert_eq!(forced, None);
}
