//! WebAssembly adapters for a Cloudflare Worker.
//!
//! This is the only module of feature 07 that names a `worker` type. Every
//! JavaScript value and every `worker` future crosses into the `Send + Sync`
//! traits inside [`foundation_compact::SendWrapper`]. The assertion is sound on
//! single-threaded wasm.

use std::sync::Arc;

use foundation_compact::SendWrapper;
use foundation_context::Ctx;
use futures::{Stream, StreamExt};
use worker::js_sys::futures::JsFuture;
use worker::wasm_bindgen::{JsCast, JsValue};

use crate::shared::cloudflare::{
    port_error_from_text, CloudflareConfig, CloudflareHost, ContainerApi, ContainerStart, DoAlarm,
    DoRecordStore, DoStorage, ModelBackend, ModelClient, ModelRequest, SandboxIndex,
    ServiceBinding,
};
use crate::shared::cloudflare::{PortError, PortRequest, PortResponse};
use crate::shared::control::{RecordStore, RecordWriter, StoreRecordWriter};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::{BoxByteStream, BoxFuture};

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
struct WorkerHostSpawn;

impl crate::shared::control::HostSpawn for WorkerHostSpawn {
    fn spawn(&self, future: crate::shared::BoxFuture<'static, ()>) {
        wasm_bindgen_futures::spawn_local(future);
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

/// One worker error as a sandbox error.
fn worker_error(error: worker::Error) -> foundation_errstacks::ErrorTrace<SandboxError> {
    SandboxError::Io {
        op: "cloudflare".to_string(),
        message: error.to_string(),
    }
    .into()
}

/// One JavaScript error as a sandbox error.
fn js_error(error: JsValue) -> foundation_errstacks::ErrorTrace<SandboxError> {
    SandboxError::Io {
        op: "cloudflare".to_string(),
        message: format!("{error:?}"),
    }
    .into()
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
    fn container(&self) -> Option<worker::Container> {
        let state: worker::worker_sys::DurableObjectState = self.state.clone().unchecked_into();
        state.container().map(worker::Container::from)
    }
}

impl ContainerApi for WorkerContainer {
    fn running(&self) -> bool {
        self.container()
            .is_some_and(|container| container.running())
    }

    fn start(&self, options: ContainerStart) -> SandboxResult<()> {
        let Some(container) = self.container() else {
            return Err(SandboxError::HostNotConfigured.into());
        };
        let mut startup = worker::ContainerStartupOptions::new();
        let entrypoint: Vec<&str> = options.entrypoint.iter().map(String::as_str).collect();
        startup.set_entrypoint(&entrypoint);
        startup.enable_internet(options.enable_internet);
        for (key, value) in &options.env {
            startup.add_env(key, value);
        }
        container.start(Some(startup)).map_err(|error| {
            SandboxError::SubstrateApi {
                status: 0,
                message: error.to_string(),
            }
            .into()
        })
    }

    fn destroy(&self) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(SendWrapper::new(async move {
            let Some(container) = self.container() else {
                return Ok(());
            };
            container.destroy(None).await.map_err(worker_error)
        }))
    }

    fn signal(&self, signo: i32) -> SandboxResult<()> {
        let Some(container) = self.container() else {
            return Err(SandboxError::HostNotConfigured.into());
        };
        container.signal(signo).map_err(worker_error)
    }

    fn wait_for_exit(&self) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(SendWrapper::new(async move {
            // A container that is already gone has finished its exit wait.
            let Some(container) = self.container() else {
                return Ok(());
            };
            container.wait_for_exit().await.map_err(worker_error)
        }))
    }

