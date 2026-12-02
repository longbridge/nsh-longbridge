//! `Alert` in a headless engine: its padding, the columns for an icon and
//! an action (only with one), the action spanning the text's rows, the
//! colors of each variant, its role and live region, a scope's tokens
//! reaching it, and its TSX face.

mod common;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use common::{bounds, css, fill, light, start, start_tsx};
use nsh_core::{
    Accessibility, AccessibilityRole, LiveRegion, MountItem, NodeId, Size as Viewport,
    platform::Os, prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_longbridge::{
    AlertVariant, IconName, ScopeTokens, Size, alert, alert_action, alert_description, alert_title,
    button,
    components::alert::{
        ALERT_DESCRIPTION_FOREGROUND, ALERT_DESTRUCTIVE_DESCRIPTION_FOREGROUND,
        ALERT_DESTRUCTIVE_FOREGROUND, ALERT_FOREGROUND,
    },
    theme::semantic::CARD,
    theme_scope,
};
use nsh_testing::Headless;

/// Alerts with and without an icon and an action, a destructive one, and
/// one in a scope, each 400 wide.
#[component]
fn Alerts() -> impl IntoElement {
    view()
        .items_start()
        .w(px(400.0))
        .gap(px(16.0))
        .child(
            alert()
                .test_id("full")
                .icon(Some(IconName::Info))
                .child(alert_title().test_id("full-title").child("Heads up"))
                .child(
                    alert_description()
                        .test_id("full-description")
                        .child("You can add components to your app.")
                        .child(text("Second paragraph")),
                ),
        )
        .child(
            alert()
                .test_id("bare")
                .child(alert_title().test_id("bare-title").child("No icon")),
        )
        .child(
            alert()
                .test_id("action")
                .icon(Some(IconName::Info))
                .child(
                    alert_title()
                        .test_id("action-title")
                        .child("With an action"),
                )
                .child(
                    alert_description()
                        .test_id("action-description")
                        .child("Spans both rows"),
                )
                .child(
                    alert_action()
                        .test_id("action-part")
                        .child(button().size(Size::Xs).child("Undo")),
                ),
        )
        .child(
            alert()
                .test_id("short")
                .child(alert_title().child("One row"))
                .child(
                    alert_action()
                        .test_id("short-action")
                        .child(button().child("Retry")),
                ),
        )
        .child(
            alert()
                .test_id("destructive")
                .variant(AlertVariant::Destructive)
                .icon(Some(IconName::OctagonX))
                .child(alert_title().child("Payment failed"))
                .child(alert_description().child("Your card was declined.")),
        )
        .child(
            theme_scope()
                .w_full()
                .tokens(
                    ScopeTokens::new()
                        .set("alert", "#2563eb")
                        .set("alert-foreground", "#e11d48")
                        .set("alert-padding-x", 8),
                )
                .child(
                    alert()
                        .test_id("scoped")
                        .child(alert_title().test_id("scoped-title").child("Scoped"))
                        .child(view().child(text("App text"))),
                ),
        )
}

#[test]
fn the_icon_has_a_column_and_the_text_starts_after_it() {
    let app = start::<Alerts>(true);
    let alert = bounds(&app, "id:full");
    let title = bounds(&app, "id:full-title");
    let description = bounds(&app, "id:full-description");
    // The edge (1), `alert-padding-x` (16), the icon (16), `alert-gap` (12).
    assert_eq!(title.origin.x.0 - alert.origin.x.0, 45.0);
    assert_eq!(description.origin.x.0, title.origin.x.0);
    // The text column fills the rest.
    assert_eq!(title.size.width.0, 400.0 - 45.0 - 17.0);
    // The edge and `alert-padding-y` (12) above the title; one 20 line;
    // `alert-title-gap` (2) to the description.
    assert_eq!(title.origin.y.0 - alert.origin.y.0, 13.0);
    assert_eq!(title.size.height.0, 20.0);
    assert_eq!(
        description.origin.y.0 - (title.origin.y.0 + title.size.height.0),
        2.0
    );
    // Two paragraphs, `alert-description-gap` (4) apart.
    assert_eq!(description.size.height.0, 44.0);
    let bottom = alert.origin.y.0 + alert.size.height.0;
    assert_eq!(
        bottom - (description.origin.y.0 + description.size.height.0),
        13.0
    );
}

#[test]
fn without_an_icon_there_is_no_column_and_no_gap() {
    let app = start::<Alerts>(true);
    let alert = bounds(&app, "id:bare");
    let title = bounds(&app, "id:bare-title");
    assert_eq!(title.origin.x.0 - alert.origin.x.0, 17.0);
    assert_eq!(title.size.width.0, 400.0 - 34.0);
    // One row: 20 and the padding.
    assert_eq!(alert.size.height.0, 20.0 + 26.0);
}

#[test]
fn the_action_has_a_column_at_the_end_across_the_text() {
    let app = start::<Alerts>(true);
    let alert = bounds(&app, "id:action");
    let action = bounds(&app, "id:action-part");
    let title = bounds(&app, "id:action-title");
    let description = bounds(&app, "id:action-description");
    // At the end, inside the padding, at the title's top.
    let end = alert.origin.x.0 + alert.size.width.0 - 17.0;
    assert_eq!(action.origin.x.0 + action.size.width.0, end);
    assert_eq!(action.origin.y.0, title.origin.y.0);
    // The text ends `alert-gap` before it.
    assert_eq!(
        title.origin.x.0 + title.size.width.0,
        action.origin.x.0 - 12.0
    );
    assert_eq!(description.size.width.0, title.size.width.0);
    // The two rows (42) are taller than an `xs` button (24): the action
    // adds no height.
    assert_eq!(alert.size.height.0, 42.0 + 26.0);
}

#[test]
fn an_action_beside_a_title_alone_adds_no_row() {
    let app = start::<Alerts>(true);
    let alert = bounds(&app, "id:short");
    let action = bounds(&app, "id:short-action");
    // The `md` button (32) is the row: no second row and gap beneath it.
    assert_eq!(action.size.height.0, 32.0);
    assert_eq!(alert.size.height.0, 32.0 + 26.0);
}

#[test]
fn each_variant_colors_its_title_and_description() {
    let app = start::<Alerts>(true);
    let color = |words: &str| {
        Some(
            app.screen()
                .span_style(&format!("text:{words}"))
                .unwrap()
                .color
                .0,
        )
    };
    assert_eq!(color("Heads up"), light(ALERT_FOREGROUND));
    assert_eq!(
        color("You can add components to your app."),
        light(ALERT_DESCRIPTION_FOREGROUND)
    );
    // An element child of the description takes its text styles too.
    assert_eq!(
        color("Second paragraph"),
        light(ALERT_DESCRIPTION_FOREGROUND)
    );
    assert_eq!(color("Payment failed"), light(ALERT_DESTRUCTIVE_FOREGROUND));
    assert_eq!(
        color("Your card was declined."),
        light(ALERT_DESTRUCTIVE_DESCRIPTION_FOREGROUND)
    );
    assert_ne!(
        light(ALERT_DESTRUCTIVE_FOREGROUND),
        light(ALERT_DESTRUCTIVE_DESCRIPTION_FOREGROUND)
    );
}

#[test]
fn the_fill_is_card_and_a_scope_reaches_it() {
    let app = start::<Alerts>(true);
    assert_eq!(fill(&app, "id:full"), light(CARD));
    assert_eq!(fill(&app, "id:scoped"), css("#2563eb"));
    let alert = bounds(&app, "id:scoped");
    let title = bounds(&app, "id:scoped-title");
    assert_eq!(title.origin.x.0 - alert.origin.x.0, 9.0);
    // The app's own text inside takes `alert-foreground`.
    let color = app.screen().span_style("text:App text").unwrap().color;
    assert_eq!(Some(color.0), css("#e11d48"));
}

/// Alerts heard at once, when idle, and not by themselves.
#[component]
fn Announced() -> impl IntoElement {
    let role = signal(AccessibilityRole::Summary);
    view()
        .w(px(400.0))
        .child(
            alert()
                .test_id("assertive")
                .icon(Some(IconName::TriangleAlert))
                .child(alert_title().child("Offline"))
                .child(alert_description().child("Changes are saved when you reconnect.")),
        )
        .child(
            alert()
                .test_id("polite")
                .role(move || Some(role.get()))
                .child(alert_title().child("Synced")),
        )
        .child(
            alert()
                .test_id("quiet")
                .role(Some(AccessibilityRole::None))
                .child(alert_title().child("Read-only")),
        )
        .child(
            view()
                .on_press(move || role.set(AccessibilityRole::Alert))
                .child(text("Urgent")),
        )
}

/// The accessibility props of each view, as the host last got them.
type Props = Arc<Mutex<HashMap<NodeId, Accessibility>>>;

fn start_announced() -> (Headless, Props) {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<Announced>())
    };
    config.environment.os = Os::MacOs;
    let mut app = Headless::start(config).unwrap();
    let props = Props::default();
    let seen = props.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::ViewProps { id, props } = item {
                seen.lock()
                    .unwrap()
                    .insert(*id, props.accessibility.clone());
            }
        }
    });
    app.first_render().unwrap();
    (app, props)
}

