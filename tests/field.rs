//! `Field` and its parts in a headless engine: the vertical, horizontal and
//! responsive layouts (a responsive field never shown vertical first in a
//! wide group), a choice control centered on the text beside it, the
//! field's state reaching its label and control, the description and the
//! error describing the control, `FieldError`'s messages, what screen
//! readers hear of it and when, choice cards, sets, legends and
//! separators, and what TSX apps get.

mod common;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use common::{bounds, fill, light, size, start, start_tsx};
use nsh_core::{
    Accessibility, AccessibilityRole, Checked, Command, LiveRegion, MountItem, NodeId,
    Size as Viewport, platform::Os, prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_longbridge::{
    FieldErrors, FieldLegendVariant, FieldOrientation, InputGroupAlign, SelectItem, Size,
    SliderValue, button, checkbox, combobox,
    components::field::{FIELD_CHOICE_CARD_CHECKED, FIELD_LABEL_FOREGROUND_INVALID},
    dialog, dialog_content, dialog_title, field, field_content, field_description, field_error,
    field_group, field_label, field_legend, field_separator, field_set, field_title,
    foundation::field::INPUT_HEIGHT_MD,
    input, input_group, input_group_addon, popover, radio_group, radio_group_item, select, slider,
    switch,
};
use nsh_testing::Headless;

/// A vertical field, a horizontal one with content and a switch, a
/// horizontal checkbox field, an invalid one and a disabled one.
#[component]
fn Layouts() -> impl IntoElement {
    let shared = signal(false);
    let same = signal(false);
    let log = signal(Vec::<String>::new());
    view()
        .p(px(20.0))
        .w(px(400.0))
        .child(
            field_group()
                .child(
                    field()
                        .child(field_label().child(text("Name")))
                        .child(
                            input()
                                .accessibility_label("Name box")
                                .on_focus(move || log.update(|l| l.push("name".into()))),
                        )
                        .child(field_description().child(text("Your full name."))),
                )
                .child(
                    field()
                        .orientation(FieldOrientation::Horizontal)
                        .child(
                            field_content()
                                .child(field_label().child(text("Share")))
                                .child(field_description().child(text("Across devices."))),
                        )
                        .child(
                            switch()
                                .checked(shared)
                                .on_change(move |c: &bool| shared.set(*c))
                                .accessibility_label("Share switch"),
                        ),
                )
                .child(
                    field()
                        .orientation(FieldOrientation::Horizontal)
                        .child(
                            checkbox()
                                .checked(same)
                                .on_change(move |c: &bool| same.set(*c))
                                .accessibility_label("Same box"),
                        )
                        .child(field_label().child(text("Same as shipping"))),
                )
                .child(
                    field()
                        .invalid(true)
                        .child(field_label().child(text("Email")))
                        .child(input().accessibility_label("Email box"))
                        .child(field_error().child(text("Enter an email."))),
                )
                .child(
                    field()
                        .disabled(true)
                        .child(field_label().child(text("Locked")))
                        .child(
                            input()
                                .accessibility_label("Locked box")
                                .on_focus(move || log.update(|l| l.push("locked".into()))),
                        ),
                ),
        )
        .child(text(move || {
            format!(
                "shared:{} same:{} log:{}",
                shared.get() as u8,
                same.get() as u8,
                log.get().join(",")
            )
        }))
}

#[test]
fn a_vertical_field_stacks_its_parts_8_apart() {
    let app = start::<Layouts>(true);
    let label = bounds(&app, "text:Name");
    let field = bounds(&app, "label:Name box");
    assert_eq!(label.origin.x, field.origin.x);
    // The label's line (20), then the gap.
    assert_eq!(field.origin.y - label.origin.y, px(20.0 + 8.0));
    // The control as wide as the field.
    assert_eq!(size(&app, "label:Name box").0, 360.0);
    // The description closer to the control, as a part of it.
    let description = bounds(&app, "text:Your full name.");
    assert_eq!(
        description.origin.y,
        field.origin.y + field.size.height + px(4.0)
    );
}

/// Two fields, the first with an error that has nothing to show.
#[component]
fn QuietError() -> impl IntoElement {
    view().p(px(20.0)).w(px(400.0)).child(
        field_group()
            .child(
                field()
                    .child(field_label().child(text("First")))
                    .child(input().accessibility_label("First box"))
                    .child(field_error().errors(FieldErrors::default())),
            )
            .child(
                field()
                    .child(field_label().child(text("Second")))
                    .child(input().accessibility_label("Second box")),
            ),
    )
}

#[test]
fn an_error_with_nothing_to_show_takes_no_gap() {
    let app = start::<QuietError>(true);
    let first = bounds(&app, "label:First box");
    let second = bounds(&app, "text:Second");
    // The group's gap (16) under the first control, nothing more.
    assert_eq!(
        second.origin.y,
        first.origin.y + first.size.height + px(16.0)
    );
}

#[test]
fn a_horizontal_field_puts_its_control_beside_the_text() {
    let app = start::<Layouts>(true);
    let content = bounds(&app, "text:Share");
    let switch = bounds(&app, "role:switch[Share switch]");
    assert!(switch.origin.x > content.origin.x + px(100.0));
    // A label after a checkbox: beside it.
    let check = bounds(&app, "role:checkbox[Same box]");
    let label = bounds(&app, "text:Same as shipping");
    assert!(label.origin.x > check.origin.x);
}

#[test]
fn a_label_focuses_or_presses_its_fields_control() {
    let mut app = start::<Layouts>(true);
    let name = app.screen().id("label:Name box").unwrap();
    app.press("text:Name").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(
        app.screen()
            .commands()
            .iter()
            .any(|(id, c)| *id == name && matches!(c, Command::Focus))
    );
    app.press("text:Share").unwrap();
    app.wait_for("text:shared:1 same:0 log:name").unwrap();
    app.press("text:Same as shipping").unwrap();
    app.wait_for("text:shared:1 same:1 log:name").unwrap();
}

#[test]
fn an_invalid_fields_label_turns_red_and_its_control_invalid() {
    let app = start::<Layouts>(true);
    assert!(
        app.screen()
            .accessibility_state("label:Email box")
            .unwrap()
            .invalid
    );
    assert_eq!(
        app.screen()
            .accessibility_description("label:Email box")
            .unwrap()
            .as_deref(),
        Some("Enter an email.")
    );
    assert_eq!(
        app.screen()
            .accessibility_description("label:Name box")
            .unwrap()
            .as_deref(),
        Some("Your full name.")
    );
    assert!(app.screen().matches("role:alert").unwrap());
    let red = app.screen().span_style("text:Email").unwrap().color;
    assert_eq!(Some(red.0), light(FIELD_LABEL_FOREGROUND_INVALID));
}

#[test]
fn a_disabled_field_dims_its_label_and_disables_its_control() {
    let mut app = start::<Layouts>(true);
    assert!(!app.screen().enabled("label:Locked box").unwrap());
    let _ = app.press("text:Locked");
    app.run_for(Duration::from_millis(50)).unwrap();
    let locked = app.screen().id("label:Locked box").unwrap();
    assert!(
        !app.screen()
            .commands()
            .iter()
            .any(|(id, c)| *id == locked && matches!(c, Command::Focus))
    );
}

/// A label beside a full-width control, in a narrow row.
#[component]
fn Beside() -> impl IntoElement {
    view().p(px(20.0)).w(px(260.0)).child(
        field()
            .orientation(FieldOrientation::Horizontal)
            .child(field_label().child(text("Alert volume level")))
            .child(input().accessibility_label("Level box")),
    )
}

#[test]
fn a_label_beside_a_full_width_control_shares_the_row_and_wraps() {
    let app = start::<Beside>(true);
    let label = bounds(&app, "text:Alert volume level");
    let input = bounds(&app, "label:Level box");
    // The control shrank to share the row; the label wraps rather than
    // running under it.
    assert!(
        label.origin.x + label.size.width + px(8.0) <= input.origin.x + px(0.5),
        "{label:?} {input:?}"
    );
    assert!(label.size.height > px(20.0), "{label:?}");
    assert!(input.size.width > px(60.0), "{input:?}");
}

/// Two horizontal fields in a group, descriptions of different lengths.
#[component]
fn Columns() -> impl IntoElement {
    let row = |name: &'static str, words: &'static str| {
        field()
            .orientation(FieldOrientation::Horizontal)
            .child(
                field_content()
                    .child(field_label().child(text(name)))
                    .child(field_description().child(text(words))),
            )
            .child(input().accessibility_label(name))
    };
    view().p(px(20.0)).w(px(560.0)).child(
        field_group()
            .child(row("Name", "Your full name."))
            .child(row(
                "Message",
                "You can write your message here. Keep it short.",
            )),
    )
}

#[test]
fn horizontal_fields_line_up_in_columns() {
    let app = start::<Columns>(true);
    let name = bounds(&app, "label:Name");
    let message = bounds(&app, "label:Message");
    // The label side and the control share each row equally, so the
    // controls start at the same x whatever the descriptions say.
    assert!(
        (name.origin.x - message.origin.x).0.abs() < 0.5,
        "{name:?} {message:?}"
    );
    assert!(
        (name.size.width - message.size.width).0.abs() < 0.5,
        "{name:?} {message:?}"
    );
    assert!(name.size.width > px(240.0), "{name:?}");
}

/// A select and a combobox beside their labels.
#[component]
fn Pickers() -> impl IntoElement {
    let items = || {
        vec![
            SelectItem::new("nl", "Netherlands"),
            SelectItem::new("jp", "Japan"),
        ]
    };
    fn row(name: &'static str, control: impl IntoElement) -> impl IntoElement {
        field()
            .orientation(FieldOrientation::Horizontal)
            .child(
                field_content()
                    .child(field_label().child(text(name)))
                    .child(field_description().child(text("Where it is."))),
            )
            .child(control)
    }
    view().p(px(20.0)).w(px(480.0)).child(
        field_group()
            .child(row(
                "Country",
                select()
                    .items(items())
                    .placeholder("Pick one")
                    .accessibility_label("Country picker"),
            ))
            .child(row(
                "Region",
                combobox()
                    .items(items())
                    .placeholder("Search")
                    .accessibility_label("Region picker"),
            )),
    )
}

#[test]
fn a_horizontal_fields_text_is_level_with_a_select_or_a_combobox() {
    let app = start::<Pickers>(true);
    for (label, control) in [
        ("text:Country", "role:combobox[Country picker]"),
        ("text:Region", "role:combobox[Region picker]"),
    ] {
        let label = bounds(&app, label);
        let control = bounds(&app, control);
        // The label's line on the control's one line of text: the same
        // middle.
        let middle = |b: Bounds<Points>| b.origin.y + b.size.height / 2.0;
        assert!(
            (middle(label) - middle(control)).0.abs() < 0.01,
            "{label:?} {control:?}"
        );
    }
}

/// `FieldError`s: none, one message, several (one repeated, one empty),
/// and children over messages.
#[component]
fn Errors() -> impl IntoElement {
    let many = signal(FieldErrors::from_iter([
        "Too short.",
        "",
        "No digits.",
        "Too short.",
    ]));
    view()
        .p(px(20.0))
        .w(px(400.0))
        .child(field_error().errors(FieldErrors::default()))
        .child(field_error().errors(FieldErrors::from_iter(["Only one."])))
        .child(field_error().errors(move || many.get()))
        .child(
            field_error()
                .errors(FieldErrors::from_iter(["Hidden."]))
                .child(text("Children win.")),
        )
        .child(
            view()
                .on_press(move || many.set(FieldErrors::default()))
                .child(text("Fix")),
        )
}

#[test]
fn field_error_shows_its_messages_once_each_and_nothing_without() {
    let mut app = start::<Errors>(true);
    let screen = app.screen();
    assert_eq!(screen.count("role:alert").unwrap(), 3);
    assert!(app.shows("Only one."));
    assert_eq!(app.screen().count("text:Too short.").unwrap(), 1);
    assert!(app.shows("No digits."));
    assert_eq!(app.screen().count("text:•").unwrap(), 2);
    assert!(app.shows("Children win."));
    assert!(!app.shows("Hidden."));
    app.press("text:Fix").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert_eq!(app.screen().count("role:alert").unwrap(), 2);
}

/// Choice cards: radios and a checkbox, each card a whole option.
#[component]
fn Cards() -> impl IntoElement {
    let plan = signal(None::<SharedString>);
    let backup = signal(false);
    let card = |title: &'static str, value: &'static str| {
        field_label().child(
            field()
                .orientation(FieldOrientation::Horizontal)
                .child(
                    field_content()
                        .child(field_title().child(text(title)))
                        .child(field_description().child(text("A plan."))),
                )
                .child(radio_group_item().value(value).accessibility_label(title)),
        )
    };
    view()
        .p(px(20.0))
        .w(px(400.0))
        .gap(px(8.0))
        .child(
            radio_group()
                .value(plan)
                .on_change(move |v: &SharedString| plan.set(Some(v.clone())))
                .accessibility_label("Plan")
                .child(card("Kubernetes", "k8s"))
                .child(card("Virtual machine", "vm")),
        )
        .child(
            field_label().child(
                field()
                    .orientation(FieldOrientation::Horizontal)
                    .child(
                        checkbox()
                            .checked(backup)
                            .on_change(move |c: &bool| backup.set(*c))
                            .accessibility_label("Backup"),
                    )
                    .child(field_content().child(field_title().child(text("Daily backup")))),
            ),
        )
        .child(text(move || {
            format!(
                "plan:{} backup:{}",
                plan.get().unwrap_or_default(),
                backup.get() as u8
            )
        }))
}

/// The card around the text `selector` names: its first ancestor that
/// starts past the padding (16) left of it (the field inside the card
/// starts at the edge's inside, the parts inside it with the text).
fn card_of(app: &Headless, selector: &str) -> String {
    let nodes = app.screen().layout_nodes();
    let x = bounds(app, selector).origin.x;
    let mut at = app.screen().id(selector).unwrap();
    loop {
        let parent = nodes.iter().find(|n| n.id == at).unwrap().parent;
        if bounds(app, &format!("view:{parent}")).origin.x < x - px(16.5) {
            return format!("view:{parent}");
        }
        at = parent;
    }
}

#[test]
fn a_choice_card_presses_its_control_and_shows_it_checked() {
    let mut app = start::<Cards>(true);
    // The edge (1), then the padding (16).
    let card = bounds(&app, &card_of(&app, "text:Kubernetes"));
    let title = bounds(&app, "text:Kubernetes");
    assert_eq!(title.origin.x - card.origin.x, px(17.0));
    assert_eq!(fill(&app, &card_of(&app, "text:Kubernetes")), None);
    app.press("text:A plan. >> nth=0").unwrap();
    app.wait_for("text:plan:k8s backup:0").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert_eq!(
        fill(&app, &card_of(&app, "text:Kubernetes")),
        light(FIELD_CHOICE_CARD_CHECKED)
    );
    // The control's own press: once.
    app.press("role:checkbox[Backup]").unwrap();
    app.wait_for("text:plan:k8s backup:1").unwrap();
    app.press("text:Daily backup").unwrap();
    app.wait_for("text:plan:k8s backup:0").unwrap();
    assert_eq!(
        app.screen()
            .accessibility_state("role:checkbox[Backup]")
            .unwrap()
            .checked,
        Some(Checked::False)
    );
}

/// A disabled set with a legend, a description and a group, and a
/// separator with a word.
#[component]
fn Sets() -> impl IntoElement {
    view()
        .p(px(20.0))
        .w(px(400.0))
        .child(
            field_set()
                .disabled(true)
                .accessibility_label("Payment")
                .child(field_legend().child(text("Payment")))
                .child(field_description().child(text("Secure.")))
                .child(
                    field_group().child(
                        field()
                            .child(field_label().child(text("Card")))
                            .child(input().accessibility_label("Card box")),
                    ),
                ),
        )
        .child(
            field_legend()
                .variant(FieldLegendVariant::Label)
                .child(text("Small legend")),
        )
        .child(field_separator().child(text("Or")))
}

#[test]
fn a_set_disables_its_fields_and_spaces_its_parts() {
    let app = start::<Sets>(true);
    assert!(app.screen().matches("role:group[Payment]").unwrap());
    assert!(!app.screen().enabled("label:Card box").unwrap());
    let legend = bounds(&app, "text:Payment");
    let description = bounds(&app, "text:Secure.");
    let card = bounds(&app, "text:Card");
    // The legend's line (24), then `field-set-header-gap` (8): the set's
    // gap (16) less the description's pull (8).
    assert_eq!(legend.size.height, px(24.0));
    assert_eq!(description.origin.y - legend.origin.y, px(24.0 + 8.0));
    // The heading to the first field: the set's gap, as far as one field
    // is from the next (`field-group-gap`).
    assert_eq!(
        card.origin.y - (description.origin.y + description.size.height),
        px(16.0)
    );
    assert_eq!(size(&app, "text:Small legend").1, 20.0);
}

#[test]
fn a_separator_is_20_tall_with_its_word_on_the_line() {
    let app = start::<Sets>(true);
    let word = bounds(&app, "text:Or");
    assert_eq!(word.size.height, px(20.0));
    // Centered on the 360-wide line.
    assert!((word.origin.x + word.size.width / 2.0 - px(200.0)).0.abs() < 1.0);
}

/// A responsive field in a wide group and in a narrow one.
#[component]
fn Responsive() -> impl IntoElement {
    let one = |name: &'static str| {
        field()
            .orientation(FieldOrientation::Responsive)
            .child(
                field_content()
                    .child(field_label().child(text(name)))
                    .child(field_description().child(text("Help."))),
            )
            .child(input().accessibility_label(name))
    };
    view()
        .p(px(20.0))
        .child(view().w(px(600.0)).child(field_group().child(one("Wide"))))
        .child(
            view()
                .w(px(300.0))
                .child(field_group().child(one("Narrow"))),
        )
}

