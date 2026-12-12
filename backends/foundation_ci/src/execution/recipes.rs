//! Construct native tool arguments from package settings.
use super::{CommandStep, Settings};
use crate::{config::DesktopTest, CiEnvironment, GateRecipe, GroupRecipe, Package};
use foundation_tasks::TaskError;
use std::path::Path;

fn flags(spec: &str) -> Result<Vec<String>, TaskError> {
    let spec = spec.trim();
    if spec.is_empty() {
        return Ok(Vec::new());
    }
    if spec.starts_with('-') {
        return shlex::split(spec)
            .ok_or_else(|| TaskError::operation(format!("invalid feature flags: {spec}")));
    }
    Ok(vec![
        "--features".into(),
        spec.split_whitespace().collect::<Vec<_>>().join(","),
    ])
}
fn cargo(args: &[&str]) -> CommandStep {
    CommandStep::new("cargo", args.iter().copied())
}

/// Drop the caller's dev codegen-backend override for a wasm build.
///
/// WHY: the mise environment sets `CARGO_PROFILE_DEV_CODEGEN_BACKEND=cranelift`
/// for fast native builds. Cranelift cannot emit wasm32, so a wasm build that
/// inherits it fails with "Support for this target has not been implemented
/// yet" (issue #1462). Removing the override uses the default, LLVM, and needs
/// no nightly `codegen-backend` opt-in, so it also works on a runner that does
/// not set `CARGO_UNSTABLE_CODEGEN_BACKEND`. Setting `llvm` failed there with
/// "config profile `dev` is not valid ... feature `codegen-backend` is
/// required" (issue #1466). `foundation_testbed` removes the same variable for
/// the same reason.
fn wasm_default_codegen(mut step: CommandStep) -> CommandStep {
    step.cmd = step.cmd.env_remove("CARGO_PROFILE_DEV_CODEGEN_BACKEND");
    step
}

pub(super) fn prepare_browser(profile: &str, manifest: &Path) -> CommandStep {
    let mut step = cargo(&[
        "run",
        "--locked",
        "--profile",
        profile,
        "-p",
        "ewe_ui",
        "--",
        "browser-prepare",
        "--manifest-path",
    ]);
    step.cmd = step.cmd.arg(manifest);
    if matches!(profile, "release" | "agent") {
        step.cmd = step.cmd.arg("--release");
    }
    step
}
fn test(name: &str, profile: &str, run: &str, args: &[String]) -> Result<CommandStep, TaskError> {
    let mut cmd = cargo(&["test", "--profile", profile, "-p", name, "--no-fail-fast"]);
    cmd.cmd = cmd
        .cmd
        .args(flags(run)?)
        .args(["--", "--nocapture"])
        .args(args.iter().cloned());
    Ok(cmd)
}

