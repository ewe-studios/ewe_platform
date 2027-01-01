//! The `DeploymentApi` over the generated Cloudflare application programming
//! interface (API) calls.
//!
//! The container application create and update calls, the Worker version
//! upload, the routes, the traffic switch and the deployment state use the
//! generated functions of `foundation_cloudflare_workers`.

use std::path::Path;
use std::time::Duration;

use foundation_auth::server_credential::Secret;
use foundation_context::Ctx;
use foundation_deployment::providers::common::ApiError;
use foundation_deployment::providers::common::{MultipartBody, MultipartPart};
use foundation_netio::DynNetClient;
use foundation_netio::PreparedRequestBuilder;
use serde_json::{json, Value};

use crate::deploy::host::{DeployFuture, DeploymentApi, Promotion, StagedWorker};
use crate::deploy::plan::{
    Binding, ContainerDeployment, DeploymentPlan, DoMigration, Route, WorkerDeployment,
};
use crate::deploy::{validate, DeployError, DeploymentId, DeploymentStatus, PreparedWorkerBundle};
use crate::generated::workers::{
    generate_image_registry_credentials_request, public_create_application_request,
    public_list_applications_request, public_update_application_request,
    worker_deployments_create_deployment_request, worker_deployments_delete_deployment_request,
    worker_deployments_get_deployment_request, worker_put_script_secret_request,
    worker_routes_create_route_request, worker_script_delete_worker_request,
    worker_script_list_workers_request, worker_script_post_subdomain_request,
    worker_script_upload_worker_module_request, worker_subdomain_get_subdomain_request,
    worker_versions_upload_version_request, CcAccountRegistryToken, CcCreateApplicationRequest,
    CcDurableObjectsConfigurationScriptAndClass, CcImageRegistryCredentialsConfiguration,
    CcPublicApplication, CcSandboxApplicationConfiguration, CcUpdateApplicationRequest,
    GenerateImageRegistryCredentialsArgs, PublicCreateApplicationArgs, PublicListApplicationsArgs,
    PublicUpdateApplicationArgs, WorkerDeploymentsCreateDeploymentArgs,
    WorkerDeploymentsDeleteDeploymentArgs, WorkerDeploymentsGetDeploymentArgs,
    WorkerPutScriptSecretArgs, WorkerRoutesCreateRouteArgs, WorkerScriptDeleteWorkerArgs,
    WorkerScriptListWorkersArgs, WorkerScriptPostSubdomainArgs, WorkerScriptPostSubdomainRequest,
    WorkerScriptUploadWorkerModuleArgs, WorkerSubdomainGetSubdomainArgs,
    WorkerVersionsUploadVersionArgs, WorkersDeploymentRequest, WorkersDeploymentVersion,
    WorkersLimits, WorkersRouteRequest,
};

#[cfg(feature = "cloudflare_access")]
mod personal_access;
#[cfg(feature = "cloudflare_access")]
mod personal_grant;
mod rollouts;
mod tracked;
#[cfg(feature = "cloudflare_access")]
pub use personal_access::{PersonalAccessApplication, PersonalWorkerReservation};
pub use tracked::WorkerContentDigest;

/// The generated calls of the Cloudflare API.
#[derive(Clone)]
pub struct GeneratedCloudflareApi {
    http: DynNetClient,
    account_id: String,
    worker_name: String,
    base_url: String,
    token: Secret,
    #[cfg(feature = "cloudflare_access")]
    personal_worker: Option<String>,
    defer_public_address: bool,
    upload_context: Option<Ctx>,
    rollout_timeout: Duration,
    rollout_interval: Duration,
}

impl GeneratedCloudflareApi {
    /// A host over one transport, account, Worker and API token.
    #[must_use]
    pub fn new(
        http: DynNetClient,
        account_id: impl Into<String>,
        worker_name: impl Into<String>,
        base_url: impl Into<String>,
        token: Secret,
    ) -> Self {
        Self {
            http,
            account_id: account_id.into(),
            worker_name: worker_name.into(),
            base_url: base_url.into(),
            token,
            #[cfg(feature = "cloudflare_access")]
            personal_worker: None,
            defer_public_address: false,
            upload_context: None,
            rollout_timeout: Duration::from_secs(600),
            rollout_interval: Duration::from_secs(2),
        }
    }

    /// Set the container rollout deadline and poll interval.
    /// The default deadline follows the ten-minute Kubernetes Deployment progress deadline.
    /// The default polling interval is two seconds.
    #[must_use]
    pub fn with_rollout_timing(mut self, timeout: Duration, interval: Duration) -> Self {
        self.rollout_timeout = timeout;
        self.rollout_interval = interval;
        self
    }

    /// Set the context for direct version and staging calls.
    #[must_use]
    pub fn with_upload_context(mut self, ctx: Ctx) -> Self {
        self.upload_context = Some(ctx);
        self
    }

    fn upload_context(&self) -> Result<&Ctx, DeployError> {
        self.upload_context
            .as_ref()
            .ok_or_else(|| DeployError::HostNotConfigured {
                entry: "Worker upload context".to_string(),
            })
    }