#[test]
fn a_responsive_field_is_horizontal_from_448_and_never_shown_vertical_first() {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<Responsive>())
    };
    config.environment.os = Os::MacOs;
    let mut app = Headless::start(config).unwrap();
    // Every frame each view is given, in order.
    let frames: Arc<Mutex<HashMap<NodeId, Vec<Bounds<Points>>>>> = Arc::default();
    let seen = frames.clone();
    let visible: Arc<Mutex<HashMap<NodeId, Vec<f32>>>> = Arc::default();
    let seen_visible = visible.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            match item {
                MountItem::Frame { id, frame } => {
                    seen.lock().unwrap().entry(*id).or_default().push(*frame);
                }
                MountItem::ViewStyle { id, style } => {
                    seen_visible
                        .lock()
                        .unwrap()
                        .entry(*id)
                        .or_default()
                        .push(style.opacity);
                }
                _ => {}
            }
        }
    });
    app.first_render().unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    let wide = bounds(&app, "label:Wide");
    let narrow = bounds(&app, "label:Narrow");
    let wide_label = bounds(&app, "text:Wide");
    let narrow_label = bounds(&app, "text:Narrow");
    // Wide: beside its text, the text level with its line (32 tall, so 6
    // down); narrow: under it.
    assert_eq!(wide_label.origin.y, wide.origin.y + px(6.0));
    assert!(narrow.origin.y > narrow_label.origin.y);
    // Every frame the wide field's input was given puts it beside its
    // text (at the field's top, past the text), from the first: never
    // under it.
    let input = app.screen().id("label:Wide").unwrap();
    let frames = frames.lock().unwrap();
    let placed = frames.get(&input).cloned().unwrap_or_default();
    assert!(!placed.is_empty());
    for frame in &placed {
        assert!(
            frame.origin.y == px(0.0) && frame.origin.x > px(0.0),
            "{placed:?}"
        );
    }
}

