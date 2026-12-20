//! Verify compiler selection and cached release tools with local executables.
#[cfg(unix)]
#[test]
fn release_tools_select_stable_or_nightly_and_check_the_cached_version() {
    use std::{fs, os::unix::fs::PermissionsExt, process::Command};
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::create_dir(root.join("ci")).unwrap();
    fs::write(root.join("ci/release-rust-toolchain"), "1.98.0\n").unwrap();
    fs::write(
        root.join("rust-toolchain.toml"),
        "[toolchain]\nchannel='nightly-2026-09-20'\n",
    )
    .unwrap();
    for (name, body) in [
        ("rustup", "#!/bin/sh\necho \"$*\" >> rustup-calls\n"),
        (
            "cargo",
            r#"#!/bin/sh
set -eu
test "$RUSTUP_TOOLCHAIN" = 1.98.0
echo "$*" >> cargo-calls
while [ "$1" != --root ];do shift; done
shift
mkdir -p "$1/bin"
printf '#!/bin/sh\necho release-plz 0.3.169\n' > "$1/bin/release-plz"
chmod +x "$1/bin/release-plz"
"#,
        ),
    ] {
        let file = root.join(name);
        fs::write(&file, body).unwrap();
        fs::set_permissions(file, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let paths = std::iter::once(root.to_owned())
        .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap()))
        .collect::<Vec<_>>();
    let path = std::env::join_paths(paths).unwrap();
    let run = |mode: &str| {
        Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
            .current_dir(root)
            .env("PATH", &path)
            .env("GITHUB_ENV", root.join("env"))
            .env("GITHUB_PATH", root.join("path"))
            .args([
                "toolchain-release",
                "--mode",
                mode,
                "--cache",
                "tool cache",
                "--version",
                "0.3.169",
                "--github-env",
            ])
            .output()
            .unwrap()
    };
    let result = run("pull-request");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        fs::read_to_string(root.join("env")).unwrap(),
        "RUSTUP_TOOLCHAIN=nightly-2026-09-20\nCARGO_UNSTABLE_CODEGEN_BACKEND=true\n"
    );
    fs::remove_file(root.join("env")).unwrap();
    assert!(run("publish").status.success());
    assert_eq!(
        fs::read_to_string(root.join("env")).unwrap(),
        "RUSTUP_TOOLCHAIN=1.98.0\n"
    );
    assert_eq!(
        fs::read_to_string(root.join("cargo-calls"))
            .unwrap()
            .lines()
            .count(),
        1
    );
    assert_eq!(
        fs::read_to_string(root.join("rustup-calls"))
            .unwrap()
            .lines()
            .count(),
        3
    );
}

#[cfg(unix)]
fn write_release_tools(tools: &std::path::Path) {
    use std::{fs, os::unix::fs::PermissionsExt};

    let gh = tools.join("gh");
    fs::write(
        &gh,
        r#"#!/bin/sh
set -eu
case "$1 $2" in
  'api graphql') printf '%s\n' '{"data":{"repository":{"release":{"tagName":"agent_sandbox-v9.9.9"}}}}' ;;
  'release view') cat "$RELEASE_TEST_STATE" ;;
  'release upload')
    printf '%s\n' "$@" > "$RELEASE_TEST_UPLOAD"
    test "$RELEASE_TEST_FAIL" != yes || exit 1
    if test -f "$RELEASE_TEST_STATE"; then
      case "$*" in
        *operator-release.json*) cp "$RELEASE_TEST_SIGNED" "$RELEASE_TEST_STATE" ;;
        *) cp "$RELEASE_TEST_DRAFT" "$RELEASE_TEST_STATE" ;;
      esac
    fi
    ;;
  'release edit')
    printf '%s\n' "$@" >> "$RELEASE_TEST_PROMOTION"
    cp "$RELEASE_TEST_PUBLIC" "$RELEASE_TEST_STATE"
    ;;
  *) exit 1 ;;
esac
"#,
    )
    .unwrap();
    fs::set_permissions(&gh, fs::Permissions::from_mode(0o755)).unwrap();
    let bash = tools.join("bash");
    fs::write(
        &bash,
        "#!/bin/sh\ntest \"$2\" = --verify-only && test \"$RELEASE_TEST_BAD_SIGNATURE\" = no\n",
    )
    .unwrap();
    fs::set_permissions(&bash, fs::Permissions::from_mode(0o755)).unwrap();
}

