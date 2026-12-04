//! `TimeField`: the library's time field on `nsh/base`'s `TimeField` (the
//! segments, their keys and presses, the native field under them that
//! owns the keyboard and what screen readers know, the value, `min` and
//! `max`). The library draws the field look on its root and the segments'
//! look. `DatePicker`'s time row is drawn by the same functions here
//! ([`field_style`], [`field_class`], [`segment_style`], [`segment_class`],
//! [`separator_style`], [`hour_cycle_or_users`]). API:
//! `docs/components/time-field.md`.

use nsh_base::time_field as base_time_field;
use nsh_core::{
    element::{Style, StyleRefinement, TextPartStyle, locale_settings},
    prelude::*,
};

pub use nsh_base::{HourCycle, TimeOfDay, TimePrecision};

use crate::{
    components::input,
    foundation::{
        class::Classes,
        field::{
            self, INPUT_BACKGROUND, INPUT_BORDER, INPUT_BORDER_FOCUS, INPUT_BORDER_INVALID,
            INPUT_BORDER_WIDTH, INPUT_FOREGROUND, INPUT_PLACEHOLDER_FOREGROUND, INPUT_RADIUS,
            INPUT_RING, INPUT_RING_INVALID, INPUT_RING_WIDTH, INPUT_SHADOW, Kind,
        },
        labels::{self, Label},
        menu::{MENU_ITEM_FOCUS, MENU_ITEM_FOCUS_FOREGROUND},
        motion, shadow,
        size::{Size, pointer},
        typography::line_height,
    },
    theme::{
        Theme, Token, kind,
        semantic::{OPACITY_DISABLED, RADIUS_XS},
        theme,
    },
    tokens,
};

tokens! {
    /// The fill of the segment the keys edit: the menu's row highlight.
    TIME_FIELD_SEGMENT_FOCUS: Color = "time-field-segment-focus" => |t| t.color(MENU_ITEM_FOCUS),
    /// The text of the segment the keys edit.
    TIME_FIELD_SEGMENT_FOCUS_FOREGROUND: Color = "time-field-segment-focus-foreground" => |t| t.color(MENU_ITEM_FOCUS_FOREGROUND),
}

/// The props of [`TimeField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimeFieldProps {
    /// The time (controlled), `"HH:MM"` or `"HH:MM:SS"`, 24-hour: the app
    /// owns it and sets it in `onChange`. Without it the field keeps its
    /// own.
    pub value: Prop<Option<TimeOfDay>>,
    /// The time at first, while `value` is not set (default `00:00`).
    #[prop(default)]
    pub default_value: Prop<TimeOfDay>,
    /// The earliest time (default none): a step that would go before it
    /// lands on it, and a typed time before it is held to it. Ignored with
    /// a `max` earlier than it.
    pub min: Prop<Option<TimeOfDay>>,
    /// The latest time (default none). As `min`, from above.
    pub max: Prop<Option<TimeOfDay>>,
    /// The smallest unit it edits (default `"minute"`): `09:30`, or
    /// `09:30:15` with `"second"`.
    #[prop(default)]
    pub precision: Prop<TimePrecision>,
    /// How it counts the hours: `"h23"` (00 to 23) or `"h12"` (12 to 11,
    /// with AM / PM); left out, the user's (12-hour where the user's
    /// settings are).
    pub hour_cycle: Prop<Option<HourCycle>>,
    /// Its size (`xs`, `sm`, `md`, `lg`): height, text and padding change
    /// together, as an `Input`'s.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No focus and no editing, at half opacity. Or'ed with an enclosing
    /// `Field`'s or `FieldSet`'s.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The app's checks reject the time: a destructive edge (and ring
    /// while focused). Or'ed with an enclosing `Field`'s.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// What screen readers call the field: "Time" (the library's `time`
    /// label) when left out.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Tailwind classes of each segment (hours, minutes, seconds, AM /
    /// PM): `focus:` on the edited one while the field has the focus,
    /// `disabled:` with the field.
    pub segment_class: Prop<Option<SharedString>>,
    /// The inline style of each segment, over the library's look.
    #[prop(default)]
    pub segment_style: Prop<TextPartStyle>,
    /// Tailwind classes of each `:` between the numbers.
    pub separator_class: Prop<Option<SharedString>>,
    /// The inline style of each `:`, over the library's look.
    #[prop(default)]
    pub separator_style: Prop<TextPartStyle>,
}

/// The events of a [`TimeField`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimeFieldEvent {
    /// The user changed the time: `"HH:MM"`, or `"HH:MM:SS"` with seconds,
    /// 24-hour. A `value` the app sets is never reported.
    #[args(value)]
    Change(TimeOfDay),
}