    /// The `Authorization` header of one request.
    fn auth(&self) -> impl FnOnce(&mut PreparedRequestBuilder) + '_ {
        let token = self.token.expose().to_string();
        move |builder: &mut PreparedRequestBuilder| {
            builder.set_bearer_token(&token);
            builder.disable_redirects();
        }
    }

    /// Check access to the account and its public Worker address before deployment.
    ///
    /// # Errors
    /// Returns an error if the account is inaccessible or has no configured subdomain.
    pub async fn check_account(&self) -> Result<(), DeployError> {
        self.account_worker_url().await.map(|_| ())
    }

    /// Read the configured account address for this Worker.
    ///
    /// # Errors
    /// Returns an error if the account is inaccessible or has no configured subdomain.
    pub async fn account_worker_url(&self) -> Result<String, DeployError> {
        self.workers_dev_url(&self.worker_name).await
    }

    /// Report whether the named application has a healthy container placement.
    ///
    /// # Errors
    /// Returns an error if Cloudflare refuses the application lookup.
    pub async fn container_ready(&self, name: &str) -> Result<bool, DeployError> {
        Ok(self.application(name).await?.is_some_and(|application| {
            application
                .health
                .and_then(|health| health.instances)
                .and_then(|instances| instances.healthy)
                .is_some_and(|healthy| healthy > 0)
        }))
    }

    /// Read the container application identifier for a configured name.
    ///
    /// # Errors
    /// Returns an error if the account API refuses the lookup.
    pub async fn container_application_id(
        &self,
        name: &str,
    ) -> Result<Option<String>, DeployError> {
        Ok(self
            .application(name)
            .await?
            .map(|application| application.id))
    }

    /// Read the identifier of a Worker in the current account.
    ///
    /// # Errors
    /// Returns an error if the account API refuses the lookup.
    pub async fn worker_id(&self, name: &str) -> Result<Option<String>, DeployError> {
        Ok(self
            .list_scripts()
            .await?
            .into_iter()
            .filter_map(|worker| worker.id)
            .find(|id| id == name))
    }

    /// Remove the script bound when this account client was configured.
    /// # Errors
    /// Returns a provider error when the existing script cannot be removed.
    pub async fn delete_configured_script(&self) -> Result<(), DeployError> {
        let result = worker_script_delete_worker_request(
            self.http.clone(),
            &WorkerScriptDeleteWorkerArgs {
                account_id: self.account_id.clone(),
                script_name: self.worker_name.clone(),
                force: None,
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await;
        match result {
            Ok(response) => self.check_response(
                "delete a Worker candidate",
                &self.worker_name,
                response.status,
                response.body.success,
                &response.body.errors,
            ),
            Err(ApiError::HttpStatus { code: 404, .. }) => Ok(()),
            Err(error) => {
                Err(self.operation_error("delete a Worker candidate", &self.worker_name, &error))
            }
        }
    }

    /// Request short-lived credentials for a registry in this account.
    ///
    /// # Errors
    /// Returns a provider error if the credentials cannot be issued.
    pub async fn registry_credentials(
        &self,
        domain: &str,
        body: CcImageRegistryCredentialsConfiguration,
    ) -> Result<CcAccountRegistryToken, DeployError> {
        let response = generate_image_registry_credentials_request(
            self.http.clone(),
            &GenerateImageRegistryCredentialsArgs {
                account_id: self.account_id.clone(),
                domain: domain.to_owned(),
                body,
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| {
            self.operation_error("generate container registry credentials", domain, &error)
        })?;
        self.check_response(
            "generate container registry credentials",
            domain,
            response.status,
            response.body.success,
            &response.body.errors,
        )?;
        Ok(response.body.result)
    }

    /// Read the named application's configuration and placement counts from Cloudflare.
    ///
    /// # Errors
    /// Returns an error if the provider refuses the lookup.
    pub async fn application(
        &self,
        name: &str,
    ) -> Result<Option<CcPublicApplication>, DeployError> {
        let list = public_list_applications_request(
            self.http.clone(),
            &PublicListApplicationsArgs {
                account_id: self.account_id.clone(),
                name: Some(name.to_string()),
                image: None,
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| self.operation_error("list container applications", name, &error))?;
        self.check_response(
            "list container applications",
            name,
            list.status,
            list.body.success,
            &list.body.errors,
        )?;
        let mut selected = list
            .body
            .result
            .into_iter()
            .filter(|entry| entry.name == name);
        let application = selected.next();
        if selected.next().is_some() {
            return Err(tracked::conflict(
                "multiple container applications match the selected name",
            ));
        }
        Ok(application)
    }

    async fn apply_container_selection(
        &self,
        worker_name: &str,
        container: &ContainerDeployment,
        tag: &str,
        existing: Option<CcPublicApplication>,
    ) -> Result<Option<CcPublicApplication>, DeployError> {
        let configuration = CcSandboxApplicationConfiguration {
            image: tag.to_owned(),
            instance_type: Some(container.instance_type.clone()),
        };
        let max_instances = Some(i64::from(container.max_instances));
        if let Some(application) = existing {
            self.roll_out_image(&application, configuration).await?;
            if application.max_instances == max_instances {
                return Ok(Some(application));
            }
            return self
                .run_container_mutation(&container.name, async {
                    let response = public_update_application_request(
                        self.http.clone(),
                        &PublicUpdateApplicationArgs {
                            account_id: self.account_id.clone(),
                            application_id: application.id.clone(),
                            body: CcUpdateApplicationRequest {
                                configuration: None,
                                max_instances,
                            },
                        },
                        &self.base_url,
                        Some(self.auth()),
                    )
                    .await
                    .map_err(|error| {
                        self.container_mutation_error(
                            "update the container application",
                            &application.id,
                            &error,
                        )
                    })?;
                    self.check_response(
                        "update the container application",
                        &application.id,
                        response.status,
                        response.body.success,
                        &response.body.errors,
                    )?;
                    Ok(response.body.result.or(Some(application)))
                })
                .await;
        }

        self.run_container_mutation(&container.name, async {
            let response = public_create_application_request(
                self.http.clone(),
                &PublicCreateApplicationArgs {
                    account_id: self.account_id.clone(),
                    body: CcCreateApplicationRequest {
                        name: container.name.clone(),
                        configuration,
                        durable_objects: CcDurableObjectsConfigurationScriptAndClass {
                            class_name: container.class_name.clone(),
                            script_name: worker_name.to_owned(),
                        },
                        instances: Some(0),
                        scheduling_policy: "default".to_string(),
                        max_instances,
                    },
                },
                &self.base_url,
                Some(self.auth()),
            )
            .await
            .map_err(|error| {
                self.container_mutation_error(
                    "create the container application",
                    &container.name,
                    &error,
                )
            })?;
            self.check_response(
                "create the container application",
                &container.name,
                response.status,
                response.body.success,
                &response.body.errors,
            )?;
            Ok(response.body.result)
        })
        .await
    }

    fn container_mutation_error(
        &self,
        operation: &str,
        resource: &str,
        error: &ApiError,
    ) -> DeployError {
        let failure = self.operation_error(operation, resource, error);
        if self
            .upload_context
            .as_ref()
            .is_some_and(|ctx| ctx.get::<crate::deploy::DeploymentResume>().is_some())
        {
            tracked::classify_mutation_error(failure)
        } else {
            failure
        }
    }

    async fn create_worker_deployment(
        &self,
        worker_name: &str,
        version: &str,
    ) -> Result<DeploymentId, DeployError> {
        let response = worker_deployments_create_deployment_request(
            self.http.clone(),
            &WorkerDeploymentsCreateDeploymentArgs {
                account_id: self.account_id.clone(),
                script_name: worker_name.to_owned(),
                force: None,
                body: WorkersDeploymentRequest {
                    strategy: "percentage".to_string(),
                    versions: vec![WorkersDeploymentVersion {
                        version_id: version.to_owned(),
                        percentage: 100.0,
                    }],
                },
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| self.operation_error("promote the Worker version", worker_name, &error))?;
        self.check_response(
            "promote the Worker version",
            worker_name,
            response.status,
            response.body.success,
            &response.body.errors,
        )?;
        let deployment = response.body.result;
        if deployment.id.is_empty() {
            return Err(tracked::conflict(
                "Cloudflare omitted the Worker deployment identifier",
            ));
        }
        Ok(DeploymentId::new(deployment.id))
    }

    async fn workers_dev_url(&self, worker_name: &str) -> Result<String, DeployError> {
        let result = worker_subdomain_get_subdomain_request(
            self.http.clone(),
            &WorkerSubdomainGetSubdomainArgs {
                account_id: self.account_id.clone(),
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| {
            self.operation_error("read the account Worker subdomain", worker_name, &error)
        })?;
        self.check_response(
            "read the account Worker subdomain",
            worker_name,
            result.status,
            result.body.success,
            &result.body.errors,
        )?;
        let subdomain = result.body.result.subdomain;
        if subdomain.is_empty() {
            return Err(DeployError::Api {
                status: 0,
                message: "the Cloudflare account has no workers.dev subdomain".to_string(),
            });
        }
        Ok(format!("https://{worker_name}.{subdomain}.workers.dev"))
    }

    async fn promoted_worker_url(&self, worker_name: &str) -> Result<String, DeployError> {
        let result = worker_subdomain_get_subdomain_request(
            self.http.clone(),
            &WorkerSubdomainGetSubdomainArgs {
                account_id: self.account_id.clone(),
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await;
        let operation = "read the account Worker subdomain";
        let subdomain = match result {
            Ok(response) => {
                self.check_response(
                    operation,
                    worker_name,
                    response.status,
                    response.body.success,
                    &response.body.errors,
                )?;
                response.body.result.subdomain
            }
            Err(ApiError::HttpStatus { code: 404, .. }) => String::new(),
            Err(error) => return Err(self.operation_error(operation, worker_name, &error)),
        };
        if subdomain.is_empty() {
            Ok(format!("https://{worker_name}.workers.dev"))
        } else {
            Ok(format!("https://{worker_name}.{subdomain}.workers.dev"))
        }
    }

    async fn list_scripts(
        &self,
    ) -> Result<Vec<crate::generated::workers::WorkersScriptResponse>, DeployError> {
        let response = worker_script_list_workers_request(
            self.http.clone(),
            &WorkerScriptListWorkersArgs {
                account_id: self.account_id.clone(),
                tags: None,
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| self.operation_error("read Worker state", &self.worker_name, &error))?;
        self.check_response(
            "read Worker state",
            &self.worker_name,
            response.status,
            response.body.success,
            &response.body.errors,
        )?;
        Ok(response.body.result)
    }

    fn staged_metadata(
        plan: &DeploymentPlan,
        main_module: &str,
        secrets: &[(String, Secret)],
        first: bool,
    ) -> Value {
        let migrations = if first {
            plan.migrations.as_slice()
        } else {
            &[]
        };
        let mut metadata =
            Self::version_metadata(&plan.worker, main_module, &plan.bindings, migrations);
        if let Some(bindings) = metadata["bindings"].as_array_mut() {
            bindings.extend(secrets.iter().map(|(name, value)| {
                json!({"type": "secret_text", "name": name, "text": value.expose()})
            }));
        }
        if !plan.containers.is_empty() {
            metadata["containers"] = Value::Array(plan.containers.iter().map(|container|
                json!({"name": container.name, "class_name": container.class_name})
            ).collect());
        }
        metadata
    }

    /// The JSON metadata of one Worker version upload.
    fn version_metadata(
        worker: &WorkerDeployment,
        main_module: &str,
        bindings: &[Binding],
        migrations: &[DoMigration],
    ) -> Value {
        let mut metadata = json!({
            "main_module": main_module,
            "compatibility_date": worker.compatibility_date,
            "bindings": bindings.iter().map(binding_json).collect::<Vec<_>>(),
        });
        if let Some(cpu_ms) = worker.cpu_ms {
            metadata["limits"] = json!(WorkersLimits {
                cpu_ms: Some(i64::from(cpu_ms)),
            });
        }
        if let Some(last) = migrations.last() {
            metadata["migrations"] = json!({
                "new_tag": last.tag,
                "steps": migrations.iter().map(migration_json).collect::<Vec<_>>(),
            });
        }
        metadata
    }

    async fn stage_modules(
        &self,
        plan: &DeploymentPlan,
        bundle: Option<&PreparedWorkerBundle>,
        secrets: &[(String, Secret)],
        ctx: &Ctx,
    ) -> Result<StagedWorker, DeployError> {
        let script_name = plan.worker.name.clone();
        let scripts = self.list_scripts().await?;
        let previous = scripts
            .iter()
            .find(|script| script.id.as_deref() == Some(script_name.as_str()));
        #[cfg(feature = "cloudflare_access")]
        let previous = if let Some(expected) = self.personal_worker.as_deref() {
            if script_name != self.worker_name
                || previous.is_some_and(|script| script.tag.as_deref() != Some(expected))
            {
                return Err(personal_access::identity_error(
                    "the personal Worker identity changed",
                ));
            }
            if self.personal_worker_deployed(expected).await? {
                Some(previous.ok_or_else(|| {
                    personal_access::identity_error("the deployed Worker is missing")
                })?)
            } else {
                // An empty reservation still needs the first upload and its migrations.
                if previous.is_some_and(|script| {
                    script.deployment_id.is_some() || script.migration_tag.is_some()
                }) {
                    return Err(personal_access::identity_error(
                        "the reserved Worker already has a deployment",
                    ));
                }
                None
            }
        } else {
            previous
        };
        let desired_tag = plan.migrations.last().map(|step| step.tag.as_str());
        if previous.is_some_and(|script| script.migration_tag.as_deref() != desired_tag) {
            return Err(DeployError::Conflict {
                message: "the live Worker has a different Durable Object migration tag".to_string(),
            });
        }
        let native_main;
        let main_module = if let Some(bundle) = bundle {
            bundle.main_module.as_str()
        } else {
            native_main = main_name(&plan.worker.main);
            native_main.as_str()
        };
        let metadata = Self::staged_metadata(plan, main_module, secrets, previous.is_none());
        let body = match bundle {
            Some(bundle) => prepared_worker_parts(bundle, &metadata),
            None => worker_parts(&plan.worker, &metadata)?,
        };
        let body = worker_upload_body(body, ctx)?;
        let tracked =
            self.defer_public_address || ctx.get::<crate::deploy::DeploymentResume>().is_some();
        if previous.is_some() {
            self.upload_staged_version(&script_name, &body, tracked)
                .await
        } else {
            self.upload_first_deployment(&script_name, &body, tracked)
                .await
        }
    }

    async fn upload_staged_version(
        &self,
        script_name: &str,
        body: &MultipartBody,
        tracked: bool,
    ) -> Result<StagedWorker, DeployError> {
        let response = worker_versions_upload_version_request(
            self.http.clone(),
            &WorkerVersionsUploadVersionArgs {
                account_id: self.account_id.clone(),
                script_name: script_name.to_owned(),
                bindings_inherit: None,
            },
            &self.base_url,
            body,
            Some(self.auth()),
        )
        .await
        .map_err(|error| {
            if tracked {
                tracked::classify_mutation_error(self.operation_error(
                    "upload Worker version",
                    script_name,
                    &error,
                ))
            } else {
                self.operation_error("upload Worker version", script_name, &error)
            }
        })?;
        self.check_response(
            "upload Worker version",
            script_name,
            response.status,
            response.body.success,
            &response.body.errors,
        )?;
        let version = response.body.result.id.ok_or_else(|| DeployError::Api {
            status: 0,
            message: "the Worker upload returned no version identifier".to_string(),
        })?;
        Ok(StagedWorker::ExistingDeployment(version))
    }

    async fn upload_first_deployment(
        &self,
        script_name: &str,
        body: &MultipartBody,
        tracked: bool,
    ) -> Result<StagedWorker, DeployError> {
        let classify = |failure| {
            if tracked {
                tracked::classify_client_rejection(failure)
            } else {
                failure
            }
        };
        let response = worker_script_upload_worker_module_request(
            self.http.clone(),
            &WorkerScriptUploadWorkerModuleArgs {
                account_id: self.account_id.clone(),
                script_name: script_name.to_owned(),
                bindings_inherit: None,
            },
            &self.base_url,
            body,
            Some(self.auth()),
        )
        .await
        .map_err(|error| {
            classify(self.operation_error("create Worker script", script_name, &error))
        })?;
        self.check_response(
            "create Worker script",
            script_name,
            response.status,
            response.body.success,
            &response.body.errors,
        )
        .map_err(classify)?;
        #[cfg(feature = "cloudflare_access")]
        if let Some(expected) = self.personal_worker.as_deref() {
            if response.body.result.tag.as_deref() != Some(expected)
                || response.body.result.id.as_deref() != Some(self.worker_name.as_str())
            {
                return Err(personal_access::identity_error(
                    "the uploaded Worker identity changed",
                ));
            }
        }
        if let Some(id) = response.body.result.deployment_id {
            return Ok(StagedWorker::FirstDeployment(DeploymentId::new(id)));
        }
        if tracked {
            return Err(tracked::conflict(
                "Cloudflare omitted the initial Worker deployment identifier",
            ));
        }
        let scripts = self.list_scripts().await?;
        let id = scripts
            .into_iter()
            .find(|script| script.id.as_deref() == Some(script_name))
            .and_then(|script| script.deployment_id)
            .ok_or_else(|| DeployError::Api {
                status: 0,
                message: "the new Worker has no deployment identifier".to_string(),
            })?;
        Ok(StagedWorker::FirstDeployment(DeploymentId::new(id)))
    }
}

impl DeploymentApi for GeneratedCloudflareApi {
    fn ensure_container(
        &self,
        worker_name: &str,
        container: &ContainerDeployment,
        tag: &str,
    ) -> DeployFuture<'_, Result<(), DeployError>> {
        let container = container.clone();
        let worker_name = worker_name.to_string();
        let tag = tag.to_string();
        Box::pin(async move {
            let existing = self.application(&container.name).await?;
            self.apply_container_selection(&worker_name, &container, &tag, existing)
                .await?;
            Ok(())
        })
    }

    fn ensure_container_in(
        &self,
        ctx: &Ctx,
        worker_name: &str,
        container: &ContainerDeployment,
        tag: &str,
    ) -> DeployFuture<'_, Result<(), DeployError>> {
        let api = self.clone().with_upload_context(ctx.clone());
        let container = container.clone();
        let worker_name = worker_name.to_owned();
        let tag = tag.to_owned();
        Box::pin(async move { api.ensure_container(&worker_name, &container, &tag).await })
    }

    fn verify_provisioning_worker(
        &self,
        worker: &str,
    ) -> DeployFuture<'_, Result<(), DeployError>> {
        let worker = worker.to_owned();
        Box::pin(async move { self.verify_tracked_worker(&worker).await })
    }

    fn ensure_container_tracked(
        &self,
        ctx: &Ctx,
        worker: &str,
        container: &ContainerDeployment,
        image: &str,
        saved: Option<&str>,
    ) -> DeployFuture<'_, Result<String, DeployError>> {
        let api = self.clone().with_upload_context(ctx.clone());
        let worker = worker.to_owned();
        let container = container.clone();
        let image = image.to_owned();
        let saved = saved.map(str::to_owned);
        Box::pin(async move {
            api.confirm_tracked_container(&worker, &container, &image, saved.as_deref())
                .await
        })
    }

    fn apply_container_tracked<'a>(
        &'a self,
        ctx: &'a Ctx,
        _resume: &'a crate::deploy::DeploymentResume,
        worker: &'a str,
        container: &'a ContainerDeployment,
        image: &'a str,
    ) -> DeployFuture<'a, Result<String, DeployError>> {
        self.ensure_container_tracked(ctx, worker, container, image, None)
    }

    fn verify_container_prewrite_recovery(
        &self,
        worker: &str,
        deployment: &DeploymentId,
        container: &ContainerDeployment,
    ) -> DeployFuture<'_, Result<(DeploymentId, String), DeployError>> {
        let (worker, deployment, container) =
            (worker.to_owned(), deployment.clone(), container.clone());
        Box::pin(async move {
            self.verify_absent_container_for_recovery(&worker, &deployment, &container)
                .await
        })
    }

    fn verify_container_owner(
        &self,
        worker: &str,
        container: &ContainerDeployment,
        id: &str,
    ) -> DeployFuture<'_, Result<(), DeployError>> {
        let worker = worker.to_owned();
        let container = container.clone();
        let id = id.to_owned();
        Box::pin(async move {
            self.read_tracked_container_owner(&worker, &container, &id)
                .await
        })
    }

    fn verify_container_rollout(
        &self,
        worker: &str,
        container: &ContainerDeployment,
        application: &str,
        rollout: &str,
    ) -> DeployFuture<'_, Result<(), DeployError>> {
        let worker = worker.to_owned();
        let container = container.clone();
        let application = application.to_owned();
        let rollout = rollout.to_owned();
        Box::pin(async move {
            self.read_tracked_rollout(&worker, &container, &application, &rollout)
                .await
        })
    }

    fn set_route_tracked(
        &self,
        worker: &str,
        route: &Route,
        saved: Option<&str>,
    ) -> DeployFuture<'_, Result<String, DeployError>> {
        let worker = worker.to_owned();
        let route = route.clone();
        let saved = saved.map(str::to_owned);
        Box::pin(async move {
            self.confirm_tracked_route(&worker, &route, saved.as_deref())
                .await
        })
    }

    fn verify_staged_worker(
        &self,
        worker: &str,
        staged: &StagedWorker,
    ) -> DeployFuture<'_, Result<(), DeployError>> {
        let worker = worker.to_owned();
        let staged = staged.clone();
        Box::pin(async move { self.verify_staged_selection(&worker, &staged).await })
    }

    fn promote_tracked(
        &self,
        worker: &str,
        staged: &StagedWorker,
        saved: Option<&DeploymentId>,
    ) -> DeployFuture<'_, Result<DeploymentId, DeployError>> {
        let worker = worker.to_owned();
        let staged = staged.clone();
        let saved = saved.cloned();
        Box::pin(async move {
            self.select_tracked_promotion(&worker, &staged, saved.as_ref())
                .await
        })
    }

    fn address_tracked(
        &self,
        worker: &str,
        staged: &StagedWorker,
        deployment: &DeploymentId,
        route: Option<&Route>,
        saved: Option<&str>,
    ) -> DeployFuture<'_, Result<String, DeployError>> {
        let worker = worker.to_owned();
        let staged = staged.clone();
        let deployment = deployment.clone();
        let route = route.cloned();
        let saved = saved.map(str::to_owned);
        Box::pin(async move {
            self.confirm_tracked_address(
                &worker,
                &staged,
                &deployment,
                route.as_ref(),
                saved.as_deref(),
            )
            .await
        })
    }

    fn stage_worker(
        &self,
        plan: &DeploymentPlan,
        secrets: &[(String, Secret)],
    ) -> DeployFuture<'_, Result<StagedWorker, DeployError>> {
        let plan = plan.clone();
        let secrets = secrets.to_vec();
        Box::pin(async move {
            self.stage_modules(&plan, None, &secrets, self.upload_context()?)
                .await
        })
    }

    fn stage_worker_in(
        &self,
        ctx: &Ctx,
        plan: &DeploymentPlan,
        secrets: &[(String, Secret)],
    ) -> DeployFuture<'_, Result<StagedWorker, DeployError>> {
        let ctx = ctx.clone();
        let plan = plan.clone();
        let secrets = secrets.to_vec();
        Box::pin(async move { self.stage_modules(&plan, None, &secrets, &ctx).await })
    }

    fn stage_prepared_worker(
        &self,
        ctx: &Ctx,
        plan: &DeploymentPlan,
        bundle: &PreparedWorkerBundle,
        secrets: &[(String, Secret)],
    ) -> DeployFuture<'_, Result<StagedWorker, DeployError>> {
        let ctx = ctx.clone();
        let plan = plan.clone();
        let bundle = bundle.clone();
        let secrets = secrets.to_vec();
        Box::pin(async move {
            validate(&plan)?;
            bundle.validate(&plan.worker)?;
            if plan.worker.name != self.worker_name
                || !self
                    .worker_name
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
            {
                return Err(DeployError::InvalidPlan {
                    field: "worker.name".to_string(),
                    reason: "the Worker name must match the configured upload target".to_string(),
                });
            }
            if !secrets
                .iter()
                .map(|(name, _)| name.as_str())
                .eq(plan.secrets.iter().map(|secret| secret.name.as_str()))
            {
                return Err(DeployError::InvalidPlan {
                    field: "secrets".to_string(),
                    reason: "the secret values must match the references in the plan".to_string(),
                });
            }
            self.stage_modules(&plan, Some(&bundle), &secrets, &ctx)
                .await
        })
    }

    fn activate_worker(
        &self,
        worker_name: &str,
        worker: StagedWorker,
        route: Option<&Route>,
    ) -> DeployFuture<'_, Result<Promotion, DeployError>> {
        let worker_name = worker_name.to_string();
        let route = route.cloned();
        Box::pin(async move {
            let deployment_id = match worker {
                StagedWorker::Version(version) | StagedWorker::ExistingDeployment(version) => {
                    return self.promote(&worker_name, &version, route.as_ref()).await;
                }
                StagedWorker::FirstDeployment(receipt)
                    if tracked::is_compact_version_receipt(&receipt) =>
                {
                    let result = async {
                        self.verify_tracked_worker(&worker_name).await?;
                        self.resolve_initial_deployment(&worker_name, &receipt)
                            .await
                    }
                    .await;
                    result.map_err(|source| DeployError::PartialDeployment {
                        deployment: receipt,
                        source: Box::new(source),
                    })?
                }
                StagedWorker::FirstDeployment(id) => id,
            };
            let worker_url = if let Some(route) = route {
                route.worker_address()
            } else {
                let partial = |source| DeployError::PartialDeployment {
                    deployment: deployment_id.clone(),
                    source: Box::new(source),
                };
                let worker_url = self.workers_dev_url(&worker_name).await.map_err(&partial)?;
                let response = worker_script_post_subdomain_request(
                    self.http.clone(),
                    &WorkerScriptPostSubdomainArgs {
                        account_id: self.account_id.clone(),
                        script_name: worker_name.clone(),
                        body: WorkerScriptPostSubdomainRequest {
                            enabled: true,
                            previews_enabled: Some(false),
                        },
                    },
                    &self.base_url,
                    Some(self.auth()),
                )
                .await
                .map_err(|error| {
                    partial(self.operation_error("enable the Worker address", &worker_name, &error))
                })?;
                self.check_response(
                    "enable the Worker address",
                    &worker_name,
                    response.status,
                    response.body.success,
                    &response.body.errors,
                )
                .map_err(partial)?;
                worker_url
            };
            Ok(Promotion {
                worker_url,
                deployment_id,
            })
        })
    }

    fn upload_version(
        &self,
        worker: &WorkerDeployment,
        bindings: &[Binding],
        migrations: &[DoMigration],
    ) -> DeployFuture<'_, Result<String, DeployError>> {
        let worker = worker.clone();
        let bindings = bindings.to_vec();
        let migrations = migrations.to_vec();
        Box::pin(async move {
            let ctx = self.upload_context()?;
            let metadata =
                Self::version_metadata(&worker, &main_name(&worker.main), &bindings, &migrations);
            let body = worker_upload_body(worker_parts(&worker, &metadata)?, ctx)?;
            let response = worker_versions_upload_version_request(
                self.http.clone(),
                &WorkerVersionsUploadVersionArgs {
                    account_id: self.account_id.clone(),
                    script_name: worker.name.clone(),
                    bindings_inherit: None,
                },
                &self.base_url,
                &body,
                Some(self.auth()),
            )
            .await
            .map_err(|error| self.operation_error("upload Worker version", &worker.name, &error))?;
            self.check_response(
                "upload Worker version",
                &worker.name,
                response.status,
                response.body.success,
                &response.body.errors,
            )?;
            response.body.result.id.ok_or_else(|| DeployError::Api {
                status: 0,
                message: "the version upload named no version".to_string(),
            })
        })
    }

    fn put_secret(
        &self,
        worker_name: &str,
        _version: &str,
        name: &str,
        value: &Secret,
    ) -> DeployFuture<'_, Result<(), DeployError>> {
        let worker_name = worker_name.to_string();
        let name = name.to_string();
        let text = value.expose().to_string();
        Box::pin(async move {
            let body = json!({ "name": name, "text": text, "type": "secret_text" });
            let response = worker_put_script_secret_request(
                self.http.clone(),
                &WorkerPutScriptSecretArgs {
                    account_id: self.account_id.clone(),
                    script_name: worker_name.clone(),
                    body,
                },
                &self.base_url,
                Some(self.auth()),
            )
            .await
            .map_err(|error| self.operation_error("write a Worker secret", &worker_name, &error))?;
            self.check_response(
                "write a Worker secret",
                &worker_name,
                response.status,
                response.body.success,
                &response.body.errors,
            )?;
            Ok(())
        })
    }

    fn set_route(
        &self,
        worker_name: &str,
        route: &Route,
    ) -> DeployFuture<'_, Result<(), DeployError>> {
        let worker_name = worker_name.to_string();
        let route = route.clone();
        Box::pin(async move {
            let Some(zone_id) = &route.zone else {
                return Err(DeployError::InvalidPlan {
                    field: "routes.zone".to_string(),
                    reason: "the generated route API needs a zone identifier".to_string(),
                });
            };
            let response = worker_routes_create_route_request(
                self.http.clone(),
                &WorkerRoutesCreateRouteArgs {
                    zone_id: zone_id.clone(),
                    body: WorkersRouteRequest {
                        pattern: route.pattern,
                        script: Some(worker_name),
                    },
                },
                &self.base_url,
                Some(self.auth()),
            )
            .await
            .map_err(|error| self.operation_error("set the Worker route", zone_id, &error))?;
            self.check_response(
                "set the Worker route",
                zone_id,
                response.status,
                response.body.success,
                &response.body.errors,
            )?;
            Ok(())
        })
    }

    fn promote(
        &self,
        worker_name: &str,
        version: &str,
        route: Option<&Route>,
    ) -> DeployFuture<'_, Result<Promotion, DeployError>> {
        let worker_name = worker_name.to_string();
        let version = version.to_string();
        let route = route.cloned();
        Box::pin(async move {
            let deployment_id = self
                .create_worker_deployment(&worker_name, &version)
                .await?;
            let worker_url = if let Some(route) = route {
                route.worker_address()
            } else {
                self.promoted_worker_url(&worker_name)
                    .await
                    .map_err(|source| DeployError::PartialDeployment {
                        deployment: deployment_id.clone(),
                        source: Box::new(source),
                    })?
            };
            Ok(Promotion {
                worker_url,
                deployment_id,
            })
        })
    }

    fn status(&self, id: &DeploymentId) -> DeployFuture<'_, Result<DeploymentStatus, DeployError>> {
        let id = id.as_str().to_string();
        Box::pin(async move {
            match worker_deployments_get_deployment_request(
                self.http.clone(),
                &WorkerDeploymentsGetDeploymentArgs {
                    account_id: self.account_id.clone(),
                    script_name: self.worker_name.clone(),
                    deployment_id: id.clone(),
                },
                &self.base_url,
                Some(self.auth()),
            )
            .await
            {
                Ok(response) => {
                    self.check_response(
                        "read the Worker deployment",
                        &id,
                        response.status,
                        response.body.success,
                        &response.body.errors,
                    )?;
                    Ok(DeploymentStatus::Live)
                }
                Err(ApiError::HttpStatus { code: 404, .. }) => Ok(DeploymentStatus::RolledBack),
                Err(error) => Err(self.operation_error("read the Worker deployment", &id, &error)),
            }
        })
    }

    fn rollback(&self, id: &DeploymentId) -> DeployFuture<'_, Result<(), DeployError>> {
        let id = id.as_str().to_string();
        Box::pin(async move {
            let result = worker_deployments_delete_deployment_request(
                self.http.clone(),
                &WorkerDeploymentsDeleteDeploymentArgs {
                    account_id: self.account_id.clone(),
                    script_name: self.worker_name.clone(),
                    deployment_id: id.clone(),
                },
                &self.base_url,
                Some(self.auth()),
            )
            .await;
            // A rollback of a deployment that is already gone is the same
            // state, so a second rollback is `Ok` (invariant I13).
            match result {
                Ok(response) => self.check_response(
                    "delete the Worker deployment",
                    &id,
                    response.status,
                    response.body.success,
                    &response.body.errors,
                ),
                Err(ApiError::HttpStatus { code: 404, .. }) => Ok(()),
                Err(error) => {
                    Err(self.operation_error("delete the Worker deployment", &id, &error))
                }
            }
        })
    }
}

