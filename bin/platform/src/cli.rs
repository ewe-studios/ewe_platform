//! Command Line Interface (CLI) for `ewe_platform`.

use std::process::ExitCode;

use foundation_tasks::{TaskResult, TaskRunner};
use foundation_ui_native::tasks::{self as native, NativeBuildEnv};

use crate::platform_tasks;

/// Run the `ewe_platform` command-line process with the default binary label.
pub fn run_main() -> ExitCode {
    run_main_for("ewe_platform")
}

/// Run the `ewe_platform` command-line process with an explicit binary label.
pub fn run_main_for(label: &'static str) -> ExitCode {
    foundation_tasks::run_entry(label, |runner| Box::pin(run(runner)))
}

async fn run(mut runner: TaskRunner) -> TaskResult {
    runner = runner.with_name("platform", "The Ewe platform toolset");
    runner.register(foundation_tasks::install::task_set(vec![
        foundation_tasks::install::Capability {
            name: "platform-codegen",
            package: "foundation_platform",
            version: "0.0.7",
            path: None,
            features: &[],
            function: "codegen::generate_platform_code",
            fallible: false,
        },
        foundation_tasks::install::Capability {
            name: "browser-runtime",
            package: "foundation_wasm_ui",
            version: "0.1.13",
            path: None,
            features: &["build-hook"],
            function: "build_hook::generate_from_cargo",
            fallible: true,
        },
        foundation_tasks::install::Capability {
            name: "resources",
            package: "foundation_resources",
            version: "0.1.1",
            path: None,
            features: &["build"],
            function: "build::stage_from_cargo",
            fallible: true,
        },
    ])?)?;
    foundation_ci::install_host(&mut runner)?;
    runner.register(foundation_ci::set()?)?;
    runner.register(foundation_ci::toolchain::set()?)?;
    runner.register(foundation_ci::wire::set()?)?;
    runner.register(foundation_ci::images::set()?)?;
    runner.register(foundation_ci::development::set()?)?;
    runner.register(foundation_ci::cloudflare::set()?)?;
    runner.register(platform_tasks::set()?)?;
    runner.register(platform_tasks::codegen()?)?;
    runner.register(platform_tasks::wasm_bins()?)?;
    runner.register(platform_tasks::wasm_bundle()?)?;
    foundation_wasm_ui::tasks::install_host(&runner);
    runner.register(foundation_wasm_ui::tasks::set()?)?;
    runner.context().store(NativeBuildEnv::from_workspace());
    runner.register(native::repository_set()?)?;
    runner.run().await
}
