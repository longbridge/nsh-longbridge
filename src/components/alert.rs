//! `Alert` and its parts: a notice in the page, with an icon, a title, a
//! description and an action, on a bordered surface. No behavior.
//! API: `docs/components/alert.md`.

use nsh_core::{LiveRegion, element::Style, prelude::*};

use crate::{
    foundation::{
        class::Classes,
        icon::{IconName, icon_size_token, icon_view, provide_text_color},
        size::Size,
        typography::{label_or_as_is, line_height, medium},
    },
    theme::{
        Theme,
        seeds::SPACING,
        semantic::{
            BORDER, BORDER_WIDTH, CARD, CARD_FOREGROUND, DESTRUCTIVE, MUTED_FOREGROUND, RADIUS_LG,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// The alert's fill.
    ALERT: Color = "alert" => |t| t.color(CARD),
    /// The alert's text: its title, icon and the app's own text in it.
    ALERT_FOREGROUND: Color = "alert-foreground" => |t| t.color(CARD_FOREGROUND),
    /// The alert's edge.
    ALERT_BORDER: Color = "alert-border" => |t| t.color(BORDER),
    /// The description's text.
    ALERT_DESCRIPTION_FOREGROUND: Color = "alert-description-foreground" => |t| t.color(MUTED_FOREGROUND),
    /// The destructive variant's title, icon and text.
    ALERT_DESTRUCTIVE_FOREGROUND: Color = "alert-destructive-foreground" => |t| t.color(DESTRUCTIVE),
    /// The destructive variant's description (`text-destructive/90`).
    ALERT_DESTRUCTIVE_DESCRIPTION_FOREGROUND: Color = "alert-destructive-description-foreground" => |t| t.color(ALERT_DESTRUCTIVE_FOREGROUND).opacity(0.9),
    /// The alert's corner radius.
    ALERT_RADIUS: Length = "alert-radius" => |t| t.length(RADIUS_LG),
    /// The padding at the alert's start and end (`px-4`).
    ALERT_PADDING_X: Length = "alert-padding-x" => |t| t.length(SPACING) * 4.0,
    /// The padding above and below the alert's content (`py-3`).
    ALERT_PADDING_Y: Length = "alert-padding-y" => |t| t.length(SPACING) * 3.0,
    /// The gap between the icon, the text and the action (`gap-x-3`).
    ALERT_GAP: Length = "alert-gap" => |t| t.length(SPACING) * 3.0,
    /// The gap between the title and the description (`gap-y-0.5`).
    ALERT_TITLE_GAP: Length = "alert-title-gap" => |t| t.length(SPACING) * 0.5,
    /// The gap between the description's paragraphs (`gap-1`).
    ALERT_DESCRIPTION_GAP: Length = "alert-description-gap" => |t| t.length(SPACING),
    /// The title's text size: Tailwind's `text-sm`.
    ALERT_TITLE_FONT_SIZE: Length = "alert-title-font-size" => |t| t.px(14.0),
    /// The description's text size, and the alert's for the app's own
    /// text in it: Tailwind's `text-sm`.
    ALERT_DESCRIPTION_FONT_SIZE: Length = "alert-description-font-size" => |t| t.px(14.0),
}

/// An alert's colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AlertVariant {
    /// The `card` surface and its text.
    #[default]
    Default,
    /// The `destructive` text: an error, a failure.
    Destructive,
}

nsh_core::static_reactive!(AlertVariant: AlertVariant);

/// What an `Alert` tells its parts: where they go in its grid and its
/// colors. The parts register, so the alert makes a column for an action
/// and the action spans the rows of the title and the descriptions.
#[derive(Debug, Clone, Copy)]
struct AlertContext {
    variant: Memo<AlertVariant>,
    icon: Memo<bool>,
    titles: Signal<u32>,
    descriptions: Signal<u32>,
    actions: Signal<u32>,
}

impl AlertContext {
    /// The column of the title and the descriptions.
    fn text_column(self) -> i16 {
        if self.icon.get() { 2 } else { 1 }
    }
}

/// Counts the current part in `count` while it is there.
fn register(count: Signal<u32>) {
    count.update(|n| *n += 1);
    cleanup(move || count.update(|n| *n = n.saturating_sub(1)));
}

/// The props of [`Alert`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertProps {
    /// Its colors: `default`, or `destructive` for an error or a failure.
    #[prop(default)]
    pub variant: Prop<AlertVariant>,
    /// An icon at its start, beside the title, in the alert's text color.
    /// Decorative: screen readers do not read it.
    pub icon: Prop<Option<IconName>>,
    /// What it is for screen readers, which also says how they hear it as
    /// it shows: `alert` (the default) at once; `summary` (ARIA's
    /// `status`) once the user is idle; any other role (`none`) not by
    /// itself, read where the reader reaches it (a notice there from the
    /// start).
    pub role: Prop<Option<AccessibilityRole>>,
    /// Tailwind classes of the icon.
    pub icon_class: Prop<Option<SharedString>>,
    /// The inline style of the icon.
    #[prop(default)]
    pub icon_style: Prop<Style>,
    /// Its parts: `AlertTitle`, `AlertDescription`, `AlertAction`.
    pub children: Prop<Children>,
}