#[cfg(unix)]
#[test]
fn attach_binaries_checks_both_standalone_slaves_before_upload() {
    use std::{fs, path::Path, process::Command};

    let fixture = tempfile::tempdir().unwrap();
    let tools = fixture.path();
    let dist = tools.join("dist");
    fs::create_dir(&dist).unwrap();
    let upload = tools.join("upload.log");
    write_release_tools(tools);
    let paths = std::iter::once(tools.to_owned())
        .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap()))
        .collect::<Vec<_>>();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let command = |mode: &str, fail: bool, bad_signature: bool| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_foundation-ci"));
        command
            .current_dir(&root)
            .env("PATH", std::env::join_paths(&paths).unwrap())
            .env("RELEASE_TEST_UPLOAD", &upload)
            .env("RELEASE_TEST_PROMOTION", tools.join("promotion.log"))
            .env("RELEASE_TEST_DRAFT", tools.join("draft.json"))
            .env("RELEASE_TEST_SIGNED", tools.join("signed.json"))
            .env("RELEASE_TEST_PUBLIC", tools.join("public.json"))
            .env("RELEASE_TEST_STATE", tools.join("state.json"))
            .env("RELEASE_TEST_FAIL", if fail { "yes" } else { "no" })
            .env(
                "RELEASE_TEST_BAD_SIGNATURE",
                if bad_signature { "yes" } else { "no" },
            )
            .args([
                "attach-binaries",
                "--tag",
                "agent_sandbox-v9.9.9",
                "--repo",
                "fixture/releases",
                "--dir",
            ])
            .arg(&dist);
        if !mode.is_empty() {
            command.arg(mode);
        }
        if mode == "--publish-sandbox" {
            command
                .arg("--manifest")
                .arg(tools.join("operator-release.json"));
        }
        command.output().unwrap()
    };
    let run = |stage: bool, fail| command(if stage { "--stage-sandbox" } else { "" }, fail, false);
    let write_asset = |name: &str| {
        let hash = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
        fs::write(dist.join(name), "hello").unwrap();
        fs::write(
            dist.join(format!("{name}.sha256")),
            format!("{hash}  {name}\n"),
        )
        .unwrap();
    };
    let amd = "ewe_sandbox_slave-agent_sandbox-v9.9.9-x86_64-unknown-linux-musl";
    let arm = "ewe_sandbox_slave-agent_sandbox-v9.9.9-aarch64-unknown-linux-musl";
    write_asset("operator.tar.gz");
    write_asset(amd);
    let missing = run(false, false);
    assert!(!missing.status.success());
    assert!(!upload.exists());

    write_asset(arm);
    fs::write(dist.join(arm), "wrong bytes").unwrap();
    let corrupt = run(false, false);
    assert!(!corrupt.status.success());
    assert!(!upload.exists());

    write_asset(arm);
    let valid = run(false, false);
    assert!(valid.status.success(), "{valid:?}");
    let args = fs::read_to_string(&upload).unwrap();
    for name in [amd, arm, "operator.tar.gz"] {
        assert!(args.lines().any(|arg| Path::new(arg) == dist.join(name)));
        assert!(args
            .lines()
            .any(|arg| Path::new(arg) == dist.join(format!("{name}.sha256"))));
    }

    verify_sandbox_publication(tools, &dist, &upload, write_asset, run, command);
}

#[cfg(unix)]
fn verify_sandbox_publication(
    tools: &std::path::Path,
    dist: &std::path::Path,
    upload: &std::path::Path,
    write_asset: impl Fn(&str),
    run: impl Fn(bool, bool) -> std::process::Output,
    command: impl Fn(&str, bool, bool) -> std::process::Output,
) {
    use sha2::{Digest, Sha256};
    use std::fs;

    fs::remove_file(dist.join("operator.tar.gz")).unwrap();
    fs::remove_file(dist.join("operator.tar.gz.sha256")).unwrap();
    write_asset("install-release.sh");
    write_asset("release-key.pub");
    write_asset(foundation_sandbox_release::preset::AGENT_RPC_WORKER_ARCHIVE);
    write_asset("sandbox-named-host-slave-examples.tar.gz");
    for target in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        write_asset(&format!(
            "agent_sandbox-agent_sandbox-v9.9.9-{target}.tar.gz"
        ));
    }
    let tag = "agent_sandbox-v9.9.9";
    let digest = hex::encode(Sha256::digest(b"hello"));
    let mut guests = Vec::new();
    let mut kernels = Vec::new();
    for arch in ["x86_64", "aarch64"] {
        let file = format!("linux-build-{tag}-{arch}.tar.gz");
        write_asset(&file);
        guests.push(serde_json::json!({"arch": arch, "file": file, "sha256": digest}));
        write_asset(&format!("python-build-{tag}-{arch}.tar.gz"));
        for driver in ["firecracker", "libkrun"] {
            let file = format!("build-kernel-{tag}-{driver}-{arch}.tar.gz");
            write_asset(&file);
            kernels.push(serde_json::json!({
                "driver": driver, "arch": arch, "file": file, "sha256": digest
            }));
        }
    }
    let mut catalog = serde_json::json!({
        "version": 1, "release_tag": tag, "guests": guests, "kernels": kernels
    });
    let write_catalog = |catalog: &serde_json::Value| {
        let name = "sandbox-release-catalog.json";
        let payload = serde_json::to_vec(catalog).unwrap();
        let digest = hex::encode(Sha256::digest(&payload));
        fs::write(dist.join(name), payload).unwrap();
        fs::write(
            dist.join(format!("{name}.sha256")),
            format!("{digest}  {name}\n"),
        )
        .unwrap();
    };
    fs::remove_file(upload).unwrap();
    let absent = run(true, false);
    assert!(!absent.status.success());
    assert!(!upload.exists());

    catalog["guests"][0]["sha256"] = serde_json::json!("0".repeat(64));
    write_catalog(&catalog);
    let invalid = run(true, false);
    assert!(!invalid.status.success());
    assert!(!upload.exists());

    let generated = std::process::Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .args(["sandbox-release-catalog", "--tag", tag, "--dir"])
        .arg(dist)
        .output()
        .unwrap();
    assert!(generated.status.success(), "{generated:?}");
    let legacy = run(true, false);
    assert!(!legacy.status.success());
    assert!(
        String::from_utf8_lossy(&legacy.stderr).contains("version 6 preset catalog")
            || String::from_utf8_lossy(&legacy.stdout).contains("version 6 preset catalog"),
        "{legacy:?}"
    );

    let preset_manifest = tools.join("complete-presets.json");
    let records = preset_fixture_records(dist, tag);
    fs::write(&preset_manifest, serde_json::to_vec(&records).unwrap()).unwrap();
    let complete_catalog = std::process::Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .args(["sandbox-release-catalog", "--tag", tag, "--dir"])
        .arg(dist)
        .arg("--preset-manifest")
        .arg(preset_manifest)
        .output()
        .unwrap();
    assert!(complete_catalog.status.success(), "{complete_catalog:?}");
    verify_release_promotion(tools, dist, upload, &run, command, &digest);
    verify_preset_publication(tools, dist, upload, run);
}

