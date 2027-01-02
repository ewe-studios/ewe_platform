//! WebAssembly adapters for a Cloudflare Worker.
//!
//! This is the only module of feature 07 that names a `worker` type. Every
//! JavaScript value and every `worker` future crosses into the `Send + Sync`
//! traits inside [`foundation_compact::SendWrapper`]. The assertion is sound on
//! single-threaded wasm.

pub mod backup;
#[cfg(feature = "cloudflare-grants")]
pub mod grants;
mod http;
mod index_do;
pub(crate) use index_do::history::{WorkerActionContext, WorkerOperation};
mod sandbox_do;

use std::sync::Arc;

use foundation_compact::SendWrapper;
use foundation_db::core::storage_provider::{
    content_etag, BlobPutCondition, BlobStore, StorageError,
};
use futures::{Stream, StreamExt};
use worker::js_sys::futures::JsFuture;
use worker::wasm_bindgen::{JsCast, JsValue};

use crate::shared::cloudflare::storage::{WorkerBinding, WorkerDeploymentStore};
use crate::shared::cloudflare::{
    bounded_port_error_message, port_error_from_text, CloudflareConfig, CloudflareHost,
    ContainerApi, ContainerStart, DoAlarm, DoRecordStore, SandboxIndex,
};
use crate::shared::cloudflare::{PortError, PortRequest, PortResponse};
use crate::shared::control::{RecordStore, RecordWriter, StoreRecordWriter};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::{BoxByteStream, BoxFuture};
use foundation_storage::DeploymentStore;

pub use http::{connect_error_response, read_bounded_body, worker_error_from_sandbox};
pub use index_do::{SandboxIndexObject, WorkerSandboxIndex};
pub use sandbox_do::SandboxObject;

/// Read the complete identity of a personal Worker in either authentication mode.
/// A project Worker without personal bindings keeps its project identity.
///
/// # Errors
/// Reject a missing field, a malformed binding or an inaccessible environment.
pub fn personal_host_binding(
    env: &worker::Env,
) -> worker::Result<Option<crate::shared::personal_host::PersonalHostKey>> {
    Ok(verified_worker_binding(env)?.map(|binding| binding.key().clone()))
}

fn verified_worker_binding(env: &worker::Env) -> worker::Result<Option<WorkerBinding>> {
    let account = "EWE_SANDBOX_ACCOUNT_ID";
    let owner = "EWE_SANDBOX_OWNER_EMAIL";
    let plane = "EWE_SANDBOX_HOST_NAME";
    let present = |name: &str| {
        worker::js_sys::Reflect::has(env, &JsValue::from_str(name))
            .map_err(|_| worker::Error::RustError("cannot check personal host bindings".into()))
    };
    if !present(account)?
        && !present(owner)?
        && !present(plane)?
        && !sandbox_do::personal_access(env)
        && !env
            .var("AGENT_RPC_LOCAL_PRINCIPAL")
            .is_ok_and(|principal| principal.to_string().starts_with("ewe-ph-"))
    {
        return Ok(None);
    }
    let key = crate::shared::personal_host::PersonalHostKey::new(
        &env.var(account)?.to_string(),
        &env.var(owner)?.to_string(),
        &env.var(plane)?.to_string(),
    )
    .map_err(|_| worker::Error::RustError("invalid personal host bindings".into()))?;
    let fingerprint = env
        .var(crate::host_client::HOST_IDENTITY_BINDING)?
        .to_string()
        .parse()
        .map_err(|_| worker::Error::RustError("invalid Worker fingerprint".into()))?;
    WorkerBinding::verify(key, &fingerprint)
        .map(Some)
        .map_err(worker_error_from_sandbox)
}

/// The binding of the sandbox Durable Object.
pub const SANDBOX_BINDING: &str = "SANDBOX";

/// Internal index route for alternate sandbox class identifiers.
pub const CLASS_ROUTE_PREFIX: &str = "/class-route/";
/// The binding of the index Durable Object.
pub const INDEX_BINDING: &str = "SANDBOX_INDEX";
/// The header that the entry sends with the sandbox identifier.
pub const SANDBOX_ID_HEADER: &str = "x-ewe-sandbox-id";
/// The internal path prefix of the index entries.
pub const INDEX_PREFIX: &str = "/index/";
/// The `List` path that the index Durable Object answers.
pub const LIST_PATH: &str = "/ewe.sandbox.control.v1.SandboxService/List";

