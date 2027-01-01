//! The Durable Object of one container sandbox.

use std::io;
use std::str::FromStr;
use std::sync::Arc;

use crate::shared::cloudflare::storage::{
    WorkerBinding, WorkerDeploymentManager, WorkerDeploymentStore,
};
use foundation_connectrpc::{CancelSignal, ConnectResult, Request, Response, RpcCtx};
use foundation_context::env::EntropySourceExt;
use foundation_context::Ctx;
use foundation_db::core::storage_provider::BlobStore;
use foundation_storage::{DeploymentStore, DeploymentStoreProvider};
use futures::lock::Mutex;
use futures::StreamExt as _;
use worker::wasm_bindgen::{closure::Closure, JsCast as _};
use worker::web_sys::AbortSignal;

use super::index_do::history::HistoryMutation;
use super::WorkerActionContext;
use crate::host_client::{HostIdentity, HOST_IDENTITY_BINDING};
use crate::shared::cloudflare::control::{dispatch_streaming, dispatch_with_body};
use crate::shared::cloudflare::routing::is_workload_stage_path;
use crate::shared::cloudflare::workload::{
    ClaimedWorkload, CloudflareWorkloadLimits, WorkerCandidate, WorkloadOwner, WorkloadSlot,
    WORKLOAD_OWNER_HEADER,
};
use crate::shared::cloudflare::{
    is_create_path, CloudflareConfig, CloudflareHost, DoAlarm, DoControlPlane, DoRecordStore,
    GuestServiceLaunch, SendStream,
};
use crate::shared::container::PortRequest;
use crate::shared::control::history::{HistoryCall, RemoteAction, RemoteOutcome, RemoteTarget};
use crate::shared::control::{authorize, HostSpawn};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::guest_deploy::{
    WorkloadActivationEvent, WorkloadBegin, WorkloadKind, WorkloadReceipt, WorkloadResult,
    WorkloadStatus, WorkloadUpload,
};
use crate::shared::ids::{DriverId, SandboxId};
use crate::shared::limits::SandboxLimits;
use crate::shared::rpc::messages::{ContainerFetchEvent, Scoped};
use crate::shared::rpc::{register_sandbox_service, SandboxService};
use crate::shared::spec::SANDBOX_NAME_LABEL;
use crate::shared::task_history::TaskEvidence;
use crate::shared::worker_workload::WorkerPublication;
use crate::shared::{BoxByteStream, Secret};

use super::http::{simple_request, worker_response};
use super::index_do::WorkerSandboxIndex;
use super::workload_program::install_program;
use super::{
    connect_error_response, read_bounded_body, worker_error_from_sandbox, WorkerAlarm,
    WorkerHostSpawn, WorkerStorage, SANDBOX_ID_HEADER, SANDBOX_TOKEN_SECRET,
};

/// Keeps the request listener alive while the response stream can run.
struct RequestAbort {
    signal: AbortSignal,
    callback: Closure<dyn FnMut()>,
}

impl RequestAbort {
    fn new(signal: AbortSignal, cancel: &CancelSignal) -> worker::Result<Self> {
        let callback = Closure::wrap(Box::new({
            let cancel = CancelSignal::clone(cancel);
            move || cancel.cancel()
        }) as Box<dyn FnMut()>);
        signal.add_event_listener_with_callback("abort", callback.as_ref().unchecked_ref())?;
        if signal.aborted() {
            cancel.cancel();
        }
        Ok(Self { signal, callback })
    }
}

impl Drop for RequestAbort {
    fn drop(&mut self) {
        if self
            .signal
            .remove_event_listener_with_callback("abort", self.callback.as_ref().unchecked_ref())
            .is_err()
        {
            tracing::warn!("cannot remove the Create abort listener");
        }
    }
}

/// The control plane behavior that a sandbox Durable Object exports.
pub struct SandboxObject {
    env: worker::Env,
    image_binding: Option<&'static str>,
    object_binding: &'static str,
    deployment: Mutex<Option<Arc<WorkerDeploymentStore>>>,
    control: Mutex<Option<Arc<DoControlPlane>>>,
    workload: Mutex<Option<Arc<WorkloadSlot>>>,
    workload_limits: CloudflareWorkloadLimits,
    state: worker::State,
    ctx: Ctx,
    limits: SandboxLimits,
}

impl SandboxObject {
    /// Use the state, environment, context, and limits of the exporting Worker.
    #[must_use]
    pub fn new(state: worker::State, env: worker::Env, ctx: Ctx, limits: SandboxLimits) -> Self {
        Self {
            state,
            env,
            image_binding: None,
            object_binding: super::SANDBOX_BINDING,
            ctx,
            limits,
            deployment: Mutex::new(None),
            control: Mutex::new(None),
            workload: Mutex::new(None),
            workload_limits: CloudflareWorkloadLimits::default(),
        }
    }

    /// Use the namespace that owns this sandbox class.
    #[must_use]
    pub fn with_object_binding(mut self, binding: &'static str) -> Self {
        self.object_binding = binding;
        self
    }

    /// Read the class image from this environment binding.
    #[must_use]
    pub fn with_image_binding(mut self, binding: &'static str) -> Self {
        self.image_binding = Some(binding);
        self
    }

    /// Use the registered project's workload upload and retention limits.
    #[must_use]
    pub fn with_workload_limits(mut self, limits: CloudflareWorkloadLimits) -> Self {
        self.workload_limits = limits;
        self
    }

    /// Read the Durable Object state for a project-owned handler.
    #[must_use]
    pub fn state(&self) -> &worker::State {
        &self.state
    }

