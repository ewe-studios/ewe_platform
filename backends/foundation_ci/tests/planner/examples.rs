//! Check standalone application ownership and the native application build.

use super::{command, fixture, write};
use std::path::Path;

const BINARY: &str = env!("CARGO_BIN_EXE_foundation-ci");

fn application_policy(root: &Path) -> Vec<String> {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let config = std::fs::read_to_string(workspace.join("ci/packages.toml")).unwrap();
    let policy: toml::Table = toml::from_str(&config).unwrap();
    let group = &policy["groups"]["examples"];
    let paths: Vec<String> = group["manifests"].clone().try_into().unwrap();
    assert_eq!(paths.len(), 10);
    assert_eq!(group["build-members"][0].as_str(), Some("answerme-agent"));
    for path in &paths {
        assert!(workspace.join(path).is_file(), "{path}");
        write(root, path, "[workspace]");
    }
    let config = format!(
        "[groups.examples]\n{}\n[packages.examples]\nbuild='enforce'\n",
        toml::to_string(group)
            .unwrap()
            .replace("answerme-agent", "tiny-app")
    );
    write(root, "ci/packages.toml", &config);
    paths
}

#[test]
fn each_manifest_selects_the_examples_group_instead_of_the_parent() {
    let dir = fixture();
    let root = dir.path();
    let paths = application_policy(root);
    // A real parent package also owns the tree above this application.
    let first_parent = Path::new(&paths[0])
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    std::fs::rename(root.join("core/src"), root.join(first_parent).join("src")).unwrap();
    std::fs::rename(
        root.join("core/Cargo.toml"),
        root.join(first_parent).join("Cargo.toml"),
    )
    .unwrap();
    write(
        root,
        "Cargo.toml",
        &format!(
            "[workspace]\nresolver='2'\nmembers=['{}','app']\n",
            first_parent.to_str().unwrap()
        ),
    );
    write(
        root,
        "app/Cargo.toml",
        "[package]\nname='tiny-app'\nversion='0.1.0'\nedition='2021'\n",
    );
    let baseline = command(root, BINARY, &["plan", "--packages", "examples"]);
    assert!(baseline.status.success(), "{baseline:?}");
    for args in [
        &["init", "-q"][..],
        &["add", "."],
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "applications",
        ],
    ] {
        assert!(command(root, "git", args).status.success());
    }
    for path in &paths {
        let change = path.replace("Cargo.toml", "src/edit.rs");
        write(root, &change, "");
        let result = command(root, BINARY, &["affected", "--base", "HEAD", "--json"]);
        assert!(result.status.success(), "{result:?}");
        let actual: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(
            actual["affected"],
            serde_json::json!({"examples": format!("{change} changed")})
        );
        std::fs::remove_file(root.join(change)).unwrap();
    }
    let other = format!(
        "{}/examples/cf-unlisted/src/lib.rs",
        first_parent.to_str().unwrap()
    );
    write(root, &other, "");
    let result = command(root, BINARY, &["affected", "--base", "HEAD", "--json"]);
    assert!(result.status.success(), "{result:?}");
    let actual: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(
        actual["affected"],
        serde_json::json!({"tiny-core": format!("{other} changed")})
    );
}

#[cfg(unix)]
#[test]
fn build_uses_all_example_manifests_and_the_native_member_only() {
    use std::{fs, os::unix::fs::PermissionsExt, process::Command};

    let dir = fixture();
    let root = dir.path();
    let paths = application_policy(root);
    write(root, "core/examples/cf-unlisted/Cargo.toml", "[workspace]");
    write(
        root,
        "cargo",
        r#"#!/bin/sh
case "$1" in
  build) printf '%s\n' "$*" >> builds;;
  *) exec "$TEST_CARGO" "$@";;
esac
"#,
    );
    fs::set_permissions(root.join("cargo"), fs::Permissions::from_mode(0o755)).unwrap();
    let existing = std::env::var_os("PATH").unwrap();
    let path = std::env::join_paths(
        std::iter::once(root.to_path_buf()).chain(std::env::split_paths(&existing)),
    )
    .unwrap();
    let output = Command::new(BINARY)
        .current_dir(root)
        .env("PATH", path)
        .env("TEST_CARGO", env!("CARGO"))
        .env_remove("GITHUB_ACTIONS")
        .args(["run", "examples", "--step", "build", "--profile", "dev"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let builds = fs::read_to_string(root.join("builds")).unwrap();
    let mut lines = builds.lines();
    for manifest in paths {
        let line = lines.next().unwrap();
        assert!(
            line.contains("--target wasm32-unknown-unknown --manifest-path"),
            "{line}"
        );
        assert!(line.ends_with(&manifest), "{line}");
    }
    assert!(lines.next().unwrap().contains("--profile dev -p tiny-app"));
    assert!(lines.next().is_none());
}