#[test]
fn a_tsx_field_error_with_a_null_child_makes_nothing() {
    let mut app = start_tsx("tests/tsx/field.tsx", true);
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(!app.screen().matches("role:alert").unwrap());
    assert_eq!(
        app.screen()
            .accessibility_description("label:Name box")
            .unwrap()
            .as_deref(),
        Some("Your full name.")
    );
    app.press("role:button[Clear]").unwrap();
    app.wait_for("text:Enter your name.").unwrap();
    assert!(app.screen().matches("role:alert").unwrap());
    assert!(
        app.screen()
            .accessibility_state("label:Name box")
            .unwrap()
            .invalid
    );
    assert_eq!(
        app.screen()
            .accessibility_description("label:Name box")
            .unwrap()
            .as_deref(),
        Some("Enter your name.")
    );
    // The label focuses the input without a ref.
    app.press("text:Name").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    let input = app.screen().id("label:Name box").unwrap();
    assert!(
        app.screen()
            .commands()
            .iter()
            .any(|(id, c)| *id == input && matches!(c, Command::Focus))
    );
}

/// TSX apps' declarations: every part, the orientation, and the errors'
/// shape (what validation libraries give).
#[test]
fn tsx_gets_the_field_parts() {
    let registry = nsh_longbridge::registry();
    assert_eq!(registry.undocumented(), Vec::<String>::new());
    let ts = nsh_core::element::declarations(&registry, &[]);
    let props = |name: &str| {
        let start = ts
            .find(&format!("export interface {name}Props"))
            .unwrap_or_else(|| panic!("{name}Props"));
        ts[start..start + ts[start..].find("\n}").unwrap()].to_owned()
    };
    for part in [
        "Field",
        "FieldLabel",
        "FieldDescription",
        "FieldError",
        "FieldContent",
        "FieldTitle",
        "FieldGroup",
        "FieldSet",
        "FieldLegend",
        "FieldSeparator",
    ] {
        props(part);
    }
    let field = props("Field");
    assert!(field.contains("orientation?:"), "{field}");
    let error = props("FieldError");
    assert!(
        error.contains("errors?: ({ message?: string | null } | null | undefined)[]"),
        "{error}"
    );
    assert!(props("FieldLabel").contains("htmlFor?:"));
}

