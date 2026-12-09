//! `HoverCard` in a headless engine: on a desktop the pointer resting on
//! its trigger opens it after its delay and leaving closes it after its
//! own, a library `Button` as the trigger included, while the keyboard
//! focus and a press open nothing; Escape closes it; the events pass
//! through, `onOpenChange` before the state changes; a controlled card
//! waits for the app; the popup surface reaches the card at its width; a
//! scope around the trigger reaches it; its entrance slides from the side
//! it went on; a tooltip inside it shows, and one beside its trigger
//! shows while it closes and after. On a phone a press on the trigger, a library `Button`
//! from TSX included, opens and closes it, and the trigger says so.

mod common;

use std::time::Duration;

use common::{bounds, light, start, watch_styles};
use nsh_core::{MountItem, NodeId, prelude::*};
use nsh_longbridge::{
    HoverCardEvent, ScopeTokens, ThemeAppearance, button, hover_card, theme::semantic::POPOVER,
    theme_scope, tooltip,
};
use nsh_testing::Headless;

/// The `onOpenChange`, `onOpen` and `onClose` a card heard, in order.
fn logged(log: Signal<Vec<String>>) -> impl Fn(&HoverCardEvent) + 'static {
    move |e: &HoverCardEvent| {
        let entry = match e {
            HoverCardEvent::OpenChange(open, reason) => format!("change:{open}:{reason:?}"),
            HoverCardEvent::Open => "open".into(),
            HoverCardEvent::Close => "close".into(),
            HoverCardEvent::Position(..) => return,
        };
        log.update(|l| l.push(entry));
    }
}

/// A mention whose card previews a profile, a place away from it, and
/// what the card reported.
#[component]
fn Basic() -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    let on = logged(log);
    let on_open = logged(log);
    let on_close = logged(log);
    view()
        .pt(px(100.0))
        .pl(px(100.0))
        .items_start()
        .child(
            hover_card()
                .on_open_change(move |e: &HoverCardEvent| on(e))
                .on_open(move || on_open(&HoverCardEvent::Open))
                .on_close(move || on_close(&HoverCardEvent::Close))
                .trigger(
                    view()
                        .test_id("trigger")
                        .focusable(true)
                        .w(px(80.0))
                        .h(px(24.0))
                        .child(text("@ada")),
                )
                .child(view().test_id("content").child(text("Ada Lovelace"))),
        )
        .child(view().test_id("away").h(px(200.0)).w(px(400.0)))
        .child(text(move || format!("log:{}", log.get().join(","))))
}

#[test]
fn resting_the_pointer_opens_it_and_leaving_closes_it() {
    let mut app = start::<Basic>(true);
    app.hover("id:trigger").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(!app.shows("Ada Lovelace"), "not before 600 ms");
    app.run_for(Duration::from_millis(150)).unwrap();
    assert!(app.shows("Ada Lovelace"));
    // Onto the card: it stays.
    app.hover("id:content").unwrap();
    app.run_for(Duration::from_millis(1000)).unwrap();
    assert!(app.shows("Ada Lovelace"), "kept while the pointer is on it");
    app.hover("id:away").unwrap();
    app.run_for(Duration::from_millis(250)).unwrap();
    assert!(app.shows("Ada Lovelace"), "not before 300 ms");
    app.run_for(Duration::from_millis(600)).unwrap();
    assert!(!app.shows("Ada Lovelace"));
    app.wait_for("text:log:change:true:Hover,open,change:false:Hover,close")
        .unwrap();
}

#[test]
fn escape_closes_it_at_once() {
    let mut app = start::<Basic>(true);
    app.hover("id:trigger").unwrap();
    app.run_for(Duration::from_millis(700)).unwrap();
    assert!(app.shows("Ada Lovelace"));
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Ada Lovelace"));
    app.wait_for("text:log:change:true:Hover,open,change:false:Cancel,close")
        .unwrap();
}

/// The keyboard focus on the trigger opens nothing: what the card shows
/// is reached another way (the spec's "Accessibility").
#[test]
fn the_keyboard_focus_opens_nothing() {
    let mut app = start::<Basic>(true);
    app.press_key("Tab").unwrap();
    app.run_for(Duration::from_millis(1000)).unwrap();
    assert!(!app.shows("Ada Lovelace"));
    assert!(app.shows("log:"), "nothing asked");
}

