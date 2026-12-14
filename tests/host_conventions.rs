//! `HostConventions` and `HostConvention`: what a host sets, by name, in
//! the theme it gives its apps (`docs/tokens.md`, "Host conventions").

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use nsh_longbridge::{
    HostConventions,
    theme::{
        HostConventionDecl, HostKind, default_theme_json, registry, switch_from_token_value,
        switch_to_token_value,
    },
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

// The generated files: `bindings/host-conventions.json`, the tables of
// `docs/tokens.md` "Host conventions" and `bindings/host-conventions.*`, all
// made from `HostConventions::decls()`.
// `NSH_LONGBRIDGE_WRITE=1 cargo test --test host_conventions` rewrites them.

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn writing() -> bool {
    std::env::var_os("NSH_LONGBRIDGE_WRITE").is_some()
}

const OUT_OF_DATE: &str = "run `NSH_LONGBRIDGE_WRITE=1 cargo test --test host_conventions`";

/// `path` holds `content`, or is rewritten to when writing.
fn check_file(path: &Path, content: &str) {
    if writing() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
        return;
    }
    let text = std::fs::read_to_string(path).unwrap_or_default();
    assert!(
        text == content,
        "{} is out of date: {OUT_OF_DATE}",
        path.display()
    );
}

/// The generated block between `<!-- host-conventions -->` and
/// `<!-- /host-conventions -->` in `path`.
fn check_block(path: &Path, content: &str) {
    let text = std::fs::read_to_string(path).unwrap();
    let open = "<!-- host-conventions -->\n";
    let close = "<!-- /host-conventions -->";
    let start = text.find(open).expect("no <!-- host-conventions -->") + open.len();
    let end = start
        + text[start..]
            .find(close)
            .expect("no <!-- /host-conventions -->");
    if writing() {
        std::fs::write(path, format!("{}{content}{}", &text[..start], &text[end..])).unwrap();
        return;
    }
    assert!(
        text[start..end] == *content,
        "the host conventions in {} are out of date: {OUT_OF_DATE}",
        path.display()
    );
}

/// A token's doc comment, on one line.
fn token_doc(name: &str) -> String {
    let decl = registry()
        .into_iter()
        .find(|d| d.name == name)
        .unwrap_or_else(|| panic!("{name} is not a token"));
    decl.doc.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn kind(d: &HostConventionDecl) -> &'static str {
    match d.kind {
        HostKind::Switch => "switch",
        HostKind::Choice => "choice",
    }
}

/// `menu-item-icon-visible` → `MenuItemIconVisible`.
fn upper_camel(token: &str) -> String {
    token
        .split('-')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_uppercase().chain(c).collect::<String>())
                .unwrap_or_default()
        })
        .collect()
}

/// `TopLeft` → `topLeft`.
fn lower_camel(name: &str) -> String {
    let mut c = name.chars();
    c.next()
        .map(|f| f.to_lowercase().chain(c).collect())
        .unwrap_or_default()
}

fn q(s: &str) -> String {
    serde_json::to_string(s).unwrap()
}

/// What a value draws, for a comment: no trailing period, then one.
fn sentence(doc: &str) -> String {
    format!("{}.", doc.trim_end_matches('.'))
}

fn manifest() -> String {
    let decls = HostConventions::decls();
    let mut out =
        String::from("{\n  \"name\": \"nsh-longbridge host conventions\",\n  \"tokens\": [\n");
    for (i, d) in decls.iter().enumerate() {
        out += "    {\n";
        out += &format!("      \"name\": {},\n", q(d.token));
        out += &format!("      \"kind\": \"{}\",\n", kind(d));
        if let Some(e) = d.enum_name {
            out += &format!("      \"enum\": {},\n", q(e));
        }
        out += &format!("      \"doc\": {},\n", q(&token_doc(d.token)));
        out += "      \"values\": [\n";
        for (j, v) in d.values.iter().enumerate() {
            let comma = if j + 1 < d.values.len() { "," } else { "" };
            out += &format!(
                "        {{ \"value\": {}, \"name\": {}, \"doc\": {} }}{comma}\n",
                v.value,
                q(v.name),
                q(v.doc)
            );
        }
        out += "      ],\n";
        out += &format!("      \"default\": {},\n", d.default);
        let by: Vec<String> = d.read_by.iter().map(|c| q(c)).collect();
        out += &format!("      \"read_by\": [{}]\n", by.join(", "));
        out += if i + 1 < decls.len() {
            "    },\n"
        } else {
            "    }\n"
        };
    }
    out + "  ]\n}\n"
}

