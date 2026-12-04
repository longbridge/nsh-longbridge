//! `TimeField` in a headless engine: digits and keys edit the time,
//! controlled and uncontrolled, a value the app sets shown and not
//! reported, seconds and a 12-hour clock, `min` and `max`; what screen
//! readers get; the sizes on pointer and touch screens; the focus edge and
//! ring, the invalid edge, `ring-inset`; joining a `Field`; a scoped token
//! reaching the edited segment.

mod common;

use std::time::Duration;

use common::{css, length, light, size, start, start_styled, watch_styles};
use nsh_core::{NodeId, prelude::*};
use nsh_longbridge::{
    HourCycle, ScopeTokens, Size, TimeOfDay, TimePrecision, button,
    chrono::NaiveTime,
    components::time_field::TIME_FIELD_SEGMENT_FOCUS,
    field, field_description, field_error, field_label,
    foundation::field::{
        INPUT_BORDER, INPUT_BORDER_FOCUS, INPUT_BORDER_INVALID, INPUT_HEIGHT_LG, INPUT_HEIGHT_MD,
        INPUT_HEIGHT_SM, INPUT_HEIGHT_XS,
    },
    theme_scope, time_field,
};
use nsh_testing::Headless;

fn at(h: u32, m: u32, s: u32) -> TimeOfDay {
    TimeOfDay(NaiveTime::from_hms_opt(h, m, s).unwrap())
}

/// The text the native field of the time field named `name` holds: the
/// time as it shows.
fn shown(app: &Headless, name: &str) -> String {
    app.screen()
        .input_text(&format!("label:{name}"))
        .unwrap()
        .unwrap_or_default()
        .to_owned()
}

/// The field (the root, which draws the look) of the time field named
/// `name`: its native field's parent.
fn frame(app: &Headless, name: &str) -> NodeId {
    common::parent_of(app, &format!("label:{name}"))
}

/// The view of the segment whose text `selector` names.
fn segment(app: &Headless, selector: &str) -> NodeId {
    common::parent_of(app, selector)
}

fn settle(app: &mut Headless) {
    app.run_for(Duration::from_millis(300)).unwrap();
}

/// A controlled field writing down what it reports, a button that sets
/// its value, and an uncontrolled one.
#[component]
fn Fields() -> impl IntoElement {
    let alarm = signal(at(9, 30, 0));
    let log = signal(Vec::<String>::new());
    view()
        .items_start()
        .gap(px(8.0))
        .child(
            time_field()
                .value(move || Some(alarm.get()))
                .hour_cycle(Some(HourCycle::H23))
                .on_change(move |v: &TimeOfDay| {
                    alarm.set(*v);
                    log.update(|l| l.push(v.0.format("%H:%M").to_string()));
                })
                .accessibility_label("Alarm"),
        )
        .child(text(move || format!("log: {}", log.get().join(","))))
        .child(
            button()
                .on_press(move |_: &_| alarm.set(at(18, 45, 0)))
                .child("Evening"),
        )
        .child(
            time_field()
                .default_value(at(7, 15, 0))
                .hour_cycle(Some(HourCycle::H23))
                .accessibility_label("Own"),
        )
}

#[test]
fn digits_edit_the_time_and_report_it() {
    let mut app = start::<Fields>(true);
    assert_eq!(shown(&app, "Alarm"), "09:30");
    app.type_text("label:Alarm", "1").unwrap();
    app.type_text("label:Alarm", "4").unwrap();
    settle(&mut app);
    assert_eq!(shown(&app, "Alarm"), "14:30");
    assert!(app.shows("log: 01:30,14:30"), "{:?}", app.screen().texts());
}

#[test]
fn a_value_the_app_sets_shows_and_is_not_reported() {
    let mut app = start::<Fields>(true);
    app.press("text:Evening").unwrap();
    settle(&mut app);
    assert_eq!(shown(&app, "Alarm"), "18:45");
    assert!(
        app.screen().texts().contains(&"log: "),
        "{:?}",
        app.screen().texts()
    );
}