    /// Handle a request to the sandbox control plane.
    ///
    /// # Errors
    /// Returns an error when the Worker cannot read or write the request.
    pub async fn fetch(&self, mut request: worker::Request) -> worker::Result<worker::Response> {
        let binding = super::verified_worker_binding(&self.env)?;
        let header = request.headers().get(SANDBOX_ID_HEADER)?;
        let id = match header.as_deref().map(SandboxId::from_str) {
            Some(Ok(id)) => id,
            Some(Err(error)) => return self.error_response(&request, &[], error),
            None => {
                return self.error_response(
                    &request,
                    &[],
                    SandboxError::InvalidSpec {
                        field: "sandbox_id".to_string(),
                        reason: format!("the {SANDBOX_ID_HEADER} header is absent"),
                    },
                );
            }
        };
        if binding.is_some() || is_workload_stage_path(&request.path()) {
            let namespace = self.env.durable_object(self.object_binding)?;
            if namespace.id_from_name(id.as_str())?.to_string() != self.state.id().to_string() {
                return self.error_response(&request, &[], SandboxError::Unauthorized);
            }
        }
        let path = request.path();
        if personal_access(&self.env) {
            let slot = self.workload_slot().await?;
            let result = async {
                let bound = slot.bound_owner().await?;
                if let Some(bound) = bound {
                    if self.access_workload_owner(&request)? != bound {
                        return Err(SandboxError::Unauthorized.into());
                    }
                } else if path == WORKLOAD_OWNER_PATH {
                    return Err(SandboxError::Unauthorized.into());
                }
                Ok::<_, foundation_errstacks::ErrorTrace<SandboxError>>(())
            }
            .await;
            if let Err(error) = result {
                return self.error_response(&request, &[], error.current_context().clone());
            }
            if path == WORKLOAD_OWNER_PATH {
                return worker::Response::empty();
            }
        }
        if is_workload_stage_path(&request.path()) {
            return self.stage_workload(request, id).await;
        }
        let limit = self.limits.max_message_bytes;
        let body = match read_bounded_body(&mut request, limit).await {
            Ok(body) => body,
            Err(error) => {
                return self.error_response(&request, &[], error.current_context().clone());
            }
        };
        let terminating = path.ends_with("/Stop") || path.ends_with("/Kill");
        let worker_operation = (path.ends_with("/Get") || terminating)
            && self
                .workload_slot()
                .await?
                .uses_worker()
                .await
                .map_err(worker_error_from_sandbox)?;
        if path.ends_with("/WorkloadActivate")
            || path.ends_with("/WorkloadStatus")
            || path.ends_with("/WorkloadFetch")
            || worker_operation
        {
            return self.activate_workload(request, id, &body).await;
        }
        // Worker termination takes this lock in stop_worker. Keep container
        // termination on the same order as activation and the expiry alarm.
        let termination_slot = if terminating {
            Some(self.workload_slot().await?)
        } else {
            None
        };
        let _activation = match termination_slot.as_ref() {
            Some(slot) => Some(slot.lock_activation().await),
            None => None,
        };
        let mut parts = simple_request(&request, &body)?;
        if HistoryCall::from_headers(&parts.headers)
            .map_err(worker_error_from_sandbox)?
            .is_some()
        {
            let owner = match self.workload_owner(&request) {
                Ok(owner) => owner,
                Err(error) => {
                    return self.error_response(&request, &body, error.current_context().clone());
                }
            };
            parts
                .extensions
                .get_or_insert_with(Default::default)
                .insert(WorkerActionContext {
                    index: Arc::new(WorkerSandboxIndex::new(self.env.clone())),
                    owner,
                });
        }
        let control = match self.control(Some(id.clone())).await {
            Ok(Some(control)) => control,
            Ok(None) => {
                return self.error_response(
                    &request,
                    &body,
                    SandboxError::NotFound {
                        what: "sandbox".to_string(),
                    },
                );
            }
            Err(error) => {
                return self.error_response(&request, &body, error.current_context().clone());
            }
        };
        use crate::shared::cloudflare::accepted_create::{CreateScope, CREATE_RETRY_HEADER};
        let retry_scope = if let Some(key) = request.headers().get(CREATE_RETRY_HEADER)? {
            let owner = match self.workload_owner(&request) {
                Ok(owner) => owner,
                Err(error) => {
                    return self.error_response(&request, &body, error.current_context().clone());
                }
            };
            let scope = match key
                .parse()
                .map_err(Into::into)
                .and_then(|key| CreateScope::new(&owner, &key))
            {
                Ok(scope) => scope,
                Err(error) => {
                    return self.error_response(&request, &body, error.current_context().clone());
                }
            };
            if scope.id() != &id {
                return self.error_response(&request, &body, SandboxError::Unauthorized);
            }
            Some((owner, scope))
        } else {
            None
        };
        if control
            .has_accepted_create()
            .await
            .map_err(worker_error_from_sandbox)?
        {
            let owner = match self.workload_owner(&request) {
                Ok(owner) => owner,
                Err(error) => {
                    return self.error_response(&request, &body, error.current_context().clone());
                }
            };
            if let Err(error) = control.check_create_owner(&owner).await {
                return self.error_response(&request, &body, error.current_context().clone());
            }
            if path.ends_with("/Kill") {
                return worker_response(control.handle_accepted_kill(parts, owner).await);
            }
            if is_create_path(&path) && retry_scope.is_none() {
                return self.error_response(&request, &body, SandboxError::Unauthorized);
            }
        }
        let parts = if is_create_path(&request.path()) {
            let cancel = CancelSignal::default();
            let abort = RequestAbort::new(request.inner().signal(), &cancel)?;
            if let Some((owner, scope)) = retry_scope {
                use sha2::{Digest, Sha256};
                let operation = crate::shared::cloudflare::control::AcceptedCreateCall {
                    control: control.clone(),
                    owner,
                    scope,
                    request_digest: Sha256::digest(&body).into(),
                };
                let mut response = control
                    .handle_accepted_create(parts, cancel, operation)
                    .await;
                response
                    .headers
                    .push((SANDBOX_ID_HEADER.into(), id.to_string()));
                response.body = Box::pin(SendStream::new(response.body.map(move |item| {
                    let _listener = &abort;
                    item
                })));
                return worker_response(response);
            }
            if let Err(error) = control.arm_create_expiry(cancel.clone()).await {
                return self.error_response(&request, &body, error.current_context().clone());
            }
            let mut response = control.handle_with_cancel(parts, cancel).await;
            response.body = Box::pin(SendStream::new(response.body.map(move |item| {
                let _listener = &abort;
                item
            })));
            response
        } else if crate::shared::cloudflare::routing::forwards_exec_caller(&path) {
            match self.exec_caller(&request, binding.is_none()) {
                Ok(caller) => control.handle_exec_caller(parts, caller).await,
                Err(error) => {
                    return self.error_response(&request, &body, error.current_context().clone());
                }
            }
        } else {
            control.handle(parts).await
        };
        // The Durable Object console line makes the next failing run show that
        // the request reached this object and which status it answered.
        worker::console_log!("sandbox {} {} -> {}", id, request.path(), parts.status);
        worker_response(parts)
    }

    /// Handle the control plane alarm.
    ///
    /// # Errors
    /// Returns an error when the object cannot open the control plane.
    pub async fn alarm(&self) -> worker::Result<worker::Response> {
        super::verified_worker_binding(&self.env)?;
        let slot = self.workload_slot().await?;
        let _activation = slot.lock_activation().await;
        let worker = slot
            .uses_worker()
            .await
            .map_err(worker_error_from_sandbox)?;
        let control = if worker {
            None
        } else {
            self.control(None)
                .await
                .map_err(worker_error_from_sandbox)?
        };
        if let Some(name) = slot
            .expired_activation(&self.ctx)
            .await
            .map_err(worker_error_from_sandbox)?
        {
            if let Some(candidate) = slot
                .read_worker_candidate()
                .await
                .map_err(worker_error_from_sandbox)?
            {
                let index = WorkerSandboxIndex::new(self.env.clone());
                let selected = index
                    .selected_workload(&name)
                    .await
                    .map_err(worker_error_from_sandbox)?;
                if selected.is_none_or(|record| record.id != candidate.receipt.as_str()) {
                    index
                        .retire_expired_worker(&candidate)
                        .await
                        .map_err(worker_error_from_sandbox)?;
                }
            }
            if let Some(control) = control.as_ref() {
                let index = WorkerSandboxIndex::new(self.env.clone());
                let selected = index
                    .selected_workload(&name)
                    .await
                    .map_err(worker_error_from_sandbox)?;
                if selected.is_none_or(|record| record.id != control.id().as_str()) {
                    control.discard_workload_container().await;
                    slot.write_service_port(None)
                        .await
                        .map_err(worker_error_from_sandbox)?;
                }
            }
        }
        if let Some(mut worker) = slot
            .read_worker_candidate()
            .await
            .map_err(worker_error_from_sandbox)?
        {
            if let Some(previous) = &worker.previous {
                let index = WorkerSandboxIndex::new(self.env.clone());
                let selected = index
                    .selected_workload(&worker.name)
                    .await
                    .map_err(worker_error_from_sandbox)?;
                if selected.is_some_and(|record| record.id == worker.receipt.as_str()) {
                    let owner = slot
                        .bound_owner()
                        .await
                        .map_err(worker_error_from_sandbox)?;
                    stop_replaced(&self.env, previous, owner.as_ref()).await?;
                    worker.previous = None;
                    slot.write_worker_candidate(Some(&worker))
                        .await
                        .map_err(worker_error_from_sandbox)?;
                }
            }
        }
        if slot
            .expire(&self.ctx)
            .await
            .map_err(worker_error_from_sandbox)?
        {
            return worker::Response::empty();
        }
        if let Some(control) = control {
            control.on_alarm().await;
        }
        arm_workload_expiry(&slot, &self.state.storage()).await?;
        worker::Response::empty()
    }

    fn project_identity(&self) -> SandboxResult<HostIdentity> {
        Ok(self
            .env
            .var(HOST_IDENTITY_BINDING)
            .map_err(|error| SandboxError::Io {
                op: "read workload project identity".into(),
                message: error.to_string(),
            })?
            .to_string()
            .parse()?)
    }

    fn access_workload_owner(&self, request: &worker::Request) -> SandboxResult<WorkloadOwner> {
        let header = request
            .headers()
            .get(WORKLOAD_OWNER_HEADER)
            .map_err(|_| SandboxError::Unauthorized)?;
        WorkloadOwner::from_private_header(&self.project_identity()?, header.as_deref())
    }