    fn fetch(
        &self,
        port: u16,
        request: PortRequest,
    ) -> BoxFuture<'_, Result<PortResponse, PortError>> {
        Box::pin(SendWrapper::new(async move {
            let Some(container) = self.container() else {
                return Err(PortError::Other(
                    "the Durable Object has no container".to_string(),
                ));
            };
            let fetcher = container.get_tcp_port(port).map_err(|error| {
                port_error_from_text(&error.to_string(), self.max_error_message)
            })?;
            let headers = worker::Headers::new();
            for (name, value) in &request.headers {
                headers
                    .append(name, value)
                    .map_err(|error| PortError::Other(error.to_string()))?;
            }
            let init = worker::RequestInit::new();
            let mut init = init;
            init.with_method(worker::Method::from(request.method));
            init.with_headers(headers);
            if !request.body.is_empty() {
                let body = worker::js_sys::Uint8Array::from(request.body.as_slice());
                init.with_body(Some(JsValue::from(body)));
            }
            let path = if request.path.starts_with('/') {
                format!("http://container.local{}", request.path)
            } else {
                format!("http://container.local/{}", request.path)
            };
            let worker_request = worker::Request::new_with_init(&path, &init)
                .map_err(|error| PortError::Other(error.to_string()))?;
            let mut response = fetcher
                .fetch_request(worker_request)
                .await
                .map_err(|error| {
                    port_error_from_text(&error.to_string(), self.max_error_message)
                })?;
            let status = response.status_code();
            let headers = response.headers().entries().collect::<Vec<_>>();
            let stream = response.stream().map_err(|error| {
                port_error_from_text(&error.to_string(), self.max_error_message)
            })?;
            let body = stream.map(|item| {
                item.map_err(|error| {
                    SandboxError::Io {
                        op: "container fetch".to_string(),
                        message: error.to_string(),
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
        }))
    }
}

/// `DoStorage` over the Durable Object's `worker::Storage`.
pub struct WorkerStorage(SendWrapper<worker::Storage>);

impl WorkerStorage {
    /// The adapter over one worker storage.
    #[must_use]
    pub fn new(storage: worker::Storage) -> Self {
        Self(SendWrapper::new(storage))
    }
}

impl DoStorage for WorkerStorage {
    fn get(&self, key: &str) -> BoxFuture<'_, SandboxResult<Option<Vec<u8>>>> {
        let key = key.to_string();
        Box::pin(SendWrapper::new(async move {
            self.0.get::<Vec<u8>>(&key).await.map_err(worker_error)
        }))
    }

    fn put(&self, key: &str, value: Vec<u8>) -> BoxFuture<'_, SandboxResult<()>> {
        let key = key.to_string();
        Box::pin(SendWrapper::new(async move {
            self.0.put(&key, value).await.map_err(worker_error)
        }))
    }

    fn delete(&self, key: &str) -> BoxFuture<'_, SandboxResult<()>> {
        let key = key.to_string();
        Box::pin(SendWrapper::new(async move {
            self.0
                .delete(&key)
                .await
                .map(|_removed| ())
                .map_err(worker_error)
        }))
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
            let date = worker::js_sys::Date::new(&JsValue::from_f64(at_unix_ms as f64));
            let promise = self
                .0
                .set_alarm(date, worker::js_sys::Object::new())
                .map_err(js_error)?;
            JsFuture::from(promise)
                .await
                .map(|_value| ())
                .map_err(js_error)
        }))
    }

    fn clear(&self) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(SendWrapper::new(async move {
            let promise = self
                .0
                .delete_alarm(worker::js_sys::Object::new())
                .map_err(js_error)?;
            JsFuture::from(promise)
                .await
                .map(|_value| ())
                .map_err(js_error)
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
        if state.container().is_none() {
            return Err(foundation_errstacks::ErrorTrace::new(
                SandboxError::HostNotConfigured,
            ));
        }
        let storage: Arc<dyn DoStorage> = Arc::new(WorkerStorage::new(state.storage()));
        let raw_storage = state.as_raw().storage().map_err(js_error)?;
        let alarm: Arc<dyn DoAlarm> = Arc::new(WorkerAlarm::new(raw_storage));
        let store: Arc<dyn RecordStore> = Arc::new(DoRecordStore::new(
            Arc::clone(&storage),
            Arc::clone(&index),
            Arc::clone(&alarm),
        ));
        let record_writer: Arc<dyn RecordWriter> = Arc::new(WorkerRecordWriter::new(store));
        Ok(Self {
            container: Arc::new(WorkerContainer::new_with_max_error_message(
                state,
                config.max_error_message,
            )),
            storage,
            alarm,
            index,
            service: None,
            record_writer,
            host_spawn: Some(Arc::new(WorkerHostSpawn)),
            config: Arc::new(config),
        })
    }

    /// The same host with the service binding of the model slave.
    #[must_use]
    pub fn with_service(mut self, service: Arc<dyn ServiceBinding>) -> Self {
        self.service = Some(service);
        self
    }
}

/// The model client over the Worker's `OpenRouter` fetch or the `AI` binding.
pub struct WorkerModelClient {
    env: SendWrapper<worker::Env>,
    ai_binding: String,
    max_answer_bytes: usize,
}

impl WorkerModelClient {
    /// A client over one Worker environment.
    #[must_use]
    pub fn new(env: worker::Env) -> Self {
        Self {
            env: SendWrapper::new(env),
            ai_binding: "AI".to_string(),
            max_answer_bytes: crate::shared::cloudflare::ModelConfig::default().max_answer_bytes,
        }
    }

    /// The same client with another `AI` binding name.
    #[must_use]
    pub fn with_ai_binding(mut self, binding: impl Into<String>) -> Self {
        self.ai_binding = binding.into();
        self
    }

    /// The same client with the cap on one streamed answer.
    #[must_use]
    pub fn with_max_answer_bytes(mut self, max: usize) -> Self {
        self.max_answer_bytes = max;
        self
    }
}

impl ModelClient for WorkerModelClient {
    fn complete(&self, _ctx: Ctx, request: ModelRequest) -> BoxFuture<'_, SandboxResult<Vec<u8>>> {
        Box::pin(SendWrapper::new(async move {
            match request.backend {
                ModelBackend::CloudflareAi { model } => {
                    let ai = self.env.ai(&self.ai_binding).map_err(worker_error)?;
                    let input = serde_json::json!({ "prompt": request.prompt });
                    let output: serde_json::Value =
                        ai.run(&model, input).await.map_err(worker_error)?;
                    let text = output
                        .get("response")
                        .and_then(serde_json::Value::as_str)
                        .map_or_else(|| output.to_string(), str::to_string);
                    Ok(text.into_bytes())
                }
                ModelBackend::OpenRouter { base_url, model } => {
                    let Some(key) = request.api_key else {
                        return Err(foundation_errstacks::ErrorTrace::new(
                            SandboxError::HostNotConfigured,
                        ));
                    };
                    let headers = worker::Headers::new();
                    headers
                        .set("content-type", "application/json")
                        .map_err(worker_error)?;
                    headers
                        .set("authorization", &format!("Bearer {}", key.expose()))
                        .map_err(worker_error)?;
                    let body = serde_json::json!({
                        "model": model,
                        "messages": [{ "role": "user", "content": request.prompt }],
                        "stream": true,
                    });
                    let init = worker::RequestInit::new();
                    let mut init = init;
                    init.with_method(worker::Method::Post);
                    init.with_headers(headers);
                    init.with_body(Some(JsValue::from_str(&body.to_string())));
                    let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));
                    let worker_request =
                        worker::Request::new_with_init(&url, &init).map_err(worker_error)?;
                    let mut response = worker::Fetch::Request(worker_request)
                        .send()
                        .await
                        .map_err(worker_error)?;
                    let status = response.status_code();
                    if !(200..300).contains(&status) {
                        return Err(foundation_errstacks::ErrorTrace::new(SandboxError::Rpc {
                            code: "unavailable".to_string(),
                            message: format!("the model API answered status {status}"),
                        }));
                    }
                    let mut stream = response.stream().map_err(worker_error)?;
                    let mut buffer = Vec::new();
                    let mut answer = Vec::new();
                    let mut saw_event = false;
                    while let Some(chunk) = stream.next().await {
                        let chunk = chunk.map_err(worker_error)?;
                        buffer.extend_from_slice(&chunk);
                        while let Some(end) = buffer.iter().position(|byte| *byte == b'\n') {
                            let line = String::from_utf8_lossy(&buffer[..end]).trim().to_string();
                            buffer.drain(..=end);
                            if !line.starts_with("data:") {
                                continue;
                            }
                            saw_event = true;
                            if let Some(delta) = crate::shared::cloudflare::open_router_delta(&line)
                            {
                                if !crate::shared::cloudflare::push_answer(
                                    &mut answer,
                                    delta.as_bytes(),
                                    self.max_answer_bytes,
                                ) {
                                    return Err(foundation_errstacks::ErrorTrace::new(
                                        SandboxError::Rpc {
                                            code: "resource_exhausted".to_string(),
                                            message: format!(
                                                "the answer is larger than the cap of {} bytes",
                                                self.max_answer_bytes
                                            ),
                                        },
                                    ));
                                }
                            }
                        }
                    }
                    if saw_event {
                        return Ok(answer);
                    }
                    // The provider ignored `stream`; read the one JSON message.
                    let value: serde_json::Value = serde_json::from_slice(&buffer)
                        .map_err(|error| worker_error(worker::Error::SerdeJsonError(error)))?;
                    let text = value
                        .get("choices")
                        .and_then(|choices| choices.get(0))
                        .and_then(|choice| choice.get("message"))
                        .and_then(|message| message.get("content"))
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default();
                    if !crate::shared::cloudflare::push_answer(
                        &mut answer,
                        text.as_bytes(),
                        self.max_answer_bytes,
                    ) {
                        return Err(foundation_errstacks::ErrorTrace::new(SandboxError::Rpc {
                            code: "resource_exhausted".to_string(),
                            message: format!(
                                "the answer is larger than the cap of {} bytes",
                                self.max_answer_bytes
                            ),
                        }));
                    }
                    Ok(answer)
                }
            }
        }))
    }
}