/// A card whose trigger is a library `Button` counting its presses.
#[component]
fn ButtonTrigger() -> impl IntoElement {
    let pressed = signal(0);
    view()
        .pt(px(100.0))
        .pl(px(100.0))
        .items_start()
        .child(
            hover_card()
                .open_delay(0.0)
                .trigger(
                    button()
                        .on_press(move |_: &_| pressed.update(|n| *n += 1))
                        .child("@ada"),
                )
                .child(text("Ada Lovelace")),
        )
        .child(view().test_id("away").h(px(200.0)).w(px(400.0)))
        .child(text(move || format!("pressed:{}", pressed.get())))
}

/// On a desktop the pointer reaches the slot through a `Button` in it,
/// and the `Button` stays a plain button: its press is its own, and it is
/// announced with no popup.
#[test]
fn on_a_desktop_a_button_trigger_follows_the_pointer_and_keeps_its_press() {
    let mut app = start::<ButtonTrigger>(true);
    let state = app.screen().accessibility_state("role:button").unwrap();
    assert!(!state.has_popup, "no popup announced on a desktop");
    assert_eq!(state.expanded, None);
    app.hover("role:button").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(app.shows("Ada Lovelace"), "the pointer opens it");
    app.hover("id:away").unwrap();
    app.run_for(Duration::from_millis(700)).unwrap();
    assert!(!app.shows("Ada Lovelace"));
    // Pressed from the keyboard: its own press, no card.
    app.press_key("Tab").unwrap();
    app.press_key("Enter").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    app.wait_for("text:pressed:1").unwrap();
    assert!(!app.shows("Ada Lovelace"), "a press opens nothing");
}

/// On a phone, which has no pointer to rest, a press on a library
/// `Button` trigger opens and closes the card (the `Button` takes the
/// press before the slot's view), the `Button`'s own press running too,
/// and it is announced as expanded while open.
#[test]
fn on_a_phone_a_button_trigger_opens_and_closes_it() {
    let mut app = start::<ButtonTrigger>(false);
    let expanded = |app: &Headless| {
        app.screen()
            .accessibility_state("role:button")
            .unwrap()
            .expanded
    };
    assert_eq!(expanded(&app), Some(false));
    app.press("role:button").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Ada Lovelace"));
    assert_eq!(expanded(&app), Some(true));
    app.press("role:button").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Ada Lovelace"));
    assert_eq!(expanded(&app), Some(false));
    app.wait_for("text:pressed:2").unwrap();
}

/// From TSX, on a phone, a library `Button` as the trigger opens and
/// closes it, a button in it is not its trigger, and a plain view still
/// opens its own.
#[test]
fn from_tsx_on_a_phone_a_button_trigger_opens_and_closes_it() {
    let mut app = common::start_tsx("tests/tsx/hover_card.tsx", false);
    app.press("role:button[@ada]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Ada Lovelace"));
    app.press("id:follow").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Ada Lovelace"), "a button in it keeps it open");
    app.press("role:button[@ada]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Ada Lovelace"), "a second press closes it");
    app.wait_for("text:pressed:2").unwrap();
    app.press("id:plain").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("From a view"));
}

/// From TSX, on a desktop, the pointer on a library `Button` trigger opens
/// the card, and a press is the button's own.
#[test]
fn from_tsx_on_a_desktop_a_button_trigger_follows_the_pointer() {
    let mut app = common::start_tsx("tests/tsx/hover_card.tsx", true);
    app.hover("role:button[@ada]").unwrap();
    app.run_for(Duration::from_millis(700)).unwrap();
    assert!(app.shows("Ada Lovelace"));
    app.hover("id:away").unwrap();
    app.run_for(Duration::from_millis(700)).unwrap();
    assert!(!app.shows("Ada Lovelace"));
}

/// A card the app owns, opened and closed only by "Toggle".
#[component]
fn Controlled() -> impl IntoElement {
    let open = signal(false);
    let log = signal(Vec::<String>::new());
    let on = logged(log);
    view()
        .pt(px(100.0))
        .pl(px(100.0))
        .items_start()
        .child(
            hover_card()
                .open(move || Some(open.get()))
                .on_open_change(move |e: &HoverCardEvent| on(e))
                .trigger(view().test_id("trigger").w(px(80.0)).h(px(24.0)))
                .child(text("Ada Lovelace")),
        )
        .child(
            // In the corner, clear of the card that opens below the trigger,
            // so a press reaches it while the card shows.
            view()
                .test_id("toggle")
                .absolute()
                .top(px(0.0))
                .right(px(0.0))
                .w(px(80.0))
                .h(px(24.0))
                .on_press(move || open.update(|o| *o = !*o)),
        )
        .child(text(move || format!("log:{}", log.get().join(","))))
}