#[test]
fn an_uncontrolled_field_keeps_its_own_time() {
    let mut app = start::<Fields>(true);
    assert_eq!(shown(&app, "Own"), "07:15");
    app.type_text("label:Own", "2").unwrap();
    app.type_text("label:Own", "2").unwrap();
    settle(&mut app);
    assert_eq!(shown(&app, "Own"), "22:15");
}

#[test]
fn keys_step_a_segment_and_move_between_them() {
    let mut app = start::<Fields>(true);
    // A press on the hours selects them and focuses the field.
    app.press("text:09").unwrap();
    settle(&mut app);
    app.press_key("up").unwrap();
    settle(&mut app);
    assert_eq!(shown(&app, "Alarm"), "10:30");
    app.press_key("right").unwrap();
    app.press_key("down").unwrap();
    settle(&mut app);
    assert_eq!(shown(&app, "Alarm"), "10:29");
    assert!(app.shows("log: 10:30,10:29"), "{:?}", app.screen().texts());
}

/// Seconds on a 12-hour clock, and a field held to a range.
#[component]
fn Shapes() -> impl IntoElement {
    view()
        .items_start()
        .gap(px(8.0))
        .child(
            time_field()
                .default_value(at(21, 5, 9))
                .precision(TimePrecision::Second)
                .hour_cycle(Some(HourCycle::H12))
                .accessibility_label("Interval"),
        )
        .child(
            time_field()
                .default_value(at(10, 0, 0))
                .min(Some(at(8, 0, 0)))
                .max(Some(at(10, 0, 0)))
                .hour_cycle(Some(HourCycle::H23))
                .accessibility_label("Opens"),
        )
}

#[test]
fn seconds_and_a_twelve_hour_clock_show_their_segments() {
    let app = start::<Shapes>(true);
    assert_eq!(shown(&app, "Interval"), "09:05:09 PM");
    for segment in ["text:09", "text:05", "text:PM"] {
        assert!(app.screen().matches(segment).unwrap(), "{segment}");
    }
}

#[test]
fn a_step_past_max_stays_at_it() {
    let mut app = start::<Shapes>(true);
    app.press("text:10").unwrap();
    settle(&mut app);
    app.press_key("up").unwrap();
    settle(&mut app);
    assert_eq!(shown(&app, "Opens"), "10:00");
    app.press_key("down").unwrap();
    settle(&mut app);
    assert_eq!(shown(&app, "Opens"), "09:00");
}

/// One named by the library, one by the app, one disabled.
#[component]
fn Named() -> impl IntoElement {
    view()
        .items_start()
        .child(time_field())
        .child(time_field().accessibility_label("Wake up"))
        .child(time_field().disabled(true).accessibility_label("Locked"))
}

#[test]
fn screen_readers_get_the_native_field_by_its_name() {
    let app = start::<Named>(true);
    assert!(app.screen().matches("label:Time").unwrap());
    assert!(app.screen().matches("label:Wake up").unwrap());
    assert!(!app.screen().enabled("label:Locked").unwrap());
}

/// Each size, labelled by it.
#[component]
fn Sizes() -> impl IntoElement {
    let mut root = view().items_start().gap(px(8.0));
    for (size, name) in [
        (Size::Xs, "xs"),
        (Size::Sm, "sm"),
        (Size::Md, "md"),
        (Size::Lg, "lg"),
    ] {
        root = root.child(
            time_field()
                .size(size)
                .hour_cycle(Some(HourCycle::H23))
                .accessibility_label(name),
        );
    }
    root
}

#[test]
fn sizes_take_an_inputs_heights() {
    let app = start::<Sizes>(true);
    for (name, token) in [
        ("xs", INPUT_HEIGHT_XS),
        ("sm", INPUT_HEIGHT_SM),
        ("md", INPUT_HEIGHT_MD),
        ("lg", INPUT_HEIGHT_LG),
    ] {
        let field = format!("view:{}", frame(&app, name));
        assert_eq!(size(&app, &field).1, length(token), "{name}");
        // As wide as its segments and padding, not the column.
        assert!(
            size(&app, &field).0 < 120.0,
            "{name}: {:?}",
            size(&app, &field)
        );
    }
}

