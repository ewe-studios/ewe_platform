//! The Durable Object of one container sandbox.

use std::io;
use std::str::FromStr;
use std::sync::Arc;

use foundation_connectrpc::{CancelSignal, ConnectResult, Request, Response, RpcCtx};
use foundation_context::env::EntropySourceExt;
use foundation_context::Ctx;
use futures::lock::Mutex;
use futures::StreamExt as _;
use worker::wasm_bindgen::{closure::Closure, JsCast as _};
use worker::web_sys::AbortSignal;

use crate::host_client::{HostIdentity, HOST_IDENTITY_BINDING};
use crate::shared::cloudflare::control::{dispatch_streaming, dispatch_with_body};
use crate::shared::cloudflare::routing::is_workload_stage_path;
use crate::shared::cloudflare::workload::{
    ClaimedWorkload, CloudflareWorkloadLimits, WorkloadOwner, WorkloadSlot,
};
use crate::shared::cloudflare::{
    is_create_path, CloudflareConfig, CloudflareHost, DoControlPlane, GuestServiceLaunch,
    SandboxIndex, SendStream,
};
use crate::shared::container::PortRequest;
use crate::shared::control::authorize;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::guest_deploy::{
    WorkloadActivationEvent, WorkloadReceipt, WorkloadResult, WorkloadUpload,
};
use crate::shared::ids::SandboxId;
use crate::shared::limits::SandboxLimits;
use crate::shared::rpc::messages::{ContainerFetchEvent, Scoped};
use crate::shared::rpc::{register_sandbox_service, SandboxService};
use crate::shared::spec::SANDBOX_NAME_LABEL;
use crate::shared::Secret;