/// Look up a named sandbox object with the deployment's optional placement hint.
///
/// Cloudflare uses the hint only for the first lookup of this name.
///
/// # Errors
/// Returns an error for an invalid hint or a failed object lookup.
pub fn sandbox_object_stub(
    env: &worker::Env,
    binding: &str,
    name: &str,
) -> worker::Result<worker::Stub> {
    use crate::project_deploy::{DurableObjectLocationHint, DURABLE_OBJECT_LOCATION_HINT_BINDING};

    let namespace = env.durable_object(binding)?;
    let key = JsValue::from(DURABLE_OBJECT_LOCATION_HINT_BINDING);
    let value = worker::js_sys::Reflect::get(env.as_ref(), &key)?;
    if value.is_undefined() {
        return namespace.get_by_name(name);
    }
    let hint = value
        .as_string()
        .ok_or_else(|| worker::Error::RustError("the sandbox location hint must be text".into()))?
        .parse::<DurableObjectLocationHint>()
        .map_err(|error| worker::Error::RustError(error.to_string()))?;
    namespace.get_by_name_with_location_hint(name, hint.as_str())
}

/// The record writer of a Worker Durable Object.
///
/// It queues the record writes of the create task. The Durable Object flushes it
/// on its own async task, where a `worker::Storage` promise settles.
pub type WorkerRecordWriter = StoreRecordWriter;

/// Runs one host input/output future on this Worker's event loop.
///
/// A container promise settles only on the host coroutine. A valtron task parks
/// on a queue wake that the promise never sends, so it hands the future here
/// and waits on a plain in-process cell (#1308, #1309, #1310).
///
/// The future is registered with the Durable Object's `waitUntil`, not with a
/// bare `spawn_local`. workers-rs replaces the wasm module when an instance
/// fails, and a detached `spawn_local` closure from the old instance then
/// throws "Cannot invoke closure from previous WASM instance". The runtime owns
/// a `waitUntil` promise, so a host future cannot outlive its instance.
struct WorkerHostSpawn {
    state: SendWrapper<JsValue>,
}

impl WorkerHostSpawn {
    /// A spawner over one Durable Object state.
    fn new(state: &worker::State) -> Self {
        Self {
            state: SendWrapper::new(
                <worker::worker_sys::DurableObjectState as AsRef<JsValue>>::as_ref(state.as_raw())
                    .clone(),
            ),
        }
    }
}

impl crate::shared::control::HostSpawn for WorkerHostSpawn {
    fn spawn(&self, future: crate::shared::BoxFuture<'static, ()>) {
        if let Err(error) = self.try_spawn(future) {
            tracing::warn!(%error, "the host future was not registered with waitUntil");
        }
    }

    fn try_spawn(
        &self,
        future: crate::shared::BoxFuture<'static, ()>,
    ) -> crate::shared::error::SandboxResult<()> {
        let state: worker::worker_sys::DurableObjectState = self.state.clone().unchecked_into();
        let (start, registered) = futures::channel::oneshot::channel();
        let promise =
            worker::js_sys::futures::future_to_promise(std::panic::AssertUnwindSafe(async move {
                if registered.await.is_ok() {
                    future.await;
                }
                Ok(worker::wasm_bindgen::JsValue::UNDEFINED)
            }));
        let rejected = || crate::shared::error::SandboxError::Io {
            op: "register accepted creation".into(),
            message: "the Durable Object refused the host task".into(),
        };
        state.wait_until(&promise).map_err(|_| rejected())?;
        start.send(()).map_err(|_| rejected().into())
    }

    fn reaps_exits(&self) -> bool {
        // A wait on the container exit would live for the whole sandbox. The
        // Durable Object finds a stopped container on its next request instead.
        true
    }
}

/// A futures stream whose `worker` value asserts `Send` on wasm.
struct WasmSendStream<S>(SendWrapper<S>);