fn desktop_test(name: &str, profile: &str, suite: &DesktopTest) -> CommandStep {
    let mut command = cargo(&[
        "test",
        "--locked",
        "--profile",
        profile,
        "-p",
        name,
        "--test",
        &suite.target,
    ]);
    if !suite.features.is_empty() {
        command.cmd = command.cmd.arg("--features").arg(suite.features.join(","));
    }
    command.cmd = command.cmd.args(["--", "--nocapture", "--test-threads=1"]);
    command
}
fn wasm_runner(
    profile: &str,
    features: &str,
    flags: &[&str],
    default_features: bool,
) -> CommandStep {
    let mut c = cargo(&["run", "-p", "foundation_testbed"]);
    if !default_features {
        c.cmd = c.cmd.arg("--no-default-features");
    }
    c.cmd = c
        .cmd
        .args([
            "--features",
            features,
            "--profile",
            profile,
            "--bin",
            "wasm-testbed",
            "--",
        ])
        .args(flags.iter().copied());
    c
}
fn browser_cases(profile: &str, directory: &str) -> Vec<CommandStep> {
    vec![
        wasm_runner(
            profile,
            "wasm",
            &[
                "browser",
                "backends/foundation_testbed/integration/module",
                "--filter",
                "passes",
                "--headless",
            ],
            false,
        ),
        wasm_runner(
            profile,
            "wasm",
            &["browser", directory, "--headless"],
            false,
        ),
    ]
}
fn wasm_build(directory: &str) -> Vec<CommandStep> {
    let mut out = Vec::new();
    for (pkg, feature, tests) in [
        ("foundation_core", "std,js-wasmbindgen", true),
        ("foundation_netio", "wasm-fetch", true),
        ("foundation_wireguard", "wasm-bindgen-test", true),
        ("foundation_http", "wasm-bindgen-http", false),
        ("foundation_connectrpc", "rpc", false),
    ] {
        let mut c = cargo(&["check"]);
        if tests {
            c.cmd = c.cmd.arg("--tests");
        }
        c.cmd = c.cmd.args([
            "--target",
            "wasm32-unknown-unknown",
            "-p",
            pkg,
            "--no-default-features",
            "--features",
            feature,
        ]);
        out.push(c);
    }
    let manifest = format!("{directory}/Cargo.toml");
    for manifest in [
        manifest.as_str(),
        "backends/foundation_db/integration/wasm_cf/Cargo.toml",
        "backends/foundation_testbed/integration/bindgen_failing_case/Cargo.toml",
    ] {
        out.push(cargo(&[
            "check",
            "--tests",
            "--target",
            "wasm32-unknown-unknown",
            "--manifest-path",
            manifest,
        ]));
        out.push(cargo(&["fmt", "--manifest-path", manifest, "--check"]));
    }
    out
}
/// The macOS `wasm-tests` runs: the owned browser cases plus the
/// wasm-bindgen browser SSE case (issue #1349).
fn wasm_suite_macos(profile: &str, directory: &str) -> Vec<CommandStep> {
    let mut out = browser_cases(profile, directory);
    // The hosted macOS runner runs the same two netio targets as Linux
    // (issues #1346 and #1349). It needs the pinned wasm-bindgen CLI, which
    // the workflow installs.
    out.push(wasm_runner(
        profile,
        "wasm",
        &[
            "test",
            "bindgen-web",
            "./backends/foundation_netio",
            "--features",
            "wasm-fetch",
            "--test",
            "wasm_browser",
            "--headless",
        ],
        true,
    ));
    out.push(wasm_runner(
        profile,
        "wasm",
        &[
            "test",
            "bindgen-deno",
            "./backends/foundation_netio",
            "--features",
            "wasm-fetch",
            "--test",
            "wasm_deno",
        ],
        true,
    ));
    out
}

#[allow(
    clippy::too_many_lines,
    reason = "one linear list of the wasm suite steps for every operating system"
)]
fn wasm_suite(
    profile: &str,
    step: &str,
    os: &str,
    host: &CiEnvironment,
    directory: &str,
) -> Vec<CommandStep> {
    if matches!(os, "macos" | "windows") {
        return if os == "macos" && step == "test" {
            wasm_suite_macos(profile, directory)
        } else {
            Vec::new()
        };
    }
    let mut out = Vec::new();
    if step == "build" {
        return wasm_build(directory);
    } else if step == "test" {
        for (path, pass_only) in [
            ("backends/foundation_testbed/integration/module", true),
            (directory, false),
        ] {
            let mut c = wasm_runner(profile, "wasm-embedded-js", &["deno", path], false);
            if pass_only {
                c.cmd = c.cmd.args(["--filter", "passes"]);
            }
            out.push(c);
        }
        out.push(CommandStep::new(
            "mise",
            [
                "install",
                "aqua:denoland/deno",
                "github:wasm-bindgen/wasm-bindgen",
            ],
        ));
        for filter in ["wasm_js_yield_integration", "async_first_api"] {
            out.push(wasm_runner(
                profile,
                "wasm",
                &[
                    "test",
                    "bindgen-deno",
                    "./backends/foundation_core",
                    "--features",
                    "js-wasmbindgen,std",
                    "--filter",
                    filter,
                ],
                true,
            ));
        }
        out.push(wasm_runner(
            profile,
            "wasm",
            &[
                "test",
                "bindgen-wrangler",
                "backends/foundation_db/integration/wasm_cf",
            ],
            false,
        ));
        out.push(CommandStep::new(
            host.binary.as_os_str(),
            ["task", "run", "ci:prepare-chromium"],
        ));
        out.extend(browser_cases(profile, directory));
        out.push(wasm_runner(
            profile,
            "wasm",
            &[
                "test",
                "bindgen-web",
                "./backends/foundation_core",
                "--features",
                "js-wasmbindgen,std",
                "--headless",
            ],
            true,
        ));
        // The netio wasm suite splits by runner (issue #1346): the browser
        // target runs the SSE, provider, WebSocket and exchange cases in
        // headless Chromium; the Deno target runs the body-stream cases under
        // the testbed's Deno echo server. No case filter is needed.
        out.push(wasm_runner(
            profile,
            "wasm",
            &[
                "test",
                "bindgen-web",
                "./backends/foundation_netio",
                "--features",
                "wasm-fetch",
                "--test",
                "wasm_browser",
                "--headless",
            ],
            true,
        ));
        out.push(wasm_runner(
            profile,
            "wasm",
            &[
                "test",
                "bindgen-deno",
                "./backends/foundation_netio",
                "--features",
                "wasm-fetch",
                "--test",
                "wasm_deno",
            ],
            true,
        ));
        out.extend(wasm_expected_failures(profile));
    }
    out
}