use super::http::{simple_request, worker_response};
use super::index_do::WorkerSandboxIndex;
use super::workload_program::install_program;
use super::{
    connect_error_response, read_bounded_body, worker_error_from_sandbox, WorkerAlarm,
    WorkerStorage, SANDBOX_ID_HEADER, SANDBOX_TOKEN_SECRET,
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
            ctx,
            limits,
            control: Mutex::new(None),
            workload: Mutex::new(None),
            workload_limits: CloudflareWorkloadLimits::default(),
        }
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
        if request.path().ends_with("/WorkloadActivate")
            || request.path().ends_with("/WorkloadFetch")
        {
            return self.activate_workload(request, id, &body).await;
        }
        let parts = simple_request(&request, &body)?;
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
        let parts = if is_create_path(&request.path()) {
            let cancel = CancelSignal::default();
            let abort = RequestAbort::new(request.inner().signal(), &cancel)?;
            if let Err(error) = control.arm_create_expiry(cancel.clone()).await {
                return self.error_response(&request, &body, error.current_context().clone());
            }
            let mut response = control.handle_with_cancel(parts, cancel).await;
            response.body = Box::pin(SendStream::new(response.body.map(move |item| {
                let _listener = &abort;
                item
            })));
            response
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
        let slot = self.workload_slot().await?;
        let control = self
            .control(None)
            .await
            .map_err(worker_error_from_sandbox)?;
        if let Some(name) = slot
            .expired_activation(&self.ctx)
            .await
            .map_err(worker_error_from_sandbox)?
        {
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
        if slot
            .expire(&self.ctx)
            .await
            .map_err(worker_error_from_sandbox)?
        {
            return worker::Response::empty();
        }
        let Some(control) = control else {
            return worker::Response::empty();
        };
        control.on_alarm().await;
        worker::Response::empty()
    }

    fn workload_owner(&self, request: &worker::Request) -> SandboxResult<WorkloadOwner> {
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
        let project = self
            .env
            .var(HOST_IDENTITY_BINDING)
            .map_err(convert)?
            .to_string()
            .parse::<HostIdentity>()?;
        Ok(WorkloadOwner::from_bearer(project, &secret))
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
        let control = self
            .control(Some(id.clone()))
            .await
            .map_err(worker_error_from_sandbox)?
            .ok_or_else(|| worker_error_from_sandbox(SandboxError::HostNotConfigured))?;
        let service = WorkloadActivationService {
            ctx: self.ctx.clone(),
            owner,
            slot: self.workload_slot().await?,
            id,
            limits: self.limits.clone(),
            index: Arc::new(WorkerSandboxIndex::new(self.env.clone())),
            env: Arc::new(foundation_compact::SendWrapper::new(self.env.clone())),
            control: Arc::clone(&control),
        };
        let mut router = foundation_connectrpc::Router::new();
        register_sandbox_service(&mut router, Arc::new(service));
        let cancel = CancelSignal::default();
        let abort = RequestAbort::new(request.inner().signal(), &cancel)?;
        let mut answer = dispatch_streaming(
            self.ctx.clone(),
            &router.into_handler(),
            simple_request(&request, body)?,
            control.config().stream_queue_len,
            Some(control.config().stream_max_duration),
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

    async fn workload_slot(&self) -> worker::Result<Arc<WorkloadSlot>> {
        let mut slot = self.workload.lock().await;
        if let Some(slot) = slot.as_ref() {
            return Ok(Arc::clone(slot));
        }
        let storage = self.state.as_raw().storage().map_err(|error| {
            worker::Error::RustError(format!("cannot open workload storage: {error:?}"))
        })?;
        let initialized = Arc::new(WorkloadSlot::new(
            Arc::new(WorkerStorage::new(self.state.storage())),
            Arc::new(WorkerAlarm::new(storage)),
            self.workload_limits.clone(),
        ));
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
        let index: Arc<dyn SandboxIndex> = Arc::new(WorkerSandboxIndex::new(self.env.clone()));
        let name = id
            .as_ref()
            .map_or_else(|| "sandbox".to_string(), ToString::to_string);
        let mut config = CloudflareConfig::new()
            .with_name(name)
            .with_idle_timeout(idle_timeout(&self.env));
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
        config.guest_service = self.guest_service().await?;
        let host = CloudflareHost::from_state(&self.state, index, config)?;
        let opened = DoControlPlane::open(self.ctx.clone(), host, id, self.limits.clone()).await?;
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
    owner: WorkloadOwner,
    runtime: Option<crate::shared::guest_deploy::CloudflareProgramRuntime>,
    slot: Arc<WorkloadSlot>,
    id: SandboxId,
    limits: SandboxLimits,
}

impl SandboxService for WorkloadStageService {
    async fn workload_stage(
        &self,
        _ctx: RpcCtx,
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
        self.runtime
            .as_ref()
            .ok_or(SandboxError::HostNotConfigured)?
            .confirm(begin.requirements.runtime.as_ref())
            .map_err(|error| {
                error
                    .current_context()
                    .to_connect(self.limits.max_error_message)
            })?;
        self.slot
            .stage(&self.ctx, self.owner.clone(), begin, requests, &self.limits)
            .await
            .map_err(|error| {
                error
                    .current_context()
                    .to_connect(self.limits.max_error_message)
            })?;
        Ok(Response::new(WorkloadReceipt {
            id: self.id.to_string(),
        }))
    }
}

type WorkloadActivationReply =
    std::pin::Pin<Box<dyn futures::Stream<Item = ConnectResult<WorkloadActivationEvent>> + Send>>;

const WORKLOAD_DIGEST_LABEL: &str = "ewe.workload-sha256";

#[derive(Clone)]
struct WorkloadActivationService {
    ctx: Ctx,
    owner: WorkloadOwner,
    slot: Arc<WorkloadSlot>,
    id: SandboxId,
    limits: SandboxLimits,
    index: Arc<WorkerSandboxIndex>,
    env: Arc<foundation_compact::SendWrapper<worker::Env>>,
    control: Arc<DoControlPlane>,
}

impl WorkloadActivationService {
    async fn stop_replaced(&self, old: &SandboxId) -> worker::Result<()> {
        use crate::shared::cloudflare::routing::SANDBOX_SERVICE_PREFIX;
        use crate::shared::rpc::messages::SandboxRef;

        let stub = super::sandbox_object_stub(&self.env, super::SANDBOX_BINDING, old.as_str())?;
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
        let token = self.env.secret(SANDBOX_TOKEN_SECRET)?.to_string();
        let headers = request.headers_mut()?;
        headers.set("authorization", &format!("Bearer {token}"))?;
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
            let attempt = self.control.fetch_workload_port(port, request);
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

    async fn activate(self, cancel: CancelSignal) -> SandboxResult<WorkloadResult> {
        let (begin, bytes) = match self.slot.claim(&self.ctx, &self.owner).await? {
            ClaimedWorkload::Activate { begin, bytes } => (begin, bytes),
            ClaimedWorkload::Complete(result) => return Ok(result),
        };
        if let Some(active) = self
            .index
            .selected_workload(&begin.requirements.name)
            .await?
        {
            if active.labels.get(WORKLOAD_DIGEST_LABEL) == Some(&begin.sha256)
                && active.state == crate::shared::control::SandboxState::Ready
            {
                let result = WorkloadResult {
                    id: active.id.parse::<SandboxId>()?,
                    service_address: None,
                };
                self.slot
                    .complete(&self.ctx, &self.owner, result.clone())
                    .await?;
                return Ok(result);
            }
        }
        let previous = begin.requirements.expected_id.clone();
        let outcome = async {
            let sandbox = self
                .control
                .prepare_workload_container(self.limits.clone(), cancel.clone())
                .await?;
            install_program(&self.ctx, &sandbox, &begin, bytes).await?;
            if let Some(port) = begin.manifest.service_port {
                self.wait_for_service(port, &cancel).await?;
            }

            if cancel.is_canceled() {
                return Err(SandboxError::StreamLost.into());
            }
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
                    .complete(&self.ctx, &self.owner, result.clone())
                    .await?;
                if let Some(old) = previous.filter(|id| id != &self.id) {
                    if let Err(error) = self.stop_replaced(&old).await {
                        tracing::warn!(%error, "cannot stop the replaced workload; its idle alarm remains active");
                    }
                }
                Ok(result)
            }
            Err(error) => {
                self.control.discard_workload_container().await;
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

impl SandboxService for WorkloadActivationService {
    async fn workload_fetch(
        &self,
        _ctx: RpcCtx,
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
            let port =
                self.slot
                    .read_service_port()
                    .await?
                    .ok_or_else(|| SandboxError::NotFound {
                        what: "workload service".into(),
                    })?;
            self.control.fetch_workload_port(port, request.inner).await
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

    fn workload_activate(
        &self,
        ctx: RpcCtx,
        receipt: Request<WorkloadReceipt>,
    ) -> impl std::future::Future<Output = ConnectResult<WorkloadActivationReply>> {
        if receipt.msg.id != self.id.as_str() {
            return std::future::ready(Err(SandboxError::Unauthorized.into()));
        }
        let service = self.clone();
        let cancel = ctx.cancel_signal().clone();
        let max_error = self.limits.max_error_message;
        let accepted = futures::stream::iter([Ok(WorkloadActivationEvent::Progress(
            crate::shared::driver::CreateProgress::Accepted,
        ))]);
        let run = futures::stream::once(foundation_compact::SendWrapper::new(async move {
            service
                .activate(cancel)
                .await
                .map(WorkloadActivationEvent::Ready)
                .map_err(|error| error.current_context().to_connect(max_error).into())
        }));
        let events: WorkloadActivationReply = Box::pin(accepted.chain(run));
        std::future::ready(Ok(events))
    }
}
