//! CLI argument definitions for the wasm-testbed tool.

use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

/// Wasm compilation target for the testbed.
#[derive(Clone, Copy, Debug, Default, ValueEnum)]
pub enum WasmTarget {
    /// `wasm32-unknown-unknown` — browser/CF Workers via JS host
    #[default]
    UnknownUnknown,
    /// `wasm32-unknown-emscripten` — browser with emscripten libc + pthreads
    Emscripten,
    /// `wasm32-wasip1` — WASI preview1 (wasmtime/wasmer/Deno)
    Wasip1,
    /// `wasm32-wasip2` — WASI preview2 component model
    Wasip2,
}

impl WasmTarget {
    /// The Rust `--target` triple for `cargo build`.
    #[must_use]
    pub fn triple(self) -> &'static str {
        match self {
            Self::UnknownUnknown => "wasm32-unknown-unknown",
            Self::Emscripten => "wasm32-unknown-emscripten",
            Self::Wasip1 => "wasm32-wasip1",
            Self::Wasip2 => "wasm32-wasip2",
        }
    }
}

/// WASM Testbed — CLI-driven test harness for wasm32-unknown-unknown.
#[derive(Parser)]
#[command(name = "wasm-testbed", version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Scaffold integration test directories for a wasm crate
    Init(InitArgs),
    /// Build, stage, and run tests for a wasm crate (legacy/interop modes —
    /// the bindgen-* modes are the explicit wasm-bindgen OPT-IN, decision 031)
    Test(TestArgs),
    /// OWNED default: build → discover `#[wasm_test]` cases → run headless on the
    /// embedded Deno runtime, in-process (requires `wasm-embedded-js`)
    Deno(OwnedRunArgs),
    /// OWNED: same loop served + run under our Chromium CDP driver
    Browser(OwnedRunArgs),
    /// F52: build → wasm-bindgen → run wasm-bindgen tests in Chromium
    Bindgen(BindgenArgs),
    /// Build for wasm32-unknown-emscripten and run via node
    Emscripten(EmscriptenArgs),
    /// Build for wasm32-wasip1/wasip2 and run via wasmtime
    Wasi(WasiArgs),
}

/// Arguments shared by the owned `deno`/`web` runners (features 12/13).
#[derive(Parser)]
pub struct OwnedRunArgs {
    /// Path to the Cargo crate containing `#[wasm_test]` cases
    pub crate_path: PathBuf,

    /// Wasm compilation target (default: unknown-unknown)
    #[arg(long, value_enum, default_value_t)]
    pub target: WasmTarget,

    /// Build in release mode (default: debug)
    #[arg(long)]
    pub release: bool,

    /// Cargo features to enable during build
    #[arg(long)]
    pub features: Option<String>,

    /// Only run cases whose name contains this substring
    #[arg(long)]
    pub filter: Option<String>,

    /// Browser to use (web mode only)
    #[arg(long, default_value = "chrome")]
    pub browser: Browser,

    /// Run the browser headless (web mode only)
    #[arg(long)]
    pub headless: bool,
}

/// F52: arguments for the `bindgen` subcommand — wasm-bindgen browser tests.
#[derive(Parser)]
pub struct BindgenArgs {
    /// Path to the Cargo crate containing `#[wasm_bindgen_test]` cases
    pub crate_path: PathBuf,

    /// Build and run one `[[test]]` target of the crate (the artifact selector)
    #[arg(long)]
    pub test: Option<String>,

    /// Build in release mode (default: debug)
    #[arg(long)]
    pub release: bool,

    /// Cargo features to enable during build
    #[arg(long)]
    pub features: Option<String>,

    /// Only run cases whose name contains this substring
    #[arg(long)]
    pub filter: Option<String>,

    /// Run Chromium headless (default: true)
    #[arg(long, default_value = "true")]
    pub headless: bool,
}

