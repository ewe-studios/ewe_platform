//! Deploy one generic sandbox control plane through the project registry.

use foundation_sandbox::project_deploy::tasks::{
    project_task_set, ContainerImage, DeploymentPlan, ProjectPlanInputs, SandboxWorkerBuild,
    SandboxWorkerImage, TaskError, TaskSet,
};

pub fn task_set() -> Result<TaskSet, TaskError> {
    project_task_set("generic-cloudflare", plan)
}

fn plan(inputs: ProjectPlanInputs<'_>) -> Result<DeploymentPlan, TaskError> {
    let mut plan = DeploymentPlan::sandbox_project(
        SandboxWorkerImage::StandardAlpine,
        SandboxWorkerBuild::SandboxOnly,
    );
    plan.worker.name.clone_from(&inputs.definition.worker_name);
    plan.worker.main = inputs.worker_main;
    let container = plan.containers.first_mut().ok_or_else(|| {
        TaskError::operation(std::io::Error::other(
            "the plan requires one sandbox container",
        ))
    })?;
    container.name.clone_from(&inputs.definition.container_name);
    container.image = ContainerImage::LocalImage(inputs.guest_image);
    Ok(plan)
}
