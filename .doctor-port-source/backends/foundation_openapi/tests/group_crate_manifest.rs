//! The manifest of a generated group crate names each sibling crate's real
//! version.
//!
//! A hard-coded version went stale. The generator wrote
//! `foundation_netio = "0.0.4"` while the crate was 0.0.6, so every build found
//! the committed manifests stale, rewrote them, and the next `cargo metadata`
//! failed: no version matched the requirement.

use std::fs;
use std::path::{Path, PathBuf};

use foundation_openapi::unified::{group_crate_manifest, GenError};

/// The three crates a Cloudflare group crate depends on by path, with versions
/// that no real crate in the workspace uses, so the assertion cannot pass by
/// accident.
const SIBLINGS: &[(&str, &str)] = &[
    ("foundation_cloudflare_types", "9.1.0"),
    ("foundation_deployment", "9.2.0"),
    ("foundation_netio", "9.4.0"),
];

/// The directory a sibling crate sits in, relative to the `backends/` root.
fn sibling_dir(crate_name: &str) -> &'static str {
    match crate_name {
        "foundation_cloudflare_types" => "cloudflare/types",
        "foundation_deployment" => "foundation_deployment",
        "foundation_netio" => "foundation_netio",
        _ => unreachable!("every sibling is listed"),
    }
}

/// The path the group manifest writes for a sibling crate, from the group crate.
fn sibling_path(crate_name: &str) -> &'static str {
    match crate_name {
        "foundation_cloudflare_types" => "../types",
        "foundation_deployment" => "../../foundation_deployment",
        "foundation_netio" => "../../foundation_netio",
        _ => unreachable!("every sibling is listed"),
    }
}