fn wasm_expected_failures(profile: &str) -> Vec<CommandStep> {
    let mut out = Vec::new();
    for name in ["bindgen-deno", "bindgen-web"] {
        let mut c = wasm_runner(
            profile,
            "wasm",
            &[
                "test",
                name,
                "backends/foundation_testbed/integration/bindgen_failing_case",
                "--filter",
                "b_fails",
            ],
            true,
        );
        if name == "bindgen-web" {
            c.cmd = c.cmd.arg("--headless");
        }
        c.expected_failure = Some(String::new());
        out.push(c);
    }
    out
}

fn example_commands(
    root: &Path,
    pkg: &Package,
    s: &Settings,
    profile: &str,
    step: &str,
) -> Result<Vec<CommandStep>, TaskError> {
    let mut out = Vec::new();
    if step == "build" {
        let mut manifests = Vec::new();
        for entry in root
            .join(&pkg.dir)
            .read_dir()
            .map_err(TaskError::operation)?
        {
            let entry = entry.map_err(TaskError::operation)?;
            let manifest = entry.path().join("Cargo.toml");
            if entry.file_name().to_string_lossy().starts_with("cf-") && manifest.is_file() {
                manifests.push(manifest);
            }
        }
        manifests.sort();
        for path in manifests {
            let manifest = path.to_string_lossy().to_string();
            let mut c = cargo(&[
                "build",
                "--target",
                "wasm32-unknown-unknown",
                "--manifest-path",
            ]);
            c.cmd = c.cmd.arg(&manifest);
            out.push(wasm_default_codegen(c));
            out.extend(
                powerset_commands(
                    &pkg.name,
                    s,
                    "dev",
                    "build",
                    Some(manifest.as_str()),
                    Some("wasm32-unknown-unknown"),
                )
                .into_iter()
                .map(wasm_default_codegen),
            );
        }
        for member in &pkg.build_members {
            out.push(cargo(&["build", "--profile", profile, "-p", member]));
            out.extend(powerset_commands(member, s, profile, "build", None, None));
        }
    }
    Ok(out)
}
/// The behaviour groups of the valtron layer suite.
///
/// Each entry is the group name and its libtest filters. The reader group has
/// two filters because its fork-boundary test has no common prefix with the
/// other reader tests.
const VALTRON_GROUPS: [(&str, &[&str]); 4] = [
    (
        "reader",
        &[
            "durable::valtron_reader::given_",
            "durable::valtron_reader::valtron_reader_spans_fork_boundary",
        ],
    ),
    ("writer", &["durable::valtron_producer"]),
    ("wait", &["durable::valtron_reader::now_live_waits"]),
    (
        "wake",
        &["durable::valtron_reader::wake_callback_fires_on_append"],
    ),
];

/// One valtron test filter. `multi` enables the wake test, which is gated on
/// that feature; the thread-pool executor runs every group.
fn valtron_test(profile: &str, filter: &str) -> CommandStep {
    cargo(&[
        "test",
        "--profile",
        profile,
        "-p",
        "foundation_core",
        "--features",
        "multi",
        "--test",
        "mod",
        "--",
        "--nocapture",
        filter,
    ])
}