/// A field whose label has the class that widens its hit area (as the
/// spec's Pointer and touch says).
#[component]
fn WidenedLabel() -> impl IntoElement {
    field_group().child(
        field()
            .child(
                field_label()
                    .test_id("label")
                    .app_class(Some("-my-1 py-1".into()))
                    .child(text("Name")),
            )
            .child(input().accessibility_label("Name box")),
    )
}

#[test]
fn a_labels_hit_area_widens_with_a_class_and_nothing_moves() {
    for desktop in [true, false] {
        let app = start::<WidenedLabel>(desktop);
        let label = bounds(&app, "id:label");
        assert_eq!((label.origin.y, label.size.height), (px(-4.0), px(28.0)));
        assert_eq!(bounds(&app, "text:Name").origin.y, px(0.0));
        assert_eq!(bounds(&app, "label:Name box").origin.y, px(28.0));
    }
}

/// Errors that say more to screen readers than they show, and errors that
/// are heard at once, when idle or only with their control.
#[component]
fn Announced() -> impl IntoElement {
    let status = signal(AccessibilityRole::Summary);
    let error = |name: &'static str, role: Option<Signal<AccessibilityRole>>| {
        let error = field_error().test_id(name).child(text("Name is required."));
        let error = match role {
            Some(role) => error.role(move || Some(role.get())),
            None => error,
        };
        field()
            .invalid(true)
            .child(field_label().child(text(name)))
            .child(input().accessibility_label(format!("{name} box")))
            .child(error)
    };
    view()
        .p(px(20.0))
        .w(px(400.0))
        .child(
            field()
                .invalid(true)
                .child(field_label().child(text("Legal name")))
                .child(input().accessibility_label("Legal name box"))
                .child(
                    field_error()
                        .accessibility_label("Name is required. Use the name on your passport.")
                        .child(text("Name is required.")),
                ),
        )
        .child(error("assertive", None))
        .child(error("polite", Some(status)))
        .child(error("quiet", Some(signal(AccessibilityRole::None))))
        .child(
            view()
                .on_press(move || status.set(AccessibilityRole::Alert))
                .child(text("Urgent")),
        )
}