/// A time of day typed or stepped a segment at a time: the hour, the
/// minute, with `precision="second"` the second, on a 12-hour clock AM /
/// PM, in a field that looks like an `Input`. Digits, Up / Down, `a` / `p`
/// and Backspace edit the selected segment; Left / Right and Tab move
/// between them; a press selects one.
#[component]
pub fn TimeField(props: TimeFieldProps, cx: Scope<TimeFieldEvent>) -> impl IntoElement {
    let t = theme();
    // `nsh/base`'s field keeps its native field to itself: a label's press
    // cannot focus it (the spec's NSH gaps 1).
    let joined = field::join(cx.__host(), Kind::Inert, move || props.disabled.get());
    let disabled = move || props.disabled.get() || joined.disabled();
    let invalid = move || props.invalid.get() || joined.invalid();
    // One line of text in the middle.
    joined.report_first_line(move || t.length(input::height_token(props.size.get())) / 2.0);
    let mut el = base_time_field()
        .value(props.value)
        .default_value(props.default_value)
        .min(props.min)
        .max(props.max)
        .precision(props.precision)
        .hour_cycle(move || hour_cycle_or_users(props.hour_cycle.get()))
        .disabled(disabled)
        .accessibility_label(move || {
            Some(
                props
                    .accessibility_label
                    .get()
                    .unwrap_or_else(|| labels::text(Label::Time)),
            )
        })
        .accessibility_described_by(move || joined.described_by())
        .segment_class(move || {
            Some(segment_class(
                t,
                TIME_FIELD_SEGMENT_FOCUS,
                TIME_FIELD_SEGMENT_FOCUS_FOREGROUND,
                props.segment_class.get(),
            ))
        })
        .separator_class(props.separator_class)
        .on_change(move |value: &TimeOfDay| cx.emit(TimeFieldEvent::Change(*value)))
        // As wide as its segments where a column stretches its children
        // (`w-fit`); beside a label in a horizontal field it shrinks with
        // the row. The app's class goes over it.
        .app_class(move || {
            let fit = if joined.in_row() {
                "w-fit min-w-0 shrink"
            } else {
                "w-fit"
            };
            Some(field_class(t, invalid(), Some(fit.into())))
        })
        // The edge and ring change over `duration`, as the other fields'.
        .inline_style(move || {
            let motion = StyleRefinement::default()
                .transition_all()
                .duration(motion::duration(t))
                .ease_bezier(0.4, 0.0, 0.2, 1.0);
            field_style(t, props.size.get(), Style::from(motion))
        });
    let parts = el.__element().__props_mut();
    parts.segment_style = Prop::from(IntoReactive::<TextPartStyle>::into_reactive(move || {
        segment_style(t, props.segment_style.get())
    }));
    parts.separator_style = Prop::from(IntoReactive::<TextPartStyle>::into_reactive(move || {
        separator_style(t, props.separator_style.get())
    }));
    el
}

/// `hour_cycle`, else the user's: 12-hour where `localeSettings()` says
/// so, else 24-hour (`nsh/base`'s default is 24-hour).
pub(crate) fn hour_cycle_or_users(hour_cycle: Option<HourCycle>) -> HourCycle {
    hour_cycle.unwrap_or_else(|| {
        if locale_settings().hour_cycle.twelve_hour() {
            HourCycle::H12
        } else {
            HourCycle::H23
        }
    })
}

/// A time field's look at `size` (the field look, but its edge's color,
/// which is a class: it changes with `focus-within:`, and an inline color
/// would win), then the app's style.
pub(crate) fn field_style(t: Theme, size: Size, app: Style) -> Style {
    let font_size = t.length(input::font_size_token(size));
    let look = StyleRefinement::default()
        .relative()
        .items_center()
        .h(t.length(input::height_token(size)))
        .px(t.length(input::padding_token(size)))
        .rounded(t.length(INPUT_RADIUS))
        .border(t.length(INPUT_BORDER_WIDTH))
        .bg(t.color(INPUT_BACKGROUND))
        .text_color(t.color(INPUT_FOREGROUND))
        .text_size(font_size)
        .line_height(line_height(font_size))
        .whitespace_nowrap()
        .cursor(Cursor::Default);
    Style::from(look)
        .then(&shadow::shadow(t, shadow::level(t.number(INPUT_SHADOW))))
        .then(&app)
}

/// A time field's classes: the field look's edge color (`invalid`'s
/// while the app rejects the time), the focus edge and (with a pointer)
/// ring while the native field inside has the focus (`focus-within:`),
/// the disabled opacity, the edge's transition; then the app's.
pub(crate) fn field_class(t: Theme, invalid: bool, app: Option<SharedString>) -> SharedString {
    let (border, focus, ring) = if invalid {
        (
            INPUT_BORDER_INVALID,
            INPUT_BORDER_INVALID,
            INPUT_RING_INVALID,
        )
    } else {
        (INPUT_BORDER, INPUT_BORDER_FOCUS, INPUT_RING)
    };
    let mut class = Classes::new();
    class = class.color("", "border", t.color(border));
    class = class.color("focus-within", "border", t.color(focus));
    if pointer() {
        class = class.push(&format!(
            "focus-within:ring-[{}px]",
            f32::from(t.length(INPUT_RING_WIDTH))
        ));
        class = class.color("focus-within", "ring", t.color(ring));
    }
    class = class.push(&format!(
        "disabled:opacity-[{}]",
        t.number(OPACITY_DISABLED)
    ));
    class.then(app)
}

/// A segment's look, then the app's style.
pub(crate) fn segment_style(t: Theme, app: TextPartStyle) -> TextPartStyle {
    let look = StyleRefinement::default()
        .px(px(2.0))
        .rounded(t.length(RADIUS_XS))
        .tabular_nums();
    TextPartStyle::from(Style::from(look).then(&Style::from(app)))
}

/// The `:` between the segments, then the app's style.
pub(crate) fn separator_style(t: Theme, app: TextPartStyle) -> TextPartStyle {
    let look = StyleRefinement::default().text_color(t.color(INPUT_PLACEHOLDER_FOREGROUND));
    TextPartStyle::from(Style::from(look).then(&Style::from(app)))
}

/// The segments' classes: the edited one's highlight in `focus` and
/// `foreground` (`focus:`, which `nsh/base` projects on it); then the
/// app's.
pub(crate) fn segment_class(
    t: Theme,
    focus: Token<kind::Color>,
    foreground: Token<kind::Color>,
    app: Option<SharedString>,
) -> SharedString {
    Classes::new()
        .color("focus", "bg", t.color(focus))
        .color("focus", "text", t.color(foreground))
        .then(app)
}
