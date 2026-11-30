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

/// Find the workspace root Cargo.toml by walking up from `crate_path`.
/// Returns the workspace root if the crate is part of a workspace,
/// or None if it's a standalone crate.
fn find_workspace_root(crate_path: &Path) -> Option<PathBuf> {
    let mut current = crate_path.canonicalize().ok()?;
    loop {
        let cargo_toml = current.join("Cargo.toml");
        if cargo_toml.exists() {
            let content = std::fs::read_to_string(&cargo_toml).ok()?;
            if content.contains("[workspace]") {
                return Some(current.clone());
            }
        }
        if !current.pop() {
            break;
        }
    }
    None
}

/// Run `cargo build --target <triple>` and return the wasm output.
///
/// Expects the crate to have `crate-type = ["cdylib"]` in its `[lib]` section
/// to produce a `.wasm` binary. Detects workspace membership to locate the
/// correct target directory.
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

    // Determine target directory. An explicit `CARGO_TARGET_DIR` wins, so a
    // machine with one central build directory does not get a second target
    // under the worktree (the machine config cannot be seen from here). A
    // workspace member otherwise uses the workspace root's target.
    let target_dir = std::env::var_os("CARGO_TARGET_DIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| find_workspace_root(crate_path).map(|root| root.join("target")))
        .unwrap_or_else(|| crate_path.join("target"));

    let artifacts = run_cargo(
        crate_path,
        release,
        features,
        include_tests,
        target_triple,
        &target_dir,
        test_target,
    )?;

    // Collect every artifact cargo reported that answers the request. For a
    // test build, an artifact is a candidate when it carries `__wbgt_` exports.
    let deps_dir = target_dir.join(target_triple).join(profile).join("deps");
    let mut candidates: Vec<PathBuf> = if include_tests {
        artifacts
            .iter()
            .filter(|(_, is_test)| *is_test)
            .filter(|(path, _)| has_wasm_bindgen_tests(path))
            .map(|(path, _)| path.clone())
            .collect()
    } else {
        artifacts
            .iter()
            .filter(|(_, is_test)| !*is_test)
            .filter(|(path, _)| {
                path.file_stem()
                    .is_some_and(|stem| stem.to_string_lossy() == package_name.replace('-', "_"))
            })
            .map(|(path, _)| path.clone())
            .collect()
    };

    // Cargo does not always report a test artifact. Scan deps/ as well: cargo
    // names the file mod-<hash>.wasm, {pkg}-<hash>.wasm or
    // {test_target}-<hash>.wasm depending on how the target is defined.
    if include_tests && deps_dir.exists() {
        for entry in std::fs::read_dir(&deps_dir)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
        {
            let Ok(meta) = entry.metadata() else { continue };
            if !meta.is_file() {
                continue;
            }
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if !name.ends_with(".wasm") {
                continue;
            }
            // Skip the bare library wasm (no tests, no __wbgt_).
            if name == format!("{package_name}.wasm") {
                continue;
            }
            let path = entry.path();
            if has_wasm_bindgen_tests(&path) && !candidates.contains(&path) {
                candidates.push(path);
            }
        }
    }

    if let Some(target) = test_target {
        let prefix = format!("{}-", target.replace('-', "_"));
        candidates.retain(|path| {
            path.file_stem()
                .is_some_and(|stem| stem.to_string_lossy().starts_with(&prefix))
        });
        if candidates.is_empty() {
            return Err(WasmTestbedError::WasmBinaryNotFound(format!(
                "test target `{target}` produced no wasm with __wbgt_ exports"
            ))
            .trace());
        }
    }

    match candidates.len() {
        0 => {}
        1 => {
            let wasm_path = candidates.remove(0);
            info!("Built wasm: {}", wasm_path.display());
            return Ok(BuildOutput {
                wasm_path,
                package_name,
                profile: profile.to_string(),
            });
        }
        _ => {
            // Two test targets in one crate build two modules. The runner
            // cannot choose one without hiding the other (rule R10).
            candidates.sort();
            return Err(WasmTestbedError::AmbiguousTestArtifact {
                candidates,
                hint: "Keep one test target per crate (rule R10): put every case in one \
                       tests/*.rs file, or keep a single [[test]] target."
                    .to_string(),
            }
            .trace());
        }
    }

    // Try top-level path first, then deps/ fallback for library wasm
    let wasm_path = target_dir
        .join(target_triple)
        .join(profile)
        .join(format!("{package_name}.wasm"));

    if !wasm_path.exists() {
        let deps_wasm = deps_dir.join(format!("{package_name}.wasm"));
        if deps_wasm.exists() {
            info!("Built wasm (deps/): {}", deps_wasm.display());
            return Ok(BuildOutput {
                wasm_path: deps_wasm,
                package_name,
                profile: profile.to_string(),
            });
        }
        return Err(WasmTestbedError::WasmBinaryNotFound(wasm_path.display().to_string()).trace());
    }
    info!("Built wasm: {}", wasm_path.display());

    Ok(BuildOutput {
        wasm_path,
        package_name,
        profile: profile.to_string(),
    })
}

/// Run `cargo build` for one target and collect the `.wasm` artifacts.
fn run_cargo(
    crate_path: &Path,
    release: bool,
    features: Option<&str>,
    include_tests: bool,
    target_triple: &str,
    target_dir: &Path,
    test_target: Option<&str>,
) -> Result<Vec<(PathBuf, bool)>> {
    which::which("cargo").map_err(|_| WasmTestbedError::CargoNotFound.trace())?;

    info!("Running cargo build --target {target_triple}...");

    let mut cmd = Command::new("cargo");
    cmd.arg("build")
        .arg("--target")
        .arg(target_triple)
        .arg("--target-dir")
        .arg(target_dir);

    if include_tests {
        // One named target is an explicit selection; `--tests` would ask for
        // every test target instead.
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
    // artifact paths (and whether each came from a test target).
    let mut artifacts: Vec<(PathBuf, bool)> = Vec::new();
    if let Some(stdout) = child.stdout.take() {
        for line in BufReader::new(stdout).lines() {
            let line = line.map_err(|e| WasmTestbedError::CargoExecFailed(e).trace())?;
            artifacts.extend(wasm_artifacts(&line));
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
/// tagged with whether it came from a test target. Other messages yield nothing.
fn wasm_artifacts(line: &str) -> Vec<(PathBuf, bool)> {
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
        .map(|name| (PathBuf::from(name), is_test))
        .collect()
}

/// Whether a wasm binary carries `#[wasm_bindgen_test]` exports (`__wbgt_`).
fn has_wasm_bindgen_tests(path: &Path) -> bool {
    std::fs::read(path).is_ok_and(|content| content.windows(7).any(|w| w == b"__wbgt_"))
}