impl<S> Stream for WasmSendStream<S>
where
    S: Stream,
{
    type Item = S::Item;

    fn poll_next(
        self: std::pin::Pin<&mut Self>,
        context: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        // SAFETY: the wrapper is boxed and pinned, so the inner stream never
        // moves after this point.
        let this = unsafe { self.get_unchecked_mut() };
        let inner = unsafe { std::pin::Pin::new_unchecked(&mut *this.0) };
        inner.poll_next(context)
    }
}

/// One worker error as a sandbox error, with the operation that failed.
fn worker_error(
    op: &str,
) -> impl Fn(worker::Error) -> foundation_errstacks::ErrorTrace<SandboxError> + use<'_> {
    move |error| {
        SandboxError::Io {
            op: op.to_string(),
            message: error.to_string(),
        }
        .into()
    }
}

/// One JavaScript error as a sandbox error, with the operation that failed.
fn js_error(
    op: &str,
) -> impl Fn(JsValue) -> foundation_errstacks::ErrorTrace<SandboxError> + use<'_> {
    move |error| {
        SandboxError::Io {
            op: op.to_string(),
            message: describe_js(&error),
        }
        .into()
    }
}

/// `ContainerApi` over the Durable Object's `worker::Container`.
///
/// The adapter holds the Durable Object state, not a `Container`. A `Container`
/// is an input/output (I/O) object of the Durable Object that made it, and the
/// platform refuses to use it from another Durable Object (issue #1125). The
/// adapter therefore obtains the container from its own state at each use, so
/// the container and the TCP port that its fetch creates belong to the object
/// that uses them.
pub struct WorkerContainer {
    state: SendWrapper<JsValue>,
    max_error_message: usize,
}

impl WorkerContainer {
    /// The adapter over one Durable Object state.
    #[must_use]
    pub fn new(state: &worker::State) -> Self {
        Self::new_with_max_error_message(
            state,
            crate::shared::limits::SandboxLimits::default().max_error_message,
        )
    }

    /// The adapter with the cap on one port error text.
    #[must_use]
    pub fn new_with_max_error_message(state: &worker::State, max: usize) -> Self {
        Self {
            state: SendWrapper::new(
                <worker::worker_sys::DurableObjectState as AsRef<JsValue>>::as_ref(state.as_raw())
                    .clone(),
            ),
            max_error_message: max,
        }
    }

    /// The container of this Durable Object, made in the current call.
    ///
    /// The `container` getter of the Durable Object state can throw. An
    /// exception that leaves wasm makes workers-rs replace the wasm module,
    /// and every closure of the old module is then stale. The getter is
    /// therefore read through `Reflect`, so a throwing host reads as "no
    /// container" and never aborts the module.
    fn container(&self) -> Option<worker::Container> {
        let state: worker::worker_sys::DurableObjectState = self.state.clone().unchecked_into();
        match worker::js_sys::Reflect::get(&state, &JsValue::from_str("container")) {
            Ok(value) if !value.is_undefined() && !value.is_null() => {
                // The getter answered a value, so it is the container of this
                // state. `unchecked_from_js` is the same wrap that the
                // wasm-bindgen getter makes; `dyn_into` would run a class check
                // that the local runtime does not answer.
                let inner: worker::worker_sys::Container =
                    worker::wasm_bindgen::JsCast::unchecked_from_js(value);
                Some(worker::Container::from(inner))
            }
            Ok(_value) => None,
            Err(error) => {
                worker::console_warn!(
                    "the Durable Object container is not readable: {}",
                    describe_js(&error)
                );
                None
            }
        }
    }
}

/// One JavaScript error as text, for a console line.
fn describe_js(value: &JsValue) -> String {
    if let Some(error) = value.dyn_ref::<worker::js_sys::Error>() {
        return format!(
            "{}: {}",
            String::from(error.name()),
            String::from(error.message())
        );
    }
    format!("{value:?}")
}

impl ContainerApi for WorkerContainer {
    fn running(&self) -> bool {
        self.status() == Some(crate::shared::container::ContainerStatus::Running)
    }

