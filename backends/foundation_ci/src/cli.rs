//! Command Line Interface (CLI) entry point for `foundation-ci`.

use foundation_tasks::{TaskResult, TaskRunner};

/// Run the `foundation-ci` command-line process.
pub fn run_main() -> std::process::ExitCode {
    if crate::rustdoc_lock::is_wrapper_invocation() {
        return crate::rustdoc_lock::run_entry();
    }
    foundation_tasks::run_entry("foundation-ci", |runner| {
        Box::pin(async move { run(runner).await })
    })
}

async fn run(mut runner: TaskRunner) -> TaskResult {
    runner = runner.with_name("foundation-ci", "Plan and run workspace checks");
    crate::install_host(&mut runner)?;
    runner.register(crate::set()?)?;
    runner.register(crate::toolchain::set()?)?;
    runner.register(crate::wire::set()?)?;
    runner.register(crate::images::set()?)?;
    runner.register(crate::development::set()?)?;
    runner.register(crate::cloudflare::set()?)?;
    runner.register(crate::services::set()?)?;
    runner.run().await
}