#[cfg(unix)]
fn verify_release_promotion(
    tools: &std::path::Path,
    dist: &std::path::Path,
    upload: &std::path::Path,
    run: impl Fn(bool, bool) -> std::process::Output,
    command: impl Fn(&str, bool, bool) -> std::process::Output,
    digest: &str,
) {
    use sha2::{Digest, Sha256};
    use std::{fs, path::Path};

    let assets = fs::read_dir(dist)
        .unwrap()
        .map(|file| {
            let file = file.unwrap();
            let name = file.file_name().into_string().unwrap();
            let digest = hex::encode(Sha256::digest(fs::read(file.path()).unwrap()));
            format!(r#"{{"name":"{name}","digest":"sha256:{digest}","state":"uploaded"}}"#)
        })
        .collect::<Vec<_>>();
    let metadata = |draft: bool, assets: &[String]| {
        format!(
            r#"{{"isDraft":{draft},"isPrerelease":false,"assets":[{}]}}"#,
            assets.join(",")
        )
    };
    let state = tools.join("state.json");
    let partial = metadata(true, &assets[..1]);
    let draft = metadata(true, &assets);
    fs::write(&state, &partial).unwrap();
    fs::write(tools.join("draft.json"), &draft).unwrap();
    let changed = partial.replace("sha256:", "sha256:changed");
    fs::write(&state, &changed).unwrap();
    assert!(!run(true, false).status.success());
    assert!(!upload.exists());
    assert_eq!(fs::read_to_string(&state).unwrap(), changed);
    fs::write(&state, &partial).unwrap();

    let interrupted = run(true, true);
    assert!(!interrupted.status.success());
    assert_eq!(fs::read_to_string(&state).unwrap(), partial);

    let resumed = run(true, false);
    assert!(resumed.status.success(), "{resumed:?}");
    assert_eq!(fs::read_to_string(&state).unwrap(), draft);
    let args = fs::read_to_string(upload).unwrap();
    let already_uploaded = assets[0].split('"').nth(3).unwrap();
    assert!(!args
        .lines()
        .any(|arg| Path::new(arg) == dist.join(already_uploaded)));

    let promotion = tools.join("promotion.log");
    assert!(!promotion.exists());
    let mut signed_assets = assets;
    for name in ["operator-release.json", "operator-release.json.sig"] {
        fs::write(tools.join(name), "hello").unwrap();
        signed_assets.push(format!(
            r#"{{"name":"{name}","digest":"sha256:{digest}","state":"uploaded"}}"#
        ));
    }
    fs::write(tools.join("signed.json"), metadata(true, &signed_assets)).unwrap();
    let complete = metadata(false, &signed_assets);
    fs::write(tools.join("public.json"), &complete).unwrap();

    fs::remove_file(upload).unwrap();
    let invalid_signature = command("--publish-sandbox", false, true);
    assert!(!invalid_signature.status.success());
    assert!(!upload.exists());
    assert!(!promotion.exists());
    assert_eq!(fs::read_to_string(&state).unwrap(), draft);

    let failed_upload = command("--publish-sandbox", true, false);
    assert!(!failed_upload.status.success());
    assert!(!promotion.exists());
    assert_eq!(fs::read_to_string(&state).unwrap(), draft);

    let published = command("--publish-sandbox", false, false);
    assert!(published.status.success(), "{published:?}");
    assert_eq!(fs::read_to_string(&state).unwrap(), complete);
    let promoted = fs::read_to_string(&promotion).unwrap();
    assert_eq!(promoted.matches("--draft=false").count(), 1);

    fs::remove_file(upload).unwrap();
    let idempotent = command("--publish-sandbox", true, false);
    assert!(idempotent.status.success(), "{idempotent:?}");
    assert!(!upload.exists());
    assert_eq!(fs::read_to_string(promotion).unwrap(), promoted);
}

#[cfg(unix)]
fn verify_preset_publication(
    tools: &std::path::Path,
    dist: &std::path::Path,
    upload: &std::path::Path,
    run: impl Fn(bool, bool) -> std::process::Output,
) {
    use foundation_sandbox_release::{Catalog, CATALOG_FILE};
    use sha2::{Digest, Sha256};
    use std::{fs, process::Command};

    let tag = "agent_sandbox-v9.9.9";
    let manifest = tools.join("presets.json");
    let records = preset_fixture_records(dist, tag);
    fs::write(&manifest, serde_json::to_vec(&records).unwrap()).unwrap();
    let generated = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .args(["sandbox-release-catalog", "--tag", tag, "--dir"])
        .arg(dist)
        .arg("--preset-manifest")
        .arg(&manifest)
        .output()
        .unwrap();
    assert!(generated.status.success(), "{generated:?}");

    let verify = || {
        Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
            .args(["attach-binaries", "--verify-sandbox", "--tag", tag, "--dir"])
            .arg(dist)
            .env_remove("GITHUB_REPOSITORY")
            .output()
            .unwrap()
    };
    let verified = verify();
    assert!(verified.status.success(), "{verified:?}");

    let worker = dist.join(foundation_sandbox_release::preset::AGENT_RPC_WORKER_ARCHIVE);
    let checksum = worker.with_extension("gz.sha256");
    let sidecar = fs::read(&checksum).unwrap();
    fs::remove_file(&checksum).unwrap();
    assert!(!run(true, false).status.success());
    assert!(!upload.exists());
    assert!(!verify().status.success());
    fs::write(&checksum, sidecar).unwrap();

    let catalog_path = dist.join(CATALOG_FILE);
    let original = fs::read(&catalog_path).unwrap();
    let mut changed: Catalog = serde_json::from_slice(&original).unwrap();
    let modules = changed
        .presets
        .values_mut()
        .flatten()
        .find_map(|entry| match &mut entry.artifacts {
            foundation_sandbox_release::preset::PresetArtifacts::CloudflareWorker {
                modules,
                ..
            } => Some(modules),
            _ => None,
        })
        .expect("the fixture must contain the Worker modules");
    modules.sha256 = "0".repeat(64);
    let replace_catalog = |bytes: &[u8]| {
        let digest = hex::encode(Sha256::digest(bytes));
        fs::write(&catalog_path, bytes).unwrap();
        fs::write(
            dist.join(format!("{CATALOG_FILE}.sha256")),
            format!("{digest}  {CATALOG_FILE}\n"),
        )
        .unwrap();
    };
    replace_catalog(&serde_json::to_vec(&changed).unwrap());
    assert!(!run(true, false).status.success());
    assert!(!upload.exists());
    replace_catalog(&original);

    let extra = write_preset_fixture(dist, "unlisted.tar.gz");
    assert!(!run(true, false).status.success());
    assert!(!upload.exists());
    fs::remove_file(dist.join(&extra.location)).unwrap();
    fs::remove_file(dist.join(format!("{}.sha256", extra.location))).unwrap();

    verify_release_asset_list(tools, dist, upload, run, &records);
}

#[cfg(unix)]
fn verify_release_asset_list(
    tools: &std::path::Path,
    dist: &std::path::Path,
    upload: &std::path::Path,
    run: impl Fn(bool, bool) -> std::process::Output,
    records: &[foundation_sandbox_release::preset::PresetEntry],
) {
    use sha2::{Digest, Sha256};
    use std::{fs, path::Path};

    let assets = fs::read_dir(dist)
        .unwrap()
        .map(|file| {
            let file = file.unwrap();
            let name = file.file_name().into_string().unwrap();
            let digest = hex::encode(Sha256::digest(fs::read(file.path()).unwrap()));
            serde_json::json!({"name": name, "digest": format!("sha256:{digest}"), "state": "uploaded"})
        })
        .collect::<Vec<_>>();
    for (name, draft, list) in [
        ("state.json", true, &[][..]),
        ("draft.json", true, assets.as_slice()),
        ("public.json", false, assets.as_slice()),
    ] {
        let response = serde_json::json!({"isDraft": draft, "isPrerelease": false, "assets": list});
        fs::write(tools.join(name), serde_json::to_vec(&response).unwrap()).unwrap();
    }
    let valid = run(true, false);
    assert!(valid.status.success(), "{valid:?}");
    let mut extra = assets.clone();
    extra.push(serde_json::json!({"name":"stale.tar.gz","digest":null,"state":"uploaded"}));
    let state = serde_json::json!({"isDraft":false,"isPrerelease":false,"assets":extra});
    fs::write(
        tools.join("state.json"),
        serde_json::to_vec(&state).unwrap(),
    )
    .unwrap();
    let rejected = run(true, false);
    assert!(!rejected.status.success(), "{rejected:?}");
    let args = fs::read_to_string(upload).unwrap();
    for archive in records
        .iter()
        .flat_map(|entry| entry.artifacts.release_archives())
    {
        for name in [
            archive.location.clone(),
            format!("{}.sha256", archive.location),
        ] {
            assert!(args.lines().any(|arg| Path::new(arg) == dist.join(&name)));
        }
    }
}

// WHY: Release installers need a catalog that names only verified assets.
// WHAT: A complete matrix generates a matching catalog and invalid inputs preserve it.
#[test]
fn sandbox_catalog_task_writes_verified_recipe_assets() {
    use sha2::{Digest, Sha256};
    use std::{fs, process::Command};

    let dir = tempfile::tempdir().unwrap();
    let tag = "agent_sandbox-v9.9.9";
    let files = [
        format!("linux-build-{tag}-x86_64.tar.gz"),
        format!("linux-build-{tag}-aarch64.tar.gz"),
        format!("python-build-{tag}-x86_64.tar.gz"),
        format!("python-build-{tag}-aarch64.tar.gz"),
        format!("build-kernel-{tag}-firecracker-x86_64.tar.gz"),
        format!("build-kernel-{tag}-firecracker-aarch64.tar.gz"),
        format!("build-kernel-{tag}-libkrun-x86_64.tar.gz"),
        format!("build-kernel-{tag}-libkrun-aarch64.tar.gz"),
    ];
    for name in &files {
        fs::write(dir.path().join(name), name.as_bytes()).unwrap();
        let digest = hex::encode(Sha256::digest(name.as_bytes()));
        fs::write(
            dir.path().join(format!("{name}.sha256")),
            format!("{digest}  {name}\n"),
        )
        .unwrap();
    }
    let run = |release_tag: &str| {
        Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
            .args(["sandbox-release-catalog", "--tag", release_tag, "--dir"])
            .arg(dir.path())
            .output()
            .unwrap()
    };
    let catalog = dir.path().join("sandbox-release-catalog.json");
    let sidecar = dir.path().join("sandbox-release-catalog.json.sha256");
    let result = run(tag);
    assert!(result.status.success(), "{result:?}");
    let body = fs::read(&catalog).unwrap();
    let expected_checksum = format!(
        "{}  sandbox-release-catalog.json\n",
        hex::encode(Sha256::digest(&body))
    );
    assert_eq!(fs::read_to_string(&sidecar).unwrap(), expected_checksum);
    let document: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(document["release_tag"], tag);
    assert_eq!(document["version"], 3);
    let recipe = include_str!("../../../ci/sandbox-release/guest/Sandboxfile");
    let base = recipe
        .lines()
        .next()
        .unwrap()
        .strip_prefix("FROM ")
        .unwrap();
    let guests = document["guests"].as_array().unwrap();
    assert_eq!(guests.len(), 4);
    for guest in &guests[..2] {
        assert_eq!(guest["name"], format!("ewe/{base}"));
    }
    for guest in &guests[2..] {
        assert_eq!(guest["name"], "ewe/python:3.12.16");
    }
    let recipes = [
        include_str!("../../../ci/sandbox-release/firecracker/Kernelfile"),
        include_str!("../../../ci/sandbox-release/libkrun/Kernelfile"),
    ];
    let kernels = document["kernels"].as_array().unwrap();
    assert_eq!(kernels.len(), 4);
    for (kernel, recipe) in kernels
        .iter()
        .zip([recipes[0], recipes[0], recipes[1], recipes[1]])
    {
        let version = recipe
            .lines()
            .next()
            .unwrap()
            .strip_prefix("FROM linux:")
            .unwrap();
        assert_eq!(kernel["name"], format!("ewe/linux-kernel:{version}"));
    }
    for (entry, name) in guests.iter().chain(kernels).zip(&files) {
        assert_eq!(entry["file"], *name);
        assert_eq!(
            entry["sha256"],
            hex::encode(Sha256::digest(name.as_bytes()))
        );
    }
    assert!(!run("agent_sandbox-v9.9.9-preview").status.success());
    let checksum_path = dir.path().join(format!("{}.sha256", files[0]));
    let checksum = fs::read(&checksum_path).unwrap();
    fs::remove_file(&checksum_path).unwrap();
    assert!(!run(tag).status.success());
    fs::write(checksum_path, checksum).unwrap();
    let archive = dir.path().join(&files[0]);
    fs::write(&archive, b"corrupt").unwrap();
    assert!(!run(tag).status.success());
    fs::remove_file(&archive).unwrap();
    assert!(!run(tag).status.success());
    assert_eq!(fs::read(&catalog).unwrap(), body);
    assert_eq!(fs::read_to_string(sidecar).unwrap(), expected_checksum);
}

fn write_catalog_fixture(
    dir: &std::path::Path,
    tag: &str,
) -> (
    Vec<foundation_sandbox_release::preset::PresetEntry>,
    std::path::PathBuf,
) {
    use std::fs;
    write_release_matrix(dir, tag);
    let manifest = dir.join("presets.json");
    let records = preset_fixture_records(dir, tag);
    fs::write(&manifest, serde_json::to_vec(&records).unwrap()).unwrap();
    (records, manifest)
}

fn run_catalog(
    dir: &std::path::Path,
    tag: &str,
    manifest: &std::path::Path,
) -> std::process::Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .args(["sandbox-release-catalog", "--tag", tag, "--dir"])
        .arg(dir)
        .arg("--preset-manifest")
        .arg(manifest)
        .output()
        .unwrap()
}