/// One Durable Object migration in the version metadata.
fn migration_json(migration: &DoMigration) -> Value {
    let mut value = json!({});
    if !migration.new_sqlite_classes.is_empty() {
        value["new_sqlite_classes"] = json!(migration.new_sqlite_classes);
    }
    if !migration.renamed_classes.is_empty() {
        let entries: Vec<_> = migration
            .renamed_classes
            .iter()
            .map(|(from, to)| json!({"from": from, "to": to}))
            .collect();
        value["renamed_classes"] = json!(entries);
    }
    value
}

/// The file name of one Worker module.
fn main_name(main: &Path) -> String {
    main.file_name()
        .and_then(std::ffi::OsStr::to_str)
        .unwrap_or("index.js")
        .to_string()
}

/// One binding in the Worker version metadata.
fn binding_json(binding: &Binding) -> Value {
    match binding {
        Binding::DurableObject { name, class_name } => json!({
            "type": "durable_object_namespace",
            "name": name,
            "class_name": class_name,
        }),
        Binding::D1 { name, database_id } => json!({
            "type": "d1",
            "name": name,
            "id": database_id,
        }),
        Binding::Kv { name, namespace_id } => json!({
            "type": "kv_namespace",
            "name": name,
            "namespace_id": namespace_id,
        }),
        Binding::R2 { name, bucket_name } => json!({
            "type": "r2_bucket",
            "name": name,
            "bucket_name": bucket_name,
        }),
        Binding::Ai { name } => json!({ "type": "ai", "name": name }),
        Binding::Service { name, service } => json!({
            "type": "service",
            "name": name,
            "service": service,
        }),
        Binding::PlainText { name, value } => json!({
            "type": "plain_text",
            "name": name,
            "text": value,
        }),
        Binding::SendEmail {
            name,
            destination_address,
            allowed_destination_addresses,
        } => {
            let mut value = json!({
                "type": "send_email",
                "name": name,
            });
            if let Some(address) = destination_address {
                value["destination_address"] = json!(address);
            }
            if !allowed_destination_addresses.is_empty() {
                value["allowed_destination_addresses"] = json!(allowed_destination_addresses);
            }
            value
        }
    }
}

