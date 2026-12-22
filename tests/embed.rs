//! `embed/` builds against the nsh commit the library is tested with.
//!
//! It is a workspace of its own, which takes nsh's crates from nsh's
//! repository at a commit it names, and nothing else ties that commit to
//! the nsh the library resolves: a runtime built from another nsh than the
//! library was tested with would go unnoticed. Each lock file has one
//! `nsh-core`, and `embed/Cargo.lock`'s is from the commit the library's
//! is: the one its Git source names while the library's `[patch.crates-io]`
//! takes nsh from a commit, else the one the crates.io crate was published
//! from (its `.cargo_vcs_info.json`).

use std::{path::Path, process::Command};

use serde_json::Value;

/// The one `nsh-core` of a lock file: its version and source.
fn nsh_core(lock: &str, file: &str) -> (String, String) {
    let packages: Vec<(String, String)> = lock
        .split("[[package]]")
        .filter(|block| block.lines().any(|line| line == r#"name = "nsh-core""#))
        .map(|block| {
            let field = |key: &str| {
                block
                    .lines()
                    .find_map(|line| line.strip_prefix(&format!(r#"{key} = ""#)))
                    .and_then(|rest| rest.strip_suffix('"'))
                    .unwrap_or_else(|| panic!("{file}: an nsh-core without a {key}: {block}"))
                    .to_owned()
            };
            (field("version"), field("source"))
        })
        .collect();
    assert_eq!(
        packages.len(),
        1,
        "{file} has {} nsh-core packages, not one: {packages:?}",
        packages.len()
    );
    packages.into_iter().next().unwrap()
}

/// Whether `commit` is a full commit hash.
fn is_commit(commit: &str) -> bool {
    commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit())
}

/// The commit a Git source names: `git+<url>?rev=<rev>#<commit>`.
fn git_commit(source: &str) -> Option<&str> {
    let commit = source.strip_prefix("git+")?.rsplit_once('#')?.1;
    assert!(is_commit(commit), "not a full commit: {source}");
    Some(commit)
}

/// The platform `cargo` runs on, as `cargo -vV` names it.
fn host_platform(cargo: &str) -> String {
    let output = Command::new(cargo)
        .arg("-vV")
        .output()
        .unwrap_or_else(|e| panic!("running `{cargo} -vV`: {e}"));
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .find_map(|line| line.strip_prefix("host: "))
        .unwrap_or_else(|| panic!("`{cargo} -vV` names no host: {text}"))
        .to_owned()
}

/// The commit nsh's crates.io crate `nsh-core` `version` was published from:
/// `git.sha1` of the `.cargo_vcs_info.json` Cargo unpacked beside its
/// manifest, found through `cargo metadata`.
///
/// The metadata is for this host's platform alone: the build that compiled
/// this test fetched no crate only another platform needs, and without them
/// `--offline` fails for every platform at once.
fn published_commit(version: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let host = host_platform(&cargo);
    let output = Command::new(&cargo)
        .args(["metadata", "--format-version", "1", "--locked", "--offline"])
        .args(["--filter-platform", &host])
        .current_dir(root)
        .output()
        .unwrap_or_else(|e| panic!("running `{cargo} metadata`: {e}"));
    assert!(
        output.status.success(),
        "`cargo metadata` failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: Value = serde_json::from_slice(&output.stdout).unwrap();
    let manifest = metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == "nsh-core" && p["version"] == version)
        .and_then(|p| p["manifest_path"].as_str())
        .unwrap_or_else(|| panic!("`cargo metadata` lists no nsh-core {version}"));
    let info = Path::new(manifest).with_file_name(".cargo_vcs_info.json");
    let text = std::fs::read_to_string(&info).unwrap_or_else(|e| {
        panic!(
            "reading {}: {e}: no commit the crate was published from",
            info.display()
        )
    });
    let info: Value = serde_json::from_str(&text).unwrap();
    let commit = info["git"]["sha1"]
        .as_str()
        .unwrap_or_else(|| panic!("no git.sha1 in {text}"));
    assert!(is_commit(commit), "not a full commit in {text}");
    commit.to_owned()
}

#[test]
fn embed_builds_against_the_librarys_nsh_commit() {
    let (version, source) = nsh_core(include_str!("../Cargo.lock"), "Cargo.lock");
    let library = match git_commit(&source) {
        Some(commit) => commit.to_owned(),
        None => {
            assert!(
                source.starts_with("registry+"),
                "Cargo.lock: nsh-core from neither a Git repository nor a registry: {source}"
            );
            published_commit(&version)
        }
    };
    let (_, source) = nsh_core(include_str!("../embed/Cargo.lock"), "embed/Cargo.lock");
    let embed = git_commit(&source).unwrap_or_else(|| {
        panic!("embed/Cargo.lock: nsh-core not from nsh's repository at a commit: {source}")
    });
    assert_eq!(
        embed, library,
        "embed/Cargo.lock's nsh-core is from another commit than the library's (nsh-core \
         {version}): move embed/ to {library} (embed/README.md, \"Moving to another NSH\")"
    );
}
