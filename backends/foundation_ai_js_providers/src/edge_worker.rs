//! Host-agnostic edge worker runtime and WebAssembly (`wasm32`) `wasm-bindgen` bindings.
//!
//! `EdgeWorkerBackend` enforces the identical permission snapshot, explicit
//! environment binding, HTTPS/redirect/header-strip, secret redaction, bounded
//! `EventQueue` backpressure, reserved terminal slot, and six-state machine
//! contract as the native Deno backend. Asynchronous work cancels and times out
//! cooperatively through `AbortToken` / `AbortSignal`, while synchronous
//! infinite loops rely on the host edge platform Central Processing Unit (CPU)
//! limit as the sole platform boundary.

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;

use crate::auth::AuthMode;
use crate::config::RuntimeConfig;
use crate::error::StructuredError;
use crate::host::{
    DnsResolver, ExecutionPlan, GuardedHttpClient, HttpRequest, HttpResponse, NetworkTransport,
    RuntimeBackend,
};
use crate::permissions::PermissionSnapshot;
use crate::redaction::SecretRedactor;
use crate::state::{
    AbortToken, EmitOutcome, ExecutionChannel, ResourceSnapshot, RuntimeResourceCounters,
    StreamEventPayload,
};
use crate::stream::JsExecutionStream;

/// Mediated host bridge passed to an edge adapter execution.
#[derive(Clone)]
pub struct EdgeExecutionBridge {
    provider_id: String,
    token: String,
    auth_mode: AuthMode,
    payload: Vec<u8>,
    channel: Arc<ExecutionChannel>,
    permissions: PermissionSnapshot,
    http_client: GuardedHttpClient,
    redactor: Arc<SecretRedactor>,
    abort: AbortToken,
}

impl EdgeExecutionBridge {
    /// Returns the registered provider identifier.
    #[must_use]
    pub fn provider_id(&self) -> &str {
        &self.provider_id
    }

    /// Returns the unforgeable per-execution stream token.
    #[must_use]
    pub fn token(&self) -> &str {
        &self.token
    }

    /// Returns the validated explicit authentication mode for this execution.
    #[must_use]
    pub fn auth_mode(&self) -> &AuthMode {
        &self.auth_mode
    }

    /// Returns the validated input payload bytes.
    #[must_use]
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }

    /// Returns the cooperative abort signal for asynchronous edge operations.
    #[must_use]
    pub fn abort_signal(&self) -> AbortToken {
        self.abort.clone()
    }

    /// Returns `true` when cancel or timeout has triggered the abort signal.
    #[must_use]
    pub fn is_aborted(&self) -> bool {
        self.abort.is_aborted()
    }

    /// Emits one ordered stream event after checking token, size, redaction, and backpressure.
    ///
    /// # Errors
    ///
    /// Returns `AdapterRuntime` when the token is forged or the event exceeds `max_event_bytes`.
    pub async fn emit(
        &self,
        token: &str,
        payload: StreamEventPayload,
        metadata: BTreeMap<String, String>,
    ) -> Result<EmitOutcome, StructuredError> {
        self.channel.emit_event(token, payload, metadata).await
    }

    /// Reads an explicit provider environment binding and blocks ambient or undeclared keys.
    ///
    /// # Errors
    ///
    /// Returns `PermissionDenial` when `key` is not declared in the immutable permission snapshot.
    pub fn get_env(&self, key: &str) -> Result<String, StructuredError> {
        self.permissions
            .get_env(key)
            .map(str::to_string)
            .map_err(|err| self.redactor.redact_error(err))
    }

    /// Performs a guarded outbound HTTP request subject to the immutable permission snapshot.
    ///
    /// # Errors
    ///
    /// Returns `Cancellation`, `PermissionDenial`, or `NetworkTransport` with secrets redacted.
    pub async fn fetch(&self, request: HttpRequest) -> Result<HttpResponse, StructuredError> {
        self.http_client.execute(request, self.abort.clone()).await
    }

    /// Appends one redacted diagnostic line within `max_diagnostic_bytes`.
    ///
    /// # Errors
    ///
    /// Returns `ResourceLimit` when log writes exceed `max_diagnostic_bytes` under strict policy.
    pub fn log(&self, level: &str, message: &str) -> Result<(), StructuredError> {
        let formatted = format!("[{level}] {message}");
        self.channel.record_diagnostic_log(&formatted)
    }

    /// Rejects a forbidden capability with a structured `PermissionDenial` error.
    #[must_use]
    pub fn deny_capability(&self, capability: &str) -> StructuredError {
        self.redactor
            .redact_error(StructuredError::permission_denial(format!(
                "capability '{capability}' is forbidden in edge worker sandbox"
            )))
    }

    /// Reports edge platform CPU-limit termination for synchronous infinite loops.
    pub fn report_platform_cpu_limit(&self) {
        let _ = self.channel.commit_failure(StructuredError::resource_limit(
            "edge platform terminated isolate after CPU limit expiry",
        ));
    }
}