#[test]
fn a_controlled_card_shows_what_the_app_says() {
    let mut app = start::<Controlled>(true);
    app.hover("id:trigger").unwrap();
    app.run_for(Duration::from_millis(700)).unwrap();
    app.wait_for("text:log:change:true:Hover").unwrap();
    assert!(!app.shows("Ada Lovelace"), "asked, the app keeps it closed");
    app.press("id:toggle").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Ada Lovelace"));
    app.press("id:toggle").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Ada Lovelace"));
}

/// Content that writes down when it is made, in `log`.
fn noting(log: Signal<Vec<String>>) -> impl IntoElement {
    log.update(|l| l.push("made".into()));
    text("Noted")
}

/// A card whose content writes down when it is made, beside its
/// `onOpenChange`.
#[component]
fn Ordered() -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    view()
        .pt(px(100.0))
        .pl(px(100.0))
        .items_start()
        .child(
            hover_card()
                .open_delay(0.0)
                .trigger(view().test_id("trigger").w(px(80.0)).h(px(24.0)))
                .on_open_change(move |e: &HoverCardEvent| {
                    if let HoverCardEvent::OpenChange(open, _) = e {
                        log.update(|l| l.push(format!("change:{open}")));
                    }
                })
                .child(dynamic(move || noting(log))),
        )
        .child(text(move || format!("log:{}", log.get().join(","))))
}

#[test]
fn open_change_is_reported_before_the_state_changes() {
    let mut app = start::<Ordered>(true);
    app.hover("id:trigger").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    app.wait_for("text:log:change:true,made").unwrap();
}

/// The view the card's panel is: the content's parent.
fn panel(app: &Headless) -> NodeId {
    let content = app.screen().id("id:content").unwrap();
    app.screen()
        .layout_nodes()
        .iter()
        .find(|n| n.id == content)
        .unwrap()
        .parent
}

/// The popup surface: the `popover` fill, `hover-card-width` wide (256),
/// and a shadow (tier 3) that nothing around it clips.
#[test]
fn the_surface_reaches_the_card() {
    let mut app = start::<Basic>(true);
    let styles = watch_styles(&mut app);
    app.hover("id:trigger").unwrap();
    app.run_for(Duration::from_millis(900)).unwrap();
    let panel = panel(&app);
    let nodes = app.screen().layout_nodes();
    let node = nodes.iter().find(|n| n.id == panel).unwrap();
    assert_eq!(node.bounds.size.width.0, 256.0);
    let style = styles.lock().unwrap().get(&panel).cloned().unwrap();
    assert_eq!(Some(style.background_color.0), light(POPOVER));
    let shadows = style
        .effects
        .as_ref()
        .map(|e| e.box_shadows.len())
        .unwrap_or(0);
    assert_eq!(shadows, 2, "tier 3 has two layers: {style:?}");
    let mut at = Some(panel);
    while let Some(id) = at {
        let Some(n) = nodes.iter().find(|n| n.id == id) else {
            break;
        };
        assert!(!n.clips || id == panel, "{id:?} clips the card");
        at = (n.parent != nsh_core::ROOT_ID).then_some(n.parent);
    }
    // Below the trigger, `popover-offset` (4) from it.
    let card = bounds(&app, &format!("view:{panel}"));
    let trigger = bounds(&app, "id:trigger");
    assert_eq!(
        card.origin.y.0,
        trigger.origin.y.0 + trigger.size.height.0 + 4.0
    );
}

/// A card in a dark scope that changes `popover` and `hover-card-width`.
#[component]
fn Scoped() -> impl IntoElement {
    view().pt(px(100.0)).pl(px(100.0)).items_start().child(
        theme_scope()
            .tokens(
                ScopeTokens::new()
                    .set("popover", "#2563eb")
                    .set("hover-card-width", "320"),
            )
            .appearance(ThemeAppearance::Dark)
            .child(
                hover_card()
                    .open_delay(0.0)
                    .trigger(view().test_id("trigger").w(px(80.0)).h(px(24.0)))
                    .child(view().test_id("content").child(text("Inside"))),
            ),
    )
}

#[test]
fn the_scope_around_the_trigger_reaches_the_card() {
    let mut app = start::<Scoped>(true);
    let styles = watch_styles(&mut app);
    app.hover("id:trigger").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let panel = panel(&app);
    let style = styles.lock().unwrap().get(&panel).cloned().unwrap();
    let blue = nsh_core::Color::parse("#2563eb").unwrap().0;
    assert_eq!(style.background_color.0, blue);
    assert_eq!(bounds(&app, &format!("view:{panel}")).size.width.0, 320.0);
}