#[test]
fn sandbox_catalog_task_verifies_preset_archives_before_replacement() {
    use foundation_sandbox_release::preset::PresetArtifacts;
    use foundation_sandbox_release::CATALOG_FILE;
    use sha2::{Digest, Sha256};
    use std::fs;

    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    let tag = "agent_sandbox-v9.9.9";
    let (records, manifest) = write_catalog_fixture(dir, tag);
    let run = || run_catalog(dir, tag, &manifest);
    let first = run();
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let catalog = fs::read(dir.join(CATALOG_FILE)).unwrap();
    let decoded: foundation_sandbox_release::Catalog = serde_json::from_slice(&catalog).unwrap();
    let mut expected: std::collections::BTreeMap<_, Vec<_>> = std::collections::BTreeMap::new();
    for entry in &records {
        expected
            .entry(entry.artifacts.platform())
            .or_default()
            .push(entry.clone());
    }
    assert_eq!(decoded.presets, expected);

    // A matching checksum cannot make an invalid Worker upload publishable.
    let mut malformed = records.clone();
    let modules = malformed
        .iter_mut()
        .find_map(|record| match &mut record.artifacts {
            PresetArtifacts::CloudflareWorker { modules, .. } => Some(modules),
            _ => None,
        })
        .unwrap();
    let path = dir.join(&modules.location);
    let original = fs::read(&path).unwrap();
    let checksum = dir.join(format!("{}.sha256", modules.location));
    let original_checksum = fs::read(&checksum).unwrap();
    let invalid = b"not a Worker upload";
    modules.sha256 = hex::encode(Sha256::digest(invalid));
    fs::write(&path, invalid).unwrap();
    fs::write(
        &checksum,
        format!("{}  {}\n", modules.sha256, modules.location),
    )
    .unwrap();
    fs::write(&manifest, serde_json::to_vec(&malformed).unwrap()).unwrap();
    assert!(!run().status.success());
    assert_eq!(fs::read(dir.join(CATALOG_FILE)).unwrap(), catalog);
    fs::write(&path, original).unwrap();
    fs::write(&checksum, original_checksum).unwrap();

    let mut changed = records.clone();
    let disk = changed
        .iter_mut()
        .find_map(|record| match &mut record.artifacts {
            PresetArtifacts::Firecracker { disk, .. } => Some(disk),
            _ => None,
        })
        .expect("the fixture must contain a Firecracker guest disk");
    disk.sha256 = "0".repeat(64);
    fs::write(&manifest, serde_json::to_vec(&changed).unwrap()).unwrap();
    assert!(!run().status.success());
    assert_eq!(fs::read(dir.join(CATALOG_FILE)).unwrap(), catalog);
}