/// The accessibility props of each view, as the host last got them.
type Props = Arc<Mutex<HashMap<NodeId, Accessibility>>>;

/// [`Announced`] on a desktop, with every view's accessibility props kept
/// from the first frame.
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
fn a_field_errors_accessibility_label_is_what_screen_readers_hear() {
    let (app, _) = start_announced();
    let said = "Name is required. Use the name on your passport.";
    // Shown as written; announced, and read with the control, with what
    // only screen readers need.
    assert!(app.shows("Name is required."));
    assert!(
        app.screen()
            .matches(&format!("role:alert[{said}]"))
            .unwrap()
    );
    assert_eq!(
        app.screen()
            .accessibility_description("label:Legal name box")
            .unwrap()
            .as_deref(),
        Some(said)
    );
    // Without one, its text.
    assert_eq!(
        app.screen()
            .accessibility_description("label:assertive box")
            .unwrap()
            .as_deref(),
        Some("Name is required.")
    );
}

#[test]
fn a_field_error_is_heard_at_once_when_idle_or_only_with_its_control() {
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
    // ARIA's `status`: heard once the user is idle.
    assert_eq!(
        live(&app, "polite"),
        (AccessibilityRole::Summary, LiveRegion::Polite)
    );
    // Not an alert, which screen readers would announce by its role
    // alone: no live region either, read with its control only.
    assert_eq!(
        live(&app, "quiet"),
        (AccessibilityRole::None, LiveRegion::None)
    );
    assert_eq!(
        app.screen()
            .accessibility_description("label:quiet box")
            .unwrap()
            .as_deref(),
        Some("Name is required.")
    );
    app.press("text:Urgent").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert_eq!(
        live(&app, "polite"),
        (AccessibilityRole::Alert, LiveRegion::Assertive)
    );
}

