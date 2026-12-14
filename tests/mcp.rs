//! The MCP server (`mcp/server.mjs`), run with Node as an app's
//! `.mcp.json` runs it: it answers the protocol, lists its tools, and serves
//! every component of the index, its tokens, the presets and the rules
//! from the files the repository generates. Skipped where Node is missing.

use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Command, Stdio},
};

use serde_json::{Value, json};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The server's answers to `requests`, in order; `None` without Node.
fn session(requests: &[Value]) -> Option<Vec<Value>> {
    let mut child = match Command::new("node")
        .arg(root().join("mcp/server.mjs"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
    {
        Ok(child) => child,
        Err(_) => {
            eprintln!("node is not installed: the MCP server is not tested");
            return None;
        }
    };
    let mut stdin = child.stdin.take().unwrap();
    for request in requests {
        writeln!(stdin, "{request}").unwrap();
    }
    drop(stdin);
    let answers: Vec<Value> = BufReader::new(child.stdout.take().unwrap())
        .lines()
        .map(|l| serde_json::from_str(&l.unwrap()).unwrap())
        .collect();
    assert!(child.wait().unwrap().success());
    Some(answers)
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

/// Each component's reference file, from the index.
fn references() -> Vec<(String, String)> {
    let index =
        std::fs::read_to_string(root().join("skills/nsh-longbridge/references/components.md"))
            .unwrap();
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
    assert_eq!(answers[0]["result"]["serverInfo"]["name"], "nsh-longbridge");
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
    assert!(list.starts_with(&format!("{} components.", references.len())));
    for (i, (name, file)) in references.iter().enumerate() {
        let (reference, error) = text(&answers[2 * i + 1]);
        assert!(!error, "{name}");
        // Titles may space their words ("# Input Group").
        assert!(reference.starts_with("# "), "{name}");
        let source =
            std::fs::read_to_string(root().join("skills/nsh-longbridge/references").join(file))
                .unwrap();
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
    assert!(rules.starts_with("# nsh-longbridge"));
    assert!(!rules.contains("](references/"));
}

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
    for needed in ["mcp/", "skills/", "docs/components/", "themes/"] {
        assert!(files.contains(&needed), "{needed}");
    }
    assert_eq!(package["bin"]["nsh-longbridge-mcp"], "mcp/server.mjs");
    let cargo = std::fs::read_to_string(root().join("Cargo.toml")).unwrap();
    let version = format!("version = \"{}\"", package["version"].as_str().unwrap());
    assert!(
        cargo.contains(&version),
        "package.json's version is the crate's"
    );
}
