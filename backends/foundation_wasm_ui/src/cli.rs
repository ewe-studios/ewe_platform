//! WHY: One command from annotation to deployable output (feature 10 §3):
//! `ewe-wasm build` orchestrates discovery → WASM compile → JS wrappers →
//! bundles → runtime assets.
//!
//! WHAT: The `wasm-bundle` subcommand (`build` + `plan`), with the spec's
//! flags: `--release`/`--dev` (conflicting), `--output`, `--target`,
//! `--skip-runtimes`, `--verbose`.
//!
//! HOW: Thin orchestration over [`crate::wasm_bundle::WasmBundleGenerator`].

// Hosted-prelude import: this module is target-gated (native-only) inside a no_std crate.
#[allow(unused_imports)]
use std::prelude::rust_2021::*;

use std::path::{Path, PathBuf};

use clap::{Arg, ArgAction, ArgMatches, Command};

use crate::build_tools::WasmBundleGenerator;

type BoxedError = Box<dyn std::error::Error + Send + Sync + 'static>;

#[must_use]
pub fn command() -> Command {
    let command = Command::new("wasm-bundle")
        .about("Build WASM entrypoints with their JS wrappers and bundles (feature 10)")
        .subcommand_required(true)
        .subcommand(
            Command::new("build")
                .about("Compile + generate wrappers/bundles into the output directory")
                .arg(crate_dir_arg())
                .arg(
                    Arg::new("release")
                        .long("release")
                        .action(ArgAction::SetTrue)
                        .conflicts_with("dev")
                        .help("Compile WASM with optimizations"),
                )
                .arg(
                    Arg::new("dev")
                        .long("dev")
                        .action(ArgAction::SetTrue)
                        .help("Compile WASM in debug mode (default; uses the uat profile — wasm32 needs LLVM)"),
                )
                .arg(
                    Arg::new("output")
                        .long("output")
                        .default_value("build")
                        .value_parser(clap::value_parser!(PathBuf))
                        .help("Output directory"),
                )
                .arg(
                    Arg::new("skip_runtimes")
                        .long("skip-runtimes")
                        .action(ArgAction::SetTrue)
                        .help("Do not copy the JS runtime assets"),
                )
                .arg(
                    Arg::new("verbose")
                        .long("verbose")
                        .action(ArgAction::SetTrue)
                        .help("Print each build step"),
                ),
        )
        .subcommand(
            Command::new("plan")
                .about("Dry-run: list what build would generate")
                .arg(crate_dir_arg())
                .arg(Arg::new("output").long("output").default_value("build").value_parser(clap::value_parser!(PathBuf))),
        );
    #[cfg(feature = "tasks")]
    let command = command.subcommand(<crate::tasks::RuntimeArgs as clap::Args>::augment_args(
        Command::new("runtime").about("Generate or verify the classic browser runtime scripts"),
    ));
    #[cfg(feature = "tasks")]
    let command = command.subcommand(
        Command::new("bindings")
            .about("Create per-instance browser bindings from wasm-bindgen bundler output")
            .arg(
                Arg::new("input")
                    .required(true)
                    .value_parser(clap::value_parser!(PathBuf)),
            )
            .arg(
                Arg::new("output")
                    .required(true)
                    .value_parser(clap::value_parser!(PathBuf)),
            ),
    );
    command
}

fn crate_dir_arg() -> Arg {
    Arg::new("crate_directory")
        .long("target")
        .default_value(".")
        .value_parser(clap::value_parser!(PathBuf))
        .help("Crate directory to scan (the spec's --target <CRATE>)")
}

/// Run a parsed `wasm-bundle` invocation.
///
/// # Errors
/// Propagates generator failures (scan, compile, IO).
pub fn run(args: &ArgMatches) -> Result<(), BoxedError> {
    args.subcommand().map_or_else(
        || unreachable!("subcommand_required"),
        |(name, matches)| run_subcommand(name, matches),
    )
}

