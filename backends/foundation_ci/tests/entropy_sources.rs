//! The owned crates read entropy and random numbers from the context
//! (issue #1254).
//!
//! WHY: rule 11 makes the context bundle (`foundation_context::Ctx`) the only
//! source of entropy and random numbers. A shipped path that names
//! `getrandom`, `rand`, `rand_core` or `rand_chacha` reads a global source and
//! bypasses the injected one.
//!
//! WHAT: scan the manifest and the sources of each crate this feature owns. A
//! normal dependency on one of the banned names fails the test, and so does an
//! import of one in `src/`.
//!
//! HOW: `foundation_compact` owns the real backends and is not in this list. A
//! dev-dependency may seed the owned RNG in a test, so only normal
//! dependencies, including target-specific normal dependencies, are scanned.

use std::path::{Path, PathBuf};

/// The crates this feature owns. The remaining audit entries are other lanes.
const CRATES: &[&str] = &[
    "foundation_core",
    "foundation_http",
    "foundation_ci",
    "foundation_event_stream",
];

/// The global entropy and random-number crates that the context replaces.
const BANNED: &[&str] = &["getrandom", "rand", "rand_core", "rand_chacha"];

/// The workspace root above `foundation_ci`.
fn repo_root() -> PathBuf {
    let mut dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    loop {
        let manifest = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap_or_default();
        if manifest.contains("[workspace]") {
            return dir;
        }
        dir = dir
            .parent()
            .expect("the foundation_ci crate sits inside the workspace")
            .to_path_buf();
    }
}

/// Record every normal dependency table entry that names a banned crate.
fn scan_dependencies(table: Option<&toml::Value>, crates: &mut Vec<String>, file: &Path) {
    let Some(table) = table.and_then(toml::Value::as_table) else {
        return;
    };
    for (name, entry) in table {
        let package = entry
            .get("package")
            .and_then(toml::Value::as_str)
            .unwrap_or(name);
        if BANNED.contains(&package) {
            crates.push(format!("{}: dependency `{package}`", file.display()));
        }
    }
}

/// Record every source line that imports a banned crate.
fn scan_sources(dir: &Path, violations: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let path_use = regex::Regex::new(
        r"\b(?:getrandom|rand|rand_core|rand_chacha)\s*::",
    )
    .expect("the path pattern compiles");
    let import = regex::Regex::new(
        r"\b(?:use\s+|extern\s+crate\s+)(?:getrandom|rand|rand_core|rand_chacha)\b",
    )
    .expect("the import pattern compiles");
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_sources(&path, violations);
            continue;
        }
        if path.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        for (index, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            if path_use.is_match(code) || import.is_match(code) {
                violations.push(format!("{}:{}: {}", path.display(), index + 1, line.trim()));
            }
        }
    }
}

#[test]
fn the_owned_crates_take_entropy_from_the_context() {
    let root = repo_root();
    let mut violations = Vec::new();
    for name in CRATES {
        let crate_dir = root.join("backends").join(name);
        let manifest_path = crate_dir.join("Cargo.toml");
        let manifest: toml::Value = toml::from_str(
            &std::fs::read_to_string(&manifest_path)
                .unwrap_or_else(|error| panic!("read {}: {error}", manifest_path.display())),
        )
        .expect("the crate manifest is valid TOML");

        scan_dependencies(manifest.get("dependencies"), &mut violations, &manifest_path);
        if let Some(targets) = manifest.get("target").and_then(toml::Value::as_table) {
            for target in targets.values() {
                scan_dependencies(
                    target.get("dependencies"),
                    &mut violations,
                    &manifest_path,
                );
            }
        }
        scan_sources(&crate_dir.join("src"), &mut violations);
    }
    assert!(
        violations.is_empty(),
        "an owned path reads a global entropy or random source:\n{}",
        violations.join("\n")
    );
}
