//! `AlertDialog` in a headless engine: an `alertdialog` named by its title,
//! opened with the focus on Cancel (else its action); the overlay does not
//! close it; Cancel, the action and Escape close it with their reasons;
//! size `sm` is 320 wide with two equal buttons; the media sits above the
//! title or beside it, its icon 32 square; the description 8 below the
//! title; on its way out the action takes no keys and Escape is not
//! another cancel; the focus goes to Cancel once, and never to the
//! action past a Cancel that cannot take it; Escape in a field leaves the
//! field before it closes the alert.

mod common;

use std::time::Duration;

use common::{bounds, light, start};
use nsh_core::prelude::*;
use nsh_longbridge::{
    AlertDialogEvent, ButtonVariant, IconName, PressEvent, Size, alert_dialog, alert_dialog_action,
    alert_dialog_cancel, alert_dialog_content, alert_dialog_description, alert_dialog_footer,
    alert_dialog_header, alert_dialog_media, alert_dialog_title, button,
    components::alert_dialog::ALERT_DIALOG_MEDIA, icon, input,
};
use nsh_testing::Headless;

const QUESTION: &str = "Are you absolutely sure?";

/// An alert opened by its trigger, writing down its events and its
/// action's presses.
fn logged(size: Size, cancel: bool, media: bool) -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    let header = alert_dialog_header().test_id("header");
    let header = if media {
        header.child(
            alert_dialog_media()
                .test_id("media")
                .child(icon().test_id("icon").name(IconName::Trash2)),
        )
    } else {
        header
    };
    let footer = alert_dialog_footer();
    let footer = if cancel {
        footer.child(alert_dialog_cancel().child("Cancel"))
    } else {
        footer
    };
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .items_start()
        .child(
            alert_dialog()
                .trigger(button().variant(ButtonVariant::Outline).child("Delete"))
                .on_open_change(move |e: &AlertDialogEvent| {
                    if let AlertDialogEvent::OpenChange(open, reason) = e {
                        let entry = format!("change:{open}:{reason:?}");
                        log.update(|l| l.push(entry));
                    }
                })
                .on_open(move || log.update(|l| l.push("open".into())))
                .on_close(move || log.update(|l| l.push("close".into())))
                .on_cancel(move || log.update(|l| l.push("cancel".into())))
                .child(
                    alert_dialog_content()
                        .size(size)
                        .child(
                            header
                                .child(alert_dialog_title().test_id("title").child(QUESTION))
                                .child(
                                    alert_dialog_description()
                                        .test_id("description")
                                        .child("This action cannot be undone."),
                                ),
                        )
                        .child(
                            footer.child(
                                alert_dialog_action()
                                    .variant(ButtonVariant::Destructive)
                                    .on_press(move |e: &PressEvent| {
                                        log.update(|l| l.push(format!("press:{}", e.click_count)))
                                    })
                                    .child("Continue"),
                            ),
                        ),
                ),
        )
        .child(text(move || format!("log:{}", log.get().join(","))))
}

#[component]
fn Basic() -> impl IntoElement {
    logged(Size::Md, true, false)
}

#[component]
fn Small() -> impl IntoElement {
    logged(Size::Sm, true, true)
}

#[component]
fn WithMedia() -> impl IntoElement {
    logged(Size::Md, true, true)
}

#[component]
fn ActionOnly() -> impl IntoElement {
    logged(Size::Md, false, false)
}

fn open(app: &mut Headless) {
    app.press("role:button[Delete]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows(QUESTION));
}

fn gone(app: &mut Headless) {
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows(QUESTION));
}

/// The panel: the view around its header (`id:header`).
fn panel(app: &Headless) -> nsh_core::geometry::Bounds<Points> {
    let header = app.screen().id("id:header").unwrap();
    let nodes = app.screen().layout_nodes();
    let parent = nodes.iter().find(|n| n.id == header).unwrap().parent;
    nodes.iter().find(|n| n.id == parent).unwrap().bounds
}