#[test]
fn sandbox_catalog_task_names_missing_preset_rows_and_worker() {
    use foundation_sandbox_release::preset::{PresetArtifacts, AGENT_RPC_WORKER_ARCHIVE};
    use foundation_sandbox_release::CATALOG_FILE;
    use std::fs;

    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    let tag = "agent_sandbox-v9.9.9";
    let (records, manifest) = write_catalog_fixture(dir, tag);
    let run = || run_catalog(dir, tag, &manifest);
    let first = run();
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let catalog = fs::read(dir.join(CATALOG_FILE)).unwrap();

    // A version 6 catalog needs the agent preset on every supported target.
    let mut incomplete = records.clone();
    incomplete
        .retain(|record| !matches!(record.artifacts, PresetArtifacts::CloudflareWorker { .. }));
    fs::write(&manifest, serde_json::to_vec(&incomplete).unwrap()).unwrap();
    let missing = run();
    assert!(!missing.status.success());
    let stderr = String::from_utf8_lossy(&missing.stderr);
    assert!(
        stderr.contains("CloudflareWorker") && stderr.contains("x86_64"),
        "the generator must name the missing preset target and architecture: {stderr}"
    );
    assert_eq!(fs::read(dir.join(CATALOG_FILE)).unwrap(), catalog);

    // A missing libkrun preset names the target and architecture.
    let mut no_libkrun = records.clone();
    no_libkrun.retain(|record| !matches!(record.artifacts, PresetArtifacts::Libkrun { .. }));
    fs::write(&manifest, serde_json::to_vec(&no_libkrun).unwrap()).unwrap();
    let missing_libkrun = run();
    assert!(!missing_libkrun.status.success());
    let stderr = String::from_utf8_lossy(&missing_libkrun.stderr);
    assert!(
        stderr.contains("Libkrun") && stderr.contains("x86_64"),
        "the generator must name the missing libkrun target and architecture: {stderr}"
    );
    assert_eq!(fs::read(dir.join(CATALOG_FILE)).unwrap(), catalog);

    // A missing Worker archive fails before the catalog is replaced.
    let worker = dir.join(AGENT_RPC_WORKER_ARCHIVE);
    let worker_archive = fs::read(&worker).unwrap();
    let worker_checksum = dir.join(format!("{AGENT_RPC_WORKER_ARCHIVE}.sha256"));
    let worker_sums = fs::read(&worker_checksum).unwrap();
    fs::remove_file(&worker).unwrap();
    fs::remove_file(&worker_checksum).unwrap();
    fs::write(&manifest, serde_json::to_vec(&records).unwrap()).unwrap();
    let missing_worker = run();
    assert!(!missing_worker.status.success());
    let stderr = String::from_utf8_lossy(&missing_worker.stderr);
    assert!(
        stderr.contains("Missing Worker archive") && stderr.contains(AGENT_RPC_WORKER_ARCHIVE),
        "the generator must name the missing Worker archive: {stderr}"
    );
    assert_eq!(fs::read(dir.join(CATALOG_FILE)).unwrap(), catalog);
    fs::write(&worker, worker_archive).unwrap();
    fs::write(&worker_checksum, worker_sums).unwrap();
}