    fn status(&self) -> Option<crate::shared::container::ContainerStatus> {
        use crate::shared::container::ContainerStatus;
        let container = self.container()?;
        // The `running` getter can throw while the local runtime reaps a
        // container. A throwing getter must not abort the wasm module, so the
        // value is read through `Reflect`. A throw is "unknown", never
        // "stopped": a control plane must not reap a live sandbox from it.
        let container: JsValue = container.into();
        match worker::js_sys::Reflect::get(&container, &JsValue::from_str("running")) {
            Ok(value) => Some(match value.as_bool() {
                Some(true) => ContainerStatus::Running,
                Some(false) => ContainerStatus::Stopped,
                None => ContainerStatus::Starting,
            }),
            Err(error) => {
                worker::console_warn!(
                    "the container running state is not readable: {}",
                    describe_js(&error)
                );
                None
            }
        }
    }

    fn start(&self, options: ContainerStart) -> SandboxResult<()> {
        use worker::js_sys::{Array, Map, Object, Reflect};

        let Some(container) = self.container() else {
            return Err(SandboxError::HostNotConfigured.into());
        };

        let startup = Object::new();
        let env = Map::new();
        let set = |object: &Object, key: &str, value: &JsValue| -> SandboxResult<()> {
            let written =
                Reflect::set(object, &JsValue::from_str(key), value).map_err(|error| {
                    worker_error("cloudflare container start options")(error.into())
                })?;
            if !written {
                return Err(SandboxError::Io {
                    op: "cloudflare container start options".into(),
                    message: format!("could not set {key}"),
                }
                .into());
            }
            Ok(())
        };
        let entrypoint: Array = options
            .entrypoint
            .iter()
            .map(|word| JsValue::from_str(word))
            .collect();
        set(&startup, "entrypoint", entrypoint.as_ref())?;
        set(
            &startup,
            "enableInternet",
            &JsValue::from_bool(options.enable_internet),
        )?;
        // The container API reads a record of environment entries.
        for (key, value) in &options.env {
            env.set(&JsValue::from_str(key), &JsValue::from_str(value));
        }
        let env = Object::from_entries(env.as_ref()).map_err(|error| {
            worker_error("cloudflare container start environment")(error.into())
        })?;
        set(&startup, "env", env.as_ref())?;
        let raw: &worker::worker_sys::Container = container.as_ref().unchecked_ref();
        raw.start(startup.as_ref()).map_err(|error| {
            SandboxError::SubstrateApi {
                status: 0,
                message: describe_js(&error),
            }
            .into()
        })
    }

    fn destroy(&self) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(SendWrapper::new(async move {
            let Some(container) = self.container() else {
                return Ok(());
            };
            container
                .destroy(None)
                .await
                .map_err(worker_error("cloudflare container destroy"))
        }))
    }

    fn signal(&self, signo: i32) -> SandboxResult<()> {
        let Some(container) = self.container() else {
            return Err(SandboxError::HostNotConfigured.into());
        };
        container
            .signal(signo)
            .map_err(worker_error("cloudflare container signal"))
    }

    fn wait_for_exit(&self) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(SendWrapper::new(async move {
            // A container that is already gone has finished its exit wait.
            let Some(container) = self.container() else {
                return Ok(());
            };
            container
                .wait_for_exit()
                .await
                .map_err(worker_error("cloudflare container wait"))
        }))
    }

    fn fetch(
        &self,
        port: u16,
        request: PortRequest,
    ) -> BoxFuture<'_, Result<PortResponse, PortError>> {
        Box::pin(SendWrapper::new(async move {
            let Some(container) = self.container() else {
                return Err(PortError::Other(bounded_port_error_message(
                    "the Durable Object has no container",
                    self.max_error_message,
                )));
            };
            let fetcher = container.get_tcp_port(port).map_err(|error| {
                port_error_from_text(&error.to_string(), self.max_error_message)
            })?;
            let worker_request = worker_port_request(
                "http://container.local",
                request,
                self.max_error_message,
                false,
            )?;
            let response = fetcher
                .fetch_request(worker_request)
                .await
                .map_err(|error| {
                    port_error_from_text(&error.to_string(), self.max_error_message)
                })?;
            worker_port_response(response, self.max_error_message)
        }))
    }
}