#[test]
fn it_is_an_alertdialog_named_by_its_title() {
    let mut app = start::<Basic>(true);
    open(&mut app);
    let screen = app.screen();
    assert!(
        screen
            .matches(&format!("role:alertdialog[{QUESTION}]"))
            .unwrap()
    );
    assert!(
        screen
            .accessibility_described_by(&format!("role:alertdialog[{QUESTION}]"))
            .unwrap()
            .is_some()
    );
    assert!(
        !screen.matches("role:button[Close]").unwrap(),
        "no close button"
    );
}

/// The focus starts on Cancel: Return right away cancels.
#[test]
fn it_opens_with_the_focus_on_cancel() {
    let mut app = start::<Basic>(true);
    open(&mut app);
    app.press_key("Enter").unwrap();
    gone(&mut app);
    app.wait_for("text:log:change:true:TriggerPress,open,change:false:Cancel,close")
        .unwrap();
}

/// Without a Cancel, the focus starts on the action.
#[test]
fn without_cancel_the_focus_is_on_the_action() {
    let mut app = start::<ActionOnly>(true);
    open(&mut app);
    app.press_key("Enter").unwrap();
    gone(&mut app);
    app.wait_for("text:log:change:true:TriggerPress,open,change:false:Select,press:0,close")
        .unwrap();
}

/// Return pressed again on the action while the alert goes (its exit
/// runs 200) does not act again: `onPress` hears one press.
#[test]
fn on_its_way_out_the_action_takes_no_keys() {
    let mut app = start::<ActionOnly>(true);
    open(&mut app);
    app.press_keys(&["Enter", "Enter"]).unwrap();
    gone(&mut app);
    app.wait_for("text:log:change:true:TriggerPress,open,change:false:Select,press:0,close")
        .unwrap();
}

/// Escape pressed again while the alert goes is not another `onCancel`.
#[test]
fn escape_on_its_way_out_is_not_another_cancel() {
    let mut app = start::<Basic>(true);
    open(&mut app);
    escape_twice(&mut app, &format!("role:alertdialog[{QUESTION}]"));
    gone(&mut app);
    app.wait_for("text:log:change:true:TriggerPress,open,cancel,change:false:Cancel,close")
        .unwrap();
}

/// A press on the overlay is heard (`onCancel`) but does not close it.
#[test]
fn the_overlay_does_not_close_it() {
    let mut app = start::<Basic>(true);
    open(&mut app);
    let candidates: Vec<String> = app
        .screen()
        .layout_nodes()
        .iter()
        .filter(|n| n.bounds.size.width.0 == 800.0 && n.bounds.size.height.0 == 600.0)
        .map(|n| format!("view:{}", n.id))
        .collect();
    let pressed = candidates
        .iter()
        .rev()
        .any(|c| app.press_at(c, point(px(10.0), px(10.0))).is_ok());
    assert!(pressed);
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows(QUESTION), "still open");
    app.wait_for("text:log:change:true:TriggerPress,open,cancel")
        .unwrap();
}

#[test]
fn cancel_and_the_action_close_it_with_their_reasons() {
    let mut app = start::<Basic>(true);
    open(&mut app);
    app.press("role:button[Cancel]").unwrap();
    gone(&mut app);
    app.wait_for("text:log:change:true:TriggerPress,open,change:false:Cancel,close")
        .unwrap();
    open(&mut app);
    app.press("role:button[Continue]").unwrap();
    gone(&mut app);
    app.wait_for(
        "text:log:change:true:TriggerPress,open,change:false:Cancel,close,\
         change:true:TriggerPress,open,change:false:Select,press:1,close",
    )
    .unwrap();
}

#[test]
fn escape_closes_it() {
    let mut app = start::<Basic>(true);
    open(&mut app);
    app.press_key("Escape").unwrap();
    gone(&mut app);
    app.wait_for("text:log:change:true:TriggerPress,open,cancel,change:false:Cancel,close")
        .unwrap();
}

