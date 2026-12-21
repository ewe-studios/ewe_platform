//! Update a scheduler-backed application and check the image before promotion.

use super::{DeployError, GeneratedCloudflareApi};
use crate::deploy::{DeploymentCheckpoint, DeploymentResume};
use crate::generated::workers::{
    public_create_sandbox_rollout_request, public_get_sandbox_rollout_request,
    public_list_sandbox_rollouts_request, CcPublicApplication, CcSandboxApplicationConfiguration,
    CcSandboxRollout, CcSandboxRolloutReadError, CcSandboxRolloutRequest,
    CcSandboxStoredConfiguration, PublicCreateSandboxRolloutArgs, PublicGetSandboxRolloutArgs,
    PublicListSandboxRolloutsArgs,
};

impl GeneratedCloudflareApi {
    pub(super) fn check_rollout_response(
        &self,
        operation: &str,
        resource: &str,
        status: u16,
        success: Option<bool>,
        errors: Option<&[CcSandboxRolloutReadError]>,
    ) -> Result<(), DeployError> {
        let errors = errors.unwrap_or_default();
        if (200..300).contains(&status) && success.unwrap_or(true) && errors.is_empty() {
            return Ok(());
        }
        let detail = super::format_provider_codes(errors.iter().filter_map(|row| row.code));
        Err(self.provider_error(operation, resource, status, &detail))
    }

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
        let ctx = self.upload_context()?;
        let tracker = ctx.get::<DeploymentResume>();
        let saved = if let Some(tracker) = &tracker {
            tracker.snapshot().rollouts.get(&application.name).cloned()
        } else {
            None
        };
        let account_id = self.account_id.clone();
        let application_id = application.id.clone();
        let history = self
            .read_rollout_history(&application_id, tracker.is_some() && saved.is_none())
            .await?;
        let mut active = history
            .iter()
            .filter(|r| matches!(r.status.as_str(), "pending" | "progressing"));
        let current = active.next();
        if tracker.is_some() && active.next().is_some() {
            return Err(super::tracked::conflict(
                "multiple container rollouts are active",
            ));
        }
        if let Some(rollout_id) = saved {
            if current.is_some_and(|active| active.id != rollout_id) {
                return Err(super::tracked::conflict(
                    "the active container rollout identifier changed",
                ));
            }
            return self
                .await_rollout(
                    ctx,
                    &application.name,
                    &desired,
                    &PublicGetSandboxRolloutArgs {
                        account_id,
                        application_id,
                        rollout_id,
                    },
                )
                .await;
        }
        let matching = |rollout: &CcSandboxRollout| {
            rollout.target_configuration.as_ref().is_some_and(|c| {
                c.image == desired.image && c.instance_type == desired.instance_type
            })
        };
        if current.is_none()
            && application
                .configuration
                .as_ref()
                .is_some_and(|c| matches_configuration(c, &desired))
        {
            return Ok(());
        }
        let rollout = if let Some(active) = current {
            if tracker.is_some() || !matching(active) {
                return Err(DeployError::Conflict {
                    message: "another image rollout is active for this application".into(),
                });
            }
            active.clone()
        } else {
            self.run_container_mutation(
                &application.name,
                self.start_rollout(&application_id, desired.clone(), tracker.is_some()),
            )
            .await?
        };
        if let Some(tracker) = tracker {
            if rollout.id.is_empty() {
                return Err(super::tracked::conflict(
                    "Cloudflare omitted the container rollout identifier",
                ));
            }
            tracker
                .checkpoint(DeploymentCheckpoint::Rollout {
                    name: application.name.clone(),
                    id: rollout.id.clone(),
                })
                .await?;
        }
        let args = PublicGetSandboxRolloutArgs {
            account_id,
            application_id,
            rollout_id: rollout.id,
        };
        self.await_rollout(ctx, &application.name, &desired, &args)
            .await
    }

    async fn read_rollout_history(
        &self,
        application_id: &str,
        before_tracked_write: bool,
    ) -> Result<Vec<CcSandboxRollout>, DeployError> {
        let classify = |error| {
            if before_tracked_write {
                super::tracked::classify_mutation_error(error)
            } else {
                error
            }
        };
        let history = public_list_sandbox_rollouts_request(
            self.http.clone(),
            &PublicListSandboxRolloutsArgs {
                account_id: self.account_id.clone(),
                application_id: application_id.to_owned(),
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| {
            classify(self.operation_error("read the container rollouts", application_id, &error))
        })?;
        self.check_rollout_response(
            "read the container rollouts",
            application_id,
            history.status,
            history.body.success,
            history.body.errors.as_deref(),
        )
        .map_err(classify)?;
        Ok(history.body.result)
    }

    async fn start_rollout(
        &self,
        application_id: &str,
        desired: CcSandboxApplicationConfiguration,
        tracked: bool,
    ) -> Result<CcSandboxRollout, DeployError> {
        let request = CcSandboxRolloutRequest {
            description: "Deploy the project container image".into(),
            strategy: "rolling".into(),
            step_percentage: Some(100),
            target_configuration: desired,
        };
        let response = public_create_sandbox_rollout_request(
            self.http.clone(),
            &PublicCreateSandboxRolloutArgs {
                account_id: self.account_id.clone(),
                application_id: application_id.to_owned(),
                body: request,
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| {
            let failure =
                self.operation_error("start the container rollout", application_id, &error);
            if tracked {
                super::tracked::classify_mutation_error(failure)
            } else {
                failure
            }
        })?;
        self.check_response(
            "start the container rollout",
            application_id,
            response.status,
            response.body.success,
            &response.body.errors,
        )?;
        Ok(response.body.result)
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
            })?;
            self.check_rollout_response(
                "check the container rollout",
                &args.rollout_id,
                state.status,
                state.body.success,
                state.body.errors.as_deref(),
            )?;
            let state = state.body.result;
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
pub(super) fn matches_configuration(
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
