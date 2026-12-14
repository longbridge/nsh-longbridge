//! `FilterChip` in a headless engine: its look applied and not, its size,
//! what screen readers get, the clear button (shown under the pointer on
//! desktops, always on touch screens) and its event, and the chip as a
//! popover's trigger: a press opens the popover, the clear button does
//! not.

mod common;

use std::time::Duration;

use common::{fill, light, size, start};
use nsh_core::prelude::*;
use nsh_longbridge::{
    components::filter_chip::{FILTER_CHIP, FILTER_CHIP_APPLIED},
    filter_chip, popover,
};

/// A chip not applied, one applied in a popover's trigger slot that the
/// app clears, and a disabled one, each writing down its events.
#[component]
fn Chips() -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    let status = signal(Some(SharedString::from("Approved")));
    view()
        .items_start()
        .gap(px(8.0))
        .p(px(40.0))
        .child(
            filter_chip()
                .test_id("owner")
                .label("Owner")
                .on_press(move |_: &_| log.update(|l| l.push("press:owner".into()))),
        )
        .child(
            popover()
                .trigger(
                    filter_chip()
                        .test_id("status")
                        .label("Status")
                        .value_text(move || status.get())
                        .on_clear(move || {
                            log.update(|l| l.push("clear".into()));
                            status.set(None);
                        }),
                )
                .child(text("Choices")),
        )
        .child(
            filter_chip()
                .test_id("off")
                .label("Region")
                .value_text(Some(SharedString::from("EU")))
                .disabled(true),
        )
        .child(text(move || format!("log:{}", log.get().join(","))))
}

#[test]
fn a_chip_is_a_control_high_and_applied_takes_the_neutral_fill() {
    for desktop in [true, false] {
        let app = start::<Chips>(desktop);
        let height = if desktop { 32.0 } else { 40.0 };
        assert_eq!(size(&app, "id:owner").1, height, "desktop {desktop}");
        assert_eq!(size(&app, "id:status").1, height, "desktop {desktop}");
    }
    let app = start::<Chips>(true);
    assert_eq!(fill(&app, "id:owner"), light(FILTER_CHIP));
    assert_eq!(fill(&app, "id:status"), light(FILTER_CHIP_APPLIED));
    assert!(app.shows("Approved"));
}

#[test]
fn screen_readers_hear_the_label_and_the_value() {
    let app = start::<Chips>(true);
    assert!(app.screen().matches("role:button[Owner]").unwrap());
    assert!(
        app.screen()
            .matches("role:button[Status: Approved]")
            .unwrap()
    );
    let state = app
        .screen()
        .accessibility_state("role:button[Status: Approved]")
        .unwrap();
    assert_eq!(state.expanded, Some(false), "a trigger, closed");
}

#[test]
fn on_a_desktop_the_clear_button_shows_under_the_pointer() {
    let mut app = start::<Chips>(true);
    assert!(!app.screen().matches("role:button[Clear]").unwrap());
    app.hover("id:status").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(app.screen().matches("role:button[Clear]").unwrap());
    // Not on a chip that is not applied, nor on a disabled one.
    app.hover("id:owner").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(!app.screen().matches("role:button[Clear]").unwrap());
}

#[test]
fn on_touch_screens_the_clear_button_always_shows() {
    let app = start::<Chips>(false);
    assert!(app.screen().matches("role:button[Clear]").unwrap());
}

#[test]
fn the_chip_opens_its_popover_and_the_clear_button_clears_without_opening() {
    let mut app = start::<Chips>(false);
    app.press("role:button[Clear]").unwrap();
    app.wait_for("text:log:clear").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(!app.shows("Choices"), "clearing opens nothing");
    // Cleared: the app left out the value.
    assert!(app.screen().matches("role:button[Status]").unwrap());
    assert!(!app.screen().matches("role:button[Clear]").unwrap());
    assert_eq!(fill(&app, "id:status"), light(FILTER_CHIP));

    app.press("role:button[Status]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Choices"));
    let state = app
        .screen()
        .accessibility_state("role:button[Status]")
        .unwrap();
    assert_eq!(state.expanded, Some(true));
}

#[test]
fn a_lone_chip_reports_its_press() {
    let mut app = start::<Chips>(true);
    app.press("role:button[Owner]").unwrap();
    app.wait_for("text:log:press:owner").unwrap();
}
