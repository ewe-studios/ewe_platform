//! Verify the recorded provider resource before a provisioning retry.

use serde::de::value::MapDeserializer;
use serde::Deserialize;

use crate::deploy::host::StagedWorker;
use crate::deploy::plan::{ContainerDeployment, Route};
use crate::deploy::{
    DeployError, DeploymentCheckpoint, DeploymentId, DeploymentPending, DeploymentResume,
};
use crate::generated::workers::{
    durable_objects_namespace_list_namespaces_request, public_get_sandbox_rollout_request,
    worker_deployments_get_deployment_request, worker_deployments_list_deployments_request,
    worker_routes_create_route_request, worker_routes_list_routes_request,
    worker_script_get_subdomain_request, worker_script_post_subdomain_request,
    worker_versions_get_version_detail_request, CcPublicApplication,
    CcSandboxApplicationConfiguration, DurableObjectsNamespaceListNamespacesArgs,
    PublicGetSandboxRolloutArgs, WorkerDeploymentsGetDeploymentArgs,
    WorkerDeploymentsListDeploymentsArgs, WorkerRoutesCreateRouteArgs, WorkerRoutesListRoutesArgs,
    WorkerScriptGetSubdomainArgs, WorkerScriptPostSubdomainArgs, WorkerScriptPostSubdomainRequest,
    WorkerVersionsGetVersionDetailArgs, WorkersDeployment, WorkersDeploymentVersion,
    WorkersRouteRequest,
};

use super::GeneratedCloudflareApi;

mod content;
mod namespace;
pub use content::WorkerContentDigest;

pub(super) fn conflict(message: &str) -> DeployError {
    DeployError::Conflict {
        message: message.into(),
    }
}

fn wrap_rejected_status(error: DeployError, predicate: fn(u16) -> bool) -> DeployError {
    if matches!(error, DeployError::Api { status, .. } if predicate(status)) {
        DeployError::MutationRejected {
            source: Box::new(error),
        }
    } else {
        error
    }
}

pub(super) fn classify_mutation_error(error: DeployError) -> DeployError {
    wrap_rejected_status(error, |status| matches!(status, 401 | 403))
}

/// Classify any 4xx response as a definite refusal before a script write.
pub(super) fn classify_client_rejection(error: DeployError) -> DeployError {
    wrap_rejected_status(error, |status| (400..=499).contains(&status))
}