/// A dialog opened from a disabled set.
#[component]
fn DialogInSet() -> impl IntoElement {
    view().p(px(20.0)).child(
        field_set()
            .disabled(true)
            .accessibility_label("Locked set")
            .child(
                field()
                    .child(field_label().child(text("Card")))
                    .child(input().accessibility_label("Card box")),
            )
            .child(
                dialog().trigger(button().child("Edit")).child(
                    dialog_content()
                        .child(dialog_title().child("Change the card"))
                        .child(input().accessibility_label("Dialog box"))
                        .child(checkbox().accessibility_label("Dialog check")),
                ),
            ),
    )
}

#[test]
fn a_dialog_opened_from_a_disabled_set_is_not_disabled() {
    let mut app = start::<DialogInSet>(true);
    assert!(!app.screen().enabled("label:Card box").unwrap());
    app.press("role:button[Edit]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Change the card"));
    assert!(app.screen().enabled("label:Dialog box").unwrap());
    assert!(app.screen().enabled("role:checkbox[Dialog check]").unwrap());
}

/// A popover in an invalid field that has no control of its own.
#[component]
fn PopoverInField() -> impl IntoElement {
    view().p(px(20.0)).w(px(400.0)).child(
        field()
            .invalid(true)
            .child(field_label().child(text("Amount")))
            .child(
                view().self_start().child(
                    popover()
                        .trigger(button().child("Pick"))
                        .child(input().accessibility_label("Popover box")),
                ),
            )
            .child(field_description().child(text("In dollars."))),
    )
}