/// Execute a parsed leaf command.
///
/// # Errors
/// Returns an error from the selected command.
pub fn run_subcommand(name: &str, arguments: &ArgMatches) -> Result<(), BoxedError> {
    match name {
        #[cfg(feature = "tasks")]
        "runtime" => {
            <crate::tasks::RuntimeArgs as clap::FromArgMatches>::from_arg_matches(arguments)?
                .generate()?;
            Ok(())
        }
        #[cfg(feature = "tasks")]
        "bindings" => {
            let input = arguments
                .try_get_one::<PathBuf>("input")?
                .ok_or("Missing input binding file")?;
            let output = arguments
                .try_get_one::<PathBuf>("output")?
                .ok_or("Missing output binding file")?;
            crate::binding_build::bindings(input, output)?;
            Ok(())
        }
        "build" => run_build(arguments),
        "plan" => run_plan(arguments),
        _ => unreachable!("subcommand_required"),
    }
}

fn generator(args: &ArgMatches) -> Result<WasmBundleGenerator, BoxedError> {
    let crate_dir = args
        .get_one::<PathBuf>("crate_directory")
        .expect("defaulted");
    let output = args.get_one::<PathBuf>("output").expect("defaulted");
    Ok(WasmBundleGenerator::new(crate_dir, output)?)
}

fn run_plan(args: &ArgMatches) -> Result<(), BoxedError> {
    let generator = generator(args)?;
    println!(
        "Discovered {} entrypoint(s):",
        generator.entrypoints().len()
    );
    for ep in generator.entrypoints() {
        println!("  {} ({:?}, {:?})", ep.name, ep.mode, ep.packaging);
    }
    println!();
    println!("Would generate:");
    for file in generator.plan() {
        println!("  {} ({})", file.path.display(), file.kind);
    }
    let output = args.get_one::<PathBuf>("output").expect("defaulted");
    for name in ["bundle.js", "bundle.tools.js"] {
        println!("  {} (runtime bundle)", output.join(name).display());
    }
    println!(
        "  {} (runtime asset)",
        output.join("foundation-ui-stats.js").display()
    );
    Ok(())
}

fn run_build(args: &ArgMatches) -> Result<(), BoxedError> {
    let generator = generator(args)?;
    let release = args.get_flag("release");
    let skip_runtimes = args.get_flag("skip_runtimes");
    let verbose = args.get_flag("verbose");

    if verbose {
        tracing::info!(
            "building {} entrypoint(s), release={release}, skip_runtimes={skip_runtimes}",
            generator.entrypoints().len()
        );
    }
    let written = generator.execute(release, skip_runtimes, &runtime_assets())?;
    for file in &written {
        tracing::info!("wrote {} ({})", file.path.display(), file.kind);
    }
    tracing::info!("done — {} file(s)", written.len());
    Ok(())
}

/// The owned runtime assets, resolved relative to the workspace layout.
fn runtime_assets() -> Vec<(&'static str, &'static Path)> {
    let mut assets = vec![(
        "foundation-wasm.js",
        Path::new("backends/foundation_wasm/runtime/foundation-wasm.js"),
    )];
    macro_rules! browser_assets {
        ($($name:literal),+ $(,)?) => {
            $(assets.push(($name, Path::new(concat!("backends/foundation_wasm_jsruntime/runtimes/", $name))));)+
        };
    }
    browser_assets!(
        "foundation-wasm-ui.js",
        "foundation-ui-charts.js",
        "foundation-ui-frames.js",
        "foundation-ui-live.js",
        "foundation-ui-recovery.js",
        "foundation-ui-connections.js",
        "foundation-ui-vocab.js",
        "foundation-ui-wire.js",
        "foundation-ui-behaviours.js",
        "foundation-ui-bootstrap.js",
        "foundation-ui-stats.js",
        "foundation-ui-actions.js",
        "platform-scheme-interceptor.js",
    );
    assets.push((
        "bundle.js",
        Path::new("backends/foundation_wasm_jsruntime/runtimes/foundation-ui-runtime.min.js"),
    ));
    browser_assets!("bundle.tools.js");
    assets
}

/// Run the `ewe_wasm_bundle` command-line process and return its exit code.
pub fn run_main() -> std::process::ExitCode {
    #[cfg(feature = "tasks")]
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("task")) {
        return foundation_tasks::run_entry("ewe_wasm_bundle", |mut runner| {
            Box::pin(async move {
                crate::tasks::install_host(&runner);
                runner.register(crate::tasks::set()?)?;
                runner.run().await
            })
        });
    }
    tracing_subscriber::fmt().with_target(false).init();
    let matches = command().get_matches();
    if let Err(error) = run(&matches) {
        tracing::error!("ewe_wasm_bundle: {error}");
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}
