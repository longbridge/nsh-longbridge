//! `HostConventions` and `HostConvention`: what a host sets, by name, in
//! the theme it gives its apps (`docs/tokens.md`, "Host conventions").

use std::collections::BTreeMap;

use nsh_longbridge::{
    HostConventions,
    theme::{default_theme_json, switch_from_token_value, switch_to_token_value},
};

/// Every number token of `themes/default.json` (its `theme` section) with
/// its value.
fn default_numbers() -> BTreeMap<String, String> {
    let json: serde_json::Value = serde_json::from_str(&default_theme_json()).unwrap();
    json["cssVars"]["theme"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), v.as_str().unwrap().to_owned()))
        .collect()
}

#[test]
fn a_builder_gives_only_what_is_set() {
    assert!(HostConventions::default().to_tokens().is_empty());
    let web = HostConventions::default()
        .link_cursor(false)
        .menu_shortcut_visible(false)
        .accordion_trigger_hover_underline(true);
    let mut set = HostConventions::default();
    set.link_cursor = Some(false);
    assert_eq!(set.to_tokens(), [("link-cursor", "0")]);
    assert_eq!(
        web.to_tokens(),
        [
            ("menu-shortcut-visible", "0"),
            ("link-cursor", "0"),
            ("accordion-trigger-hover-underline", "1"),
        ]
    );
}

#[test]
fn the_defaults_are_the_default_themes() {
    let numbers = default_numbers();
    let defaults = HostConventions::defaults().to_tokens();
    assert!(!defaults.is_empty());
    for (name, value) in defaults {
        let theme = numbers
            .get(name)
            .unwrap_or_else(|| panic!("{name} is not in themes/default.json"));
        assert_eq!(theme, value, "{name}");
    }
}

#[test]
fn a_switch_goes_to_its_value_and_back() {
    for on in [true, false] {
        assert_eq!(switch_from_token_value(switch_to_token_value(on)), Some(on));
    }
    assert_eq!(switch_from_token_value("1.0"), Some(true));
    assert_eq!(switch_from_token_value(" 0 "), Some(false));
    assert_eq!(switch_from_token_value("on"), None);
}