/// Arguments for the `init` subcommand.
#[derive(Parser)]
pub struct InitArgs {
    /// Which integration type to scaffold: web, deno, wrangler
    #[arg(value_enum)]
    pub r#type: Option<InitType>,

    /// Path to the Cargo crate to scaffold
    pub crate_path: PathBuf,
}

/// Integration type for the `init` subcommand.
#[derive(Clone, ValueEnum)]
pub enum InitType {
    /// OWNED `#[wasm_test]` scaffolding (a sample cases file — features 12/13);
    /// run via the embedded Deno runtime with `wasm-testbed deno`
    Owned,
    /// Browser test scaffolding
    Web,
    /// Deno test scaffolding (wasm-bindgen interop)
    Deno,
    /// Cloudflare Workers test scaffolding
    Wrangler,
}

/// Arguments for the `test` subcommand.
#[derive(Parser)]
pub struct TestArgs {
    /// Test mode
    #[arg(value_enum)]
    pub mode: Mode,

    /// Path to the Cargo crate to test
    pub crate_path: PathBuf,

    /// Build in release mode (default: debug)
    #[arg(long)]
    pub release: bool,

    /// Cargo features to enable during build
    #[arg(long)]
    pub features: Option<String>,

    /// Browser to use (web/bindgen-web modes only)
    #[arg(long, default_value = "chrome")]
    pub browser: Browser,

    /// Run browser in headless mode (web/bindgen-web modes only)
    #[arg(long)]
    pub headless: bool,

    /// Only run tests whose name contains this substring (bindgen-deno mode).
    /// A crate's whole `tests/` tree is built for wasm, and tests that need
    /// threads or the filesystem abort the module, so scope the run.
    #[arg(long)]
    pub filter: Option<String>,

    /// Build and run one `[[test]]` target of the crate
    ///
    /// A crate with two wasm test targets builds two artifacts. This selects
    /// the target name so the runner knows which artifact to use.
    #[arg(long)]
    pub test: Option<String>,
}

/// Test mode for the `test` subcommand.
#[derive(Clone, ValueEnum)]
pub enum Mode {
    /// Browser test with user's custom harness
    Web,
    /// Deno test with user's custom harness
    Deno,
    /// Cloudflare Workers test with user's custom harness
    Wrangler,
    /// Browser test with auto-generated wasm-bindgen harness
    BindgenWeb,
    /// Deno test with auto-generated wasm-bindgen harness
    BindgenDeno,
    /// Cloudflare Workers test with auto-generated wasm-bindgen harness
    BindgenWrangler,
}

impl Mode {
    /// Whether this mode uses auto-generated wasm-bindgen harness.
    #[must_use]
    pub fn is_bindgen(&self) -> bool {
        matches!(
            self,
            Mode::BindgenWeb | Mode::BindgenDeno | Mode::BindgenWrangler
        )
    }

    /// Returns the integration directory name for this mode.
    #[must_use]
    pub fn integration_dir(&self) -> &str {
        match self {
            Mode::Web => "web",
            Mode::Deno => "deno",
            Mode::Wrangler => "wrangler",
            Mode::BindgenWeb => "bindgen-web",
            Mode::BindgenDeno => "bindgen-deno",
            Mode::BindgenWrangler => "bindgen-wrangler",
        }
    }

    /// Whether this mode requires a Chromium binary.
    #[must_use]
    pub fn needs_browser(&self) -> bool {
        matches!(self, Mode::Web | Mode::BindgenWeb)
    }

    /// Whether this mode runs via Deno.
    #[must_use]
    pub fn needs_deno(&self) -> bool {
        matches!(self, Mode::Deno | Mode::BindgenDeno)
    }

    /// Whether this mode runs via wrangler dev.
    #[must_use]
    pub fn needs_wrangler(&self) -> bool {
        matches!(self, Mode::Wrangler | Mode::BindgenWrangler)
    }
}

/// Arguments for the `emscripten` subcommand.
#[derive(Parser)]
pub struct EmscriptenArgs {
    /// Path to the Cargo crate to build and run
    pub crate_path: PathBuf,

