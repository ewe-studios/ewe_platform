//! Update a scheduler-backed application and check the image before promotion.

use super::{DeployError, GeneratedCloudflareApi};
use crate::generated::workers::{
    public_create_sandbox_rollout_request, public_get_sandbox_rollout_request,
    public_list_sandbox_rollouts_request, CcPublicApplication, CcSandboxApplicationConfiguration,
    CcSandboxRollout, CcSandboxRolloutRequest, CcSandboxStoredConfiguration,
    PublicCreateSandboxRolloutArgs, PublicGetSandboxRolloutArgs, PublicListSandboxRolloutsArgs,
};

impl GeneratedCloudflareApi {
    pub(super) async fn roll_out_image(
        &self,
        application: &CcPublicApplication,
        desired: CcSandboxApplicationConfiguration,
    ) -> Result<(), DeployError> {
        if application
            .scheduling_policy
            .as_deref()
            .is_some_and(|policy| policy != "default")
        {
            return Err(DeployError::Conflict {
                message: "this project requires a scheduler-backed container application".into(),
            });
        }
        let account_id = self.account_id.clone();
        let application_id = application.id.clone();
        let history = public_list_sandbox_rollouts_request(
            self.http.clone(),
            &PublicListSandboxRolloutsArgs {
                account_id: account_id.clone(),
                application_id: application_id.clone(),
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| {
            self.operation_error("read the container rollouts", &application.id, &error)
        })?
        .body
        .result;
        let active = history
            .iter()
            .find(|r| matches!(r.status.as_str(), "pending" | "progressing"));
        let matching = |rollout: &CcSandboxRollout| {
            rollout.target_configuration.as_ref().is_some_and(|c| {
                c.image == desired.image && c.instance_type == desired.instance_type
            })
        };
        if active.is_none()
            && application
                .configuration
                .as_ref()
                .is_some_and(|c| matches_configuration(c, &desired))
        {
            return Ok(());
        }
        let ctx = self.upload_context()?;
        let rollout = if let Some(active) = active {
            if !matching(active) {
                return Err(DeployError::Conflict {
                    message: "another image rollout is active for this application".into(),
                });
            }
            active.clone()
        } else {
            let request = CcSandboxRolloutRequest {
                description: "Deploy the project container image".into(),
                strategy: "rolling".into(),
                step_percentage: Some(100),
                target_configuration: desired.clone(),
            };
            public_create_sandbox_rollout_request(
                self.http.clone(),
                &PublicCreateSandboxRolloutArgs {
                    account_id: account_id.clone(),
                    application_id: application_id.clone(),
                    body: request,
                },
                &self.base_url,
                Some(self.auth()),
            )
            .await
            .map_err(|error| {
                self.operation_error("start the container rollout", &application.id, &error)
            })?
            .body
            .result
        };
        let args = PublicGetSandboxRolloutArgs {
            account_id,
            application_id,
            rollout_id: rollout.id,
        };
        self.await_rollout(ctx, &application.name, &desired, &args)
            .await
    }

    async fn await_rollout(
        &self,
        ctx: &foundation_context::Ctx,
        name: &str,
        desired: &CcSandboxApplicationConfiguration,
        args: &PublicGetSandboxRolloutArgs,
    ) -> Result<(), DeployError> {
        let deadline = ctx.clock().now() + self.rollout_timeout;
        loop {
            let state = public_get_sandbox_rollout_request(
                self.http.clone(),
                args,
                &self.base_url,
                Some(self.auth()),
            )
            .await
            .map_err(|error| {
                self.operation_error("check the container rollout", &args.rollout_id, &error)
            })?
            .body
            .result;
            if state.id != args.rollout_id
                || state
                    .target_configuration
                    .as_ref()
                    .is_some_and(|c| c.image != desired.image)
            {
                return Err(DeployError::Conflict {
                    message: "the provider reports a different container rollout".into(),
                });
            }
            match state.status.as_str() {
                "completed" => {
                    let applied = self.application(name).await?;
                    if applied.is_some_and(|a| {
                        a.id == args.application_id
                            && a.health
                                .and_then(|h| h.instances)
                                .and_then(|h| h.healthy)
                                .is_some_and(|n| n > 0)
                            && a.configuration
                                .is_some_and(|c| matches_configuration(&c, desired))
                    }) {
                        return Ok(());
                    }
                }
                "pending" | "progressing" => {}
                status => {
                    return Err(DeployError::Conflict {
                        message: format!("container rollout ended with status {status}"),
                    });
                }
            }
            let now = ctx.clock().now();
            if now >= deadline {
                return Err(DeployError::Conflict { message: "the container rollout did not apply the requested image before the deadline".into() });
            }
            foundation_context::timer::sleep_for(self.rollout_interval.min(deadline - now), ctx)
                .await;
        }
    }
}

/// Cloudflare can return the CPU, memory, and disk in place of the requested instance name.
fn matches_configuration(
    stored: &CcSandboxStoredConfiguration,
    desired: &CcSandboxApplicationConfiguration,
) -> bool {
    if stored.image != desired.image {
        return false;
    }
    let Some(name) = desired.instance_type.as_deref() else {
        return true;
    };
    if let Some(actual) = stored.instance_type.as_deref() {
        return actual == name;
    }
    // The Containers instance type schema specifies CPU cores, MiB of memory and MB of disk.
    let shape = match name {
        "lite" => (0.0625, 256, 2000),
        "basic" => (0.25, 1024, 4000),
        "standard-1" => (0.5, 4096, 8000),
        "standard-2" => (1.0, 6144, 12000),
        "standard-3" => (2.0, 8192, 16000),
        "standard-4" => (4.0, 12288, 20000),
        _ => return false,
    };
    stored.vcpu == Some(shape.0)
        && stored.memory_mib == Some(shape.1)
        && stored.disk.as_ref().and_then(|d| d.size_mb) == Some(shape.2)
}