/// `md` on a wide window: as wide as a dialog, the header start-aligned,
/// the buttons in a row at the end.
#[test]
fn a_default_alert_is_a_dialogs_width() {
    let mut app = start::<Basic>(true);
    open(&mut app);
    let panel = panel(&app);
    assert_eq!(panel.size.width.0, 512.0);
    let title = bounds(&app, "id:title");
    assert_eq!(title.origin.x.0, panel.origin.x.0 + 25.0, "start-aligned");
    let cancel = bounds(&app, "role:button[Cancel]");
    let action = bounds(&app, "role:button[Continue]");
    assert_eq!(cancel.origin.y, action.origin.y);
    assert!(cancel.size.width.0 < 200.0, "content-sized: {cancel:?}");
}

/// The description sits `alert-dialog-header-gap` (8, a dialog header's)
/// below the title, start-aligned, centered and beside the media.
#[test]
fn the_description_is_8_below_the_title() {
    for (app, name) in [
        (start::<Basic>(true), "md"),
        (start::<Small>(true), "sm"),
        (start::<WithMedia>(true), "beside the media"),
    ] {
        let mut app = app;
        open(&mut app);
        let title = bounds(&app, "id:title");
        let description = bounds(&app, "id:description");
        let gap = (description.origin.y - title.origin.y - title.size.height).0;
        assert_eq!(gap, 8.0, "{name}");
    }
}

/// `sm`: 320 wide, the header centered, two equal buttons side by side,
/// Cancel on the left; the media centered above the title.
#[test]
fn a_small_alert_is_narrow_with_two_equal_buttons() {
    let mut app = start::<Small>(true);
    open(&mut app);
    let panel = panel(&app);
    assert_eq!(panel.size.width.0, 320.0);
    let cancel = bounds(&app, "role:button[Cancel]");
    let action = bounds(&app, "role:button[Continue]");
    assert_eq!(cancel.origin.y, action.origin.y, "side by side");
    assert!(cancel.origin.x < action.origin.x, "Cancel first");
    assert_eq!(cancel.size.width, action.size.width, "equal");
    // 320 less the padding (24) and the edge (1) on each side, less the gap.
    assert_eq!(cancel.size.width.0, (320.0 - 50.0 - 8.0) / 2.0);
    let media = bounds(&app, "id:media");
    let title = bounds(&app, "id:title");
    let middle = panel.origin.x.0 + panel.size.width.0 / 2.0;
    assert!(
        (media.origin.x.0 + 32.0 - middle).abs() < 0.5,
        "centered: {media:?}"
    );
    assert!(
        media.origin.y.0 + 64.0 <= title.origin.y.0,
        "above the title"
    );
}

/// `md` with media on a wide window: the media on the left, across the
/// title's and the description's rows; its icon 32 square on `muted`.
#[test]
fn the_media_sits_beside_a_start_aligned_header() {
    let mut app = start::<WithMedia>(true);
    open(&mut app);
    let media = bounds(&app, "id:media");
    let title = bounds(&app, "id:title");
    let description = bounds(&app, "id:description");
    assert_eq!((media.size.width.0, media.size.height.0), (64.0, 64.0));
    assert_eq!(
        title.origin.x.0,
        media.origin.x.0 + 64.0 + 24.0,
        "beside it"
    );
    assert_eq!(description.origin.x, title.origin.x);
    assert_eq!(title.origin.y, media.origin.y, "from its top");
    assert!(description.origin.y > title.origin.y);
    let icon = bounds(&app, "id:icon");
    assert_eq!((icon.size.width.0, icon.size.height.0), (32.0, 32.0));
    assert_eq!(common::fill(&app, "id:media"), light(ALERT_DIALOG_MEDIA));
}