    /// Build in release mode
    #[arg(long)]
    pub release: bool,

    /// Cargo features to enable during build
    #[arg(long)]
    pub features: Option<String>,
}

/// Arguments for the `wasi` subcommand.
#[derive(Parser)]
pub struct WasiArgs {
    /// Path to the Cargo crate to build and run
    pub crate_path: PathBuf,

    /// WASI target: wasip1 (default) or wasip2
    #[arg(long, value_enum, default_value_t = WasmTarget::Wasip1)]
    pub target: WasmTarget,

    /// Build in release mode
    #[arg(long)]
    pub release: bool,

    /// Cargo features to enable during build
    #[arg(long)]
    pub features: Option<String>,
}

/// Browser selection for web test modes.
#[derive(Clone, Debug, ValueEnum)]
pub enum Browser {
    Chrome,
    Firefox,
    Safari,
}

/// Run the `wasm-testbed` Command Line Interface (CLI) process.
///
/// Parses arguments, initializes tracing, and dispatches to the selected
/// subcommand handler. Exits with status 1 on failure.
pub fn run_main() {
    use tracing::error;

    use super::{emscripten_runner, fwt_runner, init, wasi_runner};

    let mut filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    // PRIMAL_CDP_TRACE=1 prints the Chrome DevTools Protocol (CDP) wire frames.
    if std::env::var("PRIMAL_CDP_TRACE").is_ok_and(|value| value == "1")
        && let Ok(directive) = "foundation_browser=trace".parse()
    {
        filter = filter.add_directive(directive);
    }
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let cli = Cli::parse();

    let result = match cli.command {
        Command::Init(args) => init::run(args),
        Command::Test(args) => run_test(&args),
        Command::Deno(args) => run_owned(fwt_runner::run_deno(&args)),
        Command::Browser(args) => {
            run_owned(fwt_runner::run_web(&args, &foundation_context::Ctx::host()))
        }
        Command::Bindgen(args) => run_bindgen_command(&args),
        Command::Emscripten(args) => run_owned(emscripten_runner::run(&args)),
        Command::Wasi(args) => run_subprocess(wasi_runner::run(&args)),
    };

    if let Err(e) = result {
        error!("{:?}", e);
        std::process::exit(1);
    }
}

/// Convert a subprocess runner outcome into the process verdict.
fn run_subprocess<T>(
    outcome: super::error::Result<T>,
) -> Result<(), foundation_errstacks::ErrorTrace<super::error::WasmTestbedError>> {
    outcome?;
    Ok(())
}

/// Convert an owned-harness outcome into the process verdict.
fn run_owned(
    outcome: super::error::Result<super::fwt_runner::RunOutcome>,
) -> Result<(), foundation_errstacks::ErrorTrace<super::error::WasmTestbedError>> {
    use super::error::{ToTrace, WasmTestbedError};
    let outcome = outcome?;
    if outcome.exit_code != 0 {
        return Err(WasmTestbedError::OwnedRunFailed {
            exit_code: outcome.exit_code,
            output: outcome.output,
        }
        .trace());
    }
    Ok(())
}

/// Convert a bindgen browser outcome into the process verdict.
#[cfg(feature = "wasm-bindgen-test")]
fn run_bindgen_outcome(
    outcome: super::error::Result<super::bindgen_runner::RunOutcome>,
) -> Result<(), foundation_errstacks::ErrorTrace<super::error::WasmTestbedError>> {
    use super::error::{ToTrace, WasmTestbedError};
    let outcome = outcome?;
    if outcome.exit_code != 0 {
        return Err(WasmTestbedError::OwnedRunFailed {
            exit_code: outcome.exit_code,
            output: outcome.output,
        }
        .trace());
    }
    Ok(())
}

