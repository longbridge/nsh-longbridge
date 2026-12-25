//! The MCP server (`mcp/server.mjs`), run with Node as an app's
//! `.mcp.json` runs it: it answers the protocol, lists its tools, serves
//! every component of the index, its tokens, the presets and the rules from
//! the files the repository generates, checks code against the specs, adds
//! the library to an app and makes theme files. Also the site's
//! `llms-full.txt`, which Node (or Bun) makes when the site is built.
//!
//! Node is required: without it these tests fail, unless
//! `NSH_UI_SKIP_NODE=1` says to skip them.

use std::{
    collections::BTreeMap,
    io::{BufRead, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use nsh_core::element::HOST_PROPS;
use serde_json::{Value, json};

/// The revision the server is told it serves, so the tests do not depend
/// on the checkout's.
const REV: &str = "0123456789abcdef0123456789abcdef01234567";
/// Another revision, pinned by an app.
const OTHER: &str = "fedcba9876543210fedcba9876543210fedcba98";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Whether Node runs here: `false` only when the tests are told to skip
/// it; otherwise a missing Node fails the test.
fn node() -> bool {
    if std::env::var_os("NSH_UI_SKIP_NODE").is_some_and(|v| v == "1") {
        eprintln!("NSH_UI_SKIP_NODE=1: the MCP server is not tested");
        return false;
    }
    let found = Command::new("node")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success());
    assert!(
        found,
        "the MCP server's tests need Node 18 or later (`node` on PATH); set NSH_UI_SKIP_NODE=1 to skip them"
    );
    true
}

/// The server's answers to `requests`, in order, run in `dir`; `None` when
/// skipped.
fn session_in(dir: &Path, requests: &[Value]) -> Option<Vec<Value>> {
    session_with(dir, None, requests)
}

/// As [`session_in`], the server told that the commit it serves is the
/// release `tag` (`NSH_UI_TAG`), or no release.
fn session_with(dir: &Path, tag: Option<&str>, requests: &[Value]) -> Option<Vec<Value>> {
    if !node() {
        return None;
    }
    let mut command = Command::new("node");
    command
        .arg(root().join("mcp/server.mjs"))
        .current_dir(dir)
        .env("NSH_UI_REV", REV);
    match tag {
        Some(tag) => command.env("NSH_UI_TAG", tag),
        None => command.env_remove("NSH_UI_TAG"),
    };
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("node runs the server");
    let mut stdin = child.stdin.take().unwrap();
    for request in requests {
        writeln!(stdin, "{request}").unwrap();
    }
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let answers: Vec<Value> = output
        .stdout
        .as_slice()
        .lines()
        .map(|l| serde_json::from_str(&l.unwrap()).unwrap())
        .collect();
    Some(answers)
}

fn session(requests: &[Value]) -> Option<Vec<Value>> {
    session_in(root(), requests)
}

fn call(id: u64, name: &str, arguments: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": "tools/call",
           "params": {"name": name, "arguments": arguments}})
}

/// A tool's text, and whether it is an error.
fn text(answer: &Value) -> (&str, bool) {
    let result = &answer["result"];
    (
        result["content"][0]["text"].as_str().unwrap(),
        result["isError"].as_bool().unwrap_or(false),
    )
}

/// One tool call's text, and whether it is an error.
fn one(name: &str, arguments: Value) -> Option<(String, bool)> {
    let answers = session(&[call(1, name, arguments)])?;
    let (t, e) = text(&answers[0]);
    Some((t.to_owned(), e))
}

/// A fresh, empty directory for one test.
fn temp(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nsh-ui-mcp-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Each component's reference file, from the index.
fn references() -> Vec<(String, String)> {
    let index =
        std::fs::read_to_string(root().join("skills/nsh-ui/references/components.md")).unwrap();
    index
        .lines()
        .filter_map(|line| {
            let (name, rest) = line.strip_prefix("| [`")?.split_once("`](")?;
            Some((name.to_owned(), rest.split(')').next()?.to_owned()))
        })
        .collect()
}

#[test]
fn it_answers_the_protocol_and_lists_its_tools() {
    let Some(answers) = session(&[
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize",
               "params": {"protocolVersion": "2025-06-18", "capabilities": {}}}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
        json!({"jsonrpc": "2.0", "id": 3, "method": "ping"}),
        json!({"jsonrpc": "2.0", "id": 4, "method": "resources/list"}),
    ]) else {
        return;
    };
    // The notification gets no answer.
    assert_eq!(answers.len(), 4);
    assert_eq!(answers[0]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(answers[0]["result"]["serverInfo"]["name"], "nsh-ui");
    assert_eq!(answers[0]["result"]["serverInfo"]["revision"], REV);
    let tools: Vec<&str> = answers[1]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        tools,
        [
            "list_components",
            "search_components",
            "get_component",
            "get_tokens",
            "check_usage",
            "add_to_project",
            "create_theme",
            "get_rules"
        ]
    );
    assert_eq!(answers[2]["result"], json!({}));
    assert_eq!(answers[3]["error"]["code"], -32601);
}

#[test]
fn it_serves_every_components_reference_and_spec() {
    let references = references();
    let mut requests = vec![call(0, "list_components", json!({}))];
    for (i, (name, _)) in references.iter().enumerate() {
        requests.push(call(
            2 * i as u64 + 1,
            "get_component",
            json!({"name": name}),
        ));
        requests.push(call(
            2 * i as u64 + 2,
            "get_component",
            json!({"name": name.to_lowercase(), "full": true}),
        ));
    }
    let Some(answers) = session(&requests) else {
        return;
    };
    let (list, _) = text(&answers[0]);
    assert!(list.contains("Not for:"));
    assert!(list.starts_with(&format!("{} components.", references.len())));
    for (i, (name, file)) in references.iter().enumerate() {
        let (reference, error) = text(&answers[2 * i + 1]);
        assert!(!error, "{name}");
        // Titles may space their words ("# Input Group").
        assert!(reference.starts_with("# "), "{name}");
        let source =
            std::fs::read_to_string(root().join("skills/nsh-ui/references").join(file)).unwrap();
        assert!(source.ends_with(reference), "{name}");
        let (spec, _) = text(&answers[2 * i + 2]);
        let source = std::fs::read_to_string(root().join("docs/components").join(file)).unwrap();
        assert_eq!(spec, source, "{name}");
    }
}