/// `md` on a phone: the header centered, the buttons stacked, the action
/// on top.
#[test]
fn on_a_narrow_window_the_buttons_stack() {
    let mut config = nsh_engine::EngineConfig {
        viewport: nsh_core::Size::new(px(390.0), px(700.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<WithMedia>())
    };
    config.environment.os = nsh_core::platform::Os::Ios;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    open(&mut app);
    let cancel = bounds(&app, "role:button[Cancel]");
    let action = bounds(&app, "role:button[Continue]");
    assert!(action.origin.y < cancel.origin.y, "the action on top");
    assert_eq!(cancel.size.width, action.size.width);
    let panel = panel(&app);
    let media = bounds(&app, "id:media");
    let middle = panel.origin.x.0 + panel.size.width.0 / 2.0;
    assert!(
        (media.origin.x.0 + 32.0 - middle).abs() < 0.5,
        "centered: {media:?}"
    );
}

/// `Icon` keeps its own size inside the media when it has one.
#[component]
fn SizedIcon() -> impl IntoElement {
    alert_dialog().default_open(true).child(
        alert_dialog_content().child(
            alert_dialog_header()
                .child(
                    alert_dialog_media()
                        .child(icon().test_id("icon").name(IconName::Info).size(Size::Sm)),
                )
                .child(alert_dialog_title().child("Sized")),
        ),
    )
}

#[test]
fn an_icon_with_its_own_size_keeps_it_in_the_media() {
    let mut app = start::<SizedIcon>(true);
    app.run_for(Duration::from_millis(400)).unwrap();
    let icon = bounds(&app, "id:icon");
    assert_eq!(icon.size.width.0, 14.0);
}

/// From TSX, a library `Button` as the trigger (it takes the press before
/// the trigger slot's view) opens it; Cancel and the action close it.
#[test]
fn from_tsx_a_button_trigger_opens_it() {
    let mut app = common::start_tsx("tests/tsx/alert_dialog.tsx", true);
    for answer in ["Cancel", "Remove"] {
        app.press("role:button[Delete]").unwrap();
        app.run_for(Duration::from_millis(400)).unwrap();
        assert!(app.shows("Delete 3 files?"), "it opens before {answer}");
        app.press(&format!("role:button[{answer}]")).unwrap();
        app.run_for(Duration::from_millis(400)).unwrap();
        assert!(!app.shows("Delete 3 files?"), "{answer} closes it");
    }
}

/// From TSX the content is made a commit after the alert: each opening,
/// the first included, it is named by its title and its Cancel has the
/// focus (Return cancels).
#[test]
fn from_tsx_it_opens_named_with_cancel_focused() {
    let mut app = common::start_tsx("tests/tsx/alert_dialog.tsx", true);
    for _ in 0..2 {
        app.press("role:button[Delete]").unwrap();
        app.run_for(Duration::from_millis(400)).unwrap();
        assert!(
            app.screen()
                .matches("role:alertdialog[Delete 3 files?]")
                .unwrap(),
            "named by its title"
        );
        app.press_key("Enter").unwrap();
        app.run_for(Duration::from_millis(400)).unwrap();
        assert!(!app.shows("Delete 3 files?"), "Return cancels");
    }
}

/// An alert with no control focused as it opens, logging the focus its
/// trigger and buttons take and the presses of its action.
#[component]
fn Unfocused() -> impl IntoElement {
    let presses = signal(0);
    let log = signal(String::from("focus"));
    let note = move |what: &'static str| log.update(|l| *l = format!("{l} {what}"));
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .items_start()
        .child(text(move || format!("presses:{}", presses.get())))
        .child(text(move || log.get()))
        .child(
            alert_dialog()
                .auto_focus(false)
                .trigger(
                    button()
                        .on_focus(move || note("trigger"))
                        .child("Open link"),
                )
                .child(
                    alert_dialog_content()
                        .child(alert_dialog_header().child(alert_dialog_title().child(QUESTION)))
                        .child(
                            alert_dialog_footer()
                                .child(
                                    alert_dialog_cancel()
                                        .on_focus(move || note("cancel"))
                                        .child("Cancel"),
                                )
                                .child(
                                    alert_dialog_action()
                                        .on_focus(move || note("open"))
                                        .on_press(move |_: &PressEvent| presses.update(|n| *n += 1))
                                        .child("Open"),
                                ),
                        ),
                ),
        )
}

/// `autoFocus={false}`: neither the alert nor NSH focuses a control as it
/// opens, so Return again answers nothing; Tab moves in and goes round it,
/// and closing gives the focus back to the trigger.
#[test]
fn without_auto_focus_it_waits_for_tab() {
    let mut app = start::<Unfocused>(true);
    app.press_key("Tab").unwrap();
    app.wait_for("text:focus trigger").unwrap();
    app.press_key("Enter").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows(QUESTION));
    app.press_key("Enter").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(app.shows("presses:0"));
    assert!(
        app.shows("focus trigger"),
        "no control of the alert is focused"
    );
    assert!(app.shows(QUESTION));
    for _ in 0..3 {
        app.press_key("Tab").unwrap();
    }
    app.wait_for("text:focus trigger cancel open cancel")
        .unwrap();
    app.press_key("Escape").unwrap();
    gone(&mut app);
    app.wait_for("text:focus trigger cancel open cancel trigger")
        .unwrap();
}

