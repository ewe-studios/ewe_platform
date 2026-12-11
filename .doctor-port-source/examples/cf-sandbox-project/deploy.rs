//! Deploy one generic sandbox control plane through the project registry.

use foundation_sandbox::project_deploy::tasks::{
    project_task_set, Binding, ContainerImage, DeploymentPlan, ProjectPlanInputs, TaskError,
    TaskSet,
};

pub fn task_set() -> Result<TaskSet, TaskError> {
    project_task_set("generic-cloudflare", plan)
}

fn plan(inputs: ProjectPlanInputs<'_>) -> Result<DeploymentPlan, TaskError> {
    let mut plan = DeploymentPlan::sandbox_worker();
    plan.worker.name.clone_from(&inputs.definition.worker_name);
    plan.worker.main = inputs.worker_main;
    plan.bindings.retain(|binding| {
        matches!(binding, Binding::DurableObject { name, .. } if name == "SANDBOX" || name == "SANDBOX_INDEX")
    });
    plan.migrations.truncate(1);
    let migration = plan.migrations.first_mut().ok_or_else(|| {
        TaskError::operation(std::io::Error::other(
            "the plan requires a sandbox migration",
        ))
    })?;
    migration
        .new_sqlite_classes
        .retain(|class| class == "SandboxDo" || class == "SandboxIndexDo");
    let container = plan.containers.first_mut().ok_or_else(|| {
        TaskError::operation(std::io::Error::other(
            "the plan requires one sandbox container",
        ))
    })?;
    container.name.clone_from(&inputs.definition.container_name);
    container.image = ContainerImage::LocalImage(inputs.guest_image);
    Ok(plan)
}