// WHY: The release pipeline receives one Wrangler upload and must publish a
// stable, verified Worker archive.
// WHAT: The task packages the upload, rejects an absent or invalid upload, and
// writes the exact checksum sidecar.
#[test]
fn sandbox_worker_archive_packages_a_prepared_upload() {
    use foundation_sandbox_release::preset::AGENT_RPC_WORKER_ARCHIVE;
    use foundation_sandbox_release::worker_archive::UPLOAD_MEMBER;
    use sha2::{Digest, Sha256};
    use std::io::Read;
    use std::{fs, process::Command};

    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    let upload = root.path().join("worker.multipart");
    let run = |upload: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
            .args(["sandbox-worker-archive", "--dir"])
            .arg(dir)
            .arg("--upload")
            .arg(upload)
            .output()
            .unwrap()
    };

    let missing = run(&root.path().join("absent.multipart"));
    assert!(!missing.status.success());
    assert!(
        String::from_utf8_lossy(&missing.stderr).contains("Missing prepared Worker upload"),
        "{}",
        String::from_utf8_lossy(&missing.stderr)
    );

    fs::write(&upload, b"not a Worker upload").unwrap();
    let invalid = run(&upload);
    assert!(!invalid.status.success());
    assert!(
        String::from_utf8_lossy(&invalid.stderr).contains("Invalid Worker upload"),
        "{}",
        String::from_utf8_lossy(&invalid.stderr)
    );

    fs::write(&upload, worker_multipart_upload()).unwrap();
    let valid = run(&upload);
    assert!(
        valid.status.success(),
        "{}",
        String::from_utf8_lossy(&valid.stderr)
    );
    let archive = dir.join(AGENT_RPC_WORKER_ARCHIVE);
    let digest = hex::encode(Sha256::digest(fs::read(&archive).unwrap()));
    assert_eq!(
        fs::read_to_string(dir.join(format!("{AGENT_RPC_WORKER_ARCHIVE}.sha256"))).unwrap(),
        format!("{digest}  {AGENT_RPC_WORKER_ARCHIVE}\n")
    );

    let mut archive = tar::Archive::new(flate2::read::MultiGzDecoder::new(
        fs::File::open(&archive).unwrap(),
    ));
    let mut entries = archive.entries().unwrap();
    let mut member = entries.next().unwrap().unwrap();
    assert_eq!(member.path_bytes().as_ref(), UPLOAD_MEMBER.as_bytes());
    let mut bytes = Vec::new();
    member.read_to_end(&mut bytes).unwrap();
    assert_eq!(bytes, worker_multipart_upload());
    assert!(entries.next().is_none());
}

