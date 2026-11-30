//! Cargo build orchestrator — runs `cargo build --target wasm32-unknown-unknown`.
//!
//! WHY: We need to compile the user's crate to wasm32-unknown-unknown before testing.
//! WHAT: Invokes cargo as a subprocess, captures output, locates the resulting .wasm.
//! HOW: Uses `std::process::Command` with inherited stderr so the user sees
//!      build output in real time, and `--message-format=json-render-diagnostics`
//!      on stdout so the built `.wasm` artifacts are located from what cargo
//!      reports rather than guessed from the target-dir layout (which changes:
//!      cargo's newer build-dir layout puts test binaries under
//!      `build/<pkg>/<hash>/out/`, not `deps/`).

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use tracing::{debug, info};

use crate::wasm::error::{Result, ToTrace, WasmTestbedError};

/// Output of a successful wasm build.
pub struct BuildOutput {
    /// Absolute path to the built .wasm file.
    pub wasm_path: PathBuf,
    /// Cargo package name.
    pub package_name: String,
    /// Build profile: "debug" or "release".
    pub profile: String,
}

/// Read the package name from a Cargo.toml file.
fn read_package_name(cargo_toml: &Path) -> Result<String> {
    let content = std::fs::read_to_string(cargo_toml).map_err(|_e| {
        WasmTestbedError::MissingPackageName(cargo_toml.display().to_string()).trace()
    })?;

    let mut in_package = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == "[package]" {
            in_package = true;
            continue;
        }
        if trimmed.starts_with('[') && in_package {
            in_package = false;
            continue;
        }
        if in_package
            && trimmed.starts_with("name")
            && let Some(value) = trimmed.split('=').nth(1)
        {
            let value = value.trim().trim_matches('"').trim_matches('\'');
            return Ok(value.to_string());
        }
    }

    Err(WasmTestbedError::MissingPackageName(cargo_toml.display().to_string()).trace())
}

/// Run `cargo build --target <triple>` and return the wasm output.
///
/// Expects the crate to have `crate-type = ["cdylib"]` in its `[lib]` section
/// to produce a `.wasm` binary. Cargo reports the path to that artifact.
///
/// # Errors
///
/// Returns an error if:
/// - cargo is not on PATH
/// - the build fails
/// - the wasm binary is not found after a successful build
/// - the crate has no [package].name
pub fn run(crate_path: &Path, release: bool, features: Option<&str>) -> Result<BuildOutput> {
    run_for_target(crate_path, release, features, "wasm32-unknown-unknown")
}

/// Build for a specific wasm target triple.
///
/// # Errors
/// Returns an error when cargo fails, the package name can't be read, or the
/// built wasm artifact can't be located.
pub fn run_for_target(
    crate_path: &Path,
    release: bool,
    features: Option<&str>,
    target_triple: &str,
) -> Result<BuildOutput> {
    run_impl(crate_path, release, features, false, target_triple, None)
}

/// Run `cargo build --target wasm32-unknown-unknown --tests` and return the wasm output.
///
/// Includes dev-dependencies so that `#[wasm_bindgen_test]` macros are expanded
/// and `__wbgt_` test exports are present in the wasm binary.
///
/// # Errors
/// Returns an error when cargo fails, the package name can't be read, or the
/// built wasm artifact can't be located.
pub fn run_with_tests(
    crate_path: &Path,
    release: bool,
    features: Option<&str>,
    test_target: Option<&str>,
) -> Result<BuildOutput> {
    run_impl(
        crate_path,
        release,
        features,
        true,
        "wasm32-unknown-unknown",
        test_target,
    )
}

fn run_impl(
    crate_path: &Path,
    release: bool,
    features: Option<&str>,
    include_tests: bool,
    target_triple: &str,
    test_target: Option<&str>,
) -> Result<BuildOutput> {
    let cargo_toml = crate_path.join("Cargo.toml");
    let package_name = read_package_name(&cargo_toml)?;

    let profile = if release { "release" } else { "debug" };

    let manifest = cargo_toml
        .canonicalize()
        .map_err(|error| WasmTestbedError::CargoExecFailed(error).trace())?;
    let mut candidates = run_cargo(
        crate_path,
        release,
        features,
        include_tests,
        target_triple,
        &manifest,
        test_target,
    )?;
    if include_tests {
        candidates.retain(|path| has_wasm_bindgen_tests(path));
    }
    candidates.sort();
    candidates.dedup();

    match candidates.len() {
        0 => Err(WasmTestbedError::WasmBinaryNotFound(
            test_target.map_or(package_name, |target| {
                format!("test target `{target}` produced no wasm with __wbgt_ exports")
            }),
        )
        .trace()),
        1 => {
            let wasm_path = candidates.remove(0);
            info!("Built wasm: {}", wasm_path.display());
            Ok(BuildOutput {
                wasm_path,
                package_name,
                profile: profile.to_string(),
            })
        }
        _ => Err(WasmTestbedError::AmbiguousTestArtifact {
            candidates,
            hint: "Use --test to select one test target.".to_string(),
        }
        .trace()),
    }
}