    fn exec_caller(
        &self,
        request: &worker::Request,
        standalone: bool,
    ) -> SandboxResult<crate::shared::control::BackgroundExecCaller> {
        use crate::shared::control::BackgroundExecCaller;

        if standalone && !personal_access(&self.env) {
            use sha2::{Digest, Sha256};

            let secret = self.verified_workload_token(request)?;
            let digest = Sha256::digest(secret.expose().as_bytes());
            return Ok(BackgroundExecCaller::verified(format!(
                "standalone:{}:{digest:x}",
                self.state.id(),
            )));
        }
        let owner = if personal_access(&self.env) {
            let key = crate::shared::cloudflare::routing::EXEC_CALLER_HEADER;
            let header = request
                .headers()
                .get(key)
                .map_err(|_| SandboxError::Unauthorized)?;
            WorkloadOwner::from_private_header(&self.project_identity()?, header.as_deref())?
        } else {
            self.workload_owner(request)?
        };
        let identity = serde_json::to_string(&owner).map_err(|error| SandboxError::Io {
            op: "encode verified command caller".into(),
            message: error.to_string(),
        })?;
        Ok(BackgroundExecCaller::verified(identity))
    }

    fn workload_owner(&self, request: &worker::Request) -> SandboxResult<WorkloadOwner> {
        if personal_access(&self.env) {
            return self.access_workload_owner(request);
        }
        let secret = self.verified_workload_token(request)?;
        Ok(WorkloadOwner::from_bearer(
            self.project_identity()?,
            &secret,
        ))
    }

    fn verified_workload_token(&self, request: &worker::Request) -> SandboxResult<Secret> {
        let convert = |error: worker::Error| SandboxError::Io {
            op: "read workload deployment authority".into(),
            message: error.to_string(),
        };
        let secret = Secret::new(
            self.env
                .secret(SANDBOX_TOKEN_SECRET)
                .map_err(convert)?
                .to_string(),
        );
        let authorization = request.headers().get("authorization").map_err(convert)?;
        authorize(authorization.as_deref(), &secret)?;
        Ok(secret)
    }

    async fn activate_workload(
        &self,
        request: worker::Request,
        id: SandboxId,
        body: &[u8],
    ) -> worker::Result<worker::Response> {
        let owner = match self.workload_owner(&request) {
            Ok(owner) => owner,
            Err(error) => {
                return self.error_response(&request, body, error.current_context().clone());
            }
        };
        let slot = self.workload_slot().await?;
        if request.path().ends_with("/WorkloadActivate") {
            if let Err(error) = slot.authorize_activation(&self.ctx, &id, &owner).await {
                return self.error_response(&request, body, error.current_context().clone());
            }
        }
        let control = if request.path().ends_with("/WorkloadStatus")
            || slot
                .uses_worker()
                .await
                .map_err(worker_error_from_sandbox)?
        {
            None
        } else {
            self.control(Some(id.clone()))
                .await
                .map_err(worker_error_from_sandbox)?
        };
        let fallback = CloudflareConfig::new();
        let config = control
            .as_ref()
            .map_or(&fallback, |control| control.config());
        let stream_queue_len = config.stream_queue_len;
        let stream_max_duration = config.stream_max_duration;
        let service = WorkloadActivationService {
            ctx: self.ctx.clone(),
            owner,
            personal_access: personal_access(&self.env),
            slot,
            id,
            limits: self.limits.clone(),
            index: Arc::new(WorkerSandboxIndex::new(self.env.clone())),
            spawn: Arc::new(WorkerHostSpawn::new(&self.state)),
            execution_timeout: stream_max_duration,
            storage: Arc::new(foundation_compact::SendWrapper::new(self.state.storage())),
            env: Arc::new(foundation_compact::SendWrapper::new(self.env.clone())),
            control,
        };
        let mut router = foundation_connectrpc::Router::new();
        register_sandbox_service(&mut router, Arc::new(service));
        let cancel = CancelSignal::default();
        let abort = RequestAbort::new(request.inner().signal(), &cancel)?;
        let mut answer = dispatch_streaming(
            self.ctx.clone(),
            &router.into_handler(),
            simple_request(&request, body)?,
            stream_queue_len,
            Some(stream_max_duration),
            cancel,
        )
        .await;
        answer.body = Box::pin(SendStream::new(answer.body.map(move |item| {
            let _listener = &abort;
            item
        })));
        worker_response(answer)
    }

    async fn stage_workload(
        &self,
        mut request: worker::Request,
        id: SandboxId,
    ) -> worker::Result<worker::Response> {
        let owner = match self.workload_owner(&request) {
            Ok(owner) => owner,
            Err(error) => {
                return self.error_response(&request, &[], error.current_context().clone());
            }
        };
        let mut router = foundation_connectrpc::Router::new();
        register_sandbox_service(
            &mut router,
            Arc::new(WorkloadStageService {
                ctx: self.ctx.clone(),
                env: foundation_compact::SendWrapper::new(self.env.clone()),
                owner,
                runtime: super::program_runtime(&self.env)?,
                slot: self.workload_slot().await?,
                id,
                limits: self.limits.clone(),
            }),
        );
        let head = simple_request(&request, &[])?;
        let cancel = CancelSignal::default();
        let _abort = RequestAbort::new(request.inner().signal(), &cancel)?;
        let body = request.stream()?.map(|chunk| {
            chunk
                .map(bytes::Bytes::from)
                .map_err(|error| io::Error::other(error.to_string()))
        });
        let response = dispatch_with_body(
            self.ctx.clone(),
            &router.into_handler(),
            head,
            Box::pin(SendStream::new(body)),
            CloudflareConfig::default().stream_queue_len,
            None,
            cancel,
        )
        .await;
        worker_response(response)
    }

    // Worker state and environment come from the same object constructor.
    // Only this boundary can connect the verified identity to the object ports.
    async fn deployment(
        &self,
        binding: &WorkerBinding,
    ) -> SandboxResult<Arc<WorkerDeploymentStore>> {
        let mut cell = self.deployment.lock().await;
        if let Some(pair) = cell.as_ref() {
            if pair.key() != binding.key() {
                return Err(SandboxError::Unauthorized.into());
            }
            return Ok(Arc::clone(pair));
        }
        let raw = self
            .state
            .as_raw()
            .storage()
            .map_err(super::js_error("cloudflare storage"))?;
        let manager = WorkerDeploymentManager::from_object(
            self.ctx.clone(),
            binding.clone(),
            Arc::new(WorkerStorage::with_tag(
                self.state.storage(),
                self.state.id().to_string(),
            )),
            Arc::new(WorkerSandboxIndex::new(self.env.clone())),
            Arc::new(WorkerAlarm::new(raw)),
        );
        let pair = Arc::new(manager.open(binding.key().clone()).await?);
        *cell = Some(Arc::clone(&pair));
        Ok(pair)
    }

    async fn workload_slot(&self) -> worker::Result<Arc<WorkloadSlot>> {
        let mut slot = self.workload.lock().await;
        if let Some(slot) = slot.as_ref() {
            return Ok(Arc::clone(slot));
        }
        let initialized = Arc::new(match super::verified_worker_binding(&self.env)? {
            Some(binding) => self
                .deployment(&binding)
                .await
                .map_err(worker_error_from_sandbox)?
                .workload_slot(self.workload_limits.clone()),
            None => {
                let storage = self.state.as_raw().storage().map_err(|error| {
                    worker::Error::RustError(format!("cannot open workload storage: {error:?}"))
                })?;
                let blobs: Arc<dyn BlobStore> = Arc::new(WorkerStorage::new(self.state.storage()));
                let alarm: Arc<dyn DoAlarm> = Arc::new(WorkerAlarm::new(storage));
                let repository = DoRecordStore::new(
                    Arc::clone(&blobs),
                    Arc::new(WorkerSandboxIndex::new(self.env.clone())),
                    Arc::clone(&alarm),
                );
                WorkloadSlot::new(blobs, alarm, self.workload_limits.clone())
                    .with_receipt_repository(repository)
            }
        });
        *slot = Some(Arc::clone(&initialized));
        Ok(initialized)
    }