// WHY: The version 6 catalog needs every target and architecture, and the
// release producer must not write placeholder images.
// WHAT: The task builds the complete preset set from the producer disks and
// the release kernels, then fails with a clear message on each gap.
#[test]
fn sandbox_preset_manifest_completes_the_version_six_set() {
    let fixture = preset_manifest_fixture();
    let valid = fixture.run(&fixture.docker, &fixture.worker);
    assert!(
        valid.status.success(),
        "{}",
        String::from_utf8_lossy(&valid.stderr)
    );
    let entries: Vec<foundation_sandbox_release::preset::PresetEntry> =
        serde_json::from_slice(&std::fs::read(&fixture.out).unwrap()).unwrap();
    assert_eq!(entries.len(), 7);
    let catalog = run_catalog(fixture.dir(), PRESET_RELEASE_TAG, &fixture.out);
    assert!(
        catalog.status.success(),
        "{}",
        String::from_utf8_lossy(&catalog.stderr)
    );
    let decoded: foundation_sandbox_release::Catalog = serde_json::from_slice(
        &std::fs::read(fixture.dir().join("sandbox-release-catalog.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        decoded.version,
        foundation_sandbox_release::NAMESPACED_CATALOG_VERSION
    );
    assert!(decoded.missing_agent_preset().is_none());
}

#[test]
fn sandbox_preset_manifest_names_missing_rows_and_images() {
    use foundation_sandbox_release::preset::{PresetArtifacts, AGENT_RPC_WORKER_ARCHIVE};
    use std::fs;

    let fixture = preset_manifest_fixture();
    let no_libkrun: Vec<_> = fixture
        .native
        .iter()
        .filter(|record| !matches!(record.artifacts, PresetArtifacts::Libkrun { .. }))
        .cloned()
        .collect();
    fs::write(
        &fixture.native_manifest,
        serde_json::to_vec(&no_libkrun).unwrap(),
    )
    .unwrap();
    let missing_libkrun = fixture.run(&fixture.docker, &fixture.worker);
    assert!(!missing_libkrun.status.success());
    let stderr = String::from_utf8_lossy(&missing_libkrun.stderr);
    assert!(
        stderr.contains("Libkrun") && stderr.contains("x86_64"),
        "the producer must name the missing libkrun target and architecture: {stderr}"
    );

    fs::write(
        &fixture.native_manifest,
        serde_json::to_vec(&fixture.native).unwrap(),
    )
    .unwrap();
    fs::remove_file(fixture.dir().join(AGENT_RPC_WORKER_ARCHIVE)).unwrap();
    let missing_worker = fixture.run(&fixture.docker, &fixture.worker);
    assert!(!missing_worker.status.success());
    let stderr = String::from_utf8_lossy(&missing_worker.stderr);
    assert!(
        stderr.contains("Missing Worker archive") && stderr.contains(AGENT_RPC_WORKER_ARCHIVE),
        "the producer must name the missing Worker archive: {stderr}"
    );

    let placeholder = fixture.run("docker.io/ewe/agent-rpc", &fixture.worker);
    assert!(!placeholder.status.success());
    assert!(
        String::from_utf8_lossy(&placeholder.stderr).contains("digest-pinned"),
        "{}",
        String::from_utf8_lossy(&placeholder.stderr)
    );
}

const PRESET_RELEASE_TAG: &str = "agent_sandbox-v9.9.9";

struct PresetManifestFixture {
    root: tempfile::TempDir,
    native: Vec<foundation_sandbox_release::preset::PresetEntry>,
    native_manifest: std::path::PathBuf,
    out: std::path::PathBuf,
    docker: String,
    worker: String,
}

impl PresetManifestFixture {
    fn dir(&self) -> &std::path::Path {
        self.root.path()
    }

    fn run(&self, docker: &str, worker: &str) -> std::process::Output {
        std::process::Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
            .args([
                "sandbox-preset-manifest",
                "--tag",
                PRESET_RELEASE_TAG,
                "--dir",
            ])
            .arg(self.dir())
            .arg("--docker-image")
            .arg(docker)
            .arg("--worker-image")
            .arg(worker)
            .arg("--native-manifest")
            .arg(&self.native_manifest)
            .arg("--out")
            .arg(&self.out)
            .output()
            .unwrap()
    }
}

fn preset_manifest_fixture() -> PresetManifestFixture {
    use foundation_sandbox_release::preset::PresetArtifacts;
    use std::{fs, process::Command};

    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    write_release_matrix(dir, PRESET_RELEASE_TAG);
    let upload = dir.join("worker.multipart");
    fs::write(&upload, worker_multipart_upload()).unwrap();
    let packaged = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .args(["sandbox-worker-archive", "--dir"])
        .arg(dir)
        .arg("--upload")
        .arg(&upload)
        .output()
        .unwrap();
    assert!(
        packaged.status.success(),
        "{}",
        String::from_utf8_lossy(&packaged.stderr)
    );
    let records = preset_fixture_records(dir, PRESET_RELEASE_TAG);
    let native: Vec<_> = records
        .iter()
        .filter(|record| {
            matches!(
                record.artifacts,
                PresetArtifacts::Firecracker { .. } | PresetArtifacts::Libkrun { .. }
            )
        })
        .cloned()
        .collect();
    let native_manifest = dir.join("native.json");
    fs::write(&native_manifest, serde_json::to_vec(&native).unwrap()).unwrap();
    let out = dir.join("presets.json");
    PresetManifestFixture {
        root,
        native,
        native_manifest,
        out,
        docker: format!("docker.io/ewe/agent-rpc@sha256:{}", "a".repeat(64)),
        worker: format!("docker.io/ewe/agent-rpc-worker@sha256:{}", "b".repeat(64)),
    }
}

fn write_release_matrix(dir: &std::path::Path, tag: &str) {
    use foundation_sandbox_release::{
        kernel_archive, GUEST_ARCHITECTURES, KERNEL_DRIVERS, RELEASE_GUESTS,
    };
    for arch in GUEST_ARCHITECTURES {
        for guest in RELEASE_GUESTS {
            write_preset_fixture(dir, &guest.archive(tag, arch));
        }
        for driver in KERNEL_DRIVERS {
            write_preset_fixture(dir, &kernel_archive(tag, driver, arch));
        }
    }
}

fn worker_multipart_upload() -> &'static [u8] {
    concat!(
        "--worker\r\nContent-Disposition: form-data; name=\"metadata\"\r\n\r\n",
        "{\"main_module\":\"index.js\",\"compatibility_date\":\"2026-01-01\",\"bindings\":[]}\r\n",
        "--worker\r\nContent-Disposition: form-data; name=\"index.js\"; filename=\"index.js\"\r\n",
        "Content-Type: application/javascript+module\r\n\r\nexport default {};\r\n--worker--\r\n",
    )
    .as_bytes()
}

fn worker_preset_archive() -> Vec<u8> {
    use flate2::{write::GzEncoder, Compression};
    let upload = worker_multipart_upload();
    let mut archive = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::default()));
    let mut header = tar::Header::new_gnu();
    header.set_size(upload.len() as u64);
    header.set_mode(0o644);
    header.set_cksum();
    archive
        .append_data(
            &mut header,
            foundation_sandbox_release::worker_archive::UPLOAD_MEMBER,
            upload,
        )
        .unwrap();
    archive.into_inner().unwrap().finish().unwrap()
}