pub(super) fn is_compact_version_receipt(id: &DeploymentId) -> bool {
    let id = id.as_str();
    id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn full_traffic_version(deployment: &WorkersDeployment) -> Option<String> {
    let [version] = deployment.versions.as_slice() else {
        return None;
    };
    let version =
        WorkersDeploymentVersion::deserialize(MapDeserializer::<_, serde_json::Error>::new(
            version.iter().map(|(key, value)| (key.as_str(), value)),
        ))
        .ok()?;
    matches!(version.percentage, 100.0).then_some(version.version_id)
}

impl GeneratedCloudflareApi {
    /// Keep address publication under control of the verified Access workflow.
    #[must_use]
    pub fn defer_public_address(mut self) -> Self {
        self.defer_public_address = true;
        self
    }

    /// Confirm that the saved deployment still owns the Worker's traffic.
    /// # Errors
    /// Returns an error for a changed Worker or deployment, or a refused provider read.
    pub async fn verify_recorded_deployment(
        &self,
        worker: &str,
        id: &DeploymentId,
    ) -> Result<(), DeployError> {
        self.verify_tracked_worker(worker).await?;
        self.verify_live_deployment(worker, id).await
    }

    pub(super) fn verify_tracked_worker(
        &self,
        worker: &str,
    ) -> impl std::future::Future<Output = Result<(), DeployError>> + '_ {
        let same_worker = worker == self.worker_name;
        async move {
            if !same_worker {
                return Err(conflict("the provider and saved Worker names differ"));
            }
            #[cfg(feature = "cloudflare_access")]
            if let Some(id) = self.personal_worker.as_deref() {
                self.personal_worker_deployed(id).await?;
            }
            Ok(())
        }
    }

    pub(super) async fn confirm_tracked_container(
        &self,
        worker: &str,
        container: &ContainerDeployment,
        image: &str,
        saved: Option<&str>,
    ) -> Result<String, DeployError> {
        let tracker = self
            .upload_context()?
            .get::<DeploymentResume>()
            .ok_or_else(|| conflict("the container operation has no verified progress record"))?;
        let progress = tracker.snapshot();
        if saved.is_none() {
            if let Some(step) = &progress.pending {
                return Err(DeployError::PendingMutation { step: step.clone() });
            }
        }
        let owner = saved.or_else(|| {
            progress
                .container_owners
                .get(&container.name)
                .map(String::as_str)
        });
        let namespace = self
            .selected_container_namespace(worker, container)
            .await
            .map_err(classify_mutation_error)?;
        let existing = self
            .application(&container.name)
            .await
            .map_err(classify_mutation_error)?;
        match (owner, existing.as_ref()) {
            (Some(id), Some(app)) if matches_container(app, container, id, &namespace) => {}
            (None, None) => {}
            _ => {
                return Err(conflict(
                    "the container application has an unverified identity; inspect its saved identifier before retrying",
                ));
            }
        }
        if let Some(id) = saved {
            if existing
                .as_ref()
                .is_some_and(|app| matches_container_settings(app, container, image))
            {
                return Ok(id.into());
            }
            return Err(conflict(
                "the saved container application configuration changed",
            ));
        }

        if let Some(proof) = progress.container_prewrite_recoveries.get(&container.name) {
            if proof.worker != worker || proof.namespace != namespace || proof.image != image {
                return Err(conflict("the recovered container identity changed"));
            }
            self.verify_live_deployment(worker, &proof.deployment)
                .await?;
        }
        let app = self
            .apply_container_selection(worker, container, image, existing)
            .await?
            .ok_or_else(|| conflict("Cloudflare omitted the container application identifier"))?;
        let id = owner.unwrap_or(&app.id);
        if !matches_container(&app, container, id, &namespace) {
            return Err(conflict(
                "Cloudflare returned an unexpected container application",
            ));
        }
        if owner.is_none() {
            tracker
                .checkpoint(DeploymentCheckpoint::ContainerOwner {
                    name: container.name.clone(),
                    id: id.to_owned(),
                })
                .await?;
        }
        let verified = self
            .application(&container.name)
            .await?
            .filter(|actual| matches_container(actual, container, id, &namespace))
            .ok_or_else(|| conflict("the created container application identity changed"))?;
        if !matches_container_settings(&verified, container, image) {
            return Err(conflict(
                "Cloudflare did not confirm the container application settings",
            ));
        }
        Ok(verified.id)
    }

    pub(super) async fn run_container_mutation<T>(
        &self,
        name: &str,
        operation: impl std::future::Future<Output = Result<T, DeployError>> + Send,
    ) -> Result<T, DeployError> {
        let tracker = self
            .upload_context
            .as_ref()
            .and_then(foundation_context::Ctx::get::<DeploymentResume>);
        if let Some(tracker) = tracker {
            return tracker
                .run_step(DeploymentPending::ContainerWrite(name.into()), operation)
                .await;
        }
        operation.await
    }

    pub(super) async fn verify_absent_container_for_recovery(
        &self,
        worker: &str,
        expected: &DeploymentId,
        container: &ContainerDeployment,
    ) -> Result<(DeploymentId, String), DeployError> {
        let namespace = self.selected_container_namespace(worker, container).await?;
        let deployment = self.resolve_initial_deployment(worker, expected).await?;
        if self.application(&container.name).await?.is_some() {
            return Err(conflict("the pending container application already exists"));
        }
        Ok((deployment, namespace))
    }

    async fn selected_container_namespace(
        &self,
        worker: &str,
        container: &ContainerDeployment,
    ) -> Result<String, DeployError> {
        self.verify_tracked_worker(worker).await?;
        self.tracked_namespace(worker, &container.class_name).await
    }

    pub(super) async fn read_tracked_container_owner(
        &self,
        worker: &str,
        container: &ContainerDeployment,
        id: &str,
    ) -> Result<(), DeployError> {
        let namespace = self.selected_container_namespace(worker, container).await?;
        if self
            .application(&container.name)
            .await?
            .is_some_and(|app| matches_container(&app, container, id, &namespace))
        {
            Ok(())
        } else {
            Err(conflict(
                "the container application has an unverified identity",
            ))
        }
    }

    pub(super) async fn read_tracked_rollout(
        &self,
        worker: &str,
        container: &ContainerDeployment,
        application: &str,
        rollout: &str,
    ) -> Result<(), DeployError> {
        self.read_tracked_container_owner(worker, container, application)
            .await?;
        let response = public_get_sandbox_rollout_request(
            self.http.clone(),
            &PublicGetSandboxRolloutArgs {
                account_id: self.account_id.clone(),
                application_id: application.into(),
                rollout_id: rollout.into(),
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| {
            self.operation_error("read the saved container rollout", rollout, &error)
        })?;
        self.check_rollout_response(
            "read the saved container rollout",
            rollout,
            response.status,
            response.body.success,
            response.body.errors.as_deref(),
        )?;
        if response.body.result.id != rollout || response.body.result.target_configuration.is_none()
        {
            return Err(conflict(
                "the saved container rollout identifier or target changed",
            ));
        }
        Ok(())
    }

    async fn tracked_namespace(&self, worker: &str, class: &str) -> Result<String, DeployError> {
        let mut pagination = namespace::Pagination::default();
        let mut observed = std::collections::BTreeSet::new();
        let mut page = 1_u64;
        let mut selected = None;
        loop {
            let response = durable_objects_namespace_list_namespaces_request(
                self.http.clone(),
                &DurableObjectsNamespaceListNamespacesArgs {
                    account_id: self.account_id.clone(),
                    page: Some(page.to_string()),
                    per_page: None,
                },
                &self.base_url,
                Some(self.auth()),
            )
            .await
            .map_err(|error| {
                self.operation_error("read Worker container namespaces", worker, &error)
            })?;
            self.check_response(
                "read Worker container namespaces",
                worker,
                response.status,
                response.body.success,
                response.body.errors.as_deref().unwrap_or_default(),
            )?;
            let namespaces = response.body.result.unwrap_or_default();
            let has_next =
                pagination.has_next(response.body.result_info.as_ref(), page, namespaces.len())?;
            for namespace in namespaces {
                if let Some(id) = &namespace.id {
                    if !observed.insert(id.clone()) {
                        return Err(conflict("Cloudflare repeated a namespace identifier"));
                    }
                }
                if namespace.script.as_deref() == Some(worker)
                    && namespace.class.as_deref() == Some(class)
                {
                    if selected.is_some() {
                        return Err(conflict(
                            "multiple namespaces match the Worker container class",
                        ));
                    }
                    selected = Some(namespace.id.filter(|id| !id.is_empty()).ok_or_else(|| {
                        conflict("Cloudflare omitted the container namespace identifier")
                    })?);
                }
            }
            if !has_next {
                return selected
                    .ok_or_else(|| conflict("the Worker container namespace is missing"));
            }
            page += 1;
        }
    }

    pub(super) async fn verify_staged_selection(
        &self,
        worker: &str,
        staged: &StagedWorker,
    ) -> Result<(), DeployError> {
        self.verify_tracked_worker(worker).await?;
        let version = match staged {
            StagedWorker::Version(version) | StagedWorker::ExistingDeployment(version) => version,
            StagedWorker::FirstDeployment(deployment) => {
                self.resolve_initial_deployment(worker, deployment).await?;
                return Ok(());
            }
        };
        let response = worker_versions_get_version_detail_request(
            self.http.clone(),
            &WorkerVersionsGetVersionDetailArgs {
                account_id: self.account_id.clone(),
                script_name: worker.into(),
                version_id: version.clone(),
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| self.operation_error("read the staged Worker version", version, &error))?;
        self.check_response(
            "read the staged Worker version",
            version,
            response.status,
            response.body.success,
            &response.body.errors,
        )?;
        if response.body.result.id.as_deref() != Some(version) {
            return Err(conflict("the staged Worker version identifier changed"));
        }
        Ok(())
    }

    async fn read_tracked_deployment(
        &self,
        worker: &str,
        id: &DeploymentId,
    ) -> Result<WorkersDeployment, DeployError> {
        let response = worker_deployments_get_deployment_request(
            self.http.clone(),
            &WorkerDeploymentsGetDeploymentArgs {
                account_id: self.account_id.clone(),
                script_name: worker.into(),
                deployment_id: id.as_str().into(),
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| {
            self.operation_error("read the saved Worker deployment", id.as_str(), &error)
        })?;
        self.check_response(
            "read the saved Worker deployment",
            id.as_str(),
            response.status,
            response.body.success,
            &response.body.errors,
        )?;
        let deployment = response.body.result;
        if deployment.id != id.as_str() {
            return Err(conflict("the Worker deployment identifier changed"));
        }
        Ok(deployment)
    }

    async fn active_deployment(&self, worker: &str) -> Result<WorkersDeployment, DeployError> {
        let mut response = worker_deployments_list_deployments_request(
            self.http.clone(),
            &WorkerDeploymentsListDeploymentsArgs {
                account_id: self.account_id.clone(),
                script_name: worker.into(),
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| {
            self.operation_error("read the active Worker deployment", worker, &error)
        })?;
        self.check_response(
            "read the active Worker deployment",
            worker,
            response.status,
            response.body.success,
            &response.body.errors,
        )?;
        // The generated result exposes the provider's deployments array as an object field.
        let history: Vec<WorkersDeployment> = response
            .body
            .result
            .remove("deployments")
            .and_then(|value| serde_json::from_value(value).ok())
            .ok_or_else(|| {
                conflict("the provider did not identify the active Worker deployment")
            })?;
        let mut history = history.into_iter();
        let latest = history
            .next()
            .ok_or_else(|| conflict("the Worker has no active deployment"))?;
        if latest.id.is_empty() || history.any(|entry| entry.id == latest.id) {
            return Err(conflict(
                "the provider did not identify one active Worker deployment",
            ));
        }
        Ok(latest)
    }

    async fn verify_live_deployment(
        &self,
        worker: &str,
        id: &DeploymentId,
    ) -> Result<(), DeployError> {
        if self.active_deployment(worker).await?.id != id.as_str() {
            return Err(conflict("the active Worker deployment identifier changed"));
        }
        Ok(())
    }

    pub(super) async fn resolve_initial_deployment(
        &self,
        worker: &str,
        receipt: &DeploymentId,
    ) -> Result<DeploymentId, DeployError> {
        let latest = self.active_deployment(worker).await?;
        let id = DeploymentId::new(latest.id.clone());
        let expected_version = if &id == receipt {
            None
        } else {
            let version = full_traffic_version(&latest).ok_or_else(|| {
                conflict("the active Worker deployment has no single full-traffic version")
            })?;
            // The script upload can report a compact version identifier in deployment_id.
            let compact = receipt.as_str();
            if !is_compact_version_receipt(receipt) {
                return Err(conflict("the initial Worker deployment identifier changed"));
            }
            let canonical = format!(
                "{}-{}-{}-{}-{}",
                &compact[..8],
                &compact[8..12],
                &compact[12..16],
                &compact[16..20],
                &compact[20..],
            );
            if !canonical.eq_ignore_ascii_case(&version) {
                return Err(conflict(
                    "the active Worker version does not match the initial upload",
                ));
            }
            Some(version)
        };
        let detail = self.read_tracked_deployment(worker, &id).await?;
        if expected_version
            .as_ref()
            .is_some_and(|expected| full_traffic_version(&detail).as_ref() != Some(expected))
        {
            return Err(conflict(
                "the active Worker traffic changed during verification",
            ));
        }
        let current = self.active_deployment(worker).await?;
        if current.id != latest.id
            || expected_version
                .as_ref()
                .is_some_and(|expected| full_traffic_version(&current).as_ref() != Some(expected))
        {
            return Err(conflict(
                "the active Worker deployment changed during verification",
            ));
        }
        Ok(id)
    }

    pub(super) async fn select_tracked_promotion(
        &self,
        worker: &str,
        staged: &StagedWorker,
        saved: Option<&DeploymentId>,
    ) -> Result<DeploymentId, DeployError> {
        self.verify_tracked_worker(worker)
            .await
            .map_err(classify_mutation_error)?;
        let version = match staged {
            StagedWorker::FirstDeployment(receipt) => {
                let id = self
                    .resolve_initial_deployment(worker, receipt)
                    .await
                    .map_err(classify_mutation_error)?;
                if saved.is_some_and(|saved| saved != &id) {
                    return Err(conflict(
                        "the saved deployment does not select the staged Worker",
                    ));
                }
                return Ok(id);
            }
            StagedWorker::Version(version) | StagedWorker::ExistingDeployment(version) => version,
        };
        if let Some(id) = saved {
            let deployment = self.read_tracked_deployment(worker, id).await?;
            self.verify_live_deployment(worker, id)
                .await
                .map_err(classify_mutation_error)?;
            if full_traffic_version(&deployment).as_ref() != Some(version) {
                return Err(conflict(
                    "the saved deployment does not select the staged Worker",
                ));
            }
            return Ok(id.clone());
        }
        self.create_worker_deployment(worker, version)
            .await
            .map_err(classify_mutation_error)
    }

    pub(super) async fn confirm_tracked_route(
        &self,
        worker: &str,
        route: &Route,
        saved: Option<&str>,
    ) -> Result<String, DeployError> {
        self.verify_tracked_worker(worker)
            .await
            .map_err(classify_mutation_error)?;
        let zone = route
            .zone
            .as_ref()
            .ok_or_else(|| DeployError::InvalidPlan {
                field: "routes.zone".into(),
                reason: "the route needs a zone identifier".into(),
            })?;
        let list = worker_routes_list_routes_request(
            self.http.clone(),
            &WorkerRoutesListRoutesArgs {
                zone_id: zone.clone(),
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| {
            classify_mutation_error(self.operation_error("list Worker routes", zone, &error))
        })?;
        self.check_response(
            "list Worker routes",
            zone,
            list.status,
            list.body.success,
            &list.body.errors,
        )
        .map_err(classify_mutation_error)?;
        let mut routes = list
            .body
            .result
            .iter()
            .filter(|entry| entry.pattern == route.pattern);
        let observed = routes.next();
        if routes.next().is_some() {
            return Err(conflict(
                "multiple Worker routes match the selected pattern",
            ));
        }
        match (saved, observed) {
            (Some(expected), Some(actual))
                if actual.id.as_str() == Some(expected)
                    && actual.script.as_deref() == Some(worker) =>
            {
                return Ok(expected.into());
            }
            (None, None) => {}
            _ => return Err(conflict("the Worker route has an unverified identity")),
        }
        let response = worker_routes_create_route_request(
            self.http.clone(),
            &WorkerRoutesCreateRouteArgs {
                zone_id: zone.clone(),
                body: WorkersRouteRequest {
                    pattern: route.pattern.clone(),
                    script: Some(worker.into()),
                },
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| {
            classify_mutation_error(self.operation_error("create the Worker route", zone, &error))
        })?;
        self.check_response(
            "create the Worker route",
            zone,
            response.status,
            response.body.success,
            &response.body.errors,
        )
        .map_err(classify_mutation_error)?;
        let actual = response.body.result;
        if actual.pattern != route.pattern || actual.script.as_deref() != Some(worker) {
            return Err(conflict("Cloudflare created an unexpected Worker route"));
        }
        actual
            .id
            .as_str()
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| conflict("Cloudflare omitted the new Worker route identifier"))
    }

    pub(super) async fn confirm_tracked_address(
        &self,
        worker: &str,
        staged: &StagedWorker,
        deployment: &DeploymentId,
        route: Option<&Route>,
        saved: Option<&str>,
    ) -> Result<String, DeployError> {
        self.verify_tracked_worker(worker)
            .await
            .map_err(classify_mutation_error)?;
        if let StagedWorker::FirstDeployment(receipt) = staged {
            let confirmed = self
                .resolve_initial_deployment(worker, receipt)
                .await
                .map_err(classify_mutation_error)?;
            if &confirmed != deployment {
                return Err(conflict(
                    "the deployment changed before address verification",
                ));
            }
        } else {
            self.verify_live_deployment(worker, deployment)
                .await
                .map_err(classify_mutation_error)?;
        }
        let address = match route {
            Some(route) => route.worker_address(),
            None => self
                .workers_dev_url(worker)
                .await
                .map_err(classify_mutation_error)?,
        };
        if saved.is_some_and(|saved| saved != address) {
            return Err(conflict("the saved Worker address changed"));
        }
        if route.is_some() || self.defer_public_address {
            return Ok(address);
        }
        let observed = worker_script_get_subdomain_request(
            self.http.clone(),
            &WorkerScriptGetSubdomainArgs {
                account_id: self.account_id.clone(),
                script_name: worker.into(),
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| {
            classify_mutation_error(self.operation_error("read the Worker address", worker, &error))
        })?;
        self.check_response(
            "read the Worker address",
            worker,
            observed.status,
            observed.body.success,
            &observed.body.errors,
        )
        .map_err(classify_mutation_error)?;
        if observed.body.result.enabled && !observed.body.result.previews_enabled {
            return Ok(address);
        }
        if saved.is_some() {
            return Err(conflict("the Worker address availability changed"));
        }
        let response = worker_script_post_subdomain_request(
            self.http.clone(),
            &WorkerScriptPostSubdomainArgs {
                account_id: self.account_id.clone(),
                script_name: worker.into(),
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
            classify_mutation_error(self.operation_error(
                "enable the Worker address",
                worker,
                &error,
            ))
        })?;
        self.check_response(
            "enable the Worker address",
            worker,
            response.status,
            response.body.success,
            &response.body.errors,
        )
        .map_err(classify_mutation_error)?;
        Ok(address)
    }
}

fn matches_container(
    app: &CcPublicApplication,
    container: &ContainerDeployment,
    id: &str,
    namespace: &str,
) -> bool {
    app.name == container.name
        && !id.is_empty()
        && app.id == id
        && app
            .durable_objects
            .as_ref()
            .is_some_and(|binding| binding.namespace_id == namespace)
}

fn matches_container_settings(
    app: &CcPublicApplication,
    container: &ContainerDeployment,
    image: &str,
) -> bool {
    app.max_instances == Some(i64::from(container.max_instances))
        && app.configuration.as_ref().is_some_and(|actual| {
            super::rollouts::matches_configuration(
                actual,
                &CcSandboxApplicationConfiguration {
                    image: image.into(),
                    instance_type: Some(container.instance_type.clone()),
                },
            )
        })
}