#[test]
fn touch_screens_take_the_touch_heights() {
    let app = start::<Sizes>(false);
    for (name, height) in [("xs", 32.0), ("sm", 36.0), ("md", 40.0), ("lg", 48.0)] {
        let field = format!("view:{}", frame(&app, name));
        assert_eq!(size(&app, &field).1, height, "{name}");
    }
}

/// A field, an invalid one.
#[component]
fn States() -> impl IntoElement {
    view()
        .items_start()
        .gap(px(12.0))
        .p(px(12.0))
        .child(
            time_field()
                .default_value(at(9, 30, 0))
                .hour_cycle(Some(HourCycle::H23))
                .accessibility_label("Plain"),
        )
        .child(
            time_field()
                .default_value(at(11, 45, 0))
                .hour_cycle(Some(HourCycle::H23))
                .invalid(true)
                .accessibility_label("Wrong"),
        )
}

#[test]
fn the_focus_draws_the_edge_and_ring_and_lights_the_edited_segment() {
    let (mut app, styles) = start_styled::<States>(true);
    settle(&mut app);
    let field = frame(&app, "Plain");
    let edge =
        |styles: &common::Styles| styles.lock().unwrap().get(&field).unwrap().borders.colors[0].0;
    assert_eq!(Some(edge(&styles)), light(INPUT_BORDER));
    app.press("text:30").unwrap();
    settle(&mut app);
    assert_eq!(Some(edge(&styles)), light(INPUT_BORDER_FOCUS));
    assert!(common::focus_ring(&styles, field).is_some(), "a ring");
    assert_eq!(
        common::fill(&app, &format!("view:{}", segment(&app, "text:30"))),
        light(TIME_FIELD_SEGMENT_FOCUS)
    );
    assert_eq!(
        common::fill(&app, &format!("view:{}", segment(&app, "text:09"))),
        None
    );
    // Tab from the last segment leaves it: the rest edge, no ring.
    app.press_key("tab").unwrap();
    settle(&mut app);
    assert_eq!(Some(edge(&styles)), light(INPUT_BORDER));
    assert!(common::focus_ring(&styles, field).is_none());
}

#[test]
fn an_invalid_field_has_a_red_edge_focused_or_not() {
    let (mut app, styles) = start_styled::<States>(true);
    settle(&mut app);
    let field = frame(&app, "Wrong");
    let edge =
        |styles: &common::Styles| styles.lock().unwrap().get(&field).unwrap().borders.colors[0].0;
    assert_eq!(Some(edge(&styles)), light(INPUT_BORDER_INVALID));
    app.press("text:45").unwrap();
    settle(&mut app);
    assert_eq!(Some(edge(&styles)), light(INPUT_BORDER_INVALID));
    let ring = common::focus_ring(&styles, field).expect("a ring");
    assert_ne!(Some(ring.color.0), light(INPUT_BORDER_FOCUS));
}

#[test]
fn touch_screens_draw_the_focus_edge_without_a_ring() {
    let (mut app, styles) = start_styled::<States>(false);
    settle(&mut app);
    let field = frame(&app, "Plain");
    app.press("text:30").unwrap();
    settle(&mut app);
    let edge = styles.lock().unwrap().get(&field).unwrap().borders.colors[0].0;
    assert_eq!(Some(edge), light(INPUT_BORDER_FOCUS));
    assert!(common::focus_ring(&styles, field).is_none());
}

/// Two of them: one as it is, one with `ring-inset` in its class.
#[component]
fn FocusRings() -> impl IntoElement {
    view()
        .items_start()
        .gap(px(8.0))
        .p(px(12.0))
        .child(time_field().accessibility_label("Outside"))
        .child(
            time_field()
                .accessibility_label("Inside")
                .app_class(Some("ring-inset".into())),
        )
}