/// An alert whose action comes first in its footer (`action_first`), its
/// Cancel `cancel_disabled` or `cancel_loading`, logging the focus its
/// buttons take and the presses of its action.
fn focusing(action_first: bool, cancel_disabled: bool, cancel_loading: bool) -> impl IntoElement {
    let presses = signal(0);
    let log = signal(String::from("focus"));
    let note = move |what: &'static str| log.update(|l| *l = format!("{l} {what}"));
    let cancel = alert_dialog_cancel()
        .disabled(cancel_disabled)
        .loading(cancel_loading)
        .on_focus(move || note("cancel"))
        .child("Cancel");
    let action = alert_dialog_action()
        .variant(ButtonVariant::Destructive)
        .on_focus(move || note("delete"))
        .on_press(move |_: &PressEvent| presses.update(|n| *n += 1))
        .child("Delete all");
    let footer = if action_first {
        alert_dialog_footer().child(action).child(cancel)
    } else {
        alert_dialog_footer().child(cancel).child(action)
    };
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .items_start()
        .child(text(move || format!("presses:{}", presses.get())))
        .child(text(move || log.get()))
        .child(
            alert_dialog().trigger(button().child("Delete")).child(
                alert_dialog_content()
                    .child(alert_dialog_header().child(alert_dialog_title().child(QUESTION)))
                    .child(footer),
            ),
        )
}

#[component]
fn ActionFirst() -> impl IntoElement {
    focusing(true, false, false)
}

#[component]
fn CancelDisabled() -> impl IntoElement {
    focusing(false, true, false)
}

#[component]
fn CancelLoading() -> impl IntoElement {
    focusing(false, false, true)
}

/// With its action first in the footer, the focus goes to Cancel at once:
/// never to the action on the way.
#[test]
fn it_focuses_cancel_once_wherever_it_is() {
    let mut app = start::<ActionFirst>(true);
    open(&mut app);
    app.wait_for("text:focus cancel").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(app.shows("focus cancel"), "{:?}", app.screen().texts());
}

/// A Cancel that cannot take the focus (disabled, loading) leaves no
/// control focused: the focus never falls to the action, so Return acts
/// on nothing.
#[test]
fn a_cancel_that_cannot_take_the_focus_leaves_none_focused() {
    for mut app in [start::<CancelDisabled>(true), start::<CancelLoading>(true)] {
        open(&mut app);
        app.press_key("Enter").unwrap();
        app.run_for(Duration::from_millis(100)).unwrap();
        assert!(app.shows("presses:0"), "{:?}", app.screen().texts());
        assert!(app.shows("focus"), "{:?}", app.screen().texts());
        assert!(app.shows(QUESTION));
    }
}

