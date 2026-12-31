//! Apply and inspect one Worker-wide Access application.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use foundation_context::Ctx;

use crate::deploy::host::StagedWorker;
use crate::deploy::{
    validate, Binding, DeployError, DeploymentApi, DeploymentId, DeploymentPlan,
    PreparedWorkerBundle,
};
use crate::generated::access::{
    access_applications_add_an_application_request,
    access_applications_delete_an_access_application_request,
    access_applications_get_an_access_application_request,
    access_applications_list_access_applications_request,
    access_applications_update_an_access_application_request, AccessAppRequest, AccessAppResponse,
    AccessApplicationsAddAnApplicationArgs, AccessApplicationsDeleteAnAccessApplicationArgs,
    AccessApplicationsGetAnAccessApplicationArgs, AccessApplicationsListAccessApplicationsArgs,
    AccessApplicationsUpdateAnAccessApplicationArgs, AccessDestination, AccessExactEmail,
    AccessExactEmailSelector, AccessPersonalOauthConfiguration, AccessPersonalOauthRegistration,
    AccessPersonalWorkerPolicy, AccessPersonalWorkerRequest, AccessPolicySelector,
    AccessWorkerDestination,
};
use crate::generated::workers::{
    create_worker_request, delete_worker_request, get_worker_request,
    worker_script_get_subdomain_request, worker_script_post_subdomain_request,
    worker_versions_get_version_detail_request, CreateWorkerArgs, CreateWorkerRequest,
    DeleteWorkerArgs, GetWorkerArgs, WorkerScriptGetSubdomainArgs, WorkerScriptPostSubdomainArgs,
    WorkerScriptPostSubdomainRequest, WorkerVersionsGetVersionDetailArgs,
};

use super::GeneratedCloudflareApi;

/// The provider identities recorded for one personal Worker.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PersonalAccessApplication {
    /// Immutable Cloudflare Worker identifier.
    pub worker_tag: String,
    /// Access application identifier.
    pub app_id: String,
    /// Application audience configured on the Worker.
    pub audience: String,
}

/// A successful create operation. Only its caller can release this new reservation.
pub struct PersonalWorkerReservation<'a> {
    api: &'a GeneratedCloudflareApi,
    id: String,
}

impl PersonalWorkerReservation<'_> {
    /// The immutable Worker identifier returned by Cloudflare.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Release this reservation after a failed write or upload. Keep any deployment.
    ///
    /// # Errors
    /// Returns an error if the Worker changed or the provider refuses cleanup.
    pub async fn release_if_empty(self) -> Result<(), DeployError> {
        self.release_confirmed_empty().await.map(|_| ())
    }

    /// Delete the recorded empty reservation and report whether the provider confirmed deletion.
    /// # Errors
    /// Returns an error if the Worker changed or the provider refuses cleanup.
    pub async fn release_confirmed_empty(self) -> Result<bool, DeployError> {
        if self.api.personal_worker_deployed(&self.id).await? {
            return Ok(false);
        }
        let response = delete_worker_request(
            self.api.http.clone(),
            &DeleteWorkerArgs {
                account_id: self.api.account_id.clone(),
                worker_id: self.id.clone(),
            },
            &self.api.base_url,
            Some(self.api.auth()),
        )
        .await
        .map_err(|error| {
            self.api
                .operation_error("release empty personal Worker", &self.id, &error)
        })?;
        self.api.check_response(
            "release empty personal Worker",
            &self.id,
            response.status,
            response.body.success,
            &response.body.errors,
        )?;
        Ok(true)
    }
}

fn valid_worker_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