/// A trigger near the bottom of the window: the card flips above it.
#[component]
fn Flipped() -> impl IntoElement {
    view().pt(px(540.0)).pl(px(100.0)).items_start().child(
        hover_card()
            .open_delay(0.0)
            .trigger(view().test_id("trigger").w(px(80.0)).h(px(24.0)))
            .child(view().test_id("content").h(px(120.0)).child(text("Tall"))),
    )
}

/// The card's entrance starts faded, 8 points toward its trigger from the
/// side it went on: after a flip to the top, from below.
#[test]
fn a_flipped_card_slides_from_the_side_it_went_on() {
    let mut app = start::<Flipped>(true);
    let firsts = std::sync::Arc::new(std::sync::Mutex::new(
        Vec::<(NodeId, nsh_core::ViewStyle)>::new(),
    ));
    let seen = firsts.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::ViewStyle { id, style } = item {
                seen.lock().unwrap().push((*id, (**style).clone()));
            }
        }
    });
    app.hover("id:trigger").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Tall"));
    let content = bounds(&app, "id:content");
    let trigger = bounds(&app, "id:trigger");
    assert!(content.origin.y < trigger.origin.y, "flipped above");
    let panel = panel(&app);
    let popup = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|n| n.id == panel)
        .unwrap()
        .parent;
    let styles = firsts.lock().unwrap();
    let first = styles
        .iter()
        .find(|(id, _)| *id == popup)
        .map(|(_, s)| s.clone())
        .expect("the popup's style");
    assert!(first.opacity < 1.0, "it starts faded: {first:?}");
    let translate_y: f32 = first
        .transform
        .ops()
        .iter()
        .filter(|op| op.kind == nsh_core::TransformKind::TranslateY)
        .map(|op| op.value)
        .sum();
    assert!(translate_y > 0.0, "it starts below its place: {first:?}");
}

/// A card that stays until Escape, with a tooltip on a view inside it.
#[component]
fn TipInside() -> impl IntoElement {
    view().pt(px(100.0)).pl(px(100.0)).items_start().child(
        hover_card()
            .open_delay(0.0)
            .close_delay(f64::INFINITY)
            .trigger(view().test_id("trigger").w(px(80.0)).h(px(24.0)))
            .child(
                view()
                    .test_id("follow")
                    .tooltip(tooltip().delay(0.0).child("Follow them"))
                    .child(text("Follow")),
            ),
    )
}

/// A tooltip inside an open card shows: its content knows it is in a
/// popup, though `nsh/base` places it under its own popup.
#[test]
fn a_tooltip_inside_the_card_shows() {
    let mut app = start::<TipInside>(true);
    app.hover("id:trigger").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Follow"));
    app.hover("id:follow").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Follow them"));
}

/// A card on a mention with its default delays, and a button with a
/// tooltip right after the mention.
#[component]
fn TipBeside() -> impl IntoElement {
    view()
        .pt(px(100.0))
        .pl(px(100.0))
        .flex_row()
        .items_start()
        .child(
            hover_card()
                .trigger(view().test_id("trigger").w(px(80.0)).h(px(24.0)))
                .child(text("Ada Lovelace")),
        )
        .child(
            view()
                .test_id("beside")
                .tooltip(tooltip().delay(0.0).child("Reply"))
                .w(px(80.0))
                .h(px(24.0)),
        )
}

/// On a desktop an open card does not hide the tooltips outside it: the
/// pointer moving from the trigger onto a button beside it shows the
/// button's tooltip while the card still waits out its close delay and
/// exit, and the tooltip stays once the card is gone (the spec's
/// Decisions 6; `nsh/base`'s tooltip would drop a hint asked for while
/// hidden and never show it).
#[test]
fn a_tooltip_beside_shows_while_the_card_closes_and_after() {
    let mut app = start::<TipBeside>(true);
    app.hover("id:trigger").unwrap();
    app.run_for(Duration::from_millis(700)).unwrap();
    assert!(app.shows("Ada Lovelace"));
    app.hover("id:beside").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(app.shows("Ada Lovelace"), "the card is still closing");
    assert!(app.shows("Reply"), "the tooltip shows at once");
    app.run_for(Duration::from_millis(1000)).unwrap();
    assert!(!app.shows("Ada Lovelace"), "the card is gone");
    assert!(app.shows("Reply"), "the tooltip stays");
}