#[test]
fn it_finds_parts_searches_and_serves_tokens_presets_and_rules() {
    let Some(answers) = session(&[
        call(1, "get_component", json!({"name": "SelectItem"})),
        call(2, "get_component", json!({"name": "ToggleGroupItem"})),
        call(3, "get_component", json!({"name": "Spreadsheet"})),
        call(
            4,
            "search_components",
            json!({"query": "confirm before deleting"}),
        ),
        call(5, "get_tokens", json!({"component": "badge"})),
        call(6, "get_tokens", json!({"preset": "default"})),
        call(7, "get_tokens", json!({"preset": "nope"})),
        call(8, "get_tokens", json!({})),
        call(9, "get_rules", json!({})),
    ]) else {
        return;
    };
    assert!(text(&answers[0]).0.starts_with("# Select\n"));
    assert!(text(&answers[1]).0.starts_with("# ToggleGroup\n"));
    assert!(text(&answers[2]).1);
    assert!(text(&answers[3]).0.contains("## AlertDialog"));
    assert!(text(&answers[4]).0.contains("| `badge-default` |"));
    let theme: Value = serde_json::from_str(text(&answers[5]).0).unwrap();
    assert!(theme["cssVars"]["theme"]["radius"].is_string());
    assert!(text(&answers[6]).1);
    assert!(text(&answers[7]).0.contains("default, "));
    let rules = text(&answers[8]).0;
    assert!(rules.starts_with("# nsh-ui"));
    assert!(!rules.contains("references/"));
    assert!(rules.contains("`list_components`"));
    assert!(rules.contains("`get_tokens`"));
    assert!(rules.contains("`get_component`"));
    assert!(!rules.contains("get_component theming"));
}

#[test]
fn only_valid_requests_can_dispatch_a_tool() {
    let app = temp("notifications");
    let config = app.join("nsh.json");
    std::fs::write(&config, "{}").unwrap();
    let edit = json!({"name":"add_to_project", "arguments":{"dir":app, "apply":true}});
    let Some(answers) = session(&[
        Value::Null,
        json!([]),
        json!({"id":1, "method":"tools/call", "params":edit}),
        json!({"jsonrpc":"2.0", "method":false}),
        json!({"jsonrpc":"2.0", "id":null, "method":"tools/call", "params":edit}),
        json!({"jsonrpc":"2.0", "id":{}, "method":"tools/call", "params":edit}),
        json!({"jsonrpc":"2.0", "method":"initialize"}),
        json!({"jsonrpc":"2.0", "method":"tools/list"}),
        json!({"jsonrpc":"2.0", "method":"tools/call", "params":edit}),
        json!({"jsonrpc":"2.0", "method":"tools/call", "params":{"name":"unknown"}}),
        json!({"jsonrpc":"2.0", "id":0, "method":"tools/call", "params":[]}),
        json!({"jsonrpc":"2.0", "id":"bad", "method":"tools/call", "params":{}}),
        json!({"jsonrpc":"2.0", "id":"ok", "method":"ping"}),
    ]) else {
        return;
    };
    assert_eq!(std::fs::read_to_string(config).unwrap(), "{}");
    assert_eq!(answers.len(), 9);
    for answer in &answers[..6] {
        assert_eq!(answer["error"]["code"], -32600);
        assert!(answer["id"].is_null());
    }
    assert_eq!(answers[6]["id"], 0);
    assert_eq!(answers[6]["error"]["code"], -32602);
    assert_eq!(answers[7]["error"]["code"], -32602);
    assert_eq!(answers[8], json!({"jsonrpc":"2.0","id":"ok","result":{}}));
    std::fs::remove_dir_all(app).unwrap();
}

#[test]
fn tool_arguments_follow_the_advertised_schemas_before_any_edit() {
    let app = temp("schema");
    let config = app.join("nsh.json");
    std::fs::write(&config, "{}").unwrap();
    let invalid = [
        ("list_components", json!({"extra":false})),
        ("get_rules", Value::Null),
        ("get_rules", json!([])),
        ("search_components", json!({})),
        ("get_component", json!({"name":"Button","full":"false"})),
        ("get_tokens", json!({"component":" "})),
        ("get_tokens", json!({"component":"Badge","preset":"blue"})),
        ("check_usage", json!({})),
        ("check_usage", json!({"code":12})),
        ("check_usage", json!({"code":"<Button/>","language":"js"})),
        ("check_usage", json!({"code":"<Button/>","dir":false})),
        ("add_to_project", json!({"dir":app,"apply":"true"})),
        (
            "add_to_project",
            json!({"dir":app,"apply":true,"rev":1234567}),
        ),
        (
            "add_to_project",
            json!({"dir":app,"apply":true,"dryRun":true}),
        ),
        ("create_theme", json!({})),
        ("create_theme", json!({"tokens":null})),
        ("create_theme", json!({"tokens":[]})),
        ("create_theme", json!({"tokens":{},"name":3})),
    ];
    let requests: Vec<_> = invalid
        .iter()
        .enumerate()
        .map(|(id, (name, args))| call(id as u64, name, args.clone()))
        .collect();
    let Some(answers) = session(&requests) else {
        return;
    };
    assert_eq!(answers.len(), requests.len());
    for (request, answer) in requests.iter().zip(answers) {
        assert_eq!(answer["id"], request["id"]);
        assert!(text(&answer).1, "{request}: {answer}");
    }
    assert_eq!(std::fs::read_to_string(config).unwrap(), "{}");
    std::fs::remove_dir_all(app).unwrap();
}