    fn error_response(
        &self,
        request: &worker::Request,
        body: &[u8],
        error: SandboxError,
    ) -> worker::Result<worker::Response> {
        connect_error_response(request, body, error, self.limits.max_error_message)
    }

    /// The one control plane of this object, built on the first request.
    ///
    /// `id` is `Some` on a request and `None` on an alarm. On an alarm with no
    /// stored identifier there is nothing to do, so the result is `None`.
    async fn control(&self, id: Option<SandboxId>) -> SandboxResult<Option<Arc<DoControlPlane>>> {
        let mut cell = self.control.lock().await;
        if let Some(control) = cell.as_ref() {
            return Ok(Some(Arc::clone(control)));
        }
        let name = id
            .as_ref()
            .map_or_else(|| "sandbox".to_string(), ToString::to_string);
        let mut config = CloudflareConfig::new()
            .with_name(name)
            .with_idle_timeout(idle_timeout(&self.env));
        if let Some(image) = self
            .image_binding
            .and_then(|binding| self.env.var(binding).ok())
        {
            config = config.with_image_name(image.to_string());
        }
        if let Ok(value) = self.env.var("SANDBOX_STREAM_MAX_DURATION_SECONDS") {
            // The Worker timer accepts a signed 32-bit millisecond delay.
            let max_seconds = u64::from(i32::MAX.unsigned_abs()) / 1000;
            let seconds = value
                .to_string()
                .trim()
                .parse::<u64>()
                .ok()
                .filter(|seconds| (1..=max_seconds).contains(seconds))
                .ok_or_else(|| SandboxError::InvalidSpec {
                    field: "SANDBOX_STREAM_MAX_DURATION_SECONDS".to_string(),
                    reason: format!("must be between 1 and {max_seconds}"),
                })?;
            config = config.with_stream_max_duration(std::time::Duration::from_secs(seconds));
        }
        let binding =
            super::verified_worker_binding(&self.env).map_err(|_| SandboxError::Unauthorized)?;
        let opened = match binding {
            Some(binding) => {
                let pair = self.deployment(&binding).await?;
                config.guest_service = self.guest_service().await?;
                let host = CloudflareHost::from_deployment(&self.state, config, &pair)?;
                DoControlPlane::open_personal(
                    self.ctx.clone(),
                    host,
                    id,
                    self.limits.clone(),
                    &binding,
                    pair,
                )
                .await?
            }
            None => {
                config.guest_service = self.guest_service().await?;
                let index = Arc::new(WorkerSandboxIndex::new(self.env.clone()));
                let host = CloudflareHost::from_state(&self.state, index, config)?;
                DoControlPlane::open(self.ctx.clone(), host, id, self.limits.clone()).await?
            }
        };
        let Some(control) = opened else {
            return Ok(None);
        };
        let control = Arc::new(control);
        *cell = Some(Arc::clone(&control));
        Ok(Some(control))
    }

    async fn guest_service(&self) -> SandboxResult<Option<GuestServiceLaunch>> {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let Ok(path) = self.env.var("SANDBOX_GUEST_SERVICE_MANIFEST") else {
            return Ok(None);
        };
        let required = |name| {
            self.env
                .var(name)
                .map(|value| value.to_string())
                .map_err(|error| SandboxError::Io {
                    op: name.into(),
                    message: error.to_string(),
                })
        };
        let label = required("SANDBOX_GUEST_SERVICE_LABEL")?;
        let value = required("SANDBOX_GUEST_SERVICE_VALUE")?;
        let manifest = path.to_string();
        let storage = self.state.storage();
        let storage_error = |error: worker::Error| SandboxError::Io {
            op: "store the guest service credential".into(),
            message: error.to_string(),
        };
        let key = "guest_service_credential";
        let token = if let Some(token) = storage.get::<String>(key).await.map_err(storage_error)? {
            token
        } else {
            let env = self
                .ctx
                .require_env()
                .map_err(|_| SandboxError::HostNotConfigured)?;
            let bytes = env
                .entropy()
                .fill_new::<32>()
                .map_err(|error| SandboxError::Io {
                    op: "generate the guest service credential".into(),
                    message: error.to_string(),
                })?;
            let mut token = String::with_capacity(bytes.len() * 2);
            for byte in bytes {
                token.push(char::from(HEX[usize::from(byte >> 4)]));
                token.push(char::from(HEX[usize::from(byte & 0x0f)]));
            }
            storage.put(key, &token).await.map_err(storage_error)?;
            token
        };
        Ok(Some(GuestServiceLaunch {
            label,
            value,
            manifest,
            credential: Secret::new(token),
        }))
    }
}

/// The idle timeout of one sandbox, from `SANDBOX_IDLE_TIMEOUT_SECONDS`.
///
/// Default 600 s: the default `sleepAfter` of `@cloudflare/containers`. The
/// demo sets a shorter value, so the clean stop wins the race with the
/// container sleep (#1321). A value below 10 s is ignored.
fn idle_timeout(env: &worker::Env) -> std::time::Duration {
    let default = std::time::Duration::from_secs(600);
    let Ok(value) = env.var("SANDBOX_IDLE_TIMEOUT_SECONDS") else {
        return default;
    };
    match value.to_string().trim().parse::<u64>() {
        Ok(seconds) if seconds >= 10 => std::time::Duration::from_secs(seconds),
        _ => default,
    }
}

struct WorkloadStageService {
    ctx: Ctx,
    env: foundation_compact::SendWrapper<worker::Env>,
    owner: WorkloadOwner,
    runtime: Option<crate::shared::guest_deploy::CloudflareProgramRuntime>,
    slot: Arc<WorkloadSlot>,
    id: SandboxId,
    limits: SandboxLimits,
}

impl SandboxService for WorkloadStageService {
    async fn workload_stage(
        &self,
        ctx: RpcCtx,
        requests: impl futures::Stream<Item = ConnectResult<WorkloadUpload>> + Send,
    ) -> ConnectResult<Response<WorkloadReceipt>> {
        let mut requests = std::pin::pin!(requests);
        let Some(WorkloadUpload::Begin(begin)) = requests.next().await.transpose()? else {
            return Err(foundation_connectrpc::ConnectError::new(
                foundation_connectrpc::Code::InvalidArgument,
                "send exactly one workload header before the archive",
            )
            .into());
        };
        let destination = foundation_compact::SendWrapper::new(async {
            if !matches!(begin.requirements.kind, WorkloadKind::Worker { .. }) {
                self.runtime
                    .as_ref()
                    .ok_or(SandboxError::HostNotConfigured)?
                    .confirm(begin.requirements.runtime.as_ref())?;
                return Ok(None);
            }
            if begin
                .manifest
                .worker
                .as_ref()
                .is_none_or(|manifest| &manifest.project != self.owner.project())
            {
                return Err(SandboxError::Unauthorized.into());
            }
            let script_name = begin
                .manifest
                .worker
                .as_ref()
                .and_then(|manifest| manifest.script_name.as_deref());
            let destination =
                super::worker_destination(&self.env, self.owner.project(), &self.id, script_name)?;
            Ok::<_, foundation_errstacks::ErrorTrace<SandboxError>>(Some(destination))
        })
        .await
        .map_err(|error| {
            error
                .current_context()
                .to_connect(self.limits.max_error_message)
        })?;
        let workload_name = begin.requirements.name.clone();
        let previous = begin.requirements.expected_id.clone();
        let history = HistoryCall::from_rpc(&ctx).map_err(|error| {
            error
                .current_context()
                .to_connect(self.limits.max_error_message)
        })?;
        let index =
            foundation_compact::SendWrapper::new(WorkerSandboxIndex::new((*self.env).clone()));
        if let Some(task) = &history {
            index
                .record_workload_task(
                    task,
                    &self.owner,
                    &workload_name,
                    &self.id,
                    HistoryMutation::StageIntent,
                )
                .await
                .map_err(|error| {
                    error
                        .current_context()
                        .to_connect(self.limits.max_error_message)
                })?;
        }
        self.slot
            .stage_receipt(
                &self.ctx,
                &self.id,
                self.owner.clone(),
                begin,
                requests,
                &self.limits,
            )
            .await
            .map_err(|error| {
                error
                    .current_context()
                    .to_connect(self.limits.max_error_message)
            })?;
        let mut receipt = WorkloadReceipt::new(self.id.to_string());
        if let Some(destination) = destination {
            foundation_compact::SendWrapper::new(async {
                let candidate = WorkerCandidate {
                    project: self.owner.project().clone(),
                    receipt: self.id.clone(),
                    name: workload_name.clone(),
                    previous,
                    publication: None,
                };
                self.slot.write_worker_candidate(Some(&candidate)).await?;
                self.slot.bind_owner(&self.owner).await?;
                WorkerSandboxIndex::new((*self.env).clone())
                    .reserve_worker(&candidate, &self.owner, destination.clone())
                    .await
            })
            .await
            .map_err(|error| {
                error
                    .current_context()
                    .to_connect(self.limits.max_error_message)
            })?;
            receipt.worker_destination = Some(destination);
        }
        if let Some(task) = &history {
            index
                .record_workload_task(
                    task,
                    &self.owner,
                    &workload_name,
                    &self.id,
                    HistoryMutation::Staged(receipt.worker_destination.clone()),
                )
                .await
                .map_err(|error| {
                    error
                        .current_context()
                        .to_connect(self.limits.max_error_message)
                })?;
        }
        Ok(Response::new(receipt))
    }
}