/// Build the module bundle, including the WebAssembly imports of worker-build.
fn worker_parts(worker: &WorkerDeployment, metadata: &Value) -> Result<MultipartBody, DeployError> {
    let file_error = |error: std::io::Error| DeployError::Io {
        op: "read the Worker module bundle".to_string(),
        message: error.to_string(),
    };
    let mut body = worker_metadata_part(metadata);
    let root = worker.main.parent().unwrap_or_else(|| Path::new("."));
    let mut directories = vec![root.to_path_buf()];
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(directory).map_err(file_error)? {
            let entry = entry.map_err(file_error)?;
            let kind = entry.file_type().map_err(file_error)?;
            if kind.is_dir() {
                directories.push(entry.path());
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            let path = entry.path();
            let content_type = match path.extension().and_then(std::ffi::OsStr::to_str) {
                Some("js" | "mjs") => "application/javascript+module",
                Some("wasm") => "application/wasm",
                _ => continue,
            };
            let name = path
                .strip_prefix(root)
                .map_err(|error| DeployError::Io {
                    op: "name a Worker module".to_string(),
                    message: error.to_string(),
                })?
                .to_string_lossy()
                .replace('\\', "/");
            if !name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._-/".contains(&byte))
            {
                return Err(DeployError::InvalidPlan {
                    field: "worker.main".to_string(),
                    reason: "a Worker module has an invalid file name".to_string(),
                });
            }
            body = body.with_part(
                MultipartPart::file(&name, path)
                    .with_filename(name.clone())
                    .with_content_type(content_type),
            );
        }
    }
    Ok(body)
}

