use foundation_tasks::{TaskResult, TaskRunner};

fn main() -> std::process::ExitCode {
    if foundation_ci::rustdoc_lock::is_wrapper_invocation() {
        return foundation_ci::rustdoc_lock::run_entry();
    }
    foundation_tasks::run_entry("foundation-ci", |runner| {
        Box::pin(async move { run(runner).await })
    })
}

async fn run(mut runner: TaskRunner) -> TaskResult {
    runner = runner.with_name("foundation-ci", "Plan and run workspace checks");
    foundation_ci::install_host(&mut runner)?;
    runner.register(foundation_ci::set()?)?;
    runner.register(foundation_ci::toolchain::set()?)?;
    runner.register(foundation_ci::wire::set()?)?;
    runner.register(foundation_ci::images::set()?)?;
    runner.register(foundation_ci::development::set()?)?;
    runner.register(foundation_ci::cloudflare::set()?)?;
    runner.register(foundation_ci::services::set()?)?;
    runner.run().await
}