type WorkloadActivationReply =
    std::pin::Pin<Box<dyn futures::Stream<Item = ConnectResult<WorkloadActivationEvent>> + Send>>;

const WORKLOAD_DIGEST_LABEL: &str = "ewe.workload-sha256";
const WORKER_SOURCE_LABEL: &str = "ewe.worker-source-sha256";
const WORKER_RECIPE_LABEL: &str = "ewe.worker-recipe-sha256";
const WORKER_SERVICE_LABEL: &str = "ewe.worker-address";
const WORKER_DEPLOYMENT_LABEL: &str = "ewe.worker-deployment";

#[derive(Clone)]
struct WorkloadActivationService {
    ctx: Ctx,
    owner: WorkloadOwner,
    personal_access: bool,
    slot: Arc<WorkloadSlot>,
    id: SandboxId,
    limits: SandboxLimits,
    index: Arc<WorkerSandboxIndex>,
    spawn: Arc<dyn HostSpawn>,
    execution_timeout: std::time::Duration,
    storage: Arc<foundation_compact::SendWrapper<worker::Storage>>,
    env: Arc<foundation_compact::SendWrapper<worker::Env>>,
    control: Option<Arc<DoControlPlane>>,
}

impl WorkloadActivationService {
    fn access_owner(&self) -> Option<&WorkloadOwner> {
        self.personal_access.then_some(&self.owner)
    }

    fn container_control(&self) -> SandboxResult<&DoControlPlane> {
        self.control
            .as_deref()
            .ok_or_else(|| SandboxError::HostNotConfigured.into())
    }

    async fn wait_for_service(&self, port: u16, cancel: &CancelSignal) -> SandboxResult<()> {
        use crate::shared::control::wait_until;
        use futures::future::{select, Either};
        let clock = self.ctx.clock();
        let deadline = clock.now() + self.limits.create_deadline();
        loop {
            let request = PortRequest {
                method: "HEAD".into(),
                path: "/".into(),
                headers: Vec::new(),
                body: Vec::new(),
            };
            let attempt = self.container_control()?.fetch_workload_port(port, request);
            let finished = select(
                Box::pin(wait_until(deadline, &self.ctx)),
                Box::pin(cancel.cancelled()),
            );
            match select(Box::pin(attempt), Box::pin(finished)).await {
                Either::Left((Ok(_), _)) => return Ok(()),
                Either::Left((Err(_), _)) => {
                    let retry = (clock.now() + self.limits.start_retry_backoff).min(deadline);
                    wait_until(retry, &self.ctx).await?;
                    if clock.now() >= deadline {
                        break;
                    }
                }
                Either::Right((Either::Left((timer, _)), _)) => {
                    timer?;
                    break;
                }
                Either::Right((Either::Right(_), _)) => return Err(SandboxError::StreamLost.into()),
            }
        }
        Err(SandboxError::InvalidSpec {
            field: "workload_service_port".into(),
            reason: "the staged program did not answer before its startup deadline".into(),
        }
        .into())
    }

    async fn selected_worker(
        &self,
        requested: &str,
        candidate: &WorkerCandidate,
    ) -> SandboxResult<crate::shared::control::SandboxInfo> {
        if requested != self.id.as_str()
            || candidate.receipt != self.id
            || &candidate.project != self.owner.project()
        {
            return Err(SandboxError::Unauthorized.into());
        }
        self.index
            .selected_workload(&candidate.name)
            .await?
            .filter(|record| record.id == self.id.as_str())
            .ok_or_else(|| {
                SandboxError::NotFound {
                    what: "selected Worker".into(),
                }
                .into()
            })
    }

    async fn begin_action(
        &self,
        ctx: &RpcCtx,
        action: RemoteAction,
        workload: Option<crate::shared::ids::SlaveName>,
    ) -> SandboxResult<Option<super::WorkerOperation>> {
        let Some(call) = HistoryCall::from_rpc(ctx)? else {
            return Ok(None);
        };
        let context = WorkerActionContext {
            index: self.index.clone(),
            owner: self.owner.clone(),
        };
        context
            .begin(
                call,
                RemoteTarget {
                    action,
                    workload,
                    resource: Some(self.id.clone()),
                },
            )
            .await
            .map(Some)
    }

    async fn stop_worker(
        &self,
        ctx: &RpcCtx,
        request: crate::shared::rpc::messages::SandboxRef,
        killed: bool,
    ) -> SandboxResult<crate::shared::control::ExitReport> {
        let _activation = self.slot.lock_activation().await;
        let worker = self
            .slot
            .read_worker_candidate()
            .await?
            .ok_or(SandboxError::HostNotConfigured)?;
        if request.sandbox_id != self.id.as_str()
            || worker.receipt != self.id
            || &worker.project != self.owner.project()
        {
            return Err(SandboxError::Unauthorized.into());
        }
        let history = self
            .begin_action(
                ctx,
                if killed {
                    RemoteAction::Kill
                } else {
                    RemoteAction::Stop
                },
                Some(worker.name.clone()),
            )
            .await?;
        let result = self.index.retire_worker(&worker, &self.owner).await;
        if let Some(history) = history {
            let outcome = if result.is_ok() {
                RemoteOutcome::Verified(Some(TaskEvidence::Stopped {
                    id: self.id.clone(),
                    code: None,
                    killed,
                }))
            } else {
                RemoteOutcome::Unconfirmed
            };
            history.record(outcome).await?;
        }
        result?;
        Ok(crate::shared::control::ExitReport {
            substrate_exit_code: None,
            killed,
        })
    }

    async fn select_published_worker(
        &self,
        begin: WorkloadBegin,
        publication: WorkerPublication,
        call: &RpcCtx,
    ) -> SandboxResult<WorkloadResult> {
        let manifest = begin
            .manifest
            .worker
            .ok_or(SandboxError::HostNotConfigured)?;
        if &manifest.project != self.owner.project() {
            return Err(SandboxError::Unauthorized.into());
        }
        let destination = super::worker_destination(
            &self.env,
            self.owner.project(),
            &self.id,
            manifest.script_name.as_deref(),
        )?;
        if publication.address != destination.address || publication.deployment.is_empty() {
            return Err(SandboxError::Unauthorized.into());
        }
        let mut candidate = self
            .slot
            .read_worker_candidate()
            .await?
            .ok_or(SandboxError::StreamLost)?;
        if candidate.receipt != self.id || candidate.name != begin.requirements.name {
            return Err(SandboxError::Unauthorized.into());
        }
        if candidate
            .publication
            .as_ref()
            .is_some_and(|saved| saved != &publication)
        {
            return Err(SandboxError::Unauthorized.into());
        }
        candidate.publication = Some(publication.clone());
        self.slot.write_worker_candidate(Some(&candidate)).await?;
        super::verify_worker_ready(&destination.address, &self.ctx, call, &self.limits).await?;
        ensure_activation_current(call)?;
        let record = worker_record(
            &self.ctx,
            &candidate,
            &publication,
            begin.sha256,
            manifest.source_sha256,
            manifest.sandboxfile_sha256,
        );
        self.index
            .select_workload(record, begin.requirements.expected_id)
            .await?;
        let result = WorkloadResult {
            id: self.id.clone(),
            service_address: Some(publication.address),
        };
        self.slot
            .complete_receipt(&self.ctx, &self.id, &self.owner, result.clone())
            .await?;
        if let Some(previous) = &candidate.previous {
            match stop_replaced(&self.env, previous, self.access_owner()).await {
                Ok(()) => {
                    candidate.previous = None;
                    self.slot.write_worker_candidate(Some(&candidate)).await?;
                }
                Err(error) => tracing::warn!(%error, "cannot stop the replaced workload"),
            }
        }
        Ok(result)
    }