#[test]
fn unexpected_file_errors_are_private_and_do_not_end_the_session() {
    let app = temp("unreadable");
    std::fs::create_dir(app.join("nsh.json")).unwrap();
    let Some(answers) = session(&[
        call(1, "add_to_project", json!({"dir":app})),
        json!({"jsonrpc":"2.0","id":2,"method":"ping"}),
    ]) else {
        return;
    };
    assert_eq!(
        answers[0]["error"],
        json!({"code":-32603,"message":"Internal error"})
    );
    assert_eq!(answers[1]["result"], json!({}));
    std::fs::remove_dir_all(app).unwrap();
}

#[test]
fn lookup_requires_a_real_name_and_serves_shared_token_sections() {
    let Some(answers) = session(&[
        call(1, "get_component", json!({"name":"ButtonTypo"})),
        call(2, "get_tokens", json!({"component":"ToggleGroupItemTypo"})),
        call(3, "get_component", json!({"name":"SelectTrigger"})),
        call(4, "get_component", json!({"name":"Input Group"})),
        call(5, "get_component", json!({"name":"dismissToast()"})),
        call(6, "get_tokens", json!({"component":"ToggleGroupItem"})),
        call(7, "get_tokens", json!({"component":"ContextMenu"})),
    ]) else {
        return;
    };
    for answer in &answers[..3] {
        assert!(text(answer).1);
    }
    assert!(text(&answers[3]).0.starts_with("# Input Group\n"));
    assert!(text(&answers[4]).0.contains("dismissToast"));
    assert!(text(&answers[5]).0.contains("toggle-outline-shadow"));
    assert!(text(&answers[6]).0.contains("popover-margin"));
}

// ---- check_usage ----

fn handler(event: &str) -> String {
    let mut c = event.chars();
    let first = c.next().unwrap().to_ascii_uppercase();
    format!("on{first}{}", c.as_str())
}

/// `triggerTestID` → `trigger_test_id`: a run of capitals is one word.
fn snake(name: &str) -> String {
    let mut out = String::new();
    let mut previous_upper = false;
    for (i, ch) in name.chars().enumerate() {
        let upper = ch.is_ascii_uppercase();
        if upper {
            if i > 0 && !previous_upper {
                out.push('_');
            }
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push(ch);
        }
        previous_upper = upper;
    }
    out
}

/// The string values a prop's TypeScript type allows, when it is a union
/// of literals, inline or named (`Size`, `Placement`), resolved through the
/// generated declarations of this library and `nsh/base`.
fn literal_values(ts: &str, declarations: &BTreeMap<String, String>) -> Option<Vec<String>> {
    let ts = ts.trim().trim_end_matches(" | null").trim();
    let union = declarations.get(ts).map_or(ts, String::as_str);
    let mut out = Vec::new();
    for part in union.split(" | ") {
        let value = part.trim().strip_prefix('"')?.strip_suffix('"')?;
        out.push(value.to_owned());
    }
    Some(out)
}

fn declarations() -> BTreeMap<String, String> {
    let ours = nsh_core::element::declarations(&nsh_ui::registry(), &[]);
    let base = nsh_core::element::declarations(&nsh_base::registry(), &[]);
    let mut out = BTreeMap::new();
    for line in base.lines().chain(ours.lines()) {
        if let Some((name, value)) = line
            .strip_prefix("export type ")
            .and_then(|l| l.split_once(" = "))
        {
            out.insert(name.to_owned(), value.trim_end_matches(';').to_owned());
        }
    }
    out
}