fn markdown() -> String {
    let decls = HostConventions::decls();
    let by = |d: &HostConventionDecl| {
        d.read_by
            .iter()
            .map(|c| format!("`{c}`"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut out = String::from(
        "| Switch | Default | 0 (`Off`) | 1 (`On`) | Read by |\n|---|---|---|---|---|\n",
    );
    for d in decls.iter().filter(|d| d.kind == HostKind::Switch) {
        out += &format!(
            "| `{}` | {} | {} | {} | {} |\n",
            d.token,
            d.default,
            d.values[0].doc,
            d.values[1].doc,
            by(d)
        );
    }
    for d in decls.iter().filter(|d| d.kind == HostKind::Choice) {
        out += &format!(
            "\n#### `{}`\n\nRust `{}`; read by {}.\n\n| Value | Name | Draws | Default |\n|---|---|---|---|\n",
            d.token,
            d.enum_name.unwrap(),
            by(d)
        );
        for v in d.values {
            let mark = if v.value == d.default { "✓" } else { "" };
            out += &format!("| {} | `{}` | {} | {mark} |\n", v.value, v.name, v.doc);
        }
    }
    out
}

const GENERATED: &str = "Generated from nsh-longbridge's host conventions \
(`bindings/host-conventions.json`, `docs/tokens.md` \"Host conventions\"). Do not edit.";

fn typescript() -> String {
    let decls = HostConventions::decls();
    let mut out = format!("// {GENERATED}\n\n");
    out += "/** The host conventions' token names. */\nexport const HostConventionToken = {\n";
    for d in &decls {
        out += &format!("  {}: {},\n", upper_camel(d.token), q(d.token));
    }
    out += "} as const;\nexport type HostConventionToken =\n  (typeof HostConventionToken)[keyof typeof HostConventionToken];\n\n";
    out += "/** A switch's values. */\nexport const HostSwitch = {\n  Off: 0,\n  On: 1,\n} as const;\nexport type HostSwitch = (typeof HostSwitch)[keyof typeof HostSwitch];\n";
    for d in decls.iter().filter(|d| d.kind == HostKind::Choice) {
        let name = d.enum_name.unwrap();
        out += &format!("\n/** `{}`. */\nexport const {name} = {{\n", d.token);
        for v in d.values {
            out += &format!("  /** {} */\n  {}: {},\n", sentence(v.doc), v.name, v.value);
        }
        out +=
            &format!("}} as const;\nexport type {name} = (typeof {name})[keyof typeof {name}];\n");
    }
    out
}

fn swift() -> String {
    let decls = HostConventions::decls();
    let mut out = format!("// {GENERATED}\n\n");
    out += "/// The host conventions' token names.\npublic enum HostConventionToken {\n";
    for d in &decls {
        out += &format!(
            "    public static let {} = {}\n",
            lower_camel(&upper_camel(d.token)),
            q(d.token)
        );
    }
    out += "}\n\n/// A switch's values.\npublic enum HostSwitch: Int {\n    case off = 0\n    case on = 1\n}\n";
    for d in decls.iter().filter(|d| d.kind == HostKind::Choice) {
        out += &format!(
            "\n/// `{}`.\npublic enum {}: Int {{\n    public static let token = {}\n\n",
            d.token,
            d.enum_name.unwrap(),
            q(d.token)
        );
        for v in d.values {
            out += &format!(
                "    /// {}\n    case {} = {}\n",
                sentence(v.doc),
                lower_camel(v.name),
                v.value
            );
        }
        out += "}\n";
    }
    out
}

fn kotlin() -> String {
    let decls = HostConventions::decls();
    let mut out = format!("// {GENERATED}\n\n");
    out += "/** The host conventions' token names. */\nobject HostConventionToken {\n";
    for d in &decls {
        out += &format!(
            "    const val {} = {}\n",
            upper_camel(d.token)
                .chars()
                .fold(String::new(), |mut s, c| {
                    if c.is_uppercase() && !s.is_empty() {
                        s.push('_');
                    }
                    s.push(c.to_ascii_uppercase());
                    s
                }),
            q(d.token)
        );
    }
    out += "}\n\n/** A switch's values. */\nenum class HostSwitch(val value: Int) {\n    Off(0),\n    On(1),\n}\n";
    for d in decls.iter().filter(|d| d.kind == HostKind::Choice) {
        out += &format!(
            "\n/** `{}`. */\nenum class {}(val value: Int) {{\n",
            d.token,
            d.enum_name.unwrap()
        );
        for v in d.values {
            out += &format!(
                "    /** {} */\n    {}({}),\n",
                sentence(v.doc),
                v.name,
                v.value
            );
        }
        out += &format!(
            "    ;\n\n    companion object {{\n        const val TOKEN = {}\n    }}\n}}\n",
            q(d.token)
        );
    }
    out
}

#[test]
fn the_generated_files_follow_the_code() {
    check_file(&root().join("bindings/host-conventions.json"), &manifest());
    check_block(&root().join("docs/tokens.md"), &markdown());
    check_file(&root().join("bindings/host-conventions.ts"), &typescript());
    check_file(&root().join("bindings/HostConventions.swift"), &swift());
    check_file(&root().join("bindings/HostConventions.kt"), &kotlin());
}

#[test]
fn every_convention_is_a_number_token_with_its_values_in_order() {
    let numbers = default_numbers();
    for d in HostConventions::decls() {
        assert!(
            numbers.contains_key(d.token),
            "{} is not a number token",
            d.token
        );
        for (i, v) in d.values.iter().enumerate() {
            assert_eq!(v.value as usize, i, "{}: {}", d.token, v.name);
            assert!(
                v.name.chars().next().is_some_and(char::is_uppercase)
                    && v.name.chars().all(char::is_alphanumeric),
                "{}: {} is not UpperCamelCase",
                d.token,
                v.name
            );
        }
        assert!(
            d.values.iter().any(|v| v.value == d.default),
            "{}: no value {}",
            d.token,
            d.default
        );
        assert!(!d.read_by.is_empty(), "{} is read by nothing", d.token);
    }
}