    async fn accept_activation(
        self,
        observer: RpcCtx,
        receipt: WorkloadReceipt,
        accepted: futures::channel::oneshot::Sender<SandboxResult<()>>,
        finished: futures::channel::oneshot::Sender<SandboxResult<WorkloadResult>>,
    ) {
        let slot = Arc::clone(&self.slot);
        let _activation = slot.lock_activation().await;
        let publication = receipt.worker_publication;
        let verified_candidate = async {
            let candidate = slot.read_worker_candidate().await?;
            match (&candidate, &publication) {
                (None, None) if receipt.worker_destination.is_none() => {}
                (Some(candidate), Some(publication)) => {
                    let expected = super::worker_destination(
                        &self.env,
                        self.owner.project(),
                        &self.id,
                        receipt
                            .worker_destination
                            .as_ref()
                            .map(|dest| dest.script.as_str())
                            .filter(|script| !script.starts_with("ewe-wl-")),
                    )?;
                    if candidate.receipt != self.id
                        || candidate.project != *self.owner.project()
                        || receipt.worker_destination.as_ref() != Some(&expected)
                        || publication.address != expected.address
                        || publication.deployment.is_empty()
                        || candidate
                            .publication
                            .as_ref()
                            .is_some_and(|saved| saved != publication)
                    {
                        return Err(SandboxError::Unauthorized.into());
                    }
                }
                _ => return Err(SandboxError::Unauthorized.into()),
            }
            Ok::<_, foundation_errstacks::ErrorTrace<SandboxError>>(candidate)
        }
        .await;
        let candidate = match verified_candidate {
            Ok(value) => value,
            Err(error) => {
                if accepted.send(Err(error)).is_err() {
                    tracing::debug!("the workload observer stopped before authority verification");
                }
                return;
            }
        };
        let history = async {
            let Some(task) = HistoryCall::from_rpc(&observer)? else {
                return Ok(None);
            };
            let (_, name) = slot
                .receipt_status(&self.ctx, &self.id, &self.owner)
                .await?;
            let name = name.ok_or(SandboxError::Unauthorized)?;
            self.index
                .record_workload_task(
                    &task,
                    &self.owner,
                    &name,
                    &self.id,
                    HistoryMutation::SelectIntent,
                )
                .await?;
            Ok::<_, foundation_errstacks::ErrorTrace<SandboxError>>(Some((task, name)))
        }
        .await;
        let history = match history {
            Ok(history) => history,
            Err(error) => {
                if accepted.send(Err(error)).is_err() {
                    tracing::debug!("the workload observer stopped before task authorization");
                }
                return;
            }
        };
        let claimed = slot
            .claim_unconsumed(
                &self.ctx,
                &self.id,
                &self.owner,
                self.execution_timeout,
                || ensure_activation_current(&observer),
            )
            .await;
        let claimed = match claimed {
            Ok(claimed) => claimed,
            Err(error) => {
                if accepted.send(Err(error)).is_err() {
                    tracing::debug!("the workload observer stopped before acceptance");
                }
                return;
            }
        };
        if accepted.send(Ok(())).is_err() {
            tracing::debug!("the workload observer stopped after acceptance");
        }

        let operation = if candidate.is_some() {
            observer
        } else {
            RpcCtx::client(self.ctx.clone()).with_deadline(self.execution_timeout)
        };
        let result = match claimed {
            ClaimedWorkload::Activate { begin, bytes } => {
                self.refresh_receipt_alarm().await;
                let outcome = self
                    .clone()
                    .activate(*begin, bytes, publication, operation)
                    .await;
                if outcome.is_err() {
                    if let Some(candidate) = candidate.as_ref() {
                        if self.index.retire_expired_worker(candidate).await.is_ok() {
                            if let Err(error) = self.slot.abort(&self.owner).await {
                                tracing::warn!(%error, "cannot remove the inactive Worker receipt");
                            }
                        }
                    }
                }
                self.refresh_receipt_alarm().await;
                outcome
            }
            ClaimedWorkload::Complete(result) => Ok(result),
        };
        let result = if let Some((task, name)) = history {
            let outcome = match &result {
                Ok(result) => HistoryMutation::Selected {
                    id: result.id.clone(),
                    address: result.service_address.clone(),
                },
                Err(_) => HistoryMutation::SelectionUnconfirmed,
            };
            match self
                .index
                .record_workload_task(&task, &self.owner, &name, &self.id, outcome)
                .await
            {
                Ok(()) => result,
                Err(error) => Err(error),
            }
        } else {
            result
        };
        if let Err(Err(error)) = finished.send(result) {
            tracing::warn!(
                code = ?error.current_context().code(),
                "accepted workload activation failed after the observer left",
            );
        }
    }

    async fn refresh_receipt_alarm(&self) {
        if arm_workload_expiry(&self.slot, &self.storage)
            .await
            .is_err()
        {
            tracing::warn!("cannot update the workload receipt alarm");
        }
    }