#[test]
fn a_ring_inset_class_draws_the_ring_within_the_edge() {
    let (mut app, styles) = start_styled::<FocusRings>(true);
    let (outside, inside) = (frame(&app, "Outside"), frame(&app, "Inside"));
    // Tab walks a field's segments before it leaves it: the first field's
    // ring from the keyboard, the second's from a press on its minutes.
    common::tab(&mut app);
    let ring = common::focus_ring(&styles, outside).expect("a ring around the first field");
    assert!(!ring.inset, "outside by default: {ring:?}");
    app.press(&format!("view:{inside} >> text:00")).unwrap();
    settle(&mut app);
    let inner = common::focus_ring(&styles, inside).expect("a ring in the second field");
    assert!(inner.inset, "inside the edge: {inner:?}");
    assert_eq!((inner.spread, inner.color), (ring.spread, ring.color));
    assert!(common::focus_ring(&styles, outside).is_none());
}

/// In an invalid `Field` with a description and an error, and in a
/// disabled one.
#[component]
fn InFields() -> impl IntoElement {
    view()
        .p(px(12.0))
        .w(px(400.0))
        .child(
            field()
                .invalid(true)
                .child(field_label().child(text("Opens at")))
                .child(time_field().accessibility_label("Opens at"))
                .child(field_description().child(text("In the morning.")))
                .child(field_error().child(text("Not before 8."))),
        )
        .child(
            field()
                .disabled(true)
                .child(field_label().child(text("Closes at")))
                .child(time_field().accessibility_label("Closes at"))
                .child(field_description().child(text("In the evening."))),
        )
}

#[test]
fn a_field_makes_it_invalid_or_disabled_and_describes_it() {
    let (app, styles) = start_styled::<InFields>(true);
    let field = frame(&app, "Opens at");
    let edge = styles.lock().unwrap().get(&field).unwrap().borders.colors[0].0;
    assert_eq!(Some(edge), light(INPUT_BORDER_INVALID));
    assert_eq!(
        app.screen()
            .accessibility_description("label:Opens at")
            .unwrap()
            .as_deref(),
        Some("Not before 8.")
    );
    assert!(!app.screen().enabled("label:Closes at").unwrap());
    assert_eq!(
        app.screen()
            .accessibility_description("label:Closes at")
            .unwrap()
            .as_deref(),
        Some("In the evening.")
    );
}

/// A field in a scope whose tokens a button changes.
#[component]
fn Live() -> impl IntoElement {
    let blue = signal(false);
    view()
        .items_start()
        .child(button().on_press(move |_: &_| blue.set(true)).child("Blue"))
        .child(
            theme_scope()
                .tokens(move || {
                    if blue.get() {
                        ScopeTokens::new().set("time-field-segment-focus", "#93c5fd")
                    } else {
                        ScopeTokens::new()
                    }
                })
                .child(
                    time_field()
                        .default_value(at(9, 30, 0))
                        .hour_cycle(Some(HourCycle::H23))
                        .accessibility_label("Live"),
                ),
        )
}

#[test]
fn a_scoped_token_reaches_the_edited_segment() {
    let mut app = start::<Live>(true);
    let styles = watch_styles(&mut app);
    app.press("text:Blue").unwrap();
    settle(&mut app);
    app.press("text:09").unwrap();
    settle(&mut app);
    assert_eq!(
        common::fill(&app, &format!("view:{}", segment(&app, "text:09"))),
        css("#93c5fd")
    );
    assert_ne!(light(TIME_FIELD_SEGMENT_FOCUS), css("#93c5fd"));
    drop(styles);
}

/// An app's `accessibilityDescribedBy` (TSX) describes the native field,
/// not the root, and wins over a `Field`'s description.
#[test]
fn an_apps_described_by_reaches_the_native_field_over_the_fields() {
    let app = common::start_tsx("tests/tsx/time_field.tsx", true);
    let hint = app.screen().id("text:Any time today.").unwrap();
    for name in ["Alone", "In a field"] {
        let field = format!("label:{name}");
        assert_eq!(
            app.screen().accessibility_described_by(&field).unwrap(),
            Some(hint),
            "{name}"
        );
        assert_eq!(
            app.screen()
                .accessibility_description(&field)
                .unwrap()
                .as_deref(),
            Some("Any time today."),
            "{name}"
        );
    }
}

