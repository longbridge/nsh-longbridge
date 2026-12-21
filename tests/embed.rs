//! `embed/` builds against the nsh the library is tested with.
//!
//! It is a workspace of its own, which takes nsh's crates from nsh's
//! repository at a commit it names, and nothing else ties that commit to
//! the nsh the library resolves: a runtime built from another nsh than the
//! library was tested with would go unnoticed. The library takes nsh's
//! crates from crates.io, so `embed/Cargo.lock` has the `nsh-core` version
//! the library's `Cargo.lock` has; while the library's `[patch.crates-io]`
//! takes them from a commit of nsh's repository instead, `embed/Cargo.toml`
//! names that commit.

use std::collections::BTreeSet;

/// The commits a manifest takes nsh's crates from.
fn nsh_revisions(manifest: &str) -> BTreeSet<&str> {
    manifest
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .filter(|line| line.contains(r#"git = "https://github.com/longbridge/nsh""#))
        .map(|line| {
            let rev = line
                .split_once(r#"rev = ""#)
                .unwrap_or_else(|| panic!("an nsh dependency without a rev: {line}"))
                .1;
            &rev[..rev.find('"').unwrap()]
        })
        .collect()
}

/// The version of `nsh-core` a lock file resolves.
fn nsh_core_version(lock: &str) -> &str {
    let versions: BTreeSet<&str> = lock
        .split("[[package]]")
        .filter(|block| block.lines().any(|line| line == r#"name = "nsh-core""#))
        .map(|block| {
            block
                .lines()
                .find_map(|line| line.strip_prefix(r#"version = ""#))
                .and_then(|rest| rest.strip_suffix('"'))
                .unwrap_or_else(|| panic!("an nsh-core without a version: {block}"))
        })
        .collect();
    assert_eq!(
        versions.len(),
        1,
        "one nsh-core in a lock file, not {versions:?}"
    );
    versions.into_iter().next().unwrap()
}

#[test]
fn embed_builds_against_the_librarys_nsh_version() {
    let library = nsh_core_version(include_str!("../Cargo.lock"));
    let embed = nsh_core_version(include_str!("../embed/Cargo.lock"));
    assert_eq!(
        embed, library,
        "embed/Cargo.lock and Cargo.lock resolve different nsh releases: move embed/ to the \
         library's nsh (embed/README.md, \"Moving to another NSH\")"
    );
}

#[test]
fn embed_builds_against_the_librarys_patched_nsh_commit() {
    let library = nsh_revisions(include_str!("../Cargo.toml"));
    if library.is_empty() {
        // Not patched: the version above is the check.
        return;
    }
    let embed = nsh_revisions(include_str!("../embed/Cargo.toml"));
    assert_eq!(
        embed, library,
        "embed/Cargo.toml and Cargo.toml's `[patch.crates-io]` name different nsh commits: move \
         embed/ to the library's (embed/README.md, \"Moving to another NSH\")"
    );
}