    async fn activate(
        self,
        begin: WorkloadBegin,
        bytes: BoxByteStream,
        publication: Option<WorkerPublication>,
        call: RpcCtx,
    ) -> SandboxResult<WorkloadResult> {
        let cancel = call.cancel_signal();
        if let Some(active) = self
            .index
            .selected_workload(&begin.requirements.name)
            .await?
        {
            if let Some(owner) = self.access_owner() {
                let active_id = active.id.parse::<SandboxId>()?;
                if active_id != self.id {
                    if let Err(error) = check_replacement_owner(&self.env, &active_id, owner).await
                    {
                        self.slot.abort(owner).await?;
                        return Err(error);
                    }
                }
            }
            let compatible =
                begin.manifest.worker.is_none() && active.driver == DriverId::CloudflareContainer;
            if compatible
                && active.labels.get(WORKLOAD_DIGEST_LABEL) == Some(&begin.sha256)
                && active.state == crate::shared::control::SandboxState::Ready
            {
                let result = WorkloadResult {
                    id: active.id.parse::<SandboxId>()?,
                    service_address: active.labels.get(WORKER_SERVICE_LABEL).cloned(),
                };
                self.slot
                    .complete_receipt(&self.ctx, &self.id, &self.owner, result.clone())
                    .await?;
                return Ok(result);
            }
        }
        if let Some(owner) = self.access_owner() {
            self.slot.bind_owner(owner).await?;
        }
        if matches!(begin.requirements.kind, WorkloadKind::Worker { .. }) {
            let publication = publication.ok_or(SandboxError::Unauthorized)?;
            return self
                .select_published_worker(begin, publication, &call)
                .await;
        }
        let previous = begin.requirements.expected_id.clone();
        let outcome = async {
            let prepare = async {
                let receipt_expiry = self
                    .slot
                    .receipt_expiry()
                    .await?
                    .ok_or(SandboxError::StreamLost)?;
                let sandbox = self
                    .container_control()?
                    .prepare_workload_container(self.limits.clone(), cancel.clone(), receipt_expiry)
                    .await?;
                self.refresh_receipt_alarm().await;
                install_program(&self.ctx, &sandbox, &begin, bytes).await?;
                if let Some(port) = begin.manifest.service_port {
                    self.wait_for_service(port, &cancel).await?;
                }
                Ok::<_, foundation_errstacks::ErrorTrace<SandboxError>>(sandbox)
            };
            let timeout = call.remaining_timeout().unwrap_or(self.execution_timeout);
            let deadline = self.ctx.clock().now() + timeout;
            let sandbox = match futures::future::select(
                Box::pin(prepare),
                Box::pin(crate::shared::control::wait_until(deadline, &self.ctx)),
            )
            .await
            {
                futures::future::Either::Left((prepared, _)) => prepared?,
                futures::future::Either::Right((elapsed, _)) => {
                    elapsed?;
                    cancel.cancel();
                    return Err(activation_deadline());
                }
            };

            ensure_activation_current(&call)?;
            let mut record = sandbox.info();
            record
                .labels
                .remove(crate::shared::cloudflare::workload::WORKLOAD_CANDIDATE_LABEL);
            record
                .labels
                .insert(WORKLOAD_DIGEST_LABEL.into(), begin.sha256.clone());
            record.labels.insert(
                SANDBOX_NAME_LABEL.into(),
                begin.requirements.name.to_string(),
            );
            self.slot
                .write_service_port(begin.manifest.service_port)
                .await?;
            ensure_activation_current(&call)?;
            self.index
                .select_workload(record, begin.requirements.expected_id)
                .await?;
            Ok(WorkloadResult {
                id: self.id.clone(),
                service_address: None,
            })
        }
        .await;

        match outcome {
            Ok(result) => {
                self.slot
                    .complete_receipt(&self.ctx, &self.id, &self.owner, result.clone())
                    .await?;
                if let Some(old) = previous.filter(|id| id != &self.id) {
                    if let Err(error) = stop_replaced(&self.env, &old, self.access_owner()).await {
                        tracing::warn!(%error, "cannot stop the replaced workload; its idle alarm remains active");
                    }
                }
                Ok(result)
            }
            Err(error) => {
                if let Some(control) = &self.control {
                    control.discard_workload_container().await;
                }
                if let Err(cleanup) = self.slot.write_service_port(None).await {
                    tracing::warn!(%cleanup, "cannot clear the rejected workload service");
                }
                if let Err(cleanup) = self.slot.abort(&self.owner).await {
                    tracing::warn!(%cleanup, "cannot remove the rejected workload receipt");
                }
                Err(error)
            }
        }
    }
}

fn worker_record(
    ctx: &Ctx,
    candidate: &WorkerCandidate,
    publication: &crate::shared::worker_workload::WorkerPublication,
    digest: String,
    source: String,
    recipe: String,
) -> crate::shared::control::SandboxInfo {
    crate::shared::control::SandboxInfo {
        id: candidate.receipt.to_string(),
        driver: DriverId::CloudflareWorker,
        state: crate::shared::control::SandboxState::Ready,
        created_unix_ms: crate::shared::control::record::created_unix_ms(ctx),
        expires_at_unix_ms: None,
        slave: None,
        labels: [
            (SANDBOX_NAME_LABEL.into(), candidate.name.to_string()),
            (WORKLOAD_DIGEST_LABEL.into(), digest),
            (WORKER_SOURCE_LABEL.into(), source),
            (WORKER_RECIPE_LABEL.into(), recipe),
            (WORKER_SERVICE_LABEL.into(), publication.address.clone()),
            (
                WORKER_DEPLOYMENT_LABEL.into(),
                publication.deployment.clone(),
            ),
        ]
        .into(),
        manifest: None,
    }
}

const WORKLOAD_OWNER_PATH: &str = "/__ewe/workload-owner";

pub(super) fn personal_access(env: &worker::Env) -> bool {
    env.var("EWE_SANDBOX_ACCESS_MODE")
        .is_ok_and(|mode| mode.to_string() == "personal")
}

async fn check_replacement_owner(
    env: &worker::Env,
    id: &SandboxId,
    owner: &WorkloadOwner,
) -> SandboxResult<()> {
    let request = async {
        let stub = super::sandbox_object_stub(env, super::SANDBOX_BINDING, id.as_str())?;
        let mut request = worker::Request::new(
            &format!("https://sandbox.rpc{WORKLOAD_OWNER_PATH}"),
            worker::Method::Get,
        )?;
        let headers = request.headers_mut()?;
        headers.set(WORKLOAD_OWNER_HEADER, &serde_json::to_string(owner)?)?;
        headers.set(SANDBOX_ID_HEADER, id.as_str())?;
        stub.fetch_with_request(request).await
    }
    .await
    .map_err(|error| SandboxError::Io {
        op: "verify replaced workload owner".into(),
        message: error.to_string(),
    })?;
    match request.status_code() {
        200..=299 => Ok(()),
        401 | 403 | 404 => Err(SandboxError::Unauthorized.into()),
        status => Err(SandboxError::Io {
            op: "verify replaced workload owner".into(),
            message: format!("the workload object answered status {status}"),
        }
        .into()),
    }
}

async fn stop_replaced(
    env: &worker::Env,
    old: &SandboxId,
    owner: Option<&WorkloadOwner>,
) -> worker::Result<()> {
    use crate::shared::cloudflare::routing::SANDBOX_SERVICE_PREFIX;
    use crate::shared::rpc::messages::SandboxRef;

    let stub = super::sandbox_object_stub(env, super::SANDBOX_BINDING, old.as_str())?;
    let body = serde_json::to_vec(&SandboxRef {
        sandbox_id: old.to_string(),
    })?;
    let mut init = worker::RequestInit::new();
    init.with_method(worker::Method::Post);
    init.with_body(Some(
        worker::js_sys::Uint8Array::from(body.as_slice()).into(),
    ));
    let mut request = worker::Request::new_with_init(
        &format!("https://sandbox.rpc{SANDBOX_SERVICE_PREFIX}Stop"),
        &init,
    )?;
    let headers = request.headers_mut()?;
    if personal_access(env) {
        let owner =
            owner.ok_or_else(|| worker::Error::RustError("missing workload owner".into()))?;
        headers.set(WORKLOAD_OWNER_HEADER, &serde_json::to_string(owner)?)?;
    } else {
        let token = env.secret(SANDBOX_TOKEN_SECRET)?.to_string();
        headers.set("authorization", &format!("Bearer {token}"))?;
    }
    headers.set("content-type", "application/json")?;
    headers.set(SANDBOX_ID_HEADER, old.as_str())?;
    let response = stub.fetch_with_request(request).await?;
    match response.status_code() {
        200..=299 | 404 => Ok(()),
        status => Err(worker::Error::RustError(format!(
            "stop returned HTTP {status}"
        ))),
    }
}

impl SandboxService for WorkloadActivationService {
    async fn get(
        &self,
        _ctx: RpcCtx,
        request: Request<crate::shared::rpc::messages::SandboxRef>,
    ) -> ConnectResult<Response<crate::shared::control::SandboxInfo>> {
        foundation_compact::SendWrapper::new(async {
            let candidate = self
                .slot
                .read_worker_candidate()
                .await?
                .ok_or(SandboxError::HostNotConfigured)?;
            self.selected_worker(&request.msg.sandbox_id, &candidate)
                .await
        })
        .await
        .map(Response::new)
        .map_err(|error| {
            error
                .current_context()
                .to_connect(self.limits.max_error_message)
                .into()
        })
    }

    async fn stop(
        &self,
        ctx: RpcCtx,
        request: Request<crate::shared::rpc::messages::SandboxRef>,
    ) -> ConnectResult<Response<crate::shared::control::ExitReport>> {
        foundation_compact::SendWrapper::new(self.stop_worker(&ctx, request.into_message(), false))
            .await
            .map(Response::new)
            .map_err(|error| {
                error
                    .current_context()
                    .to_connect(self.limits.max_error_message)
                    .into()
            })
    }

    async fn kill(
        &self,
        ctx: RpcCtx,
        request: Request<crate::shared::rpc::messages::SandboxRef>,
    ) -> ConnectResult<Response<crate::shared::control::ExitReport>> {
        foundation_compact::SendWrapper::new(self.stop_worker(&ctx, request.into_message(), true))
            .await
            .map(Response::new)
            .map_err(|error| {
                error
                    .current_context()
                    .to_connect(self.limits.max_error_message)
                    .into()
            })
    }