/// One field with the app's classes over each part's look, and one as it
/// is.
#[component]
fn Overrides() -> impl IntoElement {
    view()
        .items_start()
        .gap(px(8.0))
        .p(px(12.0))
        .child(
            time_field()
                .default_value(at(9, 30, 0))
                .hour_cycle(Some(HourCycle::H23))
                .accessibility_label("Plain"),
        )
        .child(
            time_field()
                .default_value(at(9, 30, 0))
                .hour_cycle(Some(HourCycle::H23))
                .accessibility_label("Custom")
                .app_class(Some(
                    "h-[44px] px-[20px] bg-[#fef3c7] text-[#1d4ed8] border-[#16a34a]".into(),
                ))
                .segment_class(Some("px-[6px] bg-[#e0e7ff]".into()))
                .separator_class(Some("text-[#dc2626]".into())),
        )
}

#[test]
fn the_apps_classes_override_each_parts_look() {
    let (mut app, styles) = start_styled::<Overrides>(true);
    settle(&mut app);
    let (plain, custom) = (frame(&app, "Plain"), frame(&app, "Custom"));
    // The root: height, padding, fill, edge.
    assert_eq!(
        size(&app, &format!("view:{plain}")).1,
        length(INPUT_HEIGHT_MD)
    );
    assert_eq!(size(&app, &format!("view:{custom}")).1, 44.0);
    assert_eq!(
        common::fill(&app, &format!("view:{custom}")),
        css("#fef3c7")
    );
    let edge = styles.lock().unwrap().get(&custom).unwrap().borders.colors[0].0;
    assert_eq!(Some(edge), css("#16a34a"));
    let hours = |field: NodeId| format!("view:{field} >> text:09");
    let start = |field: NodeId| {
        common::bounds(&app, &hours(field)).origin.x
            - common::bounds(&app, &format!("view:{field}")).origin.x
    };
    // 20 of padding and 6 in the segment, against 12 and 2.
    assert!(
        (start(custom) - start(plain)).0 >= 11.5,
        "{:?} {:?}",
        start(custom),
        start(plain)
    );
    // The segment: its fill; the text the root's color.
    assert_eq!(
        common::fill(&app, &format!("view:{}", segment(&app, &hours(custom)))),
        css("#e0e7ff")
    );
    let color = |selector: &str| Some(app.screen().span_style(selector).unwrap().color.0);
    assert_eq!(color(&hours(custom)), css("#1d4ed8"));
    assert_ne!(color(&hours(plain)), css("#1d4ed8"));
    // The separator: its color.
    assert_eq!(color(&format!("view:{custom} >> text::")), css("#dc2626"));
    assert_ne!(color(&format!("view:{plain} >> text::")), css("#dc2626"));
}

/// A field that leaves `hourCycle` out.
#[component]
fn Users() -> impl IntoElement {
    view().p(px(12.0)).child(
        time_field()
            .default_value(at(21, 30, 0))
            .accessibility_label("Users"),
    )
}

/// [`Users`] with the user's settings counting the hours on `cycle`.
fn start_with_cycle(cycle: nsh_core::platform::HourCycle) -> Headless {
    let mut config = nsh_engine::EngineConfig {
        viewport: nsh_core::Size::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<Users>())
    };
    config.environment.os = nsh_core::platform::Os::MacOs;
    config.pinned.hour_cycle = Some(cycle);
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

#[test]
fn without_an_hour_cycle_it_counts_the_hours_as_the_user_does() {
    use nsh_core::platform::HourCycle as Users;
    for (cycle, shows) in [
        (Users::H23, "21:30"),
        (Users::H24, "21:30"),
        (Users::H12, "09:30 PM"),
        (Users::H11, "09:30 PM"),
    ] {
        let app = start_with_cycle(cycle);
        assert_eq!(shown(&app, "Users"), shows, "{cycle:?}");
    }
}
