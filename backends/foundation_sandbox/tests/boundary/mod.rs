//! The source scans of invariants I10 and I12 (feature 06).
//!
//! I10: a boundary holds no sandbox logic. I12: a blocking drive appears only
//! at a boundary. The scan reads the crate source, so it follows every later
//! change in the same files.

use std::path::{Path, PathBuf};

/// The directory of the crate source.
fn source_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

/// Every `.rs` file below `path`.
fn rust_files(path: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().and_then(|extension| extension.to_str()) == Some("rs") {
            found.push(path);
        }
    }
}

/// A path relative to `src`, with `/` separators.
fn relative(path: &Path) -> String {
    path.strip_prefix(source_root())
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// The files that feature 06 names as boundaries.
fn is_boundary(path: &str) -> bool {
    path.starts_with("cli/")
        || path.starts_with("providers/")
        || path.starts_with("bin/")
        || path.ends_with("control/service.rs")
        || path.ends_with("native/connect.rs")
        || path.ends_with("native/serve.rs")
}

#[test]
fn blocking_only_at_boundaries() {
    let mut files = Vec::new();
    rust_files(&source_root(), &mut files);
    let mut offenders = Vec::new();
    for file in &files {
        let text = std::fs::read_to_string(file).expect("the source file");
        let path = relative(file);
        // The synchronous Provider adapter and simulation fixtures use their own boundaries.
        if path.starts_with("providers/") || path == "shared/cloudflare/testing.rs" {
            continue;
        }
        for call in ["block_on_future(", "block_on_future_scoped(", "block_on("] {
            if text.contains(call) {
                offenders.push(format!("{path}: {call}"));
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "a blocking future drive appears in the sandbox source: {offenders:?}"
    );
}

/// I5 of feature 11: the slave's control role uses the manager and adds no
/// sandbox rule.
#[cfg(all(feature = "control", feature = "firecracker"))]
#[test]
fn slave_control_uses_manager() {
    let path = source_root().join("native/slave/control.rs");
    let text = std::fs::read_to_string(&path).expect("the control module");
    assert!(
        text.contains("SandboxManager"),
        "the control role builds a SandboxManager"
    );
    assert!(
        text.contains("FirecrackerDriver"),
        "the control role runs the Firecracker driver"
    );
    for needle in ["SandboxState", "retry", "boot_timeout"] {
        assert!(
            !text.contains(needle),
            "the control role holds sandbox logic: {needle}"
        );
    }
}

#[test]
fn boundaries_have_no_logic() {
    let mut files = Vec::new();
    rust_files(&source_root(), &mut files);
    let mut offenders = Vec::new();
    for file in &files {
        let path = relative(file);
        if !is_boundary(&path) {
            continue;
        }
        let text = std::fs::read_to_string(file).expect("the source file");
        for needle in [".validate(", "boot_timeout", "Duration::from_"] {
            if text.contains(needle) {
                offenders.push(format!("{path}: {needle}"));
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "a boundary holds sandbox logic: {offenders:?}"
    );
}

#[test]
fn managed_storage_uses_native_vfs() {
    let mut files = Vec::new();
    rust_files(&source_root(), &mut files);
    let managed = [
        "address_reporter/service/",
        "cli/deploy_project.rs",
        "project_deploy/",
        "native/libkrun/",
        "host_client/",
        "native/artifacts/",
        "native/firecracker_network.rs",
        "native/images/",
        "native/install",
        "native/publication.rs",
    ];
    let mut offenders = Vec::new();
    for file in files {
        let path = relative(&file);
        let text = std::fs::read_to_string(&file).expect("the source file");
        if text.contains("HostFs") {
            offenders.push(format!("{path}: legacy filesystem"));
        }
        if managed.iter().any(|prefix| path.starts_with(prefix))
            && [
                "use std::fs",
                "std::{fs,",
                "std::fs::create",
                "std::fs::read",
                "std::fs::write",
                "std::fs::remove",
                "std::fs::set_permissions",
                "std::fs::metadata",
                "std::fs::symlink_metadata",
                "std::fs::canonicalize",
                "std::fs::rename",
                "std::fs::copy",
                "std::fs::File::open(",
                "OpenOptions::new(",
            ]
            .iter()
            .any(|pattern| text.contains(pattern))
        {
            offenders.push(format!("{path}: direct file operation"));
        }
    }
    assert!(
        offenders.is_empty(),
        "managed storage boundary violations: {offenders:?}"
    );
}
