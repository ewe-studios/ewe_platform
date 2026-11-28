//! Run the starter fixture through the Todo action endpoint.
use foundation_tasks::{task, TaskResult, TaskRunner, TaskSet};
use foundation_ui_native::tasks::NativeBuildEnv;

mod starter_seed;

#[derive(clap::Args)]
struct Seed {
    url: String,
}

#[task]
async fn main(mut runner: TaskRunner) -> TaskResult {
    runner.context().store(NativeBuildEnv::from_workspace());
    let mut set = TaskSet::new("todo_starter_seed");
    set.add(
        "seed",
        "Add one item through the Todo action endpoint",
        |ctx, args: Seed| async move { starter_seed::run(&ctx, &args.url).await },
    )?;
    runner.register(set)?;
    runner.run().await
}