fn valtron_commands(profile: &str, group: Option<&str>) -> Result<Vec<CommandStep>, TaskError> {
    if let Some(name) = group {
        if !VALTRON_GROUPS.iter().any(|(known, _)| *known == name) {
            return Err(TaskError::operation(format!(
                "unknown durable-valtron group: {name}"
            )));
        }
    }
    let mut out = Vec::new();
    for (name, filters) in VALTRON_GROUPS {
        if group.is_some_and(|wanted| wanted != name) {
            continue;
        }
        for filter in filters {
            out.push(valtron_test(profile, filter));
        }
    }
    Ok(out)
}

fn gate_commands(
    recipe: GateRecipe,
    profile: &str,
    step: &str,
    group: Option<&str>,
) -> Result<Vec<CommandStep>, TaskError> {
    if step != "test" {
        return Ok(Vec::new());
    }
    match recipe {
        GateRecipe::DurableConformance => Ok(vec![
            // The reference server and client suites, and the counts the gate
            // requires.
            CommandStep::new("bash", ["ci/durable_conformance.sh"]),
            // The cross-implementation directions: our client against our
            // server, and the reference Rust client against our server.
            cargo(&[
                "test",
                "--profile",
                profile,
                "-p",
                "foundation_http",
                "--features",
                "multi",
                "--test",
                "durable_cross_client",
                "--test",
                "durable_reference_cross_run",
            ]),
        ]),
        GateRecipe::DurableValtron => valtron_commands(profile, group),
    }
}

/// The checks of the sandbox Worker, a self-contained wasm32 workspace.
///
/// `cargo check`, `cargo clippy` and `cargo fmt` run with the nested
/// workspace's own `Cargo.toml`, because the root workspace excludes it.
fn sandbox_worker_commands(
    root: &Path,
    pkg: &Package,
    s: &Settings,
    profile: &str,
    step: &str,
) -> Vec<CommandStep> {
    let manifest = root.join(&pkg.dir).join("Cargo.toml");
    let manifest = manifest.to_string_lossy().to_string();
    let mut out = Vec::new();
    match step {
        "fmt" => out.push(cargo(&["fmt", "--manifest-path", &manifest, "--check"])),
        "build" => {
            out.push(wasm_default_codegen(cargo(&[
                "check",
                "--target",
                "wasm32-unknown-unknown",
                "--manifest-path",
                &manifest,
            ])));
            out.extend(
                powerset_commands(
                    &pkg.name,
                    s,
                    profile,
                    "build",
                    Some(manifest.as_str()),
                    Some("wasm32-unknown-unknown"),
                )
                .into_iter()
                .map(wasm_default_codegen),
            );
        }
        "clippy" => {
            out.push(wasm_default_codegen(cargo(&[
                "clippy",
                "--target",
                "wasm32-unknown-unknown",
                "--all-targets",
                "--no-deps",
                "--manifest-path",
                &manifest,
                "--",
                "-D",
                "warnings",
            ])));
            out.extend(
                powerset_commands(
                    &pkg.name,
                    s,
                    profile,
                    "clippy",
                    Some(manifest.as_str()),
                    Some("wasm32-unknown-unknown"),
                )
                .into_iter()
                .map(wasm_default_codegen),
            );
        }
        _ => {}
    }
    out
}

