//! Press feedback: a control sinks while held.

use nsh_core::{element::StyleRefinement, prelude::*};

/// How far a button sinks while pressed (`<component>-press-scale`'s
/// default for buttons and toggles).
pub const BUTTON_SCALE: f32 = 0.97;
/// How far a small control (a checkbox, a radio) sinks while pressed
/// (`<component>-press-scale`'s default for them).
pub const SMALL_SCALE: f32 = 0.9;

/// [`press`] to a scale read in the binding: a component's
/// `<component>-press-scale` token (1 does not sink).
pub fn press_scaled(
    s: StyleRefinement,
    scale: impl Fn() -> f32 + Copy + 'static,
    idle: impl Fn() -> bool + Copy + 'static,
) -> StyleRefinement {
    s.scale(move || {
        if idle() || reduce_motion() {
            1.0_f32
        } else {
            scale()
        }
    })
}

/// The pressed style: sinks to `scale` while held, unless `idle` (disabled,
/// loading) or the user asked for reduced motion. Use it in the control's
/// `.active(..)`.
pub fn press(
    s: StyleRefinement,
    scale: f32,
    idle: impl Fn() -> bool + Copy + 'static,
) -> StyleRefinement {
    s.scale(move || {
        if idle() || reduce_motion() {
            1.0_f32
        } else {
            scale
        }
    })
}