#[test]
fn a_popovers_input_in_a_field_is_not_its_control() {
    let mut app = start::<PopoverInField>(true);
    app.press("role:button[Pick]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let boxed = app.screen().id("label:Popover box").unwrap();
    // Neither the field's `invalid` nor its description reaches it.
    assert!(
        !app.screen()
            .accessibility_state("label:Popover box")
            .unwrap()
            .invalid
    );
    assert_eq!(
        app.screen()
            .accessibility_description("label:Popover box")
            .unwrap(),
        None
    );
    // The field's label does not focus it.
    app.press("text:Amount").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(
        !app.screen()
            .commands()
            .iter()
            .any(|(id, c)| *id == boxed && matches!(c, Command::Focus))
    );
}

/// A small input group whose addon opens a popover with an input.
#[component]
fn PopoverInGroup() -> impl IntoElement {
    view().p(px(20.0)).w(px(400.0)).child(
        input_group()
            .size(Size::Sm)
            .child(input().accessibility_label("Price"))
            .child(
                input_group_addon().align(InputGroupAlign::InlineEnd).child(
                    popover()
                        .trigger(button().child("Unit"))
                        .child(input().accessibility_label("Unit box")),
                ),
            ),
    )
}

#[test]
fn a_popovers_input_opened_from_a_group_draws_its_own_frame() {
    let mut app = start::<PopoverInGroup>(true);
    app.press("role:button[Unit]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    // Its own size (`md`, framed), not the group's (`sm`, inside the
    // group's frame).
    assert_eq!(
        bounds(&app, "label:Unit box").size.height.0,
        common::length(INPUT_HEIGHT_MD)
    );
}

/// A radio group in a field with a description, and one with an error.
#[component]
fn RadiosDescribed() -> impl IntoElement {
    let plan = signal(None::<SharedString>);
    view()
        .p(px(20.0))
        .w(px(400.0))
        .child(
            field()
                .child(field_label().child(text("Plan")))
                .child(
                    radio_group()
                        .value(plan)
                        .on_change(move |v: &SharedString| plan.set(Some(v.clone())))
                        .accessibility_label("Plan")
                        .child(radio_group_item().value("free").accessibility_label("Free"))
                        .child(radio_group_item().value("pro").accessibility_label("Pro")),
                )
                .child(field_description().child(text("Billed monthly."))),
        )
        .child(
            field()
                .invalid(true)
                .child(field_label().child(text("Region")))
                .child(
                    radio_group()
                        .accessibility_label("Region")
                        .child(radio_group_item().value("eu").accessibility_label("EU")),
                )
                .child(field_error().child(text("Pick a region."))),
        )
}

#[test]
fn a_radio_groups_items_are_described_by_its_field() {
    let app = start::<RadiosDescribed>(true);
    for (radio, words) in [
        ("role:radio[Free]", "Billed monthly."),
        ("role:radio[Pro]", "Billed monthly."),
        ("role:radio[EU]", "Pick a region."),
    ] {
        assert_eq!(
            app.screen()
                .accessibility_description(radio)
                .unwrap()
                .as_deref(),
            Some(words),
            "{radio}"
        );
    }
}

/// A switch, a slider, a range slider and a combobox, each in a field with
/// a description, and each in an invalid field with an error.
#[component]
fn ControlsDescribed() -> impl IntoElement {
    let items = || vec![SelectItem::new("nl", "Netherlands")];
    fn described(name: &'static str, control: impl IntoElement) -> impl IntoElement {
        field()
            .child(field_label().child(text(name)))
            .child(control)
            .child(field_description().child(text(format!("{name}, described."))))
    }
    fn failing(name: &'static str, control: impl IntoElement) -> impl IntoElement {
        field()
            .invalid(true)
            .child(field_label().child(text(name)))
            .child(control)
            .child(field_error().child(text(format!("{name}, failing."))))
    }
    view()
        .p(px(20.0))
        .w(px(400.0))
        .child(described(
            "Alerts",
            switch().checked(false).accessibility_label("Alerts"),
        ))
        .child(failing(
            "Terms",
            switch().checked(false).accessibility_label("Terms"),
        ))
        .child(described("Volume", slider().accessibility_label("Volume")))
        .child(failing(
            "Price",
            slider()
                .default_value(SliderValue::Range(20.0, 80.0))
                .start_accessibility_label("Lowest")
                .accessibility_label("Highest"),
        ))
        .child(described(
            "Country",
            combobox().items(items()).accessibility_label("Country"),
        ))
        .child(failing(
            "Region",
            combobox().items(items()).accessibility_label("Region"),
        ))
}

/// Asserts that screen readers hear each control described by `words`.
fn assert_described(app: &Headless, cases: &[(&str, &str)]) {
    for (control, words) in cases {
        assert_eq!(
            app.screen()
                .accessibility_description(control)
                .unwrap()
                .as_deref(),
            Some(*words),
            "{control}"
        );
    }
}

/// A switch's root, the element screen readers reach, is described by its
/// field: the description, or the error while the field is invalid.
#[test]
fn a_switch_is_described_by_its_field() {
    let app = start::<ControlsDescribed>(true);
    assert_described(
        &app,
        &[
            ("role:switch[Alerts]", "Alerts, described."),
            ("role:switch[Terms]", "Terms, failing."),
        ],
    );
}

/// Each thumb of a slider, a range's two included, is described by its
/// field.
#[test]
fn a_sliders_thumbs_are_described_by_their_field() {
    let app = start::<ControlsDescribed>(true);
    assert_described(
        &app,
        &[
            ("role:adjustable[Volume]", "Volume, described."),
            ("role:adjustable[Lowest]", "Price, failing."),
            ("role:adjustable[Highest]", "Price, failing."),
        ],
    );
}

/// A combobox's input is described by its field.
#[test]
fn a_comboboxs_input_is_described_by_its_field() {
    let app = start::<ControlsDescribed>(true);
    assert_described(
        &app,
        &[
            ("role:combobox[Country]", "Country, described."),
            ("role:combobox[Region]", "Region, failing."),
        ],
    );
}

/// From TSX, as from Rust: a dialog opened from a disabled set is not
/// disabled, and a popover's input in an invalid field is not its control.
#[test]
fn from_tsx_an_overlays_content_is_not_part_of_the_field_around_it() {
    let mut app = start_tsx("tests/tsx/field_overlays.tsx", true);
    assert!(!app.screen().enabled("label:Card box").unwrap());
    app.press("role:button[Edit]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Change the card"));
    assert!(app.screen().enabled("label:Dialog box").unwrap());
    // Its field has the focus, as it opens (Escape would go to it).
    app.press("role:button[Close]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Change the card"));

    app.press("role:button[Pick]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let state = app
        .screen()
        .accessibility_state("label:Popover box")
        .unwrap();
    assert!(!state.invalid);
    assert_eq!(
        app.screen()
            .accessibility_description("label:Popover box")
            .unwrap(),
        None
    );
}

/// Where a press focuses what it lands on (Windows, Linux, the web), a
/// press on a choice card focuses its control as a press on the control
/// would: the arrows go on from it at once. The pointer's focus draws no
/// ring. On macOS a press moves no focus, the card's either.
#[test]
fn a_choice_card_focuses_its_control_where_a_press_focuses() {
    let mut config = nsh_engine::EngineConfig {
        viewport: nsh_core::Size::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<Cards>())
    };
    config.environment.os = nsh_core::platform::Os::Windows;
    let mut app = Headless::start(config).unwrap();
    let styles = common::watch_styles(&mut app);
    app.first_render().unwrap();
    app.press("text:A plan. >> nth=0").unwrap();
    app.wait_for("text:plan:k8s backup:0").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let circle = |app: &Headless, name: &str| {
        let item = app.screen().id(&format!("role:radio[{name}]")).unwrap();
        app.screen()
            .layout_nodes()
            .iter()
            .find(|n| n.parent == item)
            .map(|n| n.id)
            .unwrap()
    };
    let k8s = circle(&app, "Kubernetes");
    assert_eq!(common::focus_ring(&styles, k8s), None, "no ring");
    app.press_key("Down").unwrap();
    app.wait_for("text:plan:vm backup:0").unwrap();
    // The keyboard's focus rings.
    app.run_for(Duration::from_millis(300)).unwrap();
    let vm = circle(&app, "Virtual machine");
    assert!(
        common::focus_ring(&styles, vm).is_some(),
        "the keyboard's ring"
    );

    let mut app = start::<Cards>(true);
    app.press("text:A plan. >> nth=0").unwrap();
    app.wait_for("text:plan:k8s backup:0").unwrap();
    app.press_key("Down").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(app.shows("plan:k8s backup:0"));
}