/// The standard package steps inside a self-contained workspace.
///
/// The group directory has its own `[workspace]` and `Cargo.lock`, so every
/// cargo command runs there through `--manifest-path`. That keeps the nested
/// build out of the root workspace's feature unification (a package that needs
/// `foundation_core` without `multi` must not inherit the root's `multi`).
fn cargo_directory_commands(
    root: &Path,
    pkg: &Package,
    s: &Settings,
    profile: &str,
    os: &str,
    step: &str,
) -> Result<Vec<CommandStep>, TaskError> {
    let manifest = root.join(&pkg.dir).join("Cargo.toml");
    let manifest = manifest.to_string_lossy().to_string();
    let mut out = Vec::new();
    match step {
        "fmt" => out.push(cargo(&["fmt", "--manifest-path", &manifest, "--check"])),
        "build" => {
            let mut c = cargo(&[
                "build",
                "--all-targets",
                "--profile",
                profile,
                "--manifest-path",
                &manifest,
            ]);
            c.cmd = c.cmd.args(flags(&s.runs[0])?);
            out.push(c);
        }
        "clippy" => {
            let runs = if s.clippy_runs.is_empty() {
                &s.runs[..1]
            } else {
                &s.clippy_runs[..]
            };
            for run in runs {
                let mut c = cargo(&[
                    "clippy",
                    "--all-targets",
                    "--profile",
                    profile,
                    "--manifest-path",
                    &manifest,
                ]);
                c.cmd = c.cmd.args(flags(run)?);
                if s.clippy_deny_warnings {
                    c.cmd = c.cmd.args(["--no-deps", "--", "-D", "warnings"]);
                }
                out.push(c);
            }
            out.extend(powerset_commands(
                &pkg.name,
                s,
                profile,
                "clippy",
                Some(manifest.as_str()),
                None,
            ));
        }
        "test" => {
            let runs = s.platform_runs(os).unwrap_or(&s.runs);
            for run in runs {
                let mut c = cargo(&[
                    "test",
                    "--profile",
                    profile,
                    "--no-fail-fast",
                    "--manifest-path",
                    &manifest,
                ]);
                c.cmd = c
                    .cmd
                    .args(flags(run)?)
                    .args(["--", "--nocapture"])
                    .args(s.test_args.iter().cloned());
                out.push(c);
            }
            out.extend(powerset_commands(
                &pkg.name,
                s,
                profile,
                "test",
                Some(manifest.as_str()),
                None,
            ));
        }
        _ => {}
    }
    Ok(out)
}

/// The `cargo hack` check for a package that runs every feature combination.
fn powerset_commands(
    name: &str,
    s: &Settings,
    profile: &str,
    step: &str,
    manifest: Option<&str>,
    target: Option<&str>,
) -> Vec<CommandStep> {
    if !s.powerset || !s.powerset_steps.iter().any(|enabled| enabled == step) {
        return Vec::new();
    }
    let (subcommand, all_targets) = match step {
        "clippy" => ("clippy", true),
        "test" => ("test", false),
        "build" => ("check", false),
        _ => return Vec::new(),
    };
    let mut args = vec!["hack", subcommand, "--profile", profile];
    if manifest.is_none() {
        args.extend(["-p", name]);
    }
    args.push("--feature-powerset");
    // Bound the combination list before Cargo Hack builds it in memory
    // (issue #1561). The default is unbounded; a package with many features
    // sets `powerset-depth` in ci/packages.toml. The all-features run enables
    // more features than the bound, so it is excluded.
    let depth = s.powerset_depth.map(|depth| depth.to_string());
    if let Some(depth) = depth.as_deref() {
        args.extend(["--depth", depth, "--exclude-all-features"]);
    }
    if all_targets {
        args.push("--all-targets");
    }
    if step == "test" {
        args.push("--no-fail-fast");
    }
    if let Some(manifest) = manifest {
        args.extend(["--manifest-path", manifest]);
    }
    if let Some(target) = target {
        args.extend(["--target", target]);
    }
    let excluded = s.powerset_exclude.join(",");
    if !excluded.is_empty() {
        args.extend(["--exclude-features", &excluded]);
    }
    for group in &s.powerset_exclusive {
        args.extend(["--mutually-exclusive-features", group.as_str()]);
    }
    for group in &s.powerset_require {
        let mut features = group
            .split(|character: char| character == ',' || character.is_ascii_whitespace())
            .filter(|feature| !feature.is_empty());
        match (features.next(), features.next()) {
            (Some(feature), None) => args.extend(["--features", feature]),
            _ => args.extend(["--at-least-one-of", group.as_str()]),
        }
    }
    let mut c = cargo(&args);
    match step {
        "clippy" => {
            if s.clippy_deny_warnings {
                c.cmd = c.cmd.args(["--no-deps", "--", "-D", "warnings"]);
            }
        }
        "test" => {
            c.cmd = c
                .cmd
                .args(["--", "--nocapture"])
                .args(s.test_args.iter().cloned());
        }
        _ => {}
    }
    vec![c]
}

