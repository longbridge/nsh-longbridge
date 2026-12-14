//! Host conventions from Rust: what a host sets in the theme it gives its
//! apps, by name instead of by number (`docs/tokens.md`, "Host
//! conventions").
//!
//! A switch (`menu-shortcut-visible`) is a `bool`: [`switch_to_token_value`],
//! [`switch_from_token_value`]. A choice among more (`toast-placement`) is
//! an enum implementing [`HostConvention`], each variant's discriminant the
//! value's number. [`HostConventions`] holds the ones a host sets and gives
//! them as the `(name, value)` pairs of a theme.

use super::ScopeTokens;
use crate::{
    components::accordion::ACCORDION_TRIGGER_HOVER_UNDERLINE,
    foundation::menu::{
        MENU_GROUP_SEPARATOR_VISIBLE, MENU_ITEM_ICON_VISIBLE, MENU_SHORTCUT_VISIBLE,
    },
    theme::semantic::{LINK_CURSOR, LINK_HOVER_UNDERLINE},
};

/// A host convention that chooses among more than two values: an enum, one
/// variant a value. The variants' discriminants are the values' numbers,
/// written out (`TopLeft = 0`): they are public API, so a variant is never
/// renumbered or reordered, and a new one takes the next number. Where a
/// prop chooses the same thing (`Toaster`'s `placement`), the token's
/// numbers are that prop's enum in order.
pub trait HostConvention: Copy + Default + Sized + 'static {
    /// The token's name: `toast-placement`.
    const TOKEN: &'static str;

    /// The value a theme sets for this variant: its number (`"2"`).
    fn to_token_value(self) -> &'static str;

    /// The variant a theme's value names: `"2"` (or `"2.0"`) gives the
    /// variant numbered 2; `None` for a value no variant has.
    fn from_token_value(value: &str) -> Option<Self>;
}

/// A switch's value in a theme: `"1"` on, `"0"` off.
pub fn switch_to_token_value(on: bool) -> &'static str {
    if on { "1" } else { "0" }
}

/// Whether a theme's value turns a switch on: `"0"` off, another number on
/// (as the components read it); `None` for a value that is not a number.
pub fn switch_from_token_value(value: &str) -> Option<bool> {
    let n = value.trim().parse::<f32>().ok().filter(|n| n.is_finite())?;
    Some(n != 0.0)
}

/// A value of [`HostConventions`]: what it sets in a theme.
trait TokenValue {
    fn token_value(self) -> &'static str;
}

impl TokenValue for bool {
    fn token_value(self) -> &'static str {
        switch_to_token_value(self)
    }
}

impl<T: HostConvention> TokenValue for T {
    fn token_value(self) -> &'static str {
        self.to_token_value()
    }
}

macro_rules! host_conventions {
    ($( $(#[$doc:meta])* $field:ident: $ty:ty = $default:expr => $token:path; )*) => {
        /// The host conventions a host sets: each field a token, `None` (the
        /// default) leaving it to the theme. [`HostConventions::to_tokens`]
        /// gives the ones set as a theme's `(name, value)` pairs, for the
        /// theme the host gives its apps; [`HostConventions::scope_tokens`]
        /// as a `ThemeScope`'s. Each field has a setter of its name; a new
        /// convention is a new field (`non_exhaustive`).
        ///
        /// ```
        /// # use nsh_longbridge::HostConventions;
        /// let web = HostConventions::default().menu_shortcut_visible(false);
        /// assert_eq!(web.to_tokens(), [("menu-shortcut-visible", "0")]);
        /// ```
        #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub struct HostConventions {
            $( $(#[$doc])* pub $field: Option<$ty>, )*
        }

        impl HostConventions {
            /// Every convention set to its default: the library's own look,
            /// `themes/default.json`'s values.
            pub fn defaults() -> Self {
                Self { $( $field: Some($default), )* }
            }

            $(
                #[doc = concat!("Sets `", stringify!($field), "`.")]
                pub fn $field(mut self, value: $ty) -> Self {
                    self.$field = Some(value);
                    self
                }
            )*

            /// The conventions set, as a theme's `(name, value)` pairs, in
            /// the fields' order; none for a field left `None`.
            pub fn to_tokens(&self) -> Vec<(&'static str, &'static str)> {
                let mut out = Vec::new();
                $(
                    if let Some(v) = self.$field {
                        out.push(($token.name(), TokenValue::token_value(v)));
                    }
                )*
                out
            }
        }
    };
}

host_conventions! {
    /// `menu-item-icon-visible`: whether a menu row leads with its icon
    /// (default `true`).
    menu_item_icon_visible: bool = true => MENU_ITEM_ICON_VISIBLE;
    /// `menu-group-separator-visible`: whether a line divides a menu's
    /// groups (default `true`).
    menu_group_separator_visible: bool = true => MENU_GROUP_SEPARATOR_VISIBLE;
    /// `menu-shortcut-visible`: whether a menu row shows its keyboard
    /// shortcut (default `true`).
    menu_shortcut_visible: bool = true => MENU_SHORTCUT_VISIBLE;
    /// `link-cursor`: whether the pointer over a link is the pointing hand
    /// (default `true`), else the arrow.
    link_cursor: bool = true => LINK_CURSOR;
    /// `link-hover-underline`: whether a link underlines under the pointer
    /// (default `true`).
    link_hover_underline: bool = true => LINK_HOVER_UNDERLINE;
    /// `accordion-trigger-hover-underline`: whether an accordion's title
    /// underlines under the pointer (default `true`).
    accordion_trigger_hover_underline: bool = true => ACCORDION_TRIGGER_HOVER_UNDERLINE;
}

impl HostConventions {
    /// The conventions set, as a `ThemeScope`'s tokens.
    pub fn scope_tokens(&self) -> ScopeTokens {
        self.to_tokens()
            .into_iter()
            .fold(ScopeTokens::new(), |s, (name, value)| s.set(name, value))
    }
}