/// Run the `bindgen` subcommand when `wasm-bindgen-test` is enabled.
#[cfg(feature = "wasm-bindgen-test")]
fn run_bindgen_command(
    args: &BindgenArgs,
) -> Result<(), foundation_errstacks::ErrorTrace<super::error::WasmTestbedError>> {
    run_bindgen_outcome(super::bindgen_runner::run_bindgen(
        args,
        &foundation_context::Ctx::host(),
    ))
}

/// Report that `bindgen` requires the `wasm-bindgen-test` feature.
#[cfg(not(feature = "wasm-bindgen-test"))]
fn run_bindgen_command(
    _args: &BindgenArgs,
) -> Result<(), foundation_errstacks::ErrorTrace<super::error::WasmTestbedError>> {
    use super::error::{ToTrace, WasmTestbedError};
    Err(WasmTestbedError::BrowserDriver(
        "the `bindgen` command requires the `wasm-bindgen-test` feature.\n\
         Re-run with: cargo run -p foundation_testbed \
         --features wasm,wasm-bindgen-test --bin wasm-testbed -- bindgen ..."
            .into(),
    )
    .trace())
}

fn run_test(
    args: &TestArgs,
) -> Result<(), foundation_errstacks::ErrorTrace<super::error::WasmTestbedError>> {
    use super::error::{ToTrace, WasmTestbedError};
    use super::{browser, build, deno, server, wrangler};

    let crate_path =
        std::fs::canonicalize(&args.crate_path).map_err(|e| WasmTestbedError::Io(e).trace())?;

    let integration_dir = crate_path
        .join("integrations")
        .join(args.mode.integration_dir());

    match args.mode {
        Mode::Web | Mode::Deno | Mode::Wrangler => {
            let build = build::run(&crate_path, args.release, args.features.as_deref())?;
            match args.mode {
                Mode::Web => {
                    let wasm_dest = integration_dir.join(format!("{}.wasm", build.package_name));
                    std::fs::copy(&build.wasm_path, &wasm_dest)
                        .map_err(|e| WasmTestbedError::Io(e).trace())?;
                    tracing::info!("Copied wasm to {}", wasm_dest.display());
                    let server = server::start_serving(&integration_dir)?;
                    let url = server.url("index.html");
                    tracing::info!("Serving at {}", url);
                    let output = browser::run(
                        &url,
                        &args.browser,
                        args.headless,
                        &foundation_context::Ctx::host(),
                        &browser::BrowserRunLimits::default(),
                    )?;
                    tracing::info!("Test output: {}", output.output);
                    server.shutdown();
                    if output.exit_code != 0 {
                        return Err(WasmTestbedError::BrowserTestFailed(
                            output.exit_code,
                            output.output,
                        )
                        .trace());
                    }
                }
                Mode::Deno => {
                    let wasm_dest = integration_dir.join(format!("{}.wasm", build.package_name));
                    std::fs::copy(&build.wasm_path, &wasm_dest)
                        .map_err(|e| WasmTestbedError::Io(e).trace())?;
                    tracing::info!("Copied wasm to {}", wasm_dest.display());
                    let output = deno::run(&integration_dir, "index.js")?;
                    if !output.stdout.is_empty() {
                        println!("{}", output.stdout);
                    }
                }
                Mode::Wrangler => {
                    let wasm_dest = integration_dir.join(format!("{}.wasm", build.package_name));
                    std::fs::copy(&build.wasm_path, &wasm_dest)
                        .map_err(|e| WasmTestbedError::Io(e).trace())?;
                    tracing::info!("Copied wasm to {}", wasm_dest.display());
                    let output =
                        wrangler::run(&integration_dir, None, &foundation_context::Ctx::host())?;
                    if output.status_code >= 400 {
                        return Err(WasmTestbedError::WranglerHttpFailed(format!(
                            "status {}",
                            output.status_code
                        ))
                        .trace());
                    }
                    println!("{}", output.response_body);
                }
                _ => unreachable!(),
            }
        }
        Mode::BindgenWeb | Mode::BindgenDeno | Mode::BindgenWrangler => {
            tracing::warn!(
                "INTEROP MODE: running the wasm-bindgen (non-owned) path — \
                 sanctioned only for crates that themselves use wasm-bindgen \
                 (decision 031 / feature 14)"
            );
            let build = build::run_with_tests(
                &crate_path,
                args.release,
                args.features.as_deref(),
                args.test.as_deref(),
            )?;
            match args.mode {
                Mode::BindgenWeb => {
                    run_bindgen_web(
                        &build,
                        &integration_dir,
                        &args.browser,
                        args.headless,
                        args.filter.as_deref(),
                    )?;
                }
                Mode::BindgenDeno => {
                    run_bindgen_deno(&build, &integration_dir, args.filter.as_deref())?;
                }
                Mode::BindgenWrangler => {
                    run_bindgen_wrangler(&build, &integration_dir, args.filter.as_deref())?;
                }
                _ => unreachable!(),
            }
        }
    }

    Ok(())
}