fn write_preset_fixture(
    dir: &std::path::Path,
    name: &str,
) -> foundation_sandbox_release::preset::PresetArtifact {
    use sha2::{Digest, Sha256};
    use std::fs;

    let bytes = if name == foundation_sandbox_release::preset::AGENT_RPC_WORKER_ARCHIVE {
        worker_preset_archive()
    } else {
        name.as_bytes().to_vec()
    };
    fs::write(dir.join(name), &bytes).unwrap();
    let sha256 = hex::encode(Sha256::digest(&bytes));
    fs::write(
        dir.join(format!("{name}.sha256")),
        format!("{sha256}  {name}\n"),
    )
    .unwrap();
    foundation_sandbox_release::preset::PresetArtifact {
        location: name.to_owned(),
        sha256,
    }
}

fn preset_fixture_records(
    dir: &std::path::Path,
    tag: &str,
) -> Vec<foundation_sandbox_release::preset::PresetEntry> {
    use foundation_sandbox_release::preset::{
        PresetArtifact, PresetArtifacts, PresetEntry, AGENT_RPC_BASE,
    };
    use foundation_sandbox_release::{kernel_archive, KernelDriver, GUEST_ARCHITECTURES};

    GUEST_ARCHITECTURES
        .into_iter()
        .flat_map(|arch| {
            let kernel_file = kernel_archive(tag, KernelDriver::Firecracker, arch);
            let image = PresetArtifact {
                location: format!("docker.io/ewe/agent-rpc@sha256:{}", "a".repeat(64)),
                sha256: "a".repeat(64),
            };
            let mut artifacts = vec![
                PresetArtifacts::Docker {
                    image: image.clone(),
                },
                PresetArtifacts::Firecracker {
                    disk: write_preset_fixture(dir, &format!("disk-{}.tar.gz", arch.as_str())),
                    kernel: write_preset_fixture(dir, &kernel_file),
                    driver: KernelDriver::Firecracker,
                },
                PresetArtifacts::Libkrun {
                    disk: write_preset_fixture(
                        dir,
                        &format!("libkrun-disk-{}.tar.gz", arch.as_str()),
                    ),
                    kernel: write_preset_fixture(
                        dir,
                        &kernel_archive(tag, KernelDriver::Libkrun, arch),
                    ),
                },
            ];
            if arch == foundation_sandbox_release::GuestArch::X86_64 {
                artifacts.push(PresetArtifacts::CloudflareWorker {
                    modules: write_preset_fixture(
                        dir,
                        foundation_sandbox_release::preset::AGENT_RPC_WORKER_ARCHIVE,
                    ),
                    image,
                });
            }
            artifacts.into_iter().map(move |artifacts| PresetEntry {
                program: None,
                base: AGENT_RPC_BASE.into(),
                arch,
                artifacts,
            })
        })
        .collect()
}