fn worker_port_request(
    authority: &str,
    request: PortRequest,
    limit: usize,
    fixed_authority: bool,
) -> Result<worker::Request, PortError> {
    let headers = worker::Headers::new();
    for (name, value) in request.headers {
        headers.append(&name, &value).map_err(|error| {
            PortError::Other(bounded_port_error_message(&error.to_string(), limit))
        })?;
    }
    let mut init = worker::RequestInit::new();
    init.with_method(worker::Method::from(request.method));
    init.with_headers(headers);
    if fixed_authority {
        init.with_redirect(worker::RequestRedirect::Manual);
    }
    if !request.body.is_empty() {
        let body = worker::js_sys::Uint8Array::from(request.body.as_slice());
        init.with_body(Some(JsValue::from(body)));
    }
    let path = format!("{authority}/{}", request.path.trim_start_matches('/'));
    worker::Request::new_with_init(&path, &init)
        .map_err(|error| PortError::Other(bounded_port_error_message(&error.to_string(), limit)))
}

async fn fetch_published_worker(
    address: &str,
    mut request: PortRequest,
    limit: usize,
) -> SandboxResult<PortResponse> {
    let invalid = |_| SandboxError::HostNotConfigured;
    let url = worker::Url::parse(address).map_err(invalid)?;
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(SandboxError::HostNotConfigured.into());
    }
    request
        .headers
        .retain(|(name, _)| !name.eq_ignore_ascii_case("host"));
    let request = worker_port_request(address.trim_end_matches('/'), request, limit, true)
        .map_err(|error| crate::shared::cloudflare::port_fetch_error(&error))?;
    let response = worker::Fetch::Request(request)
        .send()
        .await
        .map_err(|error| {
            crate::shared::cloudflare::port_fetch_error(&port_error_from_text(
                &error.to_string(),
                limit,
            ))
        })?;
    worker_port_response(response, limit)
        .map_err(|error| crate::shared::cloudflare::port_fetch_error(&error))
}

async fn verify_worker_ready(
    address: &str,
    ctx: &foundation_context::Ctx,
    call: &foundation_connectrpc::RpcCtx,
    limits: &crate::shared::limits::SandboxLimits,
) -> SandboxResult<()> {
    use crate::shared::control::wait_until;
    use futures::{FutureExt, StreamExt};

    let clock = ctx.clock();
    let deadline = clock.now()
        + call
            .remaining_timeout()
            .unwrap_or_else(|| limits.create_deadline())
            .min(limits.create_deadline());
    let cancel = call.cancel_signal();
    let expired = || SandboxError::ExecTimeout;
    loop {
        let request = crate::shared::container::PortRequest {
            method: "GET".into(),
            path: "/".into(),
            headers: vec![("cache-control".into(), "no-cache".into())],
            body: Vec::new(),
        };
        let response = futures::select! {
            response = fetch_published_worker(address, request, limits.max_error_message).fuse() => response?,
            timer = wait_until(deadline, ctx).fuse() => { timer?; return Err(expired().into()); },
            () = cancel.cancelled().fuse() => return Err(SandboxError::StreamLost.into()),
        };
        let provider_error = response
            .headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("cf-error-type"))
            .map(|(_, value)| value.as_str());
        match provider_error {
            Some("1022" | "1042") => {}
            Some(_) => return Err(SandboxError::HostNotConfigured.into()),
            None if response.status == 404
                && response
                    .headers
                    .iter()
                    .any(|(name, _)| name.eq_ignore_ascii_case("cf-ray")) =>
            {
                let mut body = response.body;
                let mut message = Vec::new();
                loop {
                    let chunk = futures::select! {
                        chunk = body.next().fuse() => chunk,
                        timer = wait_until(deadline, ctx).fuse() => { timer?; return Err(expired().into()); },
                        () = cancel.cancelled().fuse() => return Err(SandboxError::StreamLost.into()),
                    };
                    let Some(chunk) = chunk else {
                        break;
                    };
                    let chunk = chunk?;
                    if chunk.len() > limits.max_error_message.saturating_sub(message.len()) {
                        return Ok(());
                    }
                    message.extend_from_slice(&chunk);
                }
                if !matches!(
                    String::from_utf8_lossy(&message).trim(),
                    "error code: 1022" | "error code: 1042"
                ) {
                    return Ok(());
                }
            }
            None => return Ok(()),
        }
        let retry = (clock.now() + limits.start_retry_backoff).min(deadline);
        wait_until(retry, ctx).await?;
        if clock.now() >= deadline {
            return Err(expired().into());
        }
    }
}