/// Async adapter executor plugged into `EdgeWorkerBackend`.
#[async_trait]
pub trait EdgeAdapterExecutor: Send + Sync {
    /// Executes one isolated adapter run through the mediated `EdgeExecutionBridge`.
    async fn execute(&self, bridge: EdgeExecutionBridge) -> Result<(), StructuredError>;
}

/// Cross-platform edge worker runtime backend implementing `RuntimeBackend`.
pub struct EdgeWorkerBackend {
    config: RuntimeConfig,
    dns: Arc<dyn DnsResolver>,
    transport: Arc<dyn NetworkTransport>,
    executor: Arc<dyn EdgeAdapterExecutor>,
    counters: Arc<RuntimeResourceCounters>,
}

impl std::fmt::Debug for EdgeWorkerBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EdgeWorkerBackend")
            .field("config", &self.config)
            .field("counters", &self.counters)
            .finish_non_exhaustive()
    }
}

impl EdgeWorkerBackend {
    /// Creates a new edge worker backend with injected DNS, transport, and adapter executor.
    #[must_use]
    pub fn new(
        config: RuntimeConfig,
        dns: Arc<dyn DnsResolver>,
        transport: Arc<dyn NetworkTransport>,
        executor: Arc<dyn EdgeAdapterExecutor>,
    ) -> Self {
        Self {
            config,
            dns,
            transport,
            executor,
            counters: Arc::new(RuntimeResourceCounters::new()),
        }
    }
}

impl RuntimeBackend for EdgeWorkerBackend {
    #[tracing::instrument(skip(self, plan), fields(provider_id = %plan.provider_id))]
    fn start(&self, plan: ExecutionPlan) -> Result<JsExecutionStream, StructuredError> {
        self.counters
            .try_acquire_execution(self.config.max_concurrent_executions)?;

        let channel = ExecutionChannel::new(
            plan.execution_token.clone(),
            plan.limits.clone(),
            Arc::clone(&plan.redactor),
            plan.ctx.clock(),
            Arc::clone(&self.counters),
        );
        let stream = JsExecutionStream::new(Arc::clone(&channel), plan.ctx.clone());

        let http_client = GuardedHttpClient::new(
            plan.permissions.clone(),
            Arc::clone(&self.dns),
            Arc::clone(&self.transport),
            plan.redaction_config.clone(),
            Arc::clone(&plan.redactor),
            Arc::clone(&self.counters),
        );

        let bridge = EdgeExecutionBridge {
            provider_id: plan.provider_id.clone(),
            token: plan.execution_token.clone(),
            auth_mode: plan.auth_mode,
            payload: plan.payload,
            channel: Arc::clone(&channel),
            permissions: plan.permissions,
            http_client,
            redactor: Arc::clone(&plan.redactor),
            abort: channel.abort_token(),
        };

        let executor = Arc::clone(&self.executor);
        if let Err(err) = spawn_edge_task(
            &plan.provider_id,
            self.config.watchdog_poll_interval_ms,
            Arc::clone(&channel),
            bridge,
            executor,
        ) {
            channel.mark_isolate_reclaimed();
            return Err(err);
        }

        Ok(stream)
    }