fn worker_metadata_part(metadata: &Value) -> MultipartBody {
    MultipartBody::new().with_part(
        MultipartPart::new("metadata", metadata.to_string().into_bytes())
            .with_content_type("application/json"),
    )
}

fn worker_upload_body(body: MultipartBody, ctx: &Ctx) -> Result<MultipartBody, DeployError> {
    body.with_random_boundary(ctx).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            DeployError::HostNotConfigured {
                entry: "random number generator".to_string(),
            }
        } else {
            DeployError::Io {
                op: "generate the multipart boundary".to_string(),
                message: error.to_string(),
            }
        }
    })
}

fn prepared_worker_parts(bundle: &PreparedWorkerBundle, metadata: &Value) -> MultipartBody {
    let mut body = worker_metadata_part(metadata);
    for module in &bundle.modules {
        body = body.with_part(
            MultipartPart::file(&module.name, &module.path)
                .with_filename(&module.name)
                .with_content_type(module.kind.content_type()),
        );
    }
    body
}

impl GeneratedCloudflareApi {
    // A provider response can echo a submitted secret. Keep numeric codes only.
    fn operation_error(&self, operation: &str, resource: &str, error: &ApiError) -> DeployError {
        let (status, detail) = match error {
            ApiError::HttpStatus { code, body, .. } => (*code, provider_codes(body.as_deref())),
            ApiError::RequestBuildFailed(_) => (0, "could not build the request".into()),
            ApiError::RequestSendFailed(_) => (0, "could not send the request".into()),
            ApiError::ParseFailed(_) => (0, "could not read the response".into()),
        };
        self.provider_error(operation, resource, status, &detail)
    }