/// Run `cargo build` for one target and collect the `.wasm` artifacts.
fn run_cargo(
    crate_path: &Path,
    release: bool,
    features: Option<&str>,
    include_tests: bool,
    target_triple: &str,
    manifest: &Path,
    test_target: Option<&str>,
) -> Result<Vec<PathBuf>> {
    which::which("cargo").map_err(|_| WasmTestbedError::CargoNotFound.trace())?;

    info!("Running cargo build --target {target_triple}...");

    let mut cmd = Command::new("cargo");
    cmd.arg("build").arg("--target").arg(target_triple);

    if include_tests {
        if let Some(target) = test_target {
            cmd.arg("--test").arg(target);
        } else {
            cmd.arg("--tests");
        }
    }

    // wasm32 targets can't use native default features (ssl, multi, wire-native, etc.).
    // The caller passes the features they need (e.g. --features wasm-fetch).
    if target_triple.starts_with("wasm32") {
        cmd.arg("--no-default-features");
    }

    // Cranelift doesn't support wasm32. Drop any `dev` backend override the
    // caller's environment carries (mise's env puts `dev` on Cranelift), so the
    // nested build uses the default, LLVM. Removing it (rather than setting
    // `llvm`) needs no nightly `codegen-backend` opt-in, so it also works on
    // stable and outside mise.
    cmd.env_remove("CARGO_PROFILE_DEV_CODEGEN_BACKEND")
        .arg("--manifest-path")
        .arg(manifest)
        .current_dir(crate_path);

    if release {
        cmd.arg("--release");
    }

    if let Some(features) = features {
        cmd.arg("--features").arg(features);
    }

    cmd.arg("--message-format=json-render-diagnostics")
        .stdout(Stdio::piped());

    debug!("Executing: {:?}", cmd);

    let mut child = cmd.spawn().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            WasmTestbedError::CargoNotFound.trace()
        } else {
            WasmTestbedError::CargoExecFailed(e).trace()
        }
    })?;

    // Stream cargo's JSON messages line by line, keeping only the `.wasm`
    // artifact paths for the selected package and output mode.
    let mut artifacts = Vec::new();
    if let Some(stdout) = child.stdout.take() {
        for line in BufReader::new(stdout).lines() {
            let line = line.map_err(|e| WasmTestbedError::CargoExecFailed(e).trace())?;
            artifacts.extend(wasm_artifacts(&line, manifest, include_tests));
        }
    }

    let status = child
        .wait()
        .map_err(|e| WasmTestbedError::CargoExecFailed(e).trace())?;

    if !status.success() {
        return Err(WasmTestbedError::CargoBuildFailed(status.code()).trace());
    }

    Ok(artifacts)
}

/// The `.wasm` files a cargo `compiler-artifact` JSON message reports, each
/// for the requested manifest and test mode. Other messages yield nothing.
fn wasm_artifacts(line: &str, manifest: &Path, include_tests: bool) -> Vec<PathBuf> {
    let Ok(message) = serde_json::from_str::<serde_json::Value>(line) else {
        return Vec::new();
    };
    if message.get("reason").and_then(serde_json::Value::as_str) != Some("compiler-artifact") {
        return Vec::new();
    }
    let is_test = message
        .get("profile")
        .and_then(|p| p.get("test"))
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    if is_test != include_tests
        || !message
            .get("manifest_path")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|path| {
                let path = Path::new(path);
                path == manifest
                    || path
                        .canonicalize()
                        .is_ok_and(|canonical| canonical == manifest)
            })
    {
        return Vec::new();
    }
    message
        .get("filenames")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_str)
        .filter(|name| {
            Path::new(name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("wasm"))
        })
        .map(PathBuf::from)
        .collect()
}

/// Whether a wasm binary carries `#[wasm_bindgen_test]` exports (`__wbgt_`).
fn has_wasm_bindgen_tests(path: &Path) -> bool {
    std::fs::read(path).is_ok_and(|content| content.windows(7).any(|w| w == b"__wbgt_"))
}