    fn resource_snapshot(&self) -> ResourceSnapshot {
        self.counters.snapshot(true, true)
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn spawn_edge_task(
    provider_id: &str,
    poll_ms: u64,
    worker_channel: Arc<ExecutionChannel>,
    bridge: EdgeExecutionBridge,
    executor: Arc<dyn EdgeAdapterExecutor>,
) -> Result<(), StructuredError> {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use crate::state::TimerGuard;

    let spawn_res = std::thread::Builder::new()
        .name(format!("ewe-edge-{provider_id}"))
        .spawn(move || {
            let watchdog_done = Arc::new(AtomicBool::new(false));
            let wd_done = Arc::clone(&watchdog_done);
            let wd_channel = Arc::clone(&worker_channel);
            let timer_guard = TimerGuard::acquire(Arc::clone(worker_channel.counters()));
            let wd_thread = std::thread::Builder::new()
                .name("ewe-edge-watchdog".to_string())
                .spawn(move || {
                    let _timer = timer_guard;
                    let interval = Duration::from_millis(poll_ms);
                    while !wd_done.load(Ordering::SeqCst) && !wd_channel.state().is_terminal() {
                        if let Some(timeout_err) = wd_channel.check_timeouts() {
                            let _ = wd_channel.commit_timeout(timeout_err);
                            break;
                        }
                        std::thread::sleep(interval);
                    }
                });

            let outcome = futures_lite::future::block_on(async move {
                let abort = bridge.abort_signal();
                let exec_fut = executor.execute(bridge);
                futures_lite::future::or(async move { Ok(exec_fut.await) }, async move {
                    abort.aborted().await;
                    Err(())
                })
                .await
            });

            watchdog_done.store(true, Ordering::SeqCst);
            if let Ok(handle) = wd_thread {
                let _ = handle.join();
            }

            finalize_edge_execution(&worker_channel, outcome);
        });

    if let Err(err) = spawn_res {
        return Err(StructuredError::resource_limit(format!(
            "failed to spawn edge worker execution task: {err}"
        )));
    }
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn spawn_edge_task(
    _provider_id: &str,
    _poll_ms: u64,
    worker_channel: Arc<ExecutionChannel>,
    bridge: EdgeExecutionBridge,
    executor: Arc<dyn EdgeAdapterExecutor>,
) -> Result<(), StructuredError> {
    wasm_bindgen_futures::spawn_local(async move {
        let abort = bridge.abort_signal();
        let exec_fut = executor.execute(bridge);
        let outcome = futures_lite::future::or(async move { Ok(exec_fut.await) }, async move {
            abort.aborted().await;
            Err(())
        })
        .await;
        finalize_edge_execution(&worker_channel, outcome);
    });
    Ok(())
}

fn finalize_edge_execution(
    channel: &Arc<ExecutionChannel>,
    outcome: Result<Result<(), StructuredError>, ()>,
) {
    if !channel.state().is_terminal() {
        match outcome {
            Ok(Ok(())) => {
                let _ = channel.commit_failure(StructuredError::adapter_runtime(
                    "adapter exited without emitting a completion event",
                ));
            }
            Ok(Err(err)) => {
                let _ = channel.commit_failure(err);
            }
            Err(()) => {
                // Cooperative abort fired before terminal commit completed.
                let _ = channel.commit_cancel("execution aborted cooperatively");
            }
        }
    }
    channel.mark_isolate_reclaimed();
}

/// WebAssembly (`wasm32`) `wasm-bindgen` bindings for Cloudflare Workers (`workerd`).
#[cfg(target_arch = "wasm32")]
pub mod wasm_bindings {
    use std::collections::BTreeMap;
    use std::sync::Arc;

    use foundation_context::sync::Mutex;
    use foundation_context::Ctx;
    use js_sys::{Array, Promise, Reflect};
    use serde::Deserialize;
    use wasm_bindgen::prelude::*;
    use wasm_bindgen_futures::{future_to_promise, JsFuture};
    use web_sys::{AbortController, Headers, Request, RequestInit, Response};

    use crate::auth::{AuthMode, AuthModeKind};
    use crate::config::{ExecutionLimits, RuntimeConfig};
    use crate::error::{ErrorCategory, StructuredError};
    use crate::host::generate_execution_token;
    use crate::permissions::{
        AllowedHost, PermissionProfile, PermissionSnapshot, ProviderConfig, ProviderRegistry,
    };
    use crate::redaction::SecretRedactor;
    use crate::state::{
        ExecutionChannel, RuntimeResourceCounters, StreamEventPayload, TryPopOutcome,
    };

    #[derive(Deserialize)]
    struct WasmProviderSpec {
        provider_id: String,
        allowed_auth_modes: Vec<AuthModeKind>,
        #[serde(default)]
        allowed_hosts: Vec<AllowedHost>,
        #[serde(default)]
        env_vars: BTreeMap<String, String>,
        #[serde(default)]
        allow_loopback_http: bool,
        #[serde(default)]
        loopback_ports: Vec<u16>,
        #[serde(default)]
        max_redirect_hops: Option<usize>,
    }

    #[derive(Deserialize)]
    struct WasmStartRequest {
        provider_id: String,
        auth_mode: Option<AuthMode>,
        payload: String,
        #[serde(default)]
        limits: Option<ExecutionLimits>,
    }

    #[derive(Deserialize)]
    struct WasmEmitEnvelope {
        payload: StreamEventPayload,
        #[serde(default)]
        metadata: BTreeMap<String, String>,
    }

    #[derive(Deserialize)]
    struct WasmFetchInit {
        #[serde(default = "default_get")]
        method: String,
        #[serde(default)]
        headers: Vec<(String, String)>,
        #[serde(default)]
        body: Option<String>,
    }

    fn default_get() -> String {
        "GET".to_string()
    }

    struct ActiveWasmExecution {
        channel: Arc<ExecutionChannel>,
        permissions: PermissionSnapshot,
        redactor: Arc<SecretRedactor>,
    }

    /// Cloudflare Worker (`workerd`) runtime handle exposed over `wasm-bindgen`.
    #[wasm_bindgen]
    pub struct WasmEdgeRuntime {
        config: RuntimeConfig,
        registry: ProviderRegistry,
        counters: Arc<RuntimeResourceCounters>,
        executions: Arc<Mutex<BTreeMap<String, ActiveWasmExecution>>>,
        ctx: Ctx,
    }

    #[wasm_bindgen]
    impl WasmEdgeRuntime {
        /// Creates a new WASM edge runtime from JSON-serialized `RuntimeConfig`.
        ///
        /// # Errors
        ///
        /// Returns a JS error when `config_json` is invalid JSON or fails limit validation.
        #[wasm_bindgen(constructor)]
        pub fn new(config_json: &str) -> Result<Self, JsValue> {
            let config: RuntimeConfig = if config_json.trim().is_empty() {
                RuntimeConfig::default()
            } else {
                serde_json::from_str(config_json)
                    .map_err(|err| JsValue::from_str(&err.to_string()))?
            };
            config
                .validate()
                .map_err(|err| JsValue::from_str(&err.to_string()))?;
            Ok(Self {
                config,
                registry: ProviderRegistry::new(),
                counters: Arc::new(RuntimeResourceCounters::new()),
                executions: Arc::new(Mutex::new(BTreeMap::new())),
                ctx: Ctx::host(),
            })
        }

        /// Registers one provider profile from JSON.
        ///
        /// # Errors
        ///
        /// Returns a JS error when the provider specification or any allowed host is invalid.
        #[wasm_bindgen]
        pub fn register_provider(&self, provider_json: &str) -> Result<(), JsValue> {
            let spec: WasmProviderSpec = serde_json::from_str(provider_json)
                .map_err(|err| JsValue::from_str(&err.to_string()))?;
            let mut profile = PermissionProfile::new();
            for host in spec.allowed_hosts {
                profile = profile
                    .allow_https_host(&host.host, host.port)
                    .map_err(|err| JsValue::from_str(&err.to_string()))?;
            }
            for (k, v) in spec.env_vars {
                profile = profile.with_env_var(k, v);
            }
            if spec.allow_loopback_http {
                profile = profile.with_loopback_http(spec.loopback_ports);
            }
            if let Some(hops) = spec.max_redirect_hops {
                profile = profile.with_max_redirect_hops(hops);
            }
            let provider = ProviderConfig::new(spec.provider_id, spec.allowed_auth_modes, profile);
            self.registry
                .register(provider)
                .map_err(|err| JsValue::from_str(&err.to_string()))
        }

        /// Validates a request, snapshots permissions, and returns an unforgeable execution token.
        ///
        /// # Errors
        ///
        /// Returns a JSON-encoded `StructuredError` string when validation fails.
        #[wasm_bindgen]
        pub fn start_execution(&self, request_json: &str) -> Result<String, JsValue> {
            let req: WasmStartRequest = serde_json::from_str(request_json).map_err(|err| {
                structured_err_js(&StructuredError::invalid_request(err.to_string()))
            })?;

            if req.provider_id.trim().is_empty() {
                return Err(structured_err_js(&StructuredError::invalid_request(
                    "provider_id must not be empty",
                )));
            }
            let limits = req
                .limits
                .unwrap_or_else(|| self.config.default_limits.clone());
            limits.validate().map_err(|err| structured_err_js(&err))?;

            let payload_bytes = req.payload.as_bytes();
            if payload_bytes.is_empty() || payload_bytes.len() > limits.max_payload_bytes {
                return Err(structured_err_js(&StructuredError::invalid_request(
                    "request payload is empty or exceeds max_payload_bytes",
                )));
            }

            let (allowed_modes, snapshot, _adapter) = self
                .registry
                .snapshot(&req.provider_id)
                .map_err(|err| structured_err_js(&err))?;

            let auth = req.auth_mode.ok_or_else(|| {
                structured_err_js(&StructuredError::authentication(
                    "explicit authentication mode is required",
                ))
            })?;
            auth.validate_for_provider(&allowed_modes)
                .map_err(|err| structured_err_js(&err))?;

            self.counters
                .try_acquire_execution(self.config.max_concurrent_executions)
                .map_err(|err| structured_err_js(&err))?;

            let mut redaction_cfg = self.config.redaction.clone();
            redaction_cfg.min_secret_len = limits.min_redaction_secret_len;
            let redactor = Arc::new(SecretRedactor::new(
                redaction_cfg,
                Some(&auth),
                &snapshot.profile().env_vars,
            ));

            let token =
                generate_execution_token(&self.ctx).map_err(|err| structured_err_js(&err))?;
            let channel = ExecutionChannel::new(
                token.clone(),
                limits,
                Arc::clone(&redactor),
                self.ctx.clock(),
                Arc::clone(&self.counters),
            );

            let mut guard = recover_lock!(self.executions.lock());
            guard.insert(
                token.clone(),
                ActiveWasmExecution {
                    channel,
                    permissions: snapshot,
                    redactor,
                },
            );
            Ok(token)
        }

        /// Emits a JSON stream event onto the execution identified by `token`.
        ///
        /// # Errors
        ///
        /// Returns a JSON-encoded `StructuredError` on forged token, malformed JSON, or size cap.
        #[wasm_bindgen]
        pub fn emit_event_json(&self, token: &str, event_json: &str) -> Promise {
            let executions = Arc::clone(&self.executions);
            let token_owned = token.to_string();
            let event_owned = event_json.to_string();
            future_to_promise(async move {
                let channel = {
                    let guard = recover_lock!(executions.lock());
                    guard
                        .get(&token_owned)
                        .map(|exec| Arc::clone(&exec.channel))
                };
                let Some(channel) = channel else {
                    return Err(structured_err_js(&StructuredError::adapter_runtime(
                        "forged or unknown execution stream handle",
                    )));
                };
                let envelope: WasmEmitEnvelope =
                    serde_json::from_str(&event_owned).map_err(|err| {
                        structured_err_js(&StructuredError::adapter_runtime(format!(
                            "malformed event JSON: {err}"
                        )))
                    })?;
                channel
                    .emit_event(&token_owned, envelope.payload, envelope.metadata)
                    .await
                    .map_err(|err| structured_err_js(&err))?;
                Ok(JsValue::UNDEFINED)
            })
        }

        /// Records a redacted terminal error JSON payload onto the execution.
        ///
        /// # Errors
        ///
        /// Returns a JS error when `token` is unknown or `error_json` is invalid.
        #[wasm_bindgen]
        pub fn emit_error_json(&self, token: &str, error_json: &str) -> Result<(), JsValue> {
            let err: StructuredError = serde_json::from_str(error_json).unwrap_or_else(|_| {
                StructuredError::new(ErrorCategory::AdapterRuntime, error_json)
            });
            let guard = recover_lock!(self.executions.lock());
            let exec = guard.get(token).ok_or_else(|| {
                structured_err_js(&StructuredError::adapter_runtime(
                    "forged or unknown execution stream handle",
                ))
            })?;
            let _ = exec.channel.commit_failure(err);
            exec.channel.mark_isolate_reclaimed();
            Ok(())
        }

        /// Cancels an active execution cooperatively and drops unread buffered events.
        ///
        /// # Errors
        ///
        /// Returns a JS error when `token` is unknown.
        #[wasm_bindgen]
        pub fn cancel_execution(&self, token: &str) -> Result<(), JsValue> {
            let guard = recover_lock!(self.executions.lock());
            let exec = guard.get(token).ok_or_else(|| {
                structured_err_js(&StructuredError::adapter_runtime(
                    "forged or unknown execution stream handle",
                ))
            })?;
            let _ = exec
                .channel
                .commit_cancel("cancelled by edge worker caller");
            exec.channel.mark_isolate_reclaimed();
            Ok(())
        }

        /// Reads an explicit environment binding for the active execution.
        ///
        /// # Errors
        ///
        /// Returns a JSON-encoded `PermissionDenial` error for undeclared keys.
        #[wasm_bindgen]
        pub fn get_env(&self, token: &str, key: &str) -> Result<String, JsValue> {
            let guard = recover_lock!(self.executions.lock());
            let exec = guard.get(token).ok_or_else(|| {
                structured_err_js(&StructuredError::adapter_runtime(
                    "forged or unknown execution stream handle",
                ))
            })?;
            exec.permissions
                .get_env(key)
                .map(str::to_string)
                .map_err(|err| structured_err_js(&exec.redactor.redact_error(err)))
        }

        /// Performs a permission-checked `fetch` over host `web_sys::Request` and `Response`.
        #[wasm_bindgen]
        pub fn guarded_fetch(&self, token: &str, url: &str, init_json: &str) -> Promise {
            let executions = Arc::clone(&self.executions);
            let sensitive_headers = self.config.redaction.sensitive_headers.clone();
            let token_owned = token.to_string();
            let url_owned = url.to_string();
            let init_owned = init_json.to_string();

            future_to_promise(async move {
                let (permissions, redactor, abort) = {
                    let guard = recover_lock!(executions.lock());
                    let Some(exec) = guard.get(&token_owned) else {
                        return Err(structured_err_js(&StructuredError::adapter_runtime(
                            "forged or unknown execution stream handle",
                        )));
                    };
                    (
                        exec.permissions.clone(),
                        Arc::clone(&exec.redactor),
                        exec.channel.abort_token(),
                    )
                };

                let init: WasmFetchInit = if init_owned.trim().is_empty() {
                    WasmFetchInit {
                        method: "GET".to_string(),
                        headers: Vec::new(),
                        body: None,
                    }
                } else {
                    serde_json::from_str(&init_owned).map_err(|err| {
                        structured_err_js(&StructuredError::adapter_runtime(err.to_string()))
                    })?
                };

                let mut target = permissions
                    .validate_url(&url_owned)
                    .map_err(|err| structured_err_js(&redactor.redact_error(err)))?;
                let mut headers_list = init.headers;
                let mut method = init.method;
                let mut body = init.body;
                let mut hop: usize = 0;

                loop {
                    if abort.is_aborted() {
                        return Err(structured_err_js(&StructuredError::cancellation(
                            "edge fetch cancelled",
                        )));
                    }

                    let controller = AbortController::new().map_err(|err| err)?;
                    let req_init = RequestInit::new();
                    req_init.set_method(&method);
                    req_init.set_signal(Some(&controller.signal()));
                    if let Some(ref text_body) = body {
                        req_init.set_body(&JsValue::from_str(text_body));
                    }
                    let web_headers = Headers::new()?;
                    for (k, v) in &headers_list {
                        web_headers.append(k, v)?;
                    }
                    req_init.set_headers(&web_headers.into());

                    // Set manual redirect mode so Rust validates every hop.
                    let _ = Reflect::set(
                        &req_init,
                        &JsValue::from_str("redirect"),
                        &JsValue::from_str("manual"),
                    );

                    let request = Request::new_with_str_and_init(target.url.as_str(), &req_init)?;
                    let global = js_sys::global();
                    let fetch_fn = Reflect::get(&global, &JsValue::from_str("fetch"))?
                        .dyn_into::<js_sys::Function>()?;
                    let promise = fetch_fn.call1(&global, &request)?.dyn_into::<Promise>()?;
                    let resp_val = JsFuture::from(promise).await.map_err(|err| {
                        let msg = err
                            .as_string()
                            .unwrap_or_else(|| "fetch failed".to_string());
                        structured_err_js(
                            &redactor.redact_error(StructuredError::network_transport(msg)),
                        )
                    })?;
                    let resp: Response = resp_val.dyn_into()?;
                    let status = resp.status();

                    if matches!(status, 301 | 302 | 303 | 307 | 308) {
                        if let Ok(Some(location)) = resp.headers().get("location") {
                            let next = permissions
                                .validate_redirect(
                                    &target,
                                    &location,
                                    hop,
                                    &mut headers_list,
                                    &sensitive_headers,
                                )
                                .map_err(|err| structured_err_js(&redactor.redact_error(err)))?;
                            if status == 303 {
                                method = "GET".to_string();
                                body = None;
                            }
                            target = next;
                            hop = hop.saturating_add(1);
                            continue;
                        }
                    }

                    let body_promise = resp.text()?;
                    let body_js = JsFuture::from(body_promise).await?;
                    let body_text = body_js.as_string().unwrap_or_default();

                    let resp_headers_out = Array::new();
                    let result = serde_json::json!({
                        "status": status,
                        "body": body_text,
                        "headersCount": resp_headers_out.length(),
                    });
                    return Ok(JsValue::from_str(&result.to_string()));
                }
            })
        }

        /// Appends a redacted diagnostic log line for the execution.
        ///
        /// # Errors
        ///
        /// Returns a JSON-encoded `StructuredError` on unknown token or log cap overflow.
        #[wasm_bindgen]
        pub fn log(&self, token: &str, level: &str, message: &str) -> Result<(), JsValue> {
            let guard = recover_lock!(self.executions.lock());
            let exec = guard.get(token).ok_or_else(|| {
                structured_err_js(&StructuredError::adapter_runtime(
                    "forged or unknown execution stream handle",
                ))
            })?;
            exec.channel
                .record_diagnostic_log(&format!("[{level}] {message}"))
                .map_err(|err| structured_err_js(&err))
        }

        /// Polls the next queued event or terminal item as JSON, or returns `null` when pending/ended.
        ///
        /// # Errors
        ///
        /// Returns a JS error when `token` is unknown.
        #[wasm_bindgen]
        pub fn poll_event_json(&self, token: &str) -> Result<JsValue, JsValue> {
            let guard = recover_lock!(self.executions.lock());
            let exec = guard.get(token).ok_or_else(|| {
                structured_err_js(&StructuredError::adapter_runtime(
                    "forged or unknown execution stream handle",
                ))
            })?;
            match exec.channel.try_pop_for_consumer() {
                TryPopOutcome::Event(event) => {
                    let json = serde_json::to_string(&event)
                        .map_err(|err| JsValue::from_str(&err.to_string()))?;
                    Ok(JsValue::from_str(&json))
                }
                TryPopOutcome::Error(err) => Err(structured_err_js(&err)),
                TryPopOutcome::Pending | TryPopOutcome::Ended => Ok(JsValue::NULL),
            }
        }
    }

    fn structured_err_js(err: &StructuredError) -> JsValue {
        let json = serde_json::to_string(err).unwrap_or_else(|_| err.to_string());
        JsValue::from_str(&json)
    }
}