fn worker_port_response(
    mut response: worker::Response,
    limit: usize,
) -> Result<PortResponse, PortError> {
    let status = response.status_code();
    let headers = response.headers().entries().collect::<Vec<_>>();
    // A HEAD or 204 response has a valid head and no readable body.
    if matches!(response.body(), worker::ResponseBody::Empty) {
        return Ok(PortResponse {
            status,
            headers,
            body: Box::pin(futures::stream::empty()),
        });
    }

    let stream = response
        .stream()
        .map_err(|error| port_error_from_text(&error.to_string(), limit))?;
    let body = stream.map(move |item| {
        item.map_err(|error| {
            SandboxError::Io {
                op: "container fetch".to_string(),
                message: bounded_port_error_message(&error.to_string(), limit),
            }
            .into()
        })
    });
    let body: BoxByteStream = Box::pin(WasmSendStream(SendWrapper::new(body)));
    Ok(PortResponse {
        status,
        headers,
        body,
    })
}

/// The Worker secret that authenticates sandbox control calls.
pub const SANDBOX_TOKEN_SECRET: &str = "SANDBOX_TOKEN";

/// Reads the runtime capability for this registered project.
/// # Errors
/// Returns a configuration error when the declared runtime cannot be decoded.
pub fn program_runtime(
    env: &worker::Env,
) -> worker::Result<Option<crate::shared::guest_deploy::CloudflareProgramRuntime>> {
    let value = match env.var(crate::shared::guest_deploy::PROGRAM_RUNTIME_BINDING) {
        Ok(value) => value.to_string(),
        Err(_) => return Ok(None),
    };
    serde_json::from_str(&value).map(Some).map_err(|error| {
        worker::Error::RustError(format!("invalid program runtime binding: {error}"))
    })
}

fn worker_destination(
    env: &worker::Env,
    project: &crate::host_client::HostIdentity,
    receipt: &crate::shared::ids::SandboxId,
    script_name: Option<&str>,
) -> SandboxResult<crate::shared::worker_workload::WorkerPublicationDestination> {
    let key = personal_host_binding(env)
        .map_err(|_| SandboxError::HostNotConfigured)?
        .ok_or(SandboxError::HostNotConfigured)?;
    let endpoint = env
        .var("AGENT_RPC_PUBLIC_URL")
        .map_err(|_| SandboxError::HostNotConfigured)?
        .to_string();
    crate::shared::worker_workload::WorkerPublicationDestination::for_receipt_with_name(
        &key,
        project,
        &endpoint,
        receipt,
        script_name,
    )
}

/// `BlobStore` over the Durable Object's `worker::Storage`.
pub struct WorkerStorage {
    inner: Arc<SendWrapper<worker::Storage>>,
    tag: SendWrapper<String>,
}

impl WorkerStorage {
    /// The adapter over one worker storage.
    #[must_use]
    pub fn new(storage: worker::Storage) -> Self {
        Self::with_tag(storage, String::new())
    }

    /// The adapter over one worker storage, with the object identifier in its
    /// error lines.
    #[must_use]
    pub fn with_tag(storage: worker::Storage, tag: impl Into<String>) -> Self {
        Self {
            inner: Arc::new(SendWrapper::new(storage)),
            tag: SendWrapper::new(tag.into()),
        }
    }
}

#[async_trait::async_trait]
impl BlobStore for WorkerStorage {
    async fn get_blob(&self, key: &str) -> Result<Option<Vec<u8>>, StorageError> {
        SendWrapper::new(self.inner.get::<Vec<u8>>(key))
            .await
            .map_err(|error| StorageError::Backend(format!("cloudflare storage get: {error}")))
    }

    async fn put_blob(&self, key: &str, value: &[u8]) -> Result<(), StorageError> {
        SendWrapper::new(async {
            if key.starts_with("vfs/") {
                // Keep each file block as bytes. A JavaScript number array expands every byte.
                self.inner
                    .put_raw(key, worker::js_sys::Uint8Array::from(value))
                    .await
            } else {
                self.inner.put(key, value).await
            }
        })
        .await
        .map_err(|error| StorageError::Backend(format!("cloudflare storage put: {error}")))
    }

