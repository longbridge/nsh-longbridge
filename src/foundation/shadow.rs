//! Shadows: Tailwind's levels with fixed geometry, in the `shadow` color.
//! A component picks its level with a number token (`<c>-shadow`): 0 none,
//! 1 `xs`, 2 `sm`, 3 `md`, 4 `lg`.

use nsh_core::{
    Color,
    element::{Style, StyleRefinement, color},
    geometry::Axis,
    prelude::*,
};

use crate::theme::{
    Theme,
    semantic::{BORDER_WIDTH, SHADOW},
};

/// One layer: offset y, blur, spread and the share of the `shadow` color's
/// alpha it takes.
struct Layer(f32, f32, f32, f32);

/// The layers of `level` (Tailwind 4's `shadow-xs` to `shadow-lg`).
fn layers(level: u8) -> &'static [Layer] {
    match level {
        1 => &[Layer(1.0, 2.0, 0.0, 0.05)],
        2 => &[Layer(1.0, 3.0, 0.0, 0.1), Layer(1.0, 2.0, -1.0, 0.1)],
        3 => &[Layer(4.0, 6.0, -1.0, 0.1), Layer(2.0, 4.0, -2.0, 0.1)],
        4 => &[Layer(10.0, 15.0, -3.0, 0.1), Layer(4.0, 6.0, -4.0, 0.1)],
        _ => &[],
    }
}

/// The level a number token holds: 0 to 4, rounded and clamped.
pub fn level(n: f32) -> u8 {
    n.round().clamp(0.0, 4.0) as u8
}

/// The shadow of `level` in this theme's `shadow` color, as an inline
/// style (read it in a binding: `.inline_style(move || shadow(t, ..))`; it
/// follows the appearance, the scope and the tokens).
pub fn shadow(t: Theme, level: u8) -> Style {
    Style::from(StyleRefinement::default().shadow(box_shadows(t, level)))
}

/// The layers of the shadow of `level` in this theme's `shadow` color,
/// for a style that sets them itself (a part's style built in a
/// `style_with` binding). Read it in a binding.
pub fn box_shadows(t: Theme, level: u8) -> Vec<BoxShadow> {
    let base = color(t.color(SHADOW));
    layers(level)
        .iter()
        .map(|l| BoxShadow {
            offset_x: px(0.0),
            offset_y: px(l.0),
            blur: px(l.1),
            spread: px(l.2),
            color: Color::from(base.opacity(l.3)),
            inset: false,
        })
        .collect()
}

/// How strong the light is where it fades into the fill, of what it is along
/// the edge.
const SHEEN: f32 = 0.4;

/// A filled control's edge lit from above, as an inline style: a `border`
/// line inside its bounds, a line of `highlight` under it along the top, and
/// the same light fading down into the fill. Inset shadows, since a gradient
/// cannot be a token and a border would take room: a theme that sets the
/// colors does not resize the control. A transparent color draws nothing.
///
/// `joined` is the direction of the group the control is joined in: the
/// edge is then drawn along the group's two long sides only, since a line at
/// each boundary would double the separator between two items.
pub fn lit_edge(
    t: Theme,
    border: AdaptiveColor,
    highlight: AdaptiveColor,
    joined: Option<Axis>,
) -> Style {
    let line = t.length(BORDER_WIDTH);
    let inset = |x: Points, y: Points, blur: f32, spread: Points, color: Color| BoxShadow {
        offset_x: x,
        offset_y: y,
        blur: px(blur),
        spread,
        color,
        inset: true,
    };
    let mut layers = Vec::new();
    if border != AdaptiveColor::TRANSPARENT {
        let color = Color::from(color(border));
        let none = px(0.0);
        match joined {
            None => layers.push(inset(none, none, 0.0, line, color)),
            Some(Axis::Horizontal) => {
                layers.push(inset(none, line, 0.0, none, color));
                layers.push(inset(none, -line, 0.0, none, color));
            }
            Some(Axis::Vertical) => {
                layers.push(inset(line, none, 0.0, none, color));
                layers.push(inset(-line, none, 0.0, none, color));
            }
        }
    }
    if highlight != AdaptiveColor::TRANSPARENT {
        // Below the edge when there is one along the top, which covers its
        // first line.
        let edged = !layers.is_empty() && joined != Some(Axis::Vertical);
        let under = if edged { line } else { px(0.0) };
        layers.push(inset(
            px(0.0),
            under + px(1.0),
            0.0,
            px(0.0),
            Color::from(color(highlight)),
        ));
        layers.push(inset(
            px(0.0),
            px(8.0),
            12.0,
            px(-4.0),
            Color::from(color(highlight).opacity(SHEEN)),
        ));
    }
    Style::from(StyleRefinement::default().shadow(layers))
}