/// A workspace-shaped tree. The group crates and the shared types crate sit
/// under `backends/cloudflare/`; the other siblings sit under `backends/`. The
/// group crates are rendered under `scratch/`, which holds no sibling crate —
/// the same shape `Codegen::check` renders into.
struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "foundation_openapi_group_manifest_{name}_{}",
            std::process::id()
        ));
        // A leftover tree from a killed run must not pass the test for us.
        let _ = fs::remove_dir_all(&root);
        let backends = root.join("backends");
        for (crate_name, version) in SIBLINGS {
            let dir = backends.join(sibling_dir(crate_name));
            fs::create_dir_all(&dir).expect("create the sibling crate");
            fs::write(
                dir.join("Cargo.toml"),
                format!("[package]\nname = \"{crate_name}\"\nversion = \"{version}\"\n"),
            )
            .expect("write the sibling manifest");
        }
        Self { root }
    }

    /// The groups root: where the group crates and the shared types crate live.
    fn siblings(&self) -> PathBuf {
        self.root.join("backends/cloudflare")
    }

    fn scratch_group_crate(&self) -> PathBuf {
        self.root.join("scratch/access")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn each_path_dependency_requires_its_siblings_version() {
    let fixture = Fixture::new("versions");
    let manifest = group_crate_manifest(
        &fixture.siblings(),
        "foundation_cloudflare_access",
        "access",
    )
    .expect("render the manifest");

    assert!(manifest.contains("foundation_macros = { workspace = true }"));
    for (crate_name, version) in SIBLINGS {
        let expected = format!(
            "{crate_name} = {{ path = \"{}\", version = \"{version}\"",
            sibling_path(crate_name)
        );
        assert!(
            manifest.contains(&expected),
            "{crate_name} must require the sibling crate's own version {version}:\n{manifest}"
        );
    }
}

/// The versions come from the shipped workspace, not from the directory being
/// rendered into.
///
/// WHY: `Codegen::check` renders the group crates into a scratch tree. That tree
/// has no sibling crates in it, and reading the versions from next to the output
/// failed the Cloudflare build script with "No such file or directory".
#[test]
fn a_scratch_render_reads_the_shipped_workspace() {
    let fixture = Fixture::new("scratch");
    let group_dir = fixture.scratch_group_crate();
    fs::create_dir_all(&group_dir).expect("create the scratch group crate");
    assert!(
        !group_dir
            .parent()
            .expect("the group crate has a parent")
            .join("types")
            .exists(),
        "the test only means something when the output tree has no siblings"
    );

    let manifest = group_crate_manifest(
        &fixture.siblings(),
        "foundation_cloudflare_access",
        "access",
    )
    .expect("a scratch render still names the shipped versions");
    for (crate_name, version) in SIBLINGS {
        assert!(
            manifest.contains(&format!("version = \"{version}\"")),
            "{crate_name} must be required by {version}:\n{manifest}"
        );
    }
}

#[test]
fn a_sibling_without_a_version_names_its_manifest() {
    let fixture = Fixture::new("no_version");
    // The generator reaches the sibling through a `../` relative join, so the
    // path it names carries that component.
    let path = fixture
        .siblings()
        .join("../foundation_deployment")
        .join("Cargo.toml");
    fs::write(&path, "[package]\nname = \"foundation_deployment\"\n").expect("drop the version");

    let err = group_crate_manifest(
        &fixture.siblings(),
        "foundation_cloudflare_access",
        "access",
    )
    .expect_err("a path dependency needs a version");
    match &err {
        GenError::ManifestVersion { path: named, .. } => {
            assert_eq!(
                named,
                &path.display().to_string(),
                "the error names the manifest"
            );
        }
        other => panic!("expected ManifestVersion, got {other}"),
    }
}

/// Every committed Cloudflare group crate requires the version its sibling
/// crate actually has.
///
/// The generator writes these manifests, but a hand edit or an outdated
/// generator leaves a requirement behind, and then `cargo metadata` fails for
/// the whole workspace — with a message that names the requirement, not the
/// generator that wrote it.
#[test]
fn committed_group_manifests_require_current_sibling_versions() {
    let backends = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the crate sits under backends/");
    let groups = backends.join("cloudflare");
    let shared = groups.join("types");
    let umbrella = groups.join("deployment");

    let mut checked = 0_u32;
    for entry in fs::read_dir(&groups).expect("read the cloudflare groups directory") {
        let dir = entry.expect("a directory entry").path();
        if dir == shared || dir == umbrella {
            continue;
        }
        let name = dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        let Ok(raw) = fs::read_to_string(dir.join("Cargo.toml")) else {
            continue;
        };
        let doc: toml_edit::DocumentMut = raw.parse().expect("a manifest parses");
        let Some(deps) = doc
            .get("dependencies")
            .and_then(toml_edit::Item::as_table_like)
        else {
            continue;
        };
        for (dependency, _) in SIBLINGS {
            let Some(requirement) = deps
                .get(dependency)
                .and_then(toml_edit::Item::as_table_like)
            else {
                continue;
            };
            let Some(required) = requirement.get("version").and_then(toml_edit::Item::as_str)
            else {
                continue;
            };
            let sibling = backends.join(sibling_dir(dependency)).join("Cargo.toml");
            let sibling_raw =
                fs::read_to_string(&sibling).expect("the sibling manifest is present");
            let sibling_doc: toml_edit::DocumentMut =
                sibling_raw.parse().expect("the sibling manifest parses");
            let actual = sibling_doc
                .get("package")
                .and_then(|package| package.get("version"))
                .and_then(toml_edit::Item::as_str)
                .expect("the sibling names its version");
            assert_eq!(
                required, actual,
                "{name} requires {dependency} {required}, but the crate is {actual}"
            );
            checked += 1;
        }
    }
    assert!(checked > 0, "no generated group crate was checked");
}

/// The group crate keeps its own committed version.
///
/// WHY: the generator wrote `version = "0.1.0"` for every group crate. A
/// release bump of the committed crates then made `Codegen::check` fail, because
/// the rendered manifests no longer matched them.
#[test]
fn the_group_crate_keeps_its_committed_version() {
    let fixture = Fixture::new("own_version");
    let own = fixture.siblings().join("access");
    fs::create_dir_all(&own).expect("create the committed group crate");
    fs::write(
        own.join("Cargo.toml"),
        "[package]\nname = \"foundation_cloudflare_access\"\nversion = \"9.5.1\"\n",
    )
    .expect("write the committed group manifest");

    let manifest = group_crate_manifest(
        &fixture.siblings(),
        "foundation_cloudflare_access",
        "access",
    )
    .expect("render the manifest");

    assert!(
        manifest.contains("\nversion = \"9.5.1\"\n"),
        "the manifest must keep the committed version:\n{manifest}"
    );
}

/// A group crate that does not exist yet starts at 0.1.0.
#[test]
fn a_new_group_crate_starts_at_0_1_0() {
    let fixture = Fixture::new("new_crate");
    let manifest = group_crate_manifest(
        &fixture.siblings(),
        "foundation_cloudflare_access",
        "access",
    )
    .expect("render the manifest");

    assert!(
        manifest.contains("\nversion = \"0.1.0\"\n"),
        "a new group crate must start at 0.1.0:\n{manifest}"
    );
}