    async fn put_blob_conditionally(
        &self,
        key: &str,
        value: &[u8],
        condition: BlobPutCondition,
    ) -> Result<(), StorageError> {
        let reserved = SendWrapper::new(async {
            use std::{cell::Cell, rc::Rc};
            use worker::js_sys::{futures::future_to_promise, Array, Promise, Uint8Array};
            use worker::wasm_bindgen::closure::Closure;
            use worker::worker_sys::DurableObjectTransaction;

            let result = Rc::new(Cell::new(false));
            let completed = Rc::clone(&result);
            let name = key.to_owned();
            let data = value.to_vec();
            // The platform can retry the transaction callback.
            let transaction = Closure::<dyn FnMut(DurableObjectTransaction) -> Promise>::new(
                move |transaction: DurableObjectTransaction| {
                    let name = name.clone();
                    let value = Uint8Array::from(data.as_slice());
                    let completed = Rc::clone(&completed);
                    let condition = condition.clone();
                    future_to_promise(std::panic::AssertUnwindSafe(async move {
                        let existing = JsFuture::from(transaction.get(&name)?).await?;
                        let available = match condition {
                            BlobPutCondition::IfNoneMatch => existing.is_undefined(),
                            BlobPutCondition::IfMatch(expected) => {
                                if !(Array::is_array(&existing)
                                    || existing.is_instance_of::<Uint8Array>())
                                {
                                    false
                                } else {
                                    content_etag(&Uint8Array::new(&existing).to_vec()) == expected
                                }
                            }
                        };
                        if available {
                            JsFuture::from(transaction.put(&name, value.into())?).await?;
                        }
                        completed.set(available);
                        Ok(JsValue::UNDEFINED)
                    }))
                },
            );
            JsFuture::from(self.inner.as_raw().transaction(&transaction)?).await?;
            Ok::<_, JsValue>(result.get())
        })
        .await
        .map_err(|_| StorageError::Backend("cannot reserve a Durable Object storage key".into()))?;
        if reserved {
            Ok(())
        } else {
            Err(StorageError::PreconditionFailed(key.to_owned()))
        }
    }

    async fn delete_blob(&self, key: &str) -> Result<(), StorageError> {
        SendWrapper::new(self.inner.delete(key))
            .await
            .map(|_removed| ())
            .map_err(|error| {
                worker::console_error!(
                    "the storage delete of {key} in {} failed: {error}",
                    self.tag.as_str()
                );
                StorageError::Backend(format!("cloudflare storage delete: {error}"))
            })
    }

    async fn blob_exists(&self, key: &str) -> Result<bool, StorageError> {
        self.get_blob(key).await.map(|value| value.is_some())
    }

    async fn list_blobs_after(
        &self,
        prefix: &str,
        start_after: Option<&str>,
        limit: Option<usize>,
    ) -> Result<foundation_db::traits::BlobListStream, StorageError> {
        let state = (
            Arc::clone(&self.inner),
            prefix.to_owned(),
            start_after.map(str::to_owned),
            limit.unwrap_or(usize::MAX),
        );
        Ok(Box::pin(futures::stream::try_unfold(
            state,
            |(storage, prefix, cursor, remaining)| {
                SendWrapper::new(async move {
                    if remaining == 0 {
                        return Ok(None);
                    }
                    // The object returns values with the keys. Request only the next
                    // entry so a directory scan never buffers all stored file blocks.
                    let mut options = worker::ListOptions::new().prefix(&prefix).limit(1);
                    let start;
                    if let Some(cursor) = cursor.filter(|key| key >= &prefix) {
                        // The start bound is inclusive. The zero byte follows this key.
                        start = format!("{cursor}\0");
                        options = options.start(&start);
                    }
                    let map = storage.list_with_options(options).await.map_err(|error| {
                        StorageError::Backend(format!("list object keys: {error}"))
                    })?;
                    let next = map
                        .keys()
                        .next()
                        .map_err(|_| StorageError::Backend("cannot read object key".into()))?;
                    if next.done() {
                        return Ok(None);
                    }
                    let key = next
                        .value()
                        .as_string()
                        .ok_or_else(|| StorageError::Backend("invalid object key".into()))?;
                    Ok(Some((
                        key.clone(),
                        (storage, prefix, Some(key), remaining - 1),
                    )))
                })
            },
        )))
    }