/// The wasm32 compile checks for a package.
fn wasm_commands(name: &str, s: &Settings) -> Result<Vec<CommandStep>, TaskError> {
    let mut out = Vec::new();
    for (run, expected) in s.wasm_runs.iter().map(|r| (r, None)).chain(
        s.wasm_expect_error
            .iter()
            .map(|e| (&e.run, Some(e.contains.clone()))),
    ) {
        let mut c = cargo(&["check", "--target", "wasm32-unknown-unknown", "-p", name]);
        c.cmd = c.cmd.args(flags(run)?);
        c.deny = s.wasm_deny_warnings;
        c.expected_failure = expected;
        out.push(c);
    }
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn commands(
    root: &Path,
    pkg: &Package,
    s: &Settings,
    profile: &str,
    os: &str,
    step: &str,
    host: &CiEnvironment,
    group: Option<&str>,
) -> Result<Vec<CommandStep>, TaskError> {
    let name = &pkg.name;
    let mut out = Vec::new();
    if step == "desktop-test" {
        return Ok(s
            .desktop_tests
            .iter()
            .map(|suite| desktop_test(name, profile, suite))
            .collect());
    }
    if let Some(recipe) = pkg.gate {
        return gate_commands(recipe, profile, step, group);
    }
    if pkg.recipe == Some(GroupRecipe::WasmRuntimeTests) {
        return Ok(wasm_suite(profile, step, os, host, &pkg.dir));
    }
    if pkg.recipe == Some(GroupRecipe::ManifestContract) {
        if step == "build" {
            for flag in ["--check-schema", "--check-copies"] {
                out.push(CommandStep::new(
                    host.binary.as_os_str(),
                    ["manifest-contract", flag],
                ));
            }
        }
        return Ok(out);
    }
    if pkg.recipe == Some(GroupRecipe::CargoDirectory) {
        return cargo_directory_commands(root, pkg, s, profile, os, step);
    }
    // The wasm group workspaces build and lint on every host. Their `test`
    // step is off, so the host that selects them runs these commands as a
    // build step (issue #1461).
    if pkg.recipe == Some(GroupRecipe::ExampleApplications) {
        return example_commands(root, pkg, s, profile, step);
    }
    if pkg.recipe == Some(GroupRecipe::SandboxWorker) {
        return Ok(sandbox_worker_commands(root, pkg, s, profile, step));
    }
    if matches!(os, "macos" | "windows") {
        if step == "test" {
            for run in s.platform_runs(os).unwrap_or(&[]) {
                out.push(test(name, profile, run, &s.test_args)?);
            }
        }
        return Ok(out);
    }
    match step {
        "fmt" => out.push(cargo(&["fmt", "-p", name, "--check"])),
        "build" => {
            if name == "foundation_core" && s.build == "enforce" {
                for guard in [
                    "ci:check-executor-wake",
                    "ci:check-time-sources",
                    "ci:check-clock-params",
                    "ci:check-entropy-sources",
                ] {
                    let mut cmd = CommandStep::new(host.binary.as_os_str(), ["task", "run", guard]);
                    cmd.cmd = cmd.cmd.arg("--check");
                    out.push(cmd);
                }
                out.push(CommandStep::new(
                    if os == "windows" { "python" } else { "python3" },
                    ["-m", "unittest", "discover", "-s", "scripts/ci/tests"],
                ));
            }
            let mut c = cargo(&["build", "--profile", profile, "-p", name, "--all-targets"]);
            c.cmd = c.cmd.args(flags(&s.runs[0])?);
            out.push(c);
        }
        "clippy" => {
            let runs = if s.clippy_runs.is_empty() {
                &s.runs[..1]
            } else {
                &s.clippy_runs[..]
            };
            for run in runs {
                let mut c = cargo(&["clippy", "--profile", profile, "-p", name, "--all-targets"]);
                c.cmd = c.cmd.args(flags(run)?);
                if s.clippy_deny_warnings {
                    c.cmd = c.cmd.args(["--no-deps", "--", "-D", "warnings"]);
                }
                out.push(c);
            }
            out.extend(powerset_commands(name, s, profile, "clippy", None, None));
        }
        "test" => {
            for run in &s.runs {
                out.push(test(name, profile, run, &s.test_args)?);
            }
            out.extend(powerset_commands(name, s, profile, "test", None, None));
        }
        "wasm" => out = wasm_commands(name, s)?,
        _ => return Err(TaskError::operation(format!("unknown check step {step}"))),
    }
    Ok(out)
}
