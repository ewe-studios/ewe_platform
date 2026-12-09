#[cfg(not(target_family = "wasm"))]
fn main() -> std::process::ExitCode {
    use foundation_context::Ctx;
    use foundation_tasks::{TaskEnv, TaskRunner};

    let ctx = Ctx::host();
    let env = match foundation_core::env::system(&ctx) {
        Ok(env) => env,
        Err(error) => {
            eprintln!("cf-sandbox-demo: {error}");
            return std::process::ExitCode::FAILURE;
        }
    };
    ctx.store(TaskEnv::native(&ctx));
    let mut runner = TaskRunner::new(ctx.clone(), std::env::args_os().collect())
        .with_name("cf-sandbox-demo", "Operate the Cloudflare example");
    let result = cf_sandbox_demo::tasks::deploy::task_set().and_then(|set| runner.register(set));
    let result = match result {
        Ok(()) => run(ctx, env, runner),
        Err(error) => Err(error),
    };
    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("cf-sandbox-demo: {error}");
            std::process::ExitCode::from(error.exit_code())
        }
    }
}

#[cfg(not(target_family = "wasm"))]
#[foundation_core::valtron::valtron(ctx = ctx.clone(), env = env)]
fn run(
    ctx: foundation_context::Ctx,
    env: foundation_core::env::Env,
    runner: foundation_tasks::TaskRunner,
) -> foundation_tasks::TaskResult {
    foundation_core::valtron::block_on_future(runner.run())
}

#[cfg(target_family = "wasm")]
fn main() {}