/// Every prop, event handler and union value the registry has, on every
/// component of the index (and every NSH host prop): `check_usage` finds
/// each in the specs, so it never calls a real name invented.
#[test]
fn check_usage_accepts_every_registered_prop_event_and_value() {
    let index: Vec<String> = std::fs::read_to_string(root().join("docs/components/README.md"))
        .unwrap()
        .lines()
        .filter_map(|l| {
            l.strip_prefix("| [")
                .map(|l| l.split('|').next().unwrap().to_owned())
        })
        .flat_map(|first| {
            first
                .split('`')
                .skip(1)
                .step_by(2)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect();
    let declarations = declarations();
    let mut tsx = String::from("import * as ui from \"nsh-ui\";\n");
    let mut rust = String::from("use nsh_ui::*;\nfn f() {\n");
    let mut elements = 0;
    for c in nsh_ui::registry().specs() {
        if !index.contains(&c.export) && c.export != "ThemeScope" {
            continue;
        }
        let mut attributes: Vec<String> = c
            .props
            .iter()
            .map(|p| format!("{}={{x}}", p.name))
            .collect();
        attributes.extend(
            c.events
                .iter()
                .map(|e| format!("{}={{x}}", handler(e.name))),
        );
        attributes.extend(HOST_PROPS.iter().map(|p| format!("{p}={{x}}")));
        tsx.push_str(&format!("<ui.{} {} />;\n", c.export, attributes.join(" ")));
        elements += 1;
        for p in &c.props {
            for value in literal_values(&p.ts, &declarations).unwrap_or_default() {
                tsx.push_str(&format!("<ui.{} {}=\"{value}\" />;\n", c.export, p.name));
                elements += 1;
            }
        }
        let mut chain = format!("    {}()", snake(&c.export));
        for p in &c.props {
            chain.push_str(&format!(".{}(x)", snake(p.name)));
        }
        for e in &c.events {
            chain.push_str(&format!(".{}(x)", snake(&handler(e.name))));
        }
        rust.push_str(&chain);
        rust.push_str(";\n");
    }
    rust.push_str("}\n");
    let Some(answers) = session(&[
        call(1, "check_usage", json!({"code": tsx, "language": "tsx"})),
        call(2, "check_usage", json!({"code": rust, "language": "rust"})),
    ]) else {
        return;
    };
    let (report, _) = text(&answers[0]);
    assert!(
        report.starts_with(&format!("No problems: {elements} library elements")),
        "{report}"
    );
    let (report, _) = text(&answers[1]);
    assert!(report.starts_with("No problems:"), "{report}");
}

/// Every TSX and Rust example of the specs, and every theme file, has no
/// problem: what the docs show is what the check accepts.
#[test]
fn check_usage_accepts_the_specs_examples_and_the_themes() {
    let mut requests = Vec::new();
    let mut shown = Vec::new();
    for entry in std::fs::read_dir(root().join("docs/components")).unwrap() {
        let path = entry.unwrap().path();
        let doc = std::fs::read_to_string(&path).unwrap();
        let mut rest = doc.as_str();
        while let Some(at) = rest.find("```") {
            let after = &rest[at + 3..];
            let (lang, body) = after.split_once('\n').unwrap();
            let end = body.find("\n```").unwrap_or(body.len());
            if lang == "tsx" || lang == "rust" {
                shown.push(format!("{} ({lang} at {})", path.display(), requests.len()));
                requests.push(call(
                    requests.len() as u64,
                    "check_usage",
                    json!({"code": &body[..end], "language": lang}),
                ));
            }
            rest = &body[(end + 4).min(body.len())..];
        }
    }
    let themes = std::fs::read_dir(root().join("themes")).unwrap();
    let registry = std::fs::read_dir(root().join("registry")).unwrap();
    for entry in themes.chain(registry) {
        let path = entry.unwrap().path();
        if path.ends_with("registry.json") {
            continue;
        }
        shown.push(path.display().to_string());
        requests.push(call(
            requests.len() as u64,
            "check_usage",
            json!({"code": std::fs::read_to_string(&path).unwrap()}),
        ));
    }
    let Some(answers) = session(&requests) else {
        return;
    };
    let failed: Vec<String> = answers
        .iter()
        .zip(&shown)
        .filter(|(a, _)| !text(a).0.starts_with("No problems"))
        .map(|(a, s)| format!("{s}:\n{}", text(a).0))
        .collect();
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}

#[test]
fn check_usage_reports_invented_names_with_the_closest_ones() {
    let tsx = r##"import { Button, Select, SelectTrigger, ThemeScope } from "nsh-ui";
import { View } from "nsh";
const items = signal<SelectItem[]>([]);
export function App() {
  return (
    <View class="p-4">
      <Button color="primary" size="medium" onClick={go} class="bg-primay text-muted-foreground">Don't</Button>
      <Select onValueChange={f} items={items()} />
      <SelectTrigger />
      <ThemeScope tokens={{ primary: "#fff", "button-radiuss": "0px" }} />
      <View style={{ color: token("primray") }} class="bg-(--button-defualt)" />
    </View>
  );
}"##;
    let rust = r#"use nsh_ui::*;
fn view() -> impl IntoElement {
    button().variant(ButtonVariant::Outlined).on_pres(|_| {}).w_full();
    ScopeTokens::new().set("radiuss", 2);
}"#;
    let theme = json!({"name": "x", "cssVars": {
        "theme": {"radius": "8px", "primary": "#000"},
        "light": {"primray": "#fff"},
        "dark": {"primary": "nope!"}
    }});
    let Some(answers) = session(&[
        call(1, "check_usage", json!({"code": tsx})),
        call(2, "check_usage", json!({"code": rust})),
        call(3, "check_usage", json!({"code": theme.to_string()})),
    ]) else {
        return;
    };
    let (report, _) = text(&answers[0]);
    for expected in [
        "line 7: <Button>: no prop `color`",
        "line 7: <Button size=\"medium\">: `size` is one of \"xs\", \"sm\", \"md\", \"lg\"",
        "line 7: <Button>: no prop `onClick` (closest: `onPress`)",
        "line 7: `bg-primay`: no token `primay` (closest: `bg-primary`)",
        "line 8: <Select>: no prop `onValueChange` (closest: `onChange`)",
        "line 9: <SelectTrigger>: no such component in nsh-ui",
        "line 10: tokens: button-radiuss is not a token (closest: button-radius)",
        "line 11: --button-defualt: button-defualt is not a token (closest: button-default)",
        "line 11: token(\"primray\"): primray is not a token (closest: primary)",
    ] {
        assert!(report.contains(expected), "{expected}\n\n{report}");
    }
    // A type argument is no element; `View` is not the library's.
    assert!(report.starts_with("9 problems"), "{report}");
    let (report, _) = text(&answers[1]);
    for expected in [
        "line 3: button(): no setter `.on_pres()` in the spec (closest: `.on_press()`)",
        "line 3: ButtonVariant::Outlined: not a variant",
        "line 4: .set(\"radiuss\", …): radiuss is not a token (closest: radius)",
        "Not checked:",
        ".w_full()",
    ] {
        assert!(report.contains(expected), "{expected}\n\n{report}");
    }
    let (report, _) = text(&answers[2]);
    for expected in [
        "primary is a color: it goes in light and dark",
        "primray is not a token (closest: primary)",
        "\"nope!\" is not one",
    ] {
        assert!(report.contains(expected), "{expected}\n\n{report}");
    }
}

#[test]
fn check_usage_distinguishes_parts_and_static_values_from_comments_and_expressions() {
    let tsx = r#"// token("tyop")
import { Button, Tabs as T, TabsTrigger, TabsList } from "nsh-ui"
<Button size={"medium"} />;
<Button size={wide ? "lg" : "sm"} />;
<TabsList value="bad" />;
<TabsTrigger variant="line" />;
<T.List />;
<ButtonTypo />;
<Button clickCount={1} />;"#;
    let rust = r##"use nsh_ui::*;
// button().on_pres(f);
let message: Option<String> = Some(r#"Size::Wrong button().on_pres(f)"#.into());
label.set("hello");
button().child(")").on_pres(f);
ScopeTokens::new().set("radiuss", 2);"##;
    let Some(answers) = session(&[
        call(1, "check_usage", json!({"code":tsx})),
        call(2, "check_usage", json!({"code":rust})),
    ]) else {
        return;
    };
    let report = text(&answers[0]).0;
    assert!(report.starts_with("6 problems"), "{report}");
    for expected in [
        "line 3: <Button size=\"medium\">",
        "line 5: <TabsList>: no prop `value`",
        "line 6: <TabsTrigger>: no prop `variant`",
        "line 7: <T.List>: no such component",
        "line 8: <ButtonTypo>: no such component",
        "line 9: <Button>: no prop `clickCount`",
    ] {
        assert!(report.contains(expected), "{report}");
    }
    let report = text(&answers[1]).0;
    assert!(report.starts_with("2 problems (1 builder"), "{report}");
    assert!(report.contains("line 5: button(): no setter"), "{report}");
    assert!(report.contains("line 6: .set("), "{report}");
}

// ---- add_to_project ----

#[test]
fn add_to_project_edits_a_tsx_app() {
    let app = temp("tsx");
    let nsh_json =
        "{\n  \"name\": \"Demo\",\n  \"dependencies\": {\n    \"nsh-icon\": \"^0.2\"\n  }\n}\n";
    std::fs::write(app.join("nsh.json"), nsh_json).unwrap();
    let dir = app.to_str().unwrap();
    let Some(answers) = session(&[
        call(1, "add_to_project", json!({"dir": dir})),
        call(2, "add_to_project", json!({"dir": dir, "apply": true})),
        call(3, "add_to_project", json!({"dir": dir, "apply": true})),
    ]) else {
        return;
    };
    let (dry, error) = text(&answers[0]);
    assert!(!error, "{dry}");
    assert!(dry.starts_with("Dry run"), "{dry}");
    assert!(dry.contains(&format!("\"rev\":\"{REV}\"")), "{dry}");
    let (applied, _) = text(&answers[1]);
    assert!(applied.starts_with("Written: 1 file"), "{applied}");
    let written: Value =
        serde_json::from_str(&std::fs::read_to_string(app.join("nsh.json")).unwrap()).unwrap();
    assert_eq!(
        written["dependencies"]["nsh-ui"],
        json!({"github": "native-shell/nsh-ui", "rev": REV})
    );
    assert_eq!(written["dependencies"]["nsh-icon"], "^0.2");
    let (again, _) = text(&answers[2]);
    assert!(again.contains("already depends"), "{again}");
    let _ = std::fs::remove_dir_all(&app);
}

#[test]
fn add_to_project_edits_a_rust_app_and_a_crate() {
    let app = temp("rust");
    std::fs::write(
        app.join("nsh.json"),
        "{ \"name\": \"Demo\", \"rust\": \"app\" }\n",
    )
    .unwrap();
    std::fs::create_dir_all(app.join("app")).unwrap();
    let cargo = "[package]\nname = \"app\"\n\n[dependencies]\nserde = \"1\"\n\n[dev-dependencies]\nlog = \"0.4\"\n";
    std::fs::write(app.join("app/Cargo.toml"), cargo).unwrap();
    let krate = temp("crate");
    std::fs::write(krate.join("Cargo.toml"), "[package]\nname = \"lib\"\n").unwrap();
    let empty = temp("empty");
    let Some(answers) = session(&[
        call(1, "add_to_project", json!({"dir": app, "apply": true})),
        call(2, "add_to_project", json!({"dir": app, "apply": true})),
        call(3, "add_to_project", json!({"dir": krate, "apply": true})),
        call(4, "add_to_project", json!({"dir": empty})),
        call(
            5,
            "add_to_project",
            json!({"dir": app, "rev": "not-a-commit"}),
        ),
    ]) else {
        return;
    };
    let line =
        format!("nsh-ui = {{ git = \"https://github.com/native-shell/nsh-ui\", rev = \"{REV}\" }}");
    let (applied, error) = text(&answers[0]);
    assert!(!error, "{applied}");
    assert_eq!(
        std::fs::read_to_string(app.join("app/Cargo.toml")).unwrap(),
        format!(
            "[package]\nname = \"app\"\n\n[dependencies]\nserde = \"1\"\n{line}\n\n[dev-dependencies]\nlog = \"0.4\"\n"
        )
    );
    assert!(text(&answers[1]).0.contains("already depends"));
    assert_eq!(
        std::fs::read_to_string(krate.join("Cargo.toml")).unwrap(),
        format!("[package]\nname = \"lib\"\n\n[dependencies]\n{line}\n")
    );
    let (none, error) = text(&answers[3]);
    assert!(
        error && none.contains("no nsh.json or Cargo.toml"),
        "{none}"
    );
    assert!(text(&answers[4]).1);
    assert!(empty.read_dir().unwrap().next().is_none());
    for dir in [app, krate, empty] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// At a release, the app takes it from crates.io, as `nsh add nsh-ui`
/// lists it, and the hints name it; a tag that is not the package's
/// version, or another commit asked for, is no release.
#[test]
fn add_to_project_takes_the_release_the_docs_are_of() {
    let version = env!("CARGO_PKG_VERSION");
    let tag = format!("v{version}");
    let app = temp("release-tsx");
    std::fs::write(
        app.join("nsh.json"),
        json!({"name": "Demo", "dependencies": {"nsh-ui": {"github": "native-shell/nsh-ui", "rev": OTHER}}})
            .to_string(),
    )
    .unwrap();
    let rust = temp("release-rust");
    std::fs::write(rust.join("Cargo.toml"), "[package]\nname = \"app\"\n").unwrap();
    let fresh = temp("release-fresh");
    std::fs::write(fresh.join("Cargo.toml"), "[package]\nname = \"app\"\n").unwrap();
    let Some(answers) = session_with(
        root(),
        Some(&tag),
        &[
            call(1, "add_to_project", json!({"dir": app, "apply": true})),
            call(2, "add_to_project", json!({"dir": rust, "apply": true})),
            call(3, "add_to_project", json!({"dir": app, "apply": true})),
            call(4, "add_to_project", json!({"dir": fresh, "rev": OTHER})),
        ],
    ) else {
        return;
    };
    let (applied, error) = text(&answers[0]);
    assert!(!error, "{applied}");
    assert!(
        applied.contains(&format!("nsh add nsh-ui@^{version}")),
        "{applied}"
    );
    assert!(
        applied.contains(&format!("github:native-shell/nsh-ui#{tag}")),
        "{applied}"
    );
    let written: Value =
        serde_json::from_str(&std::fs::read_to_string(app.join("nsh.json")).unwrap()).unwrap();
    assert_eq!(
        written["dependencies"]["nsh-ui"],
        json!(format!("^{version}"))
    );
    assert_eq!(
        std::fs::read_to_string(rust.join("Cargo.toml")).unwrap(),
        format!("[package]\nname = \"app\"\n\n[dependencies]\nnsh-ui = \"^{version}\"\n")
    );
    assert!(
        text(&answers[2])
            .0
            .contains("already depends on nsh-ui at this release")
    );
    let (other, _) = text(&answers[3]);
    assert!(other.contains(&format!("rev = \"{OTHER}\"")), "{other}");
    // Not the package's version: no release.
    let Some(answers) = session_with(
        root(),
        Some("v9.9.9"),
        &[call(1, "add_to_project", json!({"dir": fresh}))],
    ) else {
        return;
    };
    let (dry, _) = text(&answers[0]);
    assert!(dry.contains(&format!("rev = \"{REV}\"")), "{dry}");
    for dir in [app, rust, fresh] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// At a release, a crates.io requirement that takes it stays as the app
/// wrote it (`nsh add nsh-ui@0.2`, or the `"0.2.0"` `nsh add` puts
/// in a Rust app's crate); one that does not, and a GitHub tag, take the
/// release from crates.io.
#[test]
fn add_to_project_keeps_a_requirement_that_takes_the_release() {
    let version = env!("CARGO_PKG_VERSION");
    let tag = format!("v{version}");
    let line = version.rsplit_once('.').unwrap().0;
    let [major, minor, _] = version.split('.').collect::<Vec<_>>()[..] else {
        unreachable!()
    };
    let newer = format!("{major}.{}", minor.parse::<u32>().unwrap() + 1);
    let mut kept = vec![];
    for (name, config) in [
        ("takes-line", json!({"dependencies": {"nsh-ui": line}})),
        (
            "takes-caret",
            json!({"dependencies": {"nsh-ui": format!("^{version}")}}),
        ),
    ] {
        let app = temp(name);
        let config = config.to_string();
        std::fs::write(app.join("nsh.json"), &config).unwrap();
        kept.push((app, "nsh.json", config));
    }
    for (name, cargo) in [
        (
            "takes-cargo",
            format!("[package]\nname = \"app\"\n\n[dependencies]\nnsh-ui = \"{version}\"\n"),
        ),
        (
            "takes-table",
            format!(
                "[package]\nname = \"app\"\n\n[dependencies]\nnsh-ui = {{ version = \"{line}\", default-features = false }}\n"
            ),
        ),
    ] {
        let app = temp(name);
        std::fs::write(app.join("Cargo.toml"), &cargo).unwrap();
        kept.push((app, "Cargo.toml", cargo));
    }
    let tsx = temp("takes-newer");
    std::fs::write(
        tsx.join("nsh.json"),
        json!({"dependencies": {"nsh-ui": {"github": "native-shell/nsh-ui", "tag": tag, "version": format!("^{version}")}}}).to_string(),
    )
    .unwrap();
    let krate = temp("takes-git");
    std::fs::write(
        krate.join("Cargo.toml"),
        format!("[package]\nname = \"app\"\n\n[dependencies]\nnsh-ui = {{ version = \"{newer}\" }}\nlog = \"0.4\"\n"),
    )
    .unwrap();
    let mut requests: Vec<Value> = kept
        .iter()
        .enumerate()
        .map(|(i, (app, ..))| {
            call(
                i as u64,
                "add_to_project",
                json!({"dir": app, "apply": true}),
            )
        })
        .collect();
    requests.push(call(
        10,
        "add_to_project",
        json!({"dir": tsx, "apply": true}),
    ));
    requests.push(call(
        11,
        "add_to_project",
        json!({"dir": krate, "apply": true}),
    ));
    let Some(answers) = session_with(root(), Some(&tag), &requests) else {
        return;
    };
    for ((app, file, original), answer) in kept.iter().zip(&answers) {
        let (said, error) = text(answer);
        assert!(
            !error && said.contains("already depends on nsh-ui"),
            "{said}"
        );
        assert_eq!(&std::fs::read_to_string(app.join(file)).unwrap(), original);
    }
    let written: Value =
        serde_json::from_str(&std::fs::read_to_string(tsx.join("nsh.json")).unwrap()).unwrap();
    assert_eq!(
        written["dependencies"]["nsh-ui"],
        json!(format!("^{version}"))
    );
    assert_eq!(
        std::fs::read_to_string(krate.join("Cargo.toml")).unwrap(),
        format!(
            "[package]\nname = \"app\"\n\n[dependencies]\nnsh-ui = \"^{version}\"\nlog = \"0.4\"\n"
        )
    );
    for dir in kept.into_iter().map(|(app, ..)| app).chain([tsx, krate]) {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// At a commit that is no release, an app that follows the library's
/// releases (crates.io, a GitHub tag, or the version `nsh add` lists alone)
/// keeps them: its dependency does not become a commit.
#[test]
fn add_to_project_keeps_an_app_that_follows_releases() {
    let version = format!("^{}", env!("CARGO_PKG_VERSION"));
    let entries = [
        json!(version),
        json!({"github": "native-shell/nsh-ui", "tag": "v0.1.0", "version": version}),
        json!({"github": "native-shell/nsh-ui", "version": version}),
    ];
    for entry in entries {
        let app = temp("follows");
        let config = json!({"dependencies": {"nsh-ui": entry}}).to_string();
        std::fs::write(app.join("nsh.json"), &config).unwrap();
        let Some((kept, error)) = one("add_to_project", json!({"dir": app, "apply": true})) else {
            return;
        };
        assert!(!error && kept.contains("left as it is"), "{kept}");
        assert_eq!(
            std::fs::read_to_string(app.join("nsh.json")).unwrap(),
            config
        );
        let _ = std::fs::remove_dir_all(app);
    }
    for entry in [
        "{ git = \"https://github.com/native-shell/nsh-ui\", tag = \"v0.1.0\" }",
        "\"0.1\"",
        "{ version = \"0.1\", default-features = false }",
    ] {
        let krate = temp("follows-rust");
        let cargo = format!("[package]\nname = \"app\"\n\n[dependencies]\nnsh-ui = {entry}\n");
        std::fs::write(krate.join("Cargo.toml"), &cargo).unwrap();
        let Some((kept, error)) = one("add_to_project", json!({"dir": krate, "apply": true}))
        else {
            return;
        };
        assert!(!error && kept.contains("left as it is"), "{kept}");
        assert_eq!(
            std::fs::read_to_string(krate.join("Cargo.toml")).unwrap(),
            cargo
        );
        let _ = std::fs::remove_dir_all(krate);
    }
}

/// An app whose lock pins another revision than the docs served hears it
/// in every tool's result, with the line serving the matching docs.
#[test]
fn every_result_notes_an_app_pinning_another_revision() {
    let app = temp("pinned");
    std::fs::write(
        app.join("Cargo.lock"),
        format!(
            "version = 4\n\n[[package]]\nname = \"app\"\nversion = \"0.1.0\"\n\n[[package]]\nname = \"nsh-ui\"\nversion = \"0.1.0\"\nsource = \"git+https://github.com/native-shell/nsh-ui?rev={}#{OTHER}\"\n",
            &OTHER[..7]
        ),
    )
    .unwrap();
    let tsx = temp("pinned-tsx");
    std::fs::write(tsx.join("nsh.json"), "{}\n").unwrap();
    std::fs::write(
        tsx.join("nsh.lock"),
        json!({"version": 2, "packages": [{"name": "nsh-ui", "version": "0.1.0",
               "source": "git+https://github.com/native-shell/nsh-ui?rev=x", "commit": OTHER}]})
        .to_string(),
    )
    .unwrap();
    let note = format!("npx -y github:native-shell/nsh-ui#{OTHER}");
    let Some(answers) = session_in(
        &app,
        &[
            call(1, "get_rules", json!({})),
            call(2, "get_component", json!({"name": "Nope"})),
            call(3, "check_usage", json!({"code": "<Button />"})),
        ],
    ) else {
        return;
    };
    for answer in &answers {
        assert!(text(answer).0.contains(&note), "{}", text(answer).0);
    }
    let Some(answers) = session(&[
        call(1, "add_to_project", json!({"dir": tsx})),
        call(2, "check_usage", json!({"dir":tsx, "code":"<Button />"})),
    ]) else {
        return;
    };
    for answer in &answers {
        assert!(text(answer).0.contains(&note), "{}", text(answer).0);
    }
    // The library's own checkout pins nothing: no note.
    let Some((rules, _)) = one("get_rules", json!({})) else {
        return;
    };
    assert!(!rules.contains("Note: this app pins"));
    for dir in [app, tsx] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[test]
fn add_to_project_validates_all_manifests_before_writing() {
    let app = temp("incomplete");
    let config = app.join("nsh.json");
    let cargo = app.join("ok/Cargo.toml");
    std::fs::create_dir(app.join("ok")).unwrap();
    std::fs::write(&cargo, "[package]\n").unwrap();
    for original in [
        "[]",
        r#"{"dependencies":[]}"#,
        r#"{"rust":["ok","missing"]}"#,
    ] {
        std::fs::write(&config, original).unwrap();
        let Some((_, error)) = one("add_to_project", json!({"dir":app,"apply":true})) else {
            return;
        };
        assert!(error, "{original}");
        assert_eq!(std::fs::read_to_string(&config).unwrap(), original);
        assert_eq!(std::fs::read_to_string(&cargo).unwrap(), "[package]\n");
    }
    std::fs::remove_dir_all(app).unwrap();
}

// ---- create_theme ----

#[test]
fn create_theme_makes_checked_theme_files() {
    let Some(answers) = session(&[
        call(
            1,
            "create_theme",
            json!({"name": "Ocean", "tokens": {
                "primary": {"light": "#2563eb", "dark": "oklch(0.7 0.15 260)"},
                "radius": 6, "control-height": "28px", "text-sm": 15, "duration": 200
            }}),
        ),
        call(
            2,
            "create_theme",
            json!({"preset": "violet", "tokens": {"radius": 0}}),
        ),
        call(3, "create_theme", json!({"tokens": {"control-heigth": 28}})),
        call(4, "create_theme", json!({"tokens": {"radius": "red"}})),
        call(
            5,
            "create_theme",
            json!({"tokens": {"primary": {"light": "#fff"}}}),
        ),
        call(
            6,
            "create_theme",
            json!({"tokens": {"radius": 4}, "preset": "nope"}),
        ),
        call(
            7,
            "create_theme",
            json!({"style": "compact", "preset": "violet", "tokens": {"radius": 4}}),
        ),
    ]) else {
        return;
    };
    let (made, error) = text(&answers[0]);
    assert!(!error, "{made}");
    let theme: Value = serde_json::from_str(made).unwrap();
    assert_eq!(theme["name"], "Ocean");
    // A style and a color theme of the registry go into one file.
    let (both, error) = text(&answers[6]);
    assert!(!error, "{both}");
    let both: Value = serde_json::from_str(both).unwrap();
    assert_eq!(both["cssVars"]["theme"]["control-height"], "28px");
    assert_eq!(both["cssVars"]["theme"]["radius"], "4px");
    assert!(both["cssVars"]["dark"]["primary"].is_string(), "{both}");
    assert_eq!(theme["cssVars"]["theme"]["radius"], "6px");
    assert_eq!(theme["cssVars"]["theme"]["control-height"], "28px");
    assert_eq!(theme["cssVars"]["theme"]["text-sm"], "15px");
    assert_eq!(theme["cssVars"]["theme"]["duration"], "200");
    assert_eq!(theme["cssVars"]["light"]["primary"], "#2563eb");
    assert_eq!(theme["cssVars"]["dark"]["primary"], "oklch(0.7 0.15 260)");
    // A readable text on the color given without one.
    assert_eq!(
        theme["cssVars"]["light"]["primary-foreground"],
        "oklch(0.985 0 0)"
    );
    assert_eq!(
        theme["cssVars"]["dark"]["primary-foreground"],
        "oklch(0.205 0 0)"
    );

    let (made, _) = text(&answers[1]);
    let theme: Value = serde_json::from_str(made).unwrap();
    assert_eq!(theme["cssVars"]["theme"]["radius"], "0px");
    assert!(theme["cssVars"]["light"]["primary"].is_string());

    let (unknown, error) = text(&answers[2]);
    assert!(
        error && unknown.contains("control-heigth is not a token (closest: control-height)"),
        "{unknown}"
    );
    let (kind, error) = text(&answers[3]);
    assert!(error && kind.contains("radius is a length"), "{kind}");
    assert!(text(&answers[4]).1);
    assert!(text(&answers[5]).1);
}

#[test]
fn theme_checks_reject_invalid_shapes_values_and_references_in_the_right_section() {
    let code = r##"{
  "cssVars": {
    "theme": null,
    "light": {"primary":"#fff"},
    "dark": {
      "primary":"#12345",
      "secondary":"var(--primray)"
    }
  }
}"##;
    let Some(answers) = session(&[
        call(1, "check_usage", json!({"code":code})),
        call(2, "check_usage", json!({"code":"{\"cssVars\":[]}"})),
        call(
            3,
            "create_theme",
            json!({"tokens":{"primary":null,"font-mono":false}}),
        ),
        call(4, "create_theme", json!({"tokens":{"primary":true}})),
        call(5, "create_theme", json!({"tokens":{"primary":"nonsense"}})),
        call(
            6,
            "create_theme",
            json!({"tokens":{"primary":{"light":["#fff"],"dark":"#000"}}}),
        ),
        call(
            7,
            "create_theme",
            json!({"tokens":{"primary":"var(--radius)"}}),
        ),
        call(8, "create_theme", json!({"tokens":{"primary":"#12345"}})),
        call(
            9,
            "create_theme",
            json!({"tokens":{"primary":"red","radius":4}}),
        ),
        call(
            10,
            "check_usage",
            json!({"code":r#"{"cssVars": {"light":"#}),
        ),
        call(11, "create_theme", json!({"tokens":{"primary":"#777"}})),
    ]) else {
        return;
    };
    let report = text(&answers[0]).0;
    assert!(report.starts_with("3 problems"), "{report}");
    for expected in [
        "line 3: cssVars.theme",
        "line 6: cssVars.dark: primary",
        "line 7: cssVars.dark: secondary",
        "closest: primary",
    ] {
        assert!(report.contains(expected), "{report}");
    }
    assert!(text(&answers[1]).0.starts_with("1 problem"));
    for answer in &answers[2..8] {
        assert!(text(answer).1, "{answer}");
    }
    assert!(text(&answers[9]).0.contains("not JSON"));
    let gray: Value = serde_json::from_str(text(&answers[10]).0).unwrap();
    assert_eq!(gray["cssVars"]["light"]["primary-foreground"], "#000");
    let made = &answers[8];
    let theme: Value = serde_json::from_str(text(made).0).unwrap();
    assert_eq!(theme["cssVars"]["light"]["primary"], "red");
    assert!(
        made["result"]["content"][1]["text"]
            .as_str()
            .unwrap()
            .contains("primary-foreground")
    );
}

// ---- The package and the site ----

/// The package an app runs with `npx` holds every file the server reads.
#[test]
fn the_package_holds_what_the_server_reads() {
    let package: Value =
        serde_json::from_str(&std::fs::read_to_string(root().join("package.json")).unwrap())
            .unwrap();
    let files: Vec<&str> = package["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f.as_str().unwrap())
        .collect();
    for needed in [
        "mcp/",
        "skills/",
        "docs/components/",
        "docs/tokens.md",
        "docs/conventions.md",
        "registry/",
        "themes/",
    ] {
        assert!(files.contains(&needed), "{needed}");
    }
    assert_eq!(package["bin"]["nsh-ui-mcp"], "mcp/server.mjs");
    let cargo = std::fs::read_to_string(root().join("Cargo.toml")).unwrap();
    let version = format!("version = \"{}\"", package["version"].as_str().unwrap());
    assert!(
        cargo.contains(&version),
        "package.json's version is the crate's"
    );
}

/// `website/scripts/llms-full.mjs`, which the site's build runs, joins the
/// rules and every reference, links made absolute.
#[test]
fn llms_full_txt_holds_every_reference() {
    if !node() {
        return;
    }
    let out = temp("llms").join("llms-full.txt");
    let status = Command::new("node")
        .arg(root().join("website/scripts/llms-full.mjs"))
        .arg(&out)
        .status()
        .unwrap();
    assert!(status.success());
    let full = std::fs::read_to_string(&out).unwrap();
    assert!(full.starts_with("# nsh-ui\n"));
    assert_eq!(full.matches("# nsh-ui\n").count(), 1);
    let references = references();
    // The rules, the index, theming and each component.
    assert_eq!(full.matches("\n---\n\n# ").count(), references.len() + 2);
    for (_, file) in &references {
        assert!(!full.contains(&format!("]({file}")), "{file}");
    }
    assert!(!full.contains("](references/"));
    assert!(!full.contains("<!-- Generated"));
    let _ = std::fs::remove_dir_all(out.parent().unwrap());
}