impl GeneratedCloudflareApi {
    /// Claim this account's Worker name before publishing images or scripts.
    ///
    /// # Errors
    /// An occupied name fails even if another client created it for the same owner.
    pub async fn reserve_personal_worker(
        &self,
    ) -> Result<PersonalWorkerReservation<'_>, DeployError> {
        self.reserve_personal_worker_with_protection(false).await
    }

    /// Reserve a personal Worker with both its public and preview addresses disabled.
    /// # Errors
    /// Returns an error if the provider refuses the reservation.
    pub async fn reserve_protected_personal_worker(
        &self,
    ) -> Result<PersonalWorkerReservation<'_>, DeployError> {
        self.reserve_personal_worker_with_protection(true).await
    }

    async fn reserve_personal_worker_with_protection(
        &self,
        protect: bool,
    ) -> Result<PersonalWorkerReservation<'_>, DeployError> {
        let response = create_worker_request(
            self.http.clone(),
            &CreateWorkerArgs {
                account_id: self.account_id.clone(),
                body: CreateWorkerRequest {
                    name: self.worker_name.clone(),
                    subdomain: protect.then_some(
                        crate::generated::workers::WorkersSandboxCreateSubdomain {
                            enabled: Some(false),
                            previews_enabled: Some(false),
                        },
                    ),
                },
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| match error {
            conflict @ super::ApiError::HttpStatus { code: 409, .. } => self
                .access_operation_error(
                    "reserve personal Worker: the personal Worker name is already occupied",
                    &self.worker_name,
                    &conflict,
                ),
            other => super::tracked::classify_mutation_error(self.operation_error(
                "reserve personal Worker",
                &self.worker_name,
                &other,
            )),
        })?;
        self.check_response(
            "reserve personal Worker",
            &self.worker_name,
            response.status,
            response.body.success,
            &response.body.errors,
        )?;
        let worker = response.body.result;
        if worker.name != self.worker_name
            || !valid_worker_id(&worker.id)
            || worker.deployed_on.is_some()
        {
            return Err(identity_error(
                "the new Worker does not match the reservation",
            ));
        }
        Ok(PersonalWorkerReservation {
            api: self,
            id: worker.id,
        })
    }

    /// Check the immutable identifier before resuming a personal deployment.
    ///
    /// # Errors
    /// Missing and renamed Workers cannot authorize a new upload.
    pub async fn personal_worker_deployed(&self, id: &str) -> Result<bool, DeployError> {
        Ok(self.read_personal_worker(id).await?.deployed_on.is_some())
    }

    /// Confirm that the reserved Worker disables previews before any upload.
    /// A Worker without verified Access coverage must also disable its public address.
    /// # Errors
    /// Returns an error for an unverified Worker or unsafe provider address settings.
    pub async fn verify_personal_address_gate(
        &self,
        id: &str,
        access_verified: bool,
    ) -> Result<(), DeployError> {
        let worker = self.read_personal_worker(id).await?;
        let enabled = worker
            .subdomain
            .get("enabled")
            .and_then(serde_json::Value::as_bool);
        let previews = worker
            .subdomain
            .get("previews_enabled")
            .and_then(serde_json::Value::as_bool);
        if previews != Some(false) || (!access_verified && enabled != Some(false)) {
            return Err(identity_error(
                "the personal Worker has an unverified public or preview address",
            ));
        }
        Ok(())
    }

    async fn read_personal_worker(
        &self,
        id: &str,
    ) -> Result<crate::generated::workers::WorkersWorker, DeployError> {
        if !valid_worker_id(id) {
            return Err(identity_error("invalid personal Worker identifier"));
        }
        let response = get_worker_request(
            self.http.clone(),
            &GetWorkerArgs {
                account_id: self.account_id.clone(),
                worker_id: id.to_owned(),
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| self.operation_error("verify personal Worker", id, &error))?;
        self.check_response(
            "verify personal Worker",
            id,
            response.status,
            response.body.success,
            &response.body.errors,
        )?;
        let worker = response.body.result;
        if worker.id != id || worker.name != self.worker_name {
            return Err(identity_error("the personal Worker identity changed"));
        }
        Ok(worker)
    }

    /// Require this immutable identifier when staging a personal Worker.
    #[must_use]
    pub fn with_personal_worker(&self, id: String) -> Self {
        let mut bound = self.clone();
        bound.personal_worker = Some(id);
        bound
    }

    /// Stage the reserved Worker without giving it an active Access audience.
    ///
    /// The caller must durably reserve the Worker name before this operation.
    /// The project bundle must contain the personal Worker authentication gate.
    ///
    /// # Errors
    /// Returns an error for invalid inputs or when Cloudflare rejects staging.
    pub async fn stage_personal_worker(
        &self,
        ctx: &Ctx,
        plan: &DeploymentPlan,
        bundle: &PreparedWorkerBundle,
    ) -> Result<String, DeployError> {
        let deployment = self.upload_personal_bootstrap(ctx, plan, bundle).await?;
        let expected = self
            .personal_worker
            .as_deref()
            .ok_or_else(|| identity_error("reserve the personal Worker before staging"))?;
        let partial = |source| DeployError::PartialDeployment {
            deployment: deployment.clone(),
            source: Box::new(source),
        };
        if self
            .worker_tag(&plan.worker.name)
            .await
            .map_err(&partial)?
            .as_deref()
            != Some(expected)
        {
            return Err(partial(identity_error(
                "the staged Worker identity changed",
            )));
        }
        self.close_personal_bootstrap(&plan.worker.name, &deployment)
            .await
            .map_err(partial)?;
        Ok(expected.to_owned())
    }

    /// Upload the closed bootstrap and return its receipt for the progress record.
    /// The receipt can identify the initial version or the traffic deployment.
    /// # Errors
    /// Returns an invalid reservation or upload error.
    pub async fn upload_personal_bootstrap(
        &self,
        ctx: &Ctx,
        plan: &DeploymentPlan,
        bundle: &PreparedWorkerBundle,
    ) -> Result<DeploymentId, DeployError> {
        validate(plan)?;
        if self.personal_worker.is_none() {
            return Err(identity_error("reserve the personal Worker before staging"));
        }
        let mut bootstrap = plan.clone();
        bootstrap.secrets.clear();
        bootstrap.routes.clear();
        set_access_bindings(&mut bootstrap, None);
        let StagedWorker::FirstDeployment(deployment) = self
            .stage_prepared_worker(ctx, &bootstrap, bundle, &[])
            .await?
        else {
            return Err(identity_error(
                "the reserved personal Worker is already present",
            ));
        };
        Ok(deployment)
    }

    /// Verify the confirmed bootstrap and keep its address disabled.
    /// # Errors
    /// Returns an error when the recorded bootstrap no longer selects the Worker.
    pub async fn close_personal_bootstrap(
        &self,
        name: &str,
        deployment: &DeploymentId,
    ) -> Result<(), DeployError> {
        if self.personal_worker.is_none() {
            return Err(identity_error(
                "reserve the personal Worker before closing the bootstrap",
            ));
        }
        self.verify_tracked_worker(name).await?;
        self.resolve_initial_deployment(name, deployment).await?;
        self.ensure_personal_url(name, false).await
    }

    /// Prepare a project plan for the saved Access application.
    ///
    /// This only checks the app. An administrator can edit its policies.
    ///
    /// # Errors
    /// Returns an error for an invalid team or an app that does not cover this Worker.
    pub async fn personal_plan(
        &self,
        mut plan: DeploymentPlan,
        team: &str,
        selected: &PersonalAccessApplication,
    ) -> Result<DeploymentPlan, DeployError> {
        if team.is_empty()
            || team.starts_with('-')
            || team.ends_with('-')
            || !team
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        {
            return Err(identity_error("the Access team label is invalid"));
        }
        if self.worker_tag(&plan.worker.name).await?.as_deref() != Some(&selected.worker_tag) {
            return Err(identity_error("the personal Worker identity changed"));
        }
        self.verify_personal_access(selected).await?;
        set_access_bindings(&mut plan, Some((team, &selected.audience)));
        validate(&plan)?;
        Ok(plan)
    }

    /// Enable the provider address only after verifying Worker-wide coverage.
    ///
    /// # Errors
    /// Returns an error if the saved identity changed or address activation failed.
    pub async fn enable_personal_worker(
        &self,
        name: &str,
        selected: &PersonalAccessApplication,
    ) -> Result<(), DeployError> {
        if self.worker_tag(name).await?.as_deref() != Some(&selected.worker_tag) {
            return Err(identity_error("the personal Worker identity changed"));
        }
        self.verify_personal_access(selected).await?;
        self.set_personal_url(name, true).await
    }

    /// Publish only the active version that has the saved Access and owner bindings.
    /// # Errors
    /// Returns an error if the selected version, binding, policy or address cannot be verified.
    pub async fn enable_verified_personal_worker(
        &self,
        name: &str,
        deployment: &DeploymentId,
        staged: Option<&StagedWorker>,
        access: &PersonalAccessApplication,
        owner_bindings: &[(&str, &str)],
        policy: Option<&str>,
    ) -> Result<(), DeployError> {
        let staged =
            staged.ok_or_else(|| identity_error("the verified Worker version is missing"))?;
        let version = match staged {
            StagedWorker::Version(version) | StagedWorker::ExistingDeployment(version) => version,
            StagedWorker::FirstDeployment(_) => {
                return Err(identity_error(
                    "the protected Worker still has only the bootstrap version",
                ));
            }
        };
        self.select_tracked_promotion(name, staged, Some(deployment))
            .await?;
        if self.worker_tag(name).await?.as_deref() != Some(&access.worker_tag) {
            return Err(identity_error("the protected Worker identifier changed"));
        }
        if Some(self.personal_policy_id(access).await?.as_str()) != policy {
            return Err(identity_error("the managed policy identity changed"));
        }
        self.verify_personal_version_bindings(name, version, owner_bindings, access)
            .await?;
        self.ensure_personal_url(name, true).await
    }

    async fn verify_personal_version_bindings(
        &self,
        name: &str,
        version: &str,
        owner_bindings: &[(&str, &str)],
        access: &PersonalAccessApplication,
    ) -> Result<(), DeployError> {
        let response = worker_versions_get_version_detail_request(
            self.http.clone(),
            &WorkerVersionsGetVersionDetailArgs {
                account_id: self.account_id.clone(),
                script_name: name.into(),
                version_id: version.into(),
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| {
            self.operation_error("read the protected Worker bindings", version, &error)
        })?;
        self.check_response(
            "read the protected Worker bindings",
            version,
            response.status,
            response.body.success,
            &response.body.errors,
        )?;
        if response.body.result.id.as_deref() != Some(version) {
            return Err(identity_error(
                "the protected Worker version identifier changed",
            ));
        }
        let bindings = response
            .body
            .result
            .resources
            .get("bindings")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| identity_error("Cloudflare omitted the protected Worker bindings"))?;
        for (name, value) in owner_bindings.iter().copied().chain([
            ("EWE_SANDBOX_ACCESS_MODE", "personal"),
            ("EWE_SANDBOX_ACCESS_APPLICATION", access.app_id.as_str()),
            ("EWE_SANDBOX_ACCESS_AUDIENCE", access.audience.as_str()),
        ]) {
            let mut matching = bindings.iter().filter(|binding| {
                binding.get("name").and_then(serde_json::Value::as_str) == Some(name)
            });
            let valid = matching.next().is_some_and(|binding| {
                binding.get("type").and_then(serde_json::Value::as_str) == Some("plain_text")
                    && binding.get("text").and_then(serde_json::Value::as_str) == Some(value)
            });
            if !valid || matching.next().is_some() {
                return Err(identity_error(
                    "the protected Worker owner or Access binding changed",
                ));
            }
        }
        Ok(())
    }

    async fn ensure_personal_url(&self, name: &str, enabled: bool) -> Result<(), DeployError> {
        let response = worker_script_get_subdomain_request(
            self.http.clone(),
            &WorkerScriptGetSubdomainArgs {
                account_id: self.account_id.clone(),
                script_name: name.into(),
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| {
            self.access_operation_error("read the personal Worker address", name, &error)
        })?;
        self.check_response(
            "read the personal Worker address",
            name,
            response.status,
            response.body.success,
            &response.body.errors,
        )?;
        if response.body.result.enabled == enabled && !response.body.result.previews_enabled {
            return Ok(());
        }
        self.set_personal_url(name, enabled).await
    }

    /// Read the immutable tag of one Worker. Access uses this tag as its destination.
    ///
    /// # Errors
    /// Returns an error if Cloudflare refuses the read or omits the immutable tag.
    pub async fn worker_tag(&self, name: &str) -> Result<Option<String>, DeployError> {
        self.list_scripts()
            .await?
            .into_iter()
            .find(|worker| worker.id.as_deref() == Some(name))
            .map(|worker| {
                worker
                    .tag
                    .filter(|tag| !tag.is_empty())
                    .ok_or_else(|| identity_error("Cloudflare returned no immutable Worker tag"))
            })
            .transpose()
    }

    /// Create protection for all addresses of the given Worker.
    ///
    /// # Errors
    /// Returns an error if the application cannot be created or verified.
    pub async fn create_personal_access(
        &self,
        name: &str,
        worker_tag: &str,
        email: &str,
    ) -> Result<PersonalAccessApplication, DeployError> {
        self.create_personal_access_for_emails(name, worker_tag, &[email.to_owned()])
            .await
    }

    /// Create protection for all addresses of the given Worker for exact email addresses.
    ///
    /// # Errors
    /// Returns an error if an email is invalid or if the application cannot be created or verified.
    pub async fn create_personal_access_for_emails(
        &self,
        name: &str,
        worker_tag: &str,
        emails: &[String],
    ) -> Result<PersonalAccessApplication, DeployError> {
        let selected = self
            .create_personal_access_unverified_for_emails(name, worker_tag, emails)
            .await?;
        self.verify_personal_access(&selected).await?;
        Ok(selected)
    }

    /// Create a scoped Access application and return its confirmed ID before a follow-up read.
    /// # Errors
    /// Returns an error if Cloudflare refuses creation or reports an unexpected identity.
    pub async fn create_personal_access_unverified(
        &self,
        name: &str,
        worker_tag: &str,
        email: &str,
    ) -> Result<PersonalAccessApplication, DeployError> {
        self.create_personal_access_unverified_for_emails(name, worker_tag, &[email.to_owned()])
            .await
    }

    /// Create a scoped Access application for exact email addresses before a follow-up read.
    ///
    /// # Errors
    /// Returns an error if an email is invalid or Cloudflare refuses creation.
    pub async fn create_personal_access_unverified_for_emails(
        &self,
        name: &str,
        worker_tag: &str,
        emails: &[String],
    ) -> Result<PersonalAccessApplication, DeployError> {
        let body = build_personal_worker_access_request(name, worker_tag, emails)?;
        let response = access_applications_add_an_application_request(
            self.http.clone(),
            &AccessApplicationsAddAnApplicationArgs {
                account_id: self.account_id.clone(),
                body,
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| {
            super::tracked::classify_mutation_error(self.access_operation_error(
                "create the Access application",
                name,
                &error,
            ))
        })?;
        self.check_response(
            "create the Access application",
            name,
            response.status,
            response.body.success,
            &response.body.errors,
        )?;
        confirmed_application(response.body.result, worker_tag)
    }

    /// Create or reconcile a scoped Access application for one published Worker tag.
    ///
    /// # Errors
    /// Returns an error if the inputs are invalid, an existing app targets another Worker, or Cloudflare refuses the change.
    pub async fn ensure_worker_access(
        &self,
        name: &str,
        worker_tag: &str,
        emails: &[String],
    ) -> Result<PersonalAccessApplication, DeployError> {
        let body = build_personal_worker_access_request(name, worker_tag, emails)?;
        let existing = self.list_personal_access(name).await?;
        let selected = match existing.len() {
            0 => {
                let response = access_applications_add_an_application_request(
                    self.http.clone(),
                    &AccessApplicationsAddAnApplicationArgs {
                        account_id: self.account_id.clone(),
                        body,
                    },
                    &self.base_url,
                    Some(self.auth()),
                )
                .await
                .map_err(|error| {
                    super::tracked::classify_mutation_error(self.access_operation_error(
                        "create the Access application",
                        name,
                        &error,
                    ))
                })?;
                self.check_response(
                    "create the Access application",
                    name,
                    response.status,
                    response.body.success,
                    &response.body.errors,
                )?;
                confirmed_application(response.body.result, worker_tag)?
            }
            1 => {
                let current = confirmed_application(existing.into_iter().next(), worker_tag)?;
                let response = access_applications_update_an_access_application_request(
                    self.http.clone(),
                    &AccessApplicationsUpdateAnAccessApplicationArgs {
                        account_id: self.account_id.clone(),
                        app_id: current.app_id.clone(),
                        body,
                    },
                    &self.base_url,
                    Some(self.auth()),
                )
                .await
                .map_err(|error| {
                    super::tracked::classify_mutation_error(self.access_operation_error(
                        "update the Access application",
                        &current.app_id,
                        &error,
                    ))
                })?;
                self.check_response(
                    "update the Access application",
                    &current.app_id,
                    response.status,
                    response.body.success,
                    &response.body.errors,
                )?;
                let updated = confirmed_application(response.body.result, worker_tag)?;
                if updated.app_id != current.app_id {
                    return Err(identity_error("the Access application identifier changed"));
                }
                updated
            }
            _ => {
                return Err(identity_error(
                    "multiple Access applications match the Worker",
                ));
            }
        };
        self.verify_personal_access(&selected).await?;
        Ok(selected)
    }

    /// Delete one Access application by identifier. Treat a missing application as deleted.
    ///
    /// # Errors
    /// Returns an error if the identifier is empty or Cloudflare refuses the deletion.
    pub async fn delete_access_application(&self, app_id: &str) -> Result<(), DeployError> {
        if app_id.trim().is_empty() {
            return Err(DeployError::InvalidPlan {
                field: "access.app_id".into(),
                reason: "the Access application identifier is empty".into(),
            });
        }
        let result = access_applications_delete_an_access_application_request(
            self.http.clone(),
            &AccessApplicationsDeleteAnAccessApplicationArgs {
                account_id: self.account_id.clone(),
                app_id: app_id.to_owned(),
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await;
        match result {
            Ok(response) => self.check_response(
                "delete the Access application",
                app_id,
                response.status,
                response.body.success,
                &response.body.errors,
            ),
            Err(super::ApiError::HttpStatus { code: 404, .. }) => Ok(()),
            Err(error) => {
                Err(self.access_operation_error("delete the Access application", app_id, &error))
            }
        }
    }

    /// Delete every Worker-scoped Access application that matches one exact workload script name.
    ///
    /// # Errors
    /// Returns an error if a matched application targets a different Worker or deletion fails.
    pub async fn delete_worker_access_applications(&self, name: &str) -> Result<(), DeployError> {
        let applications = self.list_personal_access(name).await?;
        if applications.is_empty() {
            return Ok(());
        }
        let worker_tag = self.worker_tag(name).await?;
        for app in applications {
            let AccessAppResponse::AccessPersonalWorkerResponse(candidate) = app else {
                return Err(identity_error(
                    "the matched Access application has an unexpected type",
                ));
            };
            let [AccessDestination::AccessWorkerDestination(destination)] =
                candidate.destinations.as_slice()
            else {
                return Err(identity_error(
                    "the matched Access application does not target one Worker",
                ));
            };
            if destination.r#type != "worker"
                || destination.worker_id.is_empty()
                || candidate.id.is_empty()
            {
                return Err(identity_error(
                    "the matched Access application has an invalid Worker destination",
                ));
            }
            if let Some(expected_tag) = worker_tag.as_deref() {
                if destination.worker_id != expected_tag {
                    return Err(identity_error(
                        "the matched Access application protects a different Worker",
                    ));
                }
            }
            self.delete_access_application(&candidate.id).await?;
        }
        Ok(())
    }

    /// Check whether the selected account permits listing Access applications.
    ///
    /// # Errors
    /// Returns a provider error if the read fails. This check uses no token policy access.
    pub async fn check_personal_access(&self, name: &str) -> Result<(), DeployError> {
        self.list_personal_access(name).await.map(|_| ())
    }

    /// Verify that no Access application occupies the proposed fresh name.
    ///
    /// # Errors
    /// Returns an error if the read fails or the exact name is occupied.
    pub async fn check_personal_access_name(&self, name: &str) -> Result<(), DeployError> {
        if !self.list_personal_access(name).await?.is_empty() {
            return Err(identity_error(
                "an Access application already occupies the personal name",
            ));
        }
        Ok(())
    }

    async fn list_personal_access(
        &self,
        name: &str,
    ) -> Result<Vec<AccessAppResponse>, DeployError> {
        let response = access_applications_list_access_applications_request(
            self.http.clone(),
            &AccessApplicationsListAccessApplicationsArgs {
                account_id: self.account_id.clone(),
                name: Some(name.to_owned()),
                exact: Some(true),
                ..Default::default()
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| self.access_operation_error("list Access applications", name, &error))?;
        self.check_response(
            "list Access applications",
            name,
            response.status,
            response.body.success,
            &response.body.errors,
        )?;
        Ok(response.body.result.unwrap_or_default())
    }

    pub(super) fn access_operation_error(
        &self,
        operation: &str,
        resource: &str,
        error: &super::ApiError,
    ) -> DeployError {
        match self.operation_error(operation, resource, error) {
            DeployError::Api {
                status: 409,
                message,
            } => DeployError::Conflict {
                message: format!("HTTP 409: {message}"),
            },
            error => error,
        }
    }

    /// Recover the Access application of a reserved Worker after an interrupted create.
    ///
    /// # Errors
    /// Returns an error if the provider read fails or access ownership is ambiguous.
    pub async fn recover_personal_access(
        &self,
        name: &str,
        worker_tag: &str,
    ) -> Result<Option<PersonalAccessApplication>, DeployError> {
        let applications = self.list_personal_access(name).await?;
        let mut selected = None;
        for app in applications {
            let AccessAppResponse::AccessPersonalWorkerResponse(ref candidate) = app else {
                return Err(identity_error(
                    "the reserved Access application has an unexpected type",
                ));
            };
            let attaches_worker = candidate.destinations.iter().any(|destination| {
                matches!(destination, AccessDestination::AccessWorkerDestination(destination)
                    if destination.worker_id == worker_tag)
            });
            if !attaches_worker {
                return Err(identity_error(
                    "the reserved Access application protects a different Worker",
                ));
            }
            if selected.is_some() {
                return Err(identity_error(
                    "multiple Access applications match the Worker",
                ));
            }
            selected = Some(confirmed_application(Some(app), worker_tag)?);
        }
        if let Some(selected) = &selected {
            self.verify_personal_access(selected).await?;
        }
        Ok(selected)
    }

    /// Read the saved app and verify its destination, audience, and Managed OAuth mode.
    ///
    /// # Errors
    /// Returns an error for an absent application or changed identity.
    pub async fn verify_personal_access(
        &self,
        selected: &PersonalAccessApplication,
    ) -> Result<(), DeployError> {
        let response = access_applications_get_an_access_application_request(
            self.http.clone(),
            &AccessApplicationsGetAnAccessApplicationArgs {
                account_id: self.account_id.clone(),
                app_id: selected.app_id.clone(),
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| {
            self.access_operation_error("read the Access application", &selected.app_id, &error)
        })?;
        self.check_response(
            "read the Access application",
            &selected.app_id,
            response.status,
            response.body.success,
            &response.body.errors,
        )?;
        let actual = confirmed_application(response.body.result, &selected.worker_tag)?;
        if &actual != selected {
            return Err(identity_error("the Access application identity changed"));
        }
        Ok(())
    }

    async fn set_personal_url(&self, name: &str, enabled: bool) -> Result<(), DeployError> {
        let response = worker_script_post_subdomain_request(
            self.http.clone(),
            &WorkerScriptPostSubdomainArgs {
                account_id: self.account_id.clone(),
                script_name: name.to_string(),
                body: WorkerScriptPostSubdomainRequest {
                    enabled,
                    previews_enabled: Some(false),
                },
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| {
            self.access_operation_error("set the personal Worker address", name, &error)
        })?;
        self.check_response(
            "set the personal Worker address",
            name,
            response.status,
            response.body.success,
            &response.body.errors,
        )
    }
}

fn set_access_bindings(plan: &mut DeploymentPlan, audience: Option<(&str, &str)>) {
    const MODE: &str = "EWE_SANDBOX_ACCESS_MODE";
    const TEAM: &str = "EWE_SANDBOX_ACCESS_TEAM";
    const AUDIENCE: &str = "EWE_SANDBOX_ACCESS_AUDIENCE";
    plan.bindings
        .retain(|binding| !matches!(binding.name(), MODE | TEAM | AUDIENCE));
    plan.bindings.push(Binding::PlainText {
        name: MODE.into(),
        value: "personal".into(),
    });
    if let Some((team, audience)) = audience {
        plan.bindings.extend([
            Binding::PlainText {
                name: TEAM.into(),
                value: team.into(),
            },
            Binding::PlainText {
                name: AUDIENCE.into(),
                value: audience.into(),
            },
        ]);
    }
}

fn confirmed_application(
    response: Option<AccessAppResponse>,
    worker_tag: &str,
) -> Result<PersonalAccessApplication, DeployError> {
    if let Some(AccessAppResponse::AccessPersonalWorkerResponse(app)) = response {
        let exact_destination = matches!(
            app.destinations.as_slice(),
            [AccessDestination::AccessWorkerDestination(destination)]
                if destination.r#type == "worker" && destination.worker_id == worker_tag
        );
        if app.r#type == "self_hosted"
            && exact_destination
            && !app.aud.is_empty()
            && !app.id.is_empty()
            && app.oauth_configuration.and_then(|oauth| oauth.enabled) == Some(true)
        {
            return Ok(PersonalAccessApplication {
                worker_tag: worker_tag.into(),
                app_id: app.id,
                audience: app.aud,
            });
        }
    }
    Err(identity_error(
        "Access does not protect exactly the selected Worker with Managed OAuth",
    ))
}

fn build_personal_worker_access_request(
    name: &str,
    worker_tag: &str,
    emails: &[String],
) -> Result<AccessAppRequest, DeployError> {
    if name.trim().is_empty() {
        return Err(DeployError::InvalidPlan {
            field: "access.name".into(),
            reason: "the Access application name is empty".into(),
        });
    }
    if worker_tag.trim().is_empty() {
        return Err(DeployError::InvalidPlan {
            field: "access.worker_tag".into(),
            reason: "the Worker tag is empty".into(),
        });
    }
    let normalized = normalize_exact_emails(emails)?;
    Ok(AccessAppRequest::AccessPersonalWorkerRequest(
        AccessPersonalWorkerRequest {
            r#type: "self_hosted".into(),
            name: name.into(),
            destinations: vec![AccessDestination::AccessWorkerDestination(
                AccessWorkerDestination {
                    r#type: "worker".into(),
                    worker_id: worker_tag.into(),
                },
            )],
            oauth_configuration: AccessPersonalOauthConfiguration {
                enabled: true,
                dynamic_client_registration: AccessPersonalOauthRegistration {
                    enabled: true,
                    allow_any_on_loopback: true,
                },
            },
            policies: vec![AccessPersonalWorkerPolicy {
                decision: "allow".into(),
                name: "Initial access".into(),
                include: normalized
                    .into_iter()
                    .map(|email| {
                        AccessPolicySelector::AccessExactEmailSelector(AccessExactEmailSelector {
                            email: AccessExactEmail { email },
                        })
                    })
                    .collect(),
            }],
        },
    ))
}

fn normalize_exact_emails(emails: &[String]) -> Result<Vec<String>, DeployError> {
    if emails.is_empty() {
        return Err(DeployError::InvalidPlan {
            field: "access.allow_emails".into(),
            reason: "supply at least one exact email address for Cloudflare Access".into(),
        });
    }
    let mut normalized = BTreeSet::new();
    for raw in emails {
        let email = raw.trim().to_ascii_lowercase();
        if !GeneratedCloudflareApi::is_exact_personal_email(&email) {
            return Err(DeployError::InvalidPlan {
                field: "access.allow_emails".into(),
                reason: "each Cloudflare Access entry must be an exact email address".into(),
            });
        }
        normalized.insert(email);
    }
    Ok(normalized.into_iter().collect())
}

pub(super) fn identity_error(reason: &str) -> DeployError {
    DeployError::Conflict {
        message: reason.into(),
    }
}