fn run_bindgen_web(
    build: &super::build::BuildOutput,
    integration_dir: &std::path::Path,
    browser: &Browser,
    headless: bool,
    filter: Option<&str>,
) -> Result<(), foundation_errstacks::ErrorTrace<super::error::WasmTestbedError>> {
    use super::error::{ToTrace, WasmTestbedError};
    use super::wasm::BindgenTarget;
    use super::{browser as browser_runner, init, server, wasm, wasm_test};

    tracing::info!("Running wasm-bindgen (web)...");
    wasm::run_wasm_bindgen_with_name(
        &build.wasm_path,
        integration_dir,
        BindgenTarget::Web,
        Some(&build.package_name),
    )?;

    let js_file = integration_dir.join(format!("{}.js", build.package_name));
    wasm::patch_bindgen_glue(&js_file, false)?;

    init::write_template_to(
        "bindgen-web/index.html",
        &build.package_name,
        integration_dir,
    )?;

    let bg_wasm = integration_dir.join(format!("{}_bg.wasm", build.package_name));
    let mut tests = wasm_test::discover_tests(&bg_wasm)?;
    if let Some(filter) = filter {
        tests.retain(|name| name.contains(filter));
    }
    if tests.is_empty() {
        return Err(WasmTestbedError::NoFwtCases(bg_wasm.display().to_string()).trace());
    }
    tracing::info!("Discovered {} tests", tests.len());

    init::write_bindgen_runjs_to(
        "bindgen-web/run.js",
        &build.package_name,
        &tests,
        integration_dir,
    )?;

    let server = server::start_serving(integration_dir)?;
    let url = server.url("index.html");
    tracing::info!("Serving at {}", url);

    let output = browser_runner::run(
        &url,
        browser,
        headless,
        &foundation_context::Ctx::host(),
        &browser_runner::BrowserRunLimits::default(),
    )?;
    tracing::info!("Test output: {}", output.output);

    server.shutdown();
    let summary = output.test_result.trim().to_string();
    if !summary.contains("test result:") {
        return Err(WasmTestbedError::MissingTestSummary(summary).trace());
    }
    if !summary.starts_with("test result: ok") {
        let failed = failed_count(&summary);
        return Err(WasmTestbedError::CaseFailures {
            failed,
            output: output.output,
        }
        .trace());
    }
    Ok(())
}