    /// Derive the `ETag` from the stored bytes. The Durable Object processes
    /// one instance on one thread, and the caller holds its grant lock, so the
    /// default check-then-write is serial here.
    async fn blob_etag(&self, key: &str) -> Result<Option<String>, StorageError> {
        Ok(self.get_blob(key).await?.as_deref().map(content_etag))
    }
}

/// `DoAlarm` over the Durable Object's one alarm.
pub struct WorkerAlarm(SendWrapper<worker::worker_sys::DurableObjectStorage>);

impl WorkerAlarm {
    /// The adapter over one Durable Object storage.
    #[must_use]
    pub fn new(storage: worker::worker_sys::DurableObjectStorage) -> Self {
        Self(SendWrapper::new(storage))
    }
}

impl DoAlarm for WorkerAlarm {
    fn set(&self, at_unix_ms: u64) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(SendWrapper::new(async move {
            let date = worker::Date::new(worker::DateInit::Millis(at_unix_ms)).into();
            let promise = self
                .0
                .set_alarm(date, worker::js_sys::Object::new())
                .map_err(js_error("cloudflare alarm"))?;
            JsFuture::from(promise)
                .await
                .map(|_value| ())
                .map_err(js_error("cloudflare alarm"))
        }))
    }

    fn clear(&self) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(SendWrapper::new(async move {
            let promise = self
                .0
                .delete_alarm(worker::js_sys::Object::new())
                .map_err(js_error("cloudflare alarm"))?;
            JsFuture::from(promise)
                .await
                .map(|_value| ())
                .map_err(js_error("cloudflare alarm"))
        }))
    }
}

impl CloudflareHost {
    /// Builds the host bundle of one Durable Object.
    ///
    /// # Errors
    /// [`SandboxError::HostNotConfigured`] when the Durable Object has no
    /// container, or the error of the worker storage call.
    pub fn from_state(
        state: &worker::State,
        index: Arc<dyn SandboxIndex>,
        config: CloudflareConfig,
    ) -> SandboxResult<Self> {
        let tag = state.id().to_string();
        let storage: Arc<dyn BlobStore> =
            Arc::new(WorkerStorage::with_tag(state.storage(), tag.clone()));
        let raw_storage = state
            .as_raw()
            .storage()
            .map_err(js_error("cloudflare storage"))?;
        let alarm: Arc<dyn DoAlarm> = Arc::new(WorkerAlarm::new(raw_storage));
        let store: Arc<dyn RecordStore> = Arc::new(DoRecordStore::new(
            Arc::clone(&storage),
            Arc::clone(&index),
            Arc::clone(&alarm),
        ));
        Self::with_ports(state, config, storage, alarm, index, store)
    }

    fn from_deployment(
        state: &worker::State,
        config: CloudflareConfig,
        pair: &WorkerDeploymentStore,
    ) -> SandboxResult<Self> {
        Self::with_ports(
            state,
            config,
            pair.storage(),
            pair.alarm(),
            pair.index(),
            Arc::new(pair.repository().clone()),
        )
    }

    fn with_ports(
        state: &worker::State,
        config: CloudflareConfig,
        storage: Arc<dyn BlobStore>,
        alarm: Arc<dyn DoAlarm>,
        index: Arc<dyn SandboxIndex>,
        store: Arc<dyn RecordStore>,
    ) -> SandboxResult<Self> {
        let container = Arc::new(WorkerContainer::new_with_max_error_message(
            state,
            config.max_error_message,
        ));
        // A container getter that throws reads as "no container". The typed
        // error below names the missing binding; a throw here must not abort the
        // wasm module.
        if container.container().is_none() {
            return Err(foundation_errstacks::ErrorTrace::new(
                SandboxError::HostNotConfigured,
            ));
        }
        let record_writer: Arc<dyn RecordWriter> = Arc::new(WorkerRecordWriter::new(store));
        Ok(Self {
            container,
            storage,
            alarm,
            index,
            service: None,
            record_writer,
            host_spawn: Some(Arc::new(WorkerHostSpawn::new(state))),
            config: Arc::new(config),
        })
    }
}

mod workload_program;