/// Escape pressed twice faster than the modal `selector` goes: two close
/// requests, the second while it is on its way out (a test step finishes
/// the exit's motion before the next, and ends a batch of keys typed ahead
/// at an Escape that closes a modal).
fn escape_twice(app: &mut Headless, selector: &str) {
    let modal = app.screen().id(selector).unwrap();
    let control = app.engine().control();
    let reason = nsh_core::EventPayload::Map(vec![(
        "reason",
        nsh_core::PayloadValue::Str("cancel".into()),
    )]);
    control.dispatch_event(modal, nsh_core::EventKind::RequestClose, reason.clone());
    control.dispatch_event(modal, nsh_core::EventKind::RequestClose, reason);
    app.settle();
}

/// An alert holding a field (a name to confirm), writing down the field's
/// Escape and blur and the alert's events.
#[component]
fn WithField() -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    let note = move |s: String| log.update(|l| l.push(s));
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .items_start()
        .child(
            alert_dialog()
                .trigger(button().child("Remove"))
                .on_open_change(move |e: &AlertDialogEvent| {
                    if let AlertDialogEvent::OpenChange(open, reason) = e {
                        note(format!("change:{open}:{reason:?}"));
                    }
                })
                .on_cancel(move || note("cancel".into()))
                .on_close(move || note("close".into()))
                .child(
                    alert_dialog_content()
                        .child(alert_dialog_header().child(alert_dialog_title().child(QUESTION)))
                        .child(
                            input()
                                .accessibility_label("Name")
                                .on_key_press(move |key: &String| note(format!("key:{key}")))
                                .on_blur(move || note("blur".into())),
                        )
                        .child(
                            alert_dialog_footer()
                                .child(alert_dialog_cancel().child("Cancel"))
                                .child(alert_dialog_action().child("Continue")),
                        ),
                ),
        )
        .child(text(move || format!("log:{}", log.get().join(","))))
}

/// With the focus in a field, the first Escape only leaves the field and
/// the alert stays open; the second closes it, one `onCancel` (Dialog's
/// NSH gaps 8).
#[test]
fn escape_in_a_field_leaves_it_first_and_closes_the_alert_next() {
    let mut app = start::<WithField>(true);
    app.press("role:button[Remove]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows(QUESTION));
    app.type_text("label:Name", "Ada").unwrap();
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows(QUESTION), "the first Escape keeps the alert");
    app.wait_for("text:log:change:true:TriggerPress,key:A,key:d,key:a,key:Escape,blur")
        .unwrap();
    app.press_key("Escape").unwrap();
    gone(&mut app);
    app.wait_for(
        "text:log:change:true:TriggerPress,key:A,key:d,key:a,key:Escape,blur,cancel,change:false:Cancel,close",
    )
    .unwrap();
}

/// An open alert whose button takes its page away (a router's page
/// change): its media tile and its answers leave it alone once it is gone.
#[test]
fn a_page_taken_down_with_its_open_alert_leaves_no_panic() {
    use std::sync::atomic::Ordering;
    let disposed = common::disposed_reads();
    let mut app = common::start_tsx("tests/tsx/dialog_page.tsx", true);
    for _ in 0..2 {
        app.press("role:button[Delete]").unwrap();
        app.run_for(Duration::from_millis(400)).unwrap();
        assert!(app.shows("Delete 3 files?"));
        app.press("id:leave-alert").unwrap();
        app.run_for(Duration::from_millis(400)).unwrap();
        assert!(app.shows("Another page"));
        app.press("id:back").unwrap();
        app.run_for(Duration::from_millis(100)).unwrap();
    }
    assert_eq!(disposed.load(Ordering::SeqCst), 0);
}