#[test]
fn an_alert_is_heard_at_once_when_idle_or_not_by_itself() {
    let (mut app, props) = start_announced();
    let live = |app: &Headless, name: &str| {
        let id = app.screen().id(&format!("id:{name}")).unwrap();
        let a = props.lock().unwrap()[&id].clone();
        (a.role, a.live_region)
    };
    assert_eq!(
        live(&app, "assertive"),
        (AccessibilityRole::Alert, LiveRegion::Assertive)
    );
    assert_eq!(
        live(&app, "polite"),
        (AccessibilityRole::Summary, LiveRegion::Polite)
    );
    assert_eq!(
        live(&app, "quiet"),
        (AccessibilityRole::None, LiveRegion::None)
    );
    // The alert reads its title and description; the icon is not read.
    assert!(app.screen().matches("role:alert").unwrap());
    assert!(app.shows("Offline"));
    assert!(app.shows("Changes are saved when you reconnect."));
    app.press("text:Urgent").unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(
        live(&app, "polite"),
        (AccessibilityRole::Alert, LiveRegion::Assertive)
    );
}

#[test]
fn tsx_takes_the_icon_variant_role_and_parts() {
    let app = start_tsx("tests/tsx/alert.tsx", true);
    let alert = bounds(&app, "id:tsx");
    let title = bounds(&app, "text:Payment failed");
    assert_eq!(title.origin.x.0 - alert.origin.x.0, 45.0);
    let color = app
        .screen()
        .span_style("text:Payment failed")
        .unwrap()
        .color;
    assert_eq!(Some(color.0), light(ALERT_DESTRUCTIVE_FOREGROUND));
    assert!(app.screen().matches("id:update").unwrap());
    assert!(app.screen().matches("role:summary").unwrap());
}
