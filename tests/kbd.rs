//! `Kbd` and `KbdGroup` in a headless engine: a cap's size (square for one
//! character), the group's gap, its fill, and a scope's tokens reaching it.
//! Its colors inside a `Button` are checked here, inside a `Tooltip` in
//! `tests/tooltip.rs`.

mod common;

use common::{bounds, css, fill, light, size, start};
use nsh_core::prelude::*;
use nsh_longbridge::{
    ButtonVariant, ScopeTokens, button,
    components::{
        button::{BUTTON_DEFAULT_FOREGROUND, BUTTON_OUTLINE_FOREGROUND},
        kbd::{KBD, KBD_BUTTON_OPACITY, KBD_FOREGROUND},
    },
    kbd, kbd_group,
    theme::{Token, kind},
    theme_scope,
};

/// One-character and longer caps, a group, and a cap in a scope.
#[component]
fn Caps() -> impl IntoElement {
    view()
        .items_start()
        .gap(px(8.0))
        .child(kbd().test_id("k").child("K"))
        .child(kbd().test_id("ctrl").child("Ctrl"))
        .child(
            kbd_group()
                .test_id("group")
                .child(kbd().test_id("first").child("⌘"))
                .child(kbd().test_id("second").child("K")),
        )
        .child(
            theme_scope()
                .tokens(
                    ScopeTokens::new()
                        .set("kbd", "#2563eb")
                        .set("kbd-height", 24),
                )
                .child(kbd().test_id("scoped").child("S")),
        )
}

#[test]
fn a_cap_is_20_high_and_square_for_one_character() {
    for desktop in [true, false] {
        let app = start::<Caps>(desktop);
        assert_eq!(size(&app, "id:k"), (20.0, 20.0), "desktop {desktop}");
        let (w, h) = size(&app, "id:ctrl");
        assert_eq!(h, 20.0);
        assert!(w > 20.0, "a longer name widens it: {w}");
    }
}

#[test]
fn a_group_spaces_its_caps() {
    let app = start::<Caps>(true);
    let first = bounds(&app, "id:first");
    let second = bounds(&app, "id:second");
    assert_eq!(
        second.origin.x.0 - (first.origin.x.0 + first.size.width.0),
        4.0
    );
    assert_eq!(second.origin.y.0, first.origin.y.0);
}

#[test]
fn the_fill_is_kbd_and_a_scope_reaches_it() {
    let app = start::<Caps>(true);
    assert_eq!(fill(&app, "id:k"), light(KBD));
    assert_eq!(fill(&app, "id:scoped"), css("#2563eb"));
    assert_eq!(size(&app, "id:scoped").1, 24.0);
}

#[test]
fn a_cap_is_read_as_its_text() {
    let app = start::<Caps>(true);
    assert!(app.shows("Ctrl"));
    assert!(!app.screen().matches("role:keyboardkey[Ctrl]").unwrap());
}

/// Caps in a default (filled) button and in an outline one, and one
/// beside them.
#[component]
fn InButtons() -> impl IntoElement {
    view()
        .items_start()
        .gap(px(8.0))
        .child(
            button()
                .child("Allow")
                .child(kbd().test_id("in-default").child("↵")),
        )
        .child(
            button()
                .variant(ButtonVariant::Outline)
                .child("Deny")
                .child(kbd().test_id("in-outline").child("Esc")),
        )
        .child(kbd().test_id("alone").child("K"))
}

/// The button's text color at `kbd-button-opacity`.
fn faint(token: Token<kind::Color>) -> Option<u32> {
    let tokens = nsh_base::Theme::default().into_tokens();
    let c = nsh_longbridge::theme::resolve_color_in(&tokens, &[], true, token);
    let alpha = nsh_longbridge::theme::resolve_number_in(&tokens, &[], true, KBD_BUTTON_OPACITY);
    Some(nsh_core::Color::from(c.light.opacity(alpha)).0)
}

#[test]
fn in_a_button_a_cap_takes_the_buttons_text_color_and_that_color_faint_as_its_fill() {
    let app = start::<InButtons>(true);
    assert_eq!(
        fill(&app, "id:in-default"),
        faint(BUTTON_DEFAULT_FOREGROUND)
    );
    assert_eq!(
        fill(&app, "id:in-outline"),
        faint(BUTTON_OUTLINE_FOREGROUND)
    );
    assert_eq!(fill(&app, "id:alone"), light(KBD));
    let text = |words: &str| {
        app.screen()
            .span_style(&format!("text:{words}"))
            .unwrap()
            .color
            .0
    };
    assert_eq!(Some(text("↵")), light(BUTTON_DEFAULT_FOREGROUND));
    assert_eq!(Some(text("Esc")), light(BUTTON_OUTLINE_FOREGROUND));
    assert_eq!(Some(text("K")), light(KBD_FOREGROUND));
    // Its text sits in the cap's own line: none of it cut.
    common::assert_strut_fits_words(&app, "Esc");
}
