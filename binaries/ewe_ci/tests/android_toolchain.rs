//! Verify that `toolchain-android` honors `ANDROID_HOME` and `ANDROID_SDK_ROOT` before `/usr/local/lib/android`.
#![cfg(unix)]

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
};

fn install_fake_sdkmanager(bin_dir: &Path) {
    let script = bin_dir.join("sdkmanager");
    fs::write(
        &script,
        r#"#!/bin/sh
set -eu
sdk_root=""
case "${1:-}" in
  --sdk_root=*)
    sdk_root="${1#--sdk_root=}"
    shift
    ;;
esac
printf 'ARGS=--sdk_root=%s|%s|ENV_HOME=%s|ENV_ROOT=%s\n' \
  "$sdk_root" "$*" "${ANDROID_HOME:-}" "${ANDROID_SDK_ROOT:-}" >> "$SDK_LOG"
case "${1:-}" in
  --licenses)
    IFS= read -r answer
    [ "$answer" = "y" ]
    ;;
  --install)
    shift
    for pkg in "$@"; do
      dir="$sdk_root/$(printf '%s' "$pkg" | tr ';' '/')"
      mkdir -p "$dir"
      : > "$dir/source.properties"
    done
    ;;
  *)
    exit 2
    ;;
esac
"#,
    )
    .unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
}

fn run_toolchain_android(
    root: &Path,
    bin_dir: &Path,
    log: &Path,
    android_home: Option<&Path>,
    android_sdk_root: Option<&Path>,
    user_home: &Path,
) -> Output {
    let system_path = std::env::var_os("PATH").unwrap_or_default();
    let path = std::env::join_paths(
        std::iter::once(bin_dir.to_path_buf()).chain(std::env::split_paths(&system_path)),
    )
    .unwrap();

    let mut command = Command::new(env!("CARGO_BIN_EXE_foundation-ci"));
    command
        .current_dir(root)
        .env("PATH", path)
        .env("HOME", user_home)
        .env("SDK_LOG", log)
        .env("ANDROID_COMPILE_SDK", "36")
        .env("ANDROID_UI_COMPILE_SDK", "37.2")
        .env("ANDROID_BUILD_TOOLS", "36.0.0")
        .env("ANDROID_NDK", "27.0.12077973")
        .arg("toolchain-android");
    match android_home {
        Some(value) => {
            command.env("ANDROID_HOME", value);
        }
        None => {
            command.env_remove("ANDROID_HOME");
        }
    }
    match android_sdk_root {
        Some(value) => {
            command.env("ANDROID_SDK_ROOT", value);
        }
        None => {
            command.env_remove("ANDROID_SDK_ROOT");
        }
    }
    command.output().unwrap()
}

#[test]
fn toolchain_android_prefers_android_home_and_sdk_root_over_system_path() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let bin_dir = root.join("bin");
    fs::create_dir_all(&bin_dir).unwrap();
    install_fake_sdkmanager(&bin_dir);

    let user_home = root.join("home");
    fs::create_dir_all(&user_home).unwrap();

    let mise_sdk = root.join("mise-android-sdk");
    let other_sdk = root.join("other-android-sdk");
    let log = root.join("sdk.log");
    let first = run_toolchain_android(
        root,
        &bin_dir,
        &log,
        Some(&mise_sdk),
        Some(&other_sdk),
        &user_home,
    );
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let recorded = fs::read_to_string(&log).unwrap();
    let expected_prefix = format!(
        "ARGS=--sdk_root={}|--licenses|ENV_HOME={}|ENV_ROOT={}",
        mise_sdk.display(),
        mise_sdk.display(),
        mise_sdk.display()
    );
    assert!(recorded.contains(&expected_prefix), "log was:\n{recorded}");
    assert!(!recorded.contains("/usr/local/lib/android"));

    let second = run_toolchain_android(
        root,
        &bin_dir,
        &log,
        Some(&mise_sdk),
        Some(&other_sdk),
        &user_home,
    );
    assert!(
        second.status.success(),
        "{}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert!(String::from_utf8_lossy(&second.stdout).contains("All Android SDK packages are present."));

    fs::remove_file(&log).unwrap();
    let sdk_root_only = root.join("sdk-root-only");
    let empty_home = PathBuf::from("");
    let via_sdk_root = run_toolchain_android(
        root,
        &bin_dir,
        &log,
        Some(&empty_home),
        Some(&sdk_root_only),
        &user_home,
    );
    assert!(
        via_sdk_root.status.success(),
        "{}",
        String::from_utf8_lossy(&via_sdk_root.stderr)
    );
    let recorded_root = fs::read_to_string(&log).unwrap();
    assert!(
        recorded_root.contains(&format!("--sdk_root={}", sdk_root_only.display())),
        "log was:\n{recorded_root}"
    );
    assert!(!recorded_root.contains("/usr/local/lib/android"));

    let system_sdk = Path::new("/usr/local/lib/android/sdk");
    let system_writable = system_sdk.is_dir()
        && tempfile::Builder::new()
            .prefix(".ewe-ci-probe-")
            .tempfile_in(system_sdk)
            .is_ok();
    if !system_writable {
        fs::remove_file(&log).unwrap();
        let fallback = run_toolchain_android(root, &bin_dir, &log, None, None, &user_home);
        assert!(
            fallback.status.success(),
            "{}",
            String::from_utf8_lossy(&fallback.stderr)
        );
        let expected_fallback = user_home.join(".local/share/android-sdk");
        let recorded_fallback = fs::read_to_string(&log).unwrap();
        assert!(
            recorded_fallback.contains(&format!("--sdk_root={}", expected_fallback.display())),
            "log was:\n{recorded_fallback}"
        );
    }
}