    async fn workload_fetch(
        &self,
        ctx: RpcCtx,
        request: Request<Scoped<PortRequest>>,
    ) -> ConnectResult<
        std::pin::Pin<Box<dyn futures::Stream<Item = ConnectResult<ContainerFetchEvent>> + Send>>,
    > {
        let max = self.limits.max_error_message;
        let request = request.into_message();
        if request.sandbox_id != self.id.as_str() {
            return Err(SandboxError::Unauthorized.into());
        }
        let result = foundation_compact::SendWrapper::new(async {
            let candidate = self.slot.read_worker_candidate().await?;
            let history = if HistoryCall::from_rpc(&ctx)?.is_some() {
                if request.inner.method != "GET" {
                    return Err(SandboxError::Unauthorized.into());
                }
                let workload = match &candidate {
                    Some(candidate) => Some(candidate.name.clone()),
                    None => self
                        .container_control()?
                        .sandboxes()
                        .get(self.id.clone())
                        .await?
                        .info()
                        .name()?,
                };
                self.begin_action(&ctx, RemoteAction::Fetch, workload)
                    .await?
            } else {
                None
            };
            let answer = async {
                if let Some(candidate) = candidate {
                    self.selected_worker(&request.sandbox_id, &candidate)
                        .await?;
                    let publication = candidate
                        .publication
                        .ok_or(SandboxError::HostNotConfigured)?;
                    return super::fetch_published_worker(&publication.address, request.inner, max)
                        .await;
                }
                if let Some(owner) = self.access_owner() {
                    return self
                        .container_control()?
                        .fetch_private_service(Some(owner), request.inner)
                        .await;
                }
                let port =
                    self.slot
                        .read_service_port()
                        .await?
                        .ok_or_else(|| SandboxError::NotFound {
                            what: "workload service".into(),
                        })?;
                self.container_control()?
                    .fetch_workload_port(port, request.inner)
                    .await
            }
            .await;
            if let Some(history) = history {
                let outcome = match &answer {
                    Ok(reply) => RemoteOutcome::Verified(Some(TaskEvidence::HttpStatus {
                        code: reply.status,
                    })),
                    Err(_) => RemoteOutcome::Unconfirmed,
                };
                history.record(outcome).await?;
            }
            answer
        })
        .await;
        let answer = result.map_err(|error| error.current_context().to_connect(max))?;
        let head = futures::stream::iter([Ok(ContainerFetchEvent::Head {
            status: answer.status,
            headers: answer.headers,
        })]);
        Ok(Box::pin(head.chain(answer.body.map(move |item| {
            item.map(|data| ContainerFetchEvent::Chunk { data })
                .map_err(|error| error.current_context().to_connect(max).into())
        }))))
    }

    async fn workload_status(
        &self,
        ctx: RpcCtx,
        request: Request<WorkloadReceipt>,
    ) -> ConnectResult<Response<WorkloadStatus>> {
        if request.msg.id != self.id.as_str() {
            return Err(SandboxError::Unauthorized.into());
        }
        let (status, name) = self
            .slot
            .receipt_status(&self.ctx, &self.id, &self.owner)
            .await
            .map_err(|error| {
                error
                    .current_context()
                    .to_connect(self.limits.max_error_message)
            })?;
        let status = match (status, name) {
            (WorkloadStatus::Ready(result), Some(name)) => {
                let selected =
                    foundation_compact::SendWrapper::new(self.index.selected_workload(&name))
                        .await
                        .map_err(|error| {
                            error
                                .current_context()
                                .to_connect(self.limits.max_error_message)
                        })?;
                if selected.is_some_and(|record| {
                    record.id == result.id.as_str()
                        && record.state == crate::shared::control::SandboxState::Ready
                }) {
                    let task = HistoryCall::from_rpc(&ctx).map_err(|error| {
                        error
                            .current_context()
                            .to_connect(self.limits.max_error_message)
                    })?;
                    if let Some(task) = task {
                        self.index
                            .record_workload_task(
                                &task,
                                &self.owner,
                                &name,
                                &self.id,
                                HistoryMutation::Selected {
                                    id: result.id.clone(),
                                    address: result.service_address.clone(),
                                },
                            )
                            .await
                            .map_err(|error| {
                                error
                                    .current_context()
                                    .to_connect(self.limits.max_error_message)
                            })?;
                    }
                    WorkloadStatus::Ready(result)
                } else {
                    WorkloadStatus::Inactive(result)
                }
            }
            (status, _) => status,
        };
        Ok(Response::new(status))
    }

    fn workload_activate(
        &self,
        ctx: RpcCtx,
        receipt: Request<WorkloadReceipt>,
    ) -> impl std::future::Future<Output = ConnectResult<WorkloadActivationReply>> {
        async move {
            if receipt.msg.id != self.id.as_str() {
                return Err(SandboxError::Unauthorized.into());
            }
            let service = self.clone();
            let max_error = self.limits.max_error_message;
            let (accepted, acceptance) = futures::channel::oneshot::channel();
            let (finished, result) = futures::channel::oneshot::channel();
            self.spawn
                .try_spawn(Box::pin(foundation_compact::SendWrapper::new(
                    service.accept_activation(ctx.clone(), receipt.msg, accepted, finished),
                )))
                .map_err(|error| error.current_context().to_connect(max_error))?;

            observe_activation(&ctx, acceptance)
                .await
                .map_err(|error| error.current_context().to_connect(max_error))?;
            let accepted = futures::stream::iter([Ok(WorkloadActivationEvent::Progress(
                crate::shared::driver::CreateProgress::Accepted,
            ))]);
            let ready = futures::stream::once(async move {
                observe_activation(&ctx, result)
                    .await
                    .map(WorkloadActivationEvent::Ready)
                    .map_err(|error| error.current_context().to_connect(max_error).into())
            });
            let events: WorkloadActivationReply = Box::pin(accepted.chain(ready));
            Ok(events)
        }
    }
}

// A Durable Object has one alarm. Keep the earlier of the workload and
// container deadlines, including when the container alarm is rearmed.
async fn arm_workload_expiry(slot: &WorkloadSlot, storage: &worker::Storage) -> worker::Result<()> {
    let Some(expires) = slot
        .receipt_expiry()
        .await
        .map_err(worker_error_from_sandbox)?
    else {
        return Ok(());
    };
    let current = storage
        .get_alarm()
        .await?
        .and_then(|value| u64::try_from(value).ok());
    if current.is_none_or(|value| expires < value) {
        let date = worker::Date::new(worker::DateInit::Millis(expires)).into();
        let alarm = storage
            .as_raw()
            .set_alarm(date, worker::js_sys::Object::new())?;
        worker::js_sys::futures::JsFuture::from(alarm).await?;
    }
    Ok(())
}

async fn observe_activation<T>(
    observer: &RpcCtx,
    result: futures::channel::oneshot::Receiver<SandboxResult<T>>,
) -> SandboxResult<T> {
    if let Some(deadline) = observer.request.deadline {
        use futures::future::{select, Either};
        let elapsed = crate::shared::control::wait_until(deadline, &observer.ctx);
        return match select(Box::pin(elapsed), result).await {
            Either::Left((elapsed, _)) => {
                elapsed?;
                Err(activation_deadline())
            }
            Either::Right((result, _)) => result.map_err(|_| SandboxError::StreamLost)?,
        };
    }
    result.await.map_err(|_| SandboxError::StreamLost)?
}

fn activation_deadline() -> foundation_errstacks::ErrorTrace<SandboxError> {
    SandboxError::from_connect(&foundation_connectrpc::ConnectError::deadline_exceeded(
        "workload activation deadline elapsed",
    ))
    .into()
}

fn ensure_activation_current(call: &RpcCtx) -> SandboxResult<()> {
    if call.remaining_timeout().is_some_and(|time| time.is_zero()) {
        return Err(activation_deadline());
    }
    if call.is_canceled() {
        return Err(SandboxError::StreamLost.into());
    }
    Ok(())
}