fn run_bindgen_deno(
    build: &super::build::BuildOutput,
    integration_dir: &std::path::Path,
    filter: Option<&str>,
) -> Result<(), foundation_errstacks::ErrorTrace<super::error::WasmTestbedError>> {
    use super::error::{ToTrace, WasmTestbedError};
    use super::wasm::BindgenTarget;
    use super::{deno, init, wasm, wasm_test};

    tracing::info!("Running wasm-bindgen (deno)...");
    wasm::run_wasm_bindgen_with_name(
        &build.wasm_path,
        integration_dir,
        BindgenTarget::Deno,
        Some(&build.package_name),
    )?;

    let js_file = integration_dir.join(format!("{}.js", build.package_name));
    wasm::patch_bindgen_glue(&js_file, true)?;

    let bg_wasm = integration_dir.join(format!("{}_bg.wasm", build.package_name));
    let mut tests = wasm_test::discover_tests(&bg_wasm)?;
    if let Some(filter) = filter {
        tests.retain(|name| name.contains(filter));
    }
    tracing::info!("Discovered {} tests", tests.len());

    init::write_bindgen_runjs_to(
        "bindgen-deno/run.js",
        &build.package_name,
        &tests,
        integration_dir,
    )?;

    let output = deno::run_status(integration_dir, "run.js")?;
    if !output.stdout.is_empty() {
        println!("{}", output.stdout);
    }
    let Some(summary) = output
        .stdout
        .lines()
        .rfind(|line| line.contains("test result:"))
        .map(|line| line.trim().to_string())
    else {
        return Err(WasmTestbedError::MissingTestSummary(output.stdout).trace());
    };
    let passed = summary.starts_with("test result: ok");
    if passed != (output.exit_code == 0) {
        return Err(WasmTestbedError::VerdictMismatch {
            exit_code: output.exit_code,
            summary: summary.clone(),
        }
        .trace());
    }
    if !passed {
        let failed = failed_count(&summary);
        return Err(WasmTestbedError::CaseFailures {
            failed,
            output: output.stdout,
        }
        .trace());
    }
    Ok(())
}

/// Return the count before `failed` in a `test result:` summary line.
fn failed_count(summary: &str) -> usize {
    summary
        .split(';')
        .find(|part| part.contains("failed"))
        .and_then(|part| part.split_whitespace().next())
        .and_then(|count| count.parse().ok())
        .unwrap_or(0)
}

fn run_bindgen_wrangler(
    build: &super::build::BuildOutput,
    integration_dir: &std::path::Path,
    filter: Option<&str>,
) -> Result<(), foundation_errstacks::ErrorTrace<super::error::WasmTestbedError>> {
    use super::error::{ToTrace, WasmTestbedError};
    use super::wasm::BindgenTarget;
    use super::{init, wasm, wasm_test, wrangler};

    tracing::info!("Running wasm-bindgen (module)...");
    wasm::run_wasm_bindgen_with_name(
        &build.wasm_path,
        integration_dir,
        BindgenTarget::EsModules,
        Some(&build.package_name),
    )?;

    let js_file = integration_dir.join(format!("{}.js", build.package_name));
    wasm::patch_bindgen_glue(&js_file, true)?;

    let bg_wasm = integration_dir.join(format!("{}_bg.wasm", build.package_name));
    let mut tests = wasm_test::discover_tests(&bg_wasm)?;
    if let Some(filter) = filter {
        tests.retain(|name| name.contains(filter));
    }
    if tests.is_empty() {
        return Err(WasmTestbedError::NoFwtCases(bg_wasm.display().to_string()).trace());
    }
    tracing::info!("Discovered {} tests", tests.len());

    init::write_bindgen_runjs_to(
        "bindgen-wrangler/worker.js",
        &build.package_name,
        &tests,
        integration_dir,
    )?;

    init::write_template_to(
        "bindgen-wrangler/wrangler.toml",
        &build.package_name,
        integration_dir,
    )?;

    let output = wrangler::run(integration_dir, None, &foundation_context::Ctx::host())?;
    let passed = serde_json::from_str::<serde_json::Value>(&output.response_body)
        .ok()
        .and_then(|value| value.get("passed").and_then(serde_json::Value::as_bool));
    if output.status_code >= 400 || passed != Some(true) {
        return Err(WasmTestbedError::WranglerHttpFailed(format!(
            "status {}: {} (wrangler: {})",
            output.status_code, output.response_body, output.wrangler_stderr
        ))
        .trace());
    }
    println!("{}", output.response_body);
    Ok(())
}