/// An alert: a notice in the page, on a bordered surface, with an icon
/// (`icon`), an `AlertTitle`, an `AlertDescription` and an `AlertAction`.
/// Not interactive: the controls inside work as usual. Screen readers hear
/// it as it shows (its `role`).
#[component]
pub fn Alert(props: AlertProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let cx = AlertContext {
        variant: computed(move || props.variant.get()),
        icon: computed(move || props.icon.get().is_some()),
        titles: signal(0),
        descriptions: signal(0),
        actions: signal(0),
    };
    provide_context(cx);
    let font_size = move || t.length(ALERT_DESCRIPTION_FONT_SIZE);
    let role = move || props.role.get().unwrap_or(AccessibilityRole::Alert);
    let icon_side = move || t.length(icon_size_token(Size::Md));
    // The icon centered on the title's line, in the first column.
    let icon = move || {
        props.icon.get().map(|name| {
            view()
                .col_start(1i16)
                .row_start(1i16)
                .h(move || line_height(t.length(ALERT_TITLE_FONT_SIZE)))
                .items_center()
                .justify_center()
                .child(
                    icon_view(t, move || name, icon_side)
                        .app_class(props.icon_class)
                        .inline_style(move || props.icon_style.get()),
                )
        })
    };
    view()
        .grid()
        .grid_template_columns(move || {
            SharedString::from(match (cx.icon.get(), cx.actions.get() > 0) {
                (true, true) => "auto minmax(0, 1fr) auto",
                (true, false) => "auto minmax(0, 1fr)",
                (false, true) => "minmax(0, 1fr) auto",
                (false, false) => "minmax(0, 1fr)",
            })
        })
        .items_start()
        // `w-full`: as wide as its parent, also in a row. A class, so the
        // app's class goes over it.
        .app_class(Some(Classes::new().push("w-full").build()))
        .gap_x(move || t.length(ALERT_GAP))
        .gap_y(move || t.length(ALERT_TITLE_GAP))
        .px(move || t.length(ALERT_PADDING_X))
        .py(move || t.length(ALERT_PADDING_Y))
        .rounded(move || t.length(ALERT_RADIUS))
        .border(move || t.length(BORDER_WIDTH))
        .border_color(move || t.color(ALERT_BORDER))
        .bg(move || t.color(ALERT))
        .text_color(move || foreground(t, cx.variant.get()))
        .text_size(font_size)
        .line_height(move || line_height(font_size()))
        .role(role)
        // The live region the role implies in ARIA, set for the platforms
        // that do not infer it from the role.
        .accessibility_live_region(move || match role() {
            AccessibilityRole::Alert => LiveRegion::Assertive,
            AccessibilityRole::Summary => LiveRegion::Polite,
            _ => LiveRegion::None,
        })
        .child(dynamic(icon))
        .child(props.children)
}