    fn check_response(
        &self,
        operation: &str,
        resource: &str,
        status: u16,
        success: bool,
        errors: &[std::collections::HashMap<String, Value>],
    ) -> Result<(), DeployError> {
        if success && errors.is_empty() {
            return Ok(());
        }
        let detail = format_provider_codes(
            errors
                .iter()
                .filter_map(|error| error.get("code").and_then(Value::as_i64)),
        );
        Err(self.provider_error(operation, resource, status, &detail))
    }

    fn provider_error(
        &self,
        operation: &str,
        resource: &str,
        status: u16,
        detail: &str,
    ) -> DeployError {
        let safe_identifier = |value: &str| {
            let credential = self.token.expose();
            if (!credential.is_empty() && value.contains(credential))
                || !value
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b".-_".contains(&byte))
            {
                return "[hidden]".to_string();
            }
            value.to_string()
        };
        let account = safe_identifier(&self.account_id);
        let worker = safe_identifier(&self.worker_name);
        let resource = safe_identifier(resource);
        let mut message = format!(
            "{operation} for Cloudflare account {account}, Worker {worker}, resource {resource}"
        );
        if !detail.is_empty() {
            message.push_str(" (");
            message.push_str(detail);
            message.push(')');
        }
        if matches!(status, 401 | 403) {
            message.push_str(
                ". Check that the selected credentials can perform this operation in this account, then retry.",
            );
        }
        DeployError::Api { status, message }
    }
}

fn provider_codes(body: Option<&str>) -> String {
    let Some(body) = body.and_then(|body| serde_json::from_str::<Value>(body).ok()) else {
        return String::new();
    };
    let codes = body
        .get("errors")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|error| error.get("code").and_then(Value::as_i64));
    format_provider_codes(codes)
}

fn format_provider_codes(codes: impl Iterator<Item = i64>) -> String {
    let mut codes = codes.peekable();
    if codes.peek().is_none() {
        return String::new();
    }
    let mut message = "Cloudflare error codes".to_string();
    for code in codes {
        message.push(' ');
        message.push_str(&code.to_string());
    }
    message
}