fn foreground(t: Theme, variant: AlertVariant) -> AdaptiveColor {
    match variant {
        AlertVariant::Default => t.color(ALERT_FOREGROUND),
        AlertVariant::Destructive => t.color(ALERT_DESTRUCTIVE_FOREGROUND),
    }
}

fn description_foreground(t: Theme, variant: AlertVariant) -> AdaptiveColor {
    match variant {
        AlertVariant::Default => t.color(ALERT_DESCRIPTION_FOREGROUND),
        AlertVariant::Destructive => t.color(ALERT_DESTRUCTIVE_DESCRIPTION_FOREGROUND),
    }
}

/// The props of [`AlertTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertTitleProps {
    /// The title: text.
    pub children: Prop<Children>,
}

/// An alert's title: one line (cut with an ellipsis), medium weight, in
/// the alert's text color.
#[component]
pub fn AlertTitle(props: AlertTitleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let cx = use_context::<AlertContext>();
    if let Some(cx) = cx {
        register(cx.titles);
    }
    let font_size = move || t.length(ALERT_TITLE_FONT_SIZE);
    let title = text("")
        .number_of_lines(1u32)
        .text_size(font_size)
        .line_height(move || line_height(font_size()))
        .font_weight(medium(t))
        .child(props.children);
    match cx {
        Some(cx) => title.col_start(move || cx.text_column()).row_start(1i16),
        None => title,
    }
}

/// The props of [`AlertDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDescriptionProps {
    /// The description: text, paragraphs, a list, a link.
    pub children: Prop<Children>,
}

/// An alert's description, under its title: its children in a column,
/// muted (in the destructive variant, the destructive color). A string
/// child is a text in the description's text styles.
#[component]
pub fn AlertDescription(props: AlertDescriptionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let cx = use_context::<AlertContext>();
    if let Some(cx) = cx {
        register(cx.descriptions);
    }
    let variant = move || cx.map(|cx| cx.variant.get()).unwrap_or_default();
    let font_size = move || t.length(ALERT_DESCRIPTION_FONT_SIZE);
    let description = view()
        .flex_col()
        .items_start()
        .gap(move || t.length(ALERT_DESCRIPTION_GAP))
        .text_size(font_size)
        .line_height(move || line_height(font_size()))
        .text_color(move || description_foreground(t, variant()))
        .children_each(props.children, |child, _| {
            label_or_as_is(child, || text(""))
        });
    match cx {
        Some(cx) => description.col_start(move || cx.text_column()),
        None => description,
    }
}

/// The props of [`AlertAction`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertActionProps {
    /// The action: a button, a close button.
    pub children: Prop<Children>,
}

/// An alert's action, at its end, beside the title and the description.
/// Only inside an `Alert`.
#[component]
pub fn AlertAction(props: AlertActionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let cx = use_context::<AlertContext>();
    match cx {
        Some(cx) => register(cx.actions),
        None => {
            if cfg!(debug_assertions) {
                log::warn!("AlertAction: not inside an Alert, so not placed at its end");
            }
        }
    }
    let action = view().self_start().child(props.children);
    match cx {
        // The span first: it sets the row's start too, which `row_start`
        // then replaces. Both in one binding, so a change of the span
        // sets the start again after it.
        Some(cx) => action.style_with(move |s| {
            let rows = cx.titles.get().min(1) + cx.descriptions.get();
            s.row_span(rows.clamp(1, u32::from(u16::MAX)) as u16)
                .row_start(1)
                .col_start(if cx.icon.get() { 3 } else { 2 })
        }),
        None => action,
    }
}
