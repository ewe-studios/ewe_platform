//! The Worker entry: one isolate-wide host over `CfHttpApp` (spec 83 feature
//! 05, section 5.3).
//!
//! WHY: the Worker is the public endpoint. It checks the caller, keeps the
//! instance index in D1 and forwards each call to the instance Durable Object.
//! It holds no instance state between requests (invariant I1).
//!
//! WHAT: [`WorkerHost`].
//!
//! HOW: build the trust store on D1, the bearer-secret verifier and the auth
//! providers once per isolate. The Connect handler and its limits travel in the
//! `Ctx`. `fetch` answers a preflight, removes every incoming
//! `ewe-forwarded-*` header, copies the Cloudflare client-certificate facts and
//! dispatches. The response body stays a `ReadableStream`.

use std::sync::Arc;

use foundation_auth::client_auth::{
    AccessPolicy, AnyOf, CfMtlsAuth, CfTlsClientAuth, ClientAuth, Principal, SignedSecretAuth,
};
use foundation_auth::secret::{
    SecretDomain, SecretVerifier, SigningAlgorithm, VerifyPolicy, VerifyingKey,
};
use foundation_auth::trust::{SqlTrustStore, TrustedClients};
use foundation_connectrpc::{Interceptor, Router};
use foundation_connectrpc_auth::ClientAuthInterceptor;
use foundation_context::Ctx;
use foundation_db::wasm::bindgen::cf::D1Database;
use foundation_db::D1WasmStorage;
use foundation_http::shared::app::HttpApp;
use foundation_http::wasm::bridge::cf::CfHttpApp;
use foundation_http::wasm::serve_cf::CfServe;
use foundation_netio::HttpClientBuilder;
use wasm_bindgen::{JsCast, JsValue};

use foundation_ai::backends::workers_ai::{AiBinding, AiBindingInput, BindingAiProvider};
use foundation_ai::backends::workers_ai_decision::{
    BindingClefConfig, BindingClefProvider, ClefBindingInput, DecisionAiBinding,
};
use foundation_ai::types::{
    BoxDecisionModel, DecisionProvider, ModelId, ProviderRouter, RoutableProviderBox,
};

use crate::core::cors::CorsConfig;
use crate::core::local::local_auth_info;
use crate::core::model::{
    AgentRpcFuture, DecisionCatalog, Device, KindSupport, LoadState, ModelCapabilities,
    ModelCatalog, ModelDescriptor, ModelHandle, ModelKind, ModelRequest, RemoteCatalog,
};
use crate::core::registry::{InMemoryStores, InstanceRegistry, LocalInstanceRegistry};
use crate::core::service::AgentRpcService;
use crate::error::{AgentRpcError, AgentRpcResult};
use crate::host::worker::config::{ServeLimits, WorkerHostConfig};
use crate::host::worker::do_client::InstanceStub;
use crate::host::worker::object::TEST_RESET_VAR;
use crate::host::worker::registry::DurableObjectRegistry;
use crate::host::worker::secrets::read_api_keys;
use crate::host::worker::serve::{
    incoming_from_web_request, ConnectService, HealthCheck, ServedAgent,
};
use crate::host::worker::SERVICE_PATHS;
use crate::proto::v1::agent_service::register_agent_service;

/// The vars and bindings that the Worker reads.
pub const PUBLIC_KEYS_VAR: &str = "AGENT_RPC_SECRET_PUBLIC_KEYS";
/// The D1 binding of the trust store and the instance index.
pub const DATABASE_BINDING: &str = "AGENT_RPC_DB";

/// The Worker host: the isolate-wide parts of one Worker.
pub struct WorkerHost {
    env: worker::Env,
    ctx: Ctx,
    config: WorkerHostConfig,
    app: CfHttpApp,
    limits: ServeLimits,
    /// The D1 index of the full host. A thin orchestrator has no index.
    registry: Option<Arc<DurableObjectRegistry>>,
    /// Whether the test-only reset endpoint is enabled.
    test_reset: bool,
}

impl std::fmt::Debug for WorkerHost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WorkerHost")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl WorkerHost {
    /// Build the full host once per isolate.
    ///
    /// The host keeps the instance index in D1 and each session in the
    /// instance Durable Object. Use
    /// [`new_orchestrator`](Self::new_orchestrator) for the thin orchestrator
    /// on a Worker.
    ///
    /// # Errors
    /// [`AgentRpcError::Config`] for a bad var, [`AgentRpcError::Storage`] for
    /// a D1 failure and [`AgentRpcError::Auth`] for bad public keys.
    pub async fn new(env: worker::Env, ctx: Ctx) -> AgentRpcResult<Self> {
        let config = WorkerHostConfig::from_bindings(&env)?;
        reject_enrollment(&config)?;
        let env_js = JsValue::from(env.clone());
        let d1 = D1Database::from_env(&env_js, DATABASE_BINDING).map_err(|error| {
            AgentRpcError::Config(format!(
                "the D1 binding {DATABASE_BINDING} is missing: {error:?}"
            ))
        })?;
        let storage = Arc::new(D1WasmStorage::new(Arc::new(d1.clone()), "agent_rpc"));
        let trust_store = SqlTrustStore::new(Arc::clone(&storage), "agent_rpc")
            .map_err(|error| AgentRpcError::Storage(error.to_string()))?;
        let trust = TrustedClients::open(Arc::new(trust_store), &ctx, config.trust.clone())
            .await
            .map_err(|error| AgentRpcError::Storage(error.to_string()))?;
        let (catalog, decision_catalog) = build_catalogs(&env, &config, &ctx).await?;
        let limits = ServeLimits::from(&config);
        let registry = Arc::new(
            DurableObjectRegistry::new(
                env.clone(),
                d1,
                config.registry.clone(),
                limits.clone(),
                ctx.clone(),
            )
            .await?,
        );
        let registry_trait: Arc<dyn InstanceRegistry> = registry.clone();
        Self::assemble(
            env,
            ctx,
            config,
            trust,
            catalog,
            decision_catalog,
            registry_trait,
            Some(registry),
        )
    }

    /// Build the thin orchestrator once per isolate.
    ///
    /// The thin orchestrator keeps its instances in this isolate, not in a
    /// Durable Object, and it reads its trust store from memory. It serves the
    /// agentic layer and the remote model providers over the same Connect
    /// router as the full host.
    ///
    /// # Errors
    /// [`AgentRpcError::Config`] for a bad var, and
    /// [`AgentRpcError::Auth`] for bad public keys. The caller installs the
    /// `Env` first, because the local registry reads its identifiers and its
    /// timer from it.
    pub async fn new_orchestrator(env: worker::Env, ctx: Ctx) -> AgentRpcResult<Self> {
        let config = WorkerHostConfig::from_bindings(&env)?;
        reject_enrollment(&config)?;
        let trust = TrustedClients::open(
            Arc::new(foundation_auth::trust::MemoryTrustStore::new()),
            &ctx,
            config.trust.clone(),
        )
        .await
        .map_err(|error| AgentRpcError::Storage(error.to_string()))?;
        let (catalog, decision_catalog) = build_catalogs(&env, &config, &ctx).await?;
        let registry = Arc::new(LocalInstanceRegistry::new(
            Arc::clone(&catalog),
            InMemoryStores,
            config.registry.clone(),
            config.turns.clone(),
            ctx.clone(),
        )?);
        let registry_trait: Arc<dyn InstanceRegistry> = registry;
        Self::assemble(
            env,
            ctx,
            config,
            trust,
            catalog,
            decision_catalog,
            registry_trait,
            None,
        )
    }

    /// Build the shared parts over one registry and one trust store.
    #[allow(clippy::too_many_arguments)]
    fn assemble(
        env: worker::Env,
        ctx: Ctx,
        config: WorkerHostConfig,
        trust: Arc<TrustedClients>,
        catalog: Arc<dyn ModelCatalog>,
        decision_catalog: Option<Arc<dyn DecisionCatalog>>,
        registry: Arc<dyn InstanceRegistry>,
        index: Option<Arc<DurableObjectRegistry>>,
    ) -> AgentRpcResult<Self> {
        let verifier = access_verifier(&env, &config, &ctx)?;
        let mut providers: Vec<Arc<dyn ClientAuth>> = Vec::new();
        if config.cloudflare_mtls {
            providers.push(Arc::new(CfMtlsAuth::new(Arc::clone(&trust), &ctx)));
        }
        providers.push(Arc::new(SignedSecretAuth::new(
            verifier,
            trust,
            AccessPolicy::default(),
        )));

        let limits = ServeLimits::from(&config);
        let mut service = AgentRpcService::new(
            registry,
            catalog,
            config.registry.clone(),
            config.turns.clone(),
            vec!["connect".into(), "grpc-web".into()],
            providers
                .iter()
                .map(|provider| provider.mode().to_string())
                .collect(),
            "worker",
        );
        if let Some(decision_catalog) = decision_catalog {
            service = service.with_decision_catalog(decision_catalog);
        }
        let service = Arc::new(service);
        let interceptor: Arc<dyn Interceptor> =
            Arc::new(ClientAuthInterceptor::new(Arc::new(AnyOf::new(providers))));
        let mut router = Router::new().with_global_interceptors(vec![interceptor]);
        register_agent_service(&mut router, service);

        let mut app = HttpApp::<Arc<dyn CfServe>>::with_ctx(ctx.clone());
        app.route_any_cf::<HealthCheck>("/healthz");
        for path in SERVICE_PATHS {
            app.route_any_cf::<ConnectService>(path);
        }
        ctx.store(ServedAgent {
            handler: Arc::new(router.into_handler()),
            limits: limits.clone(),
        });
        let test_reset = env
            .var(TEST_RESET_VAR)
            .is_ok_and(|value| value.to_string() == "1");
        Ok(Self {
            env,
            ctx,
            config,
            app: CfHttpApp::from_app(app),
            limits,
            registry: index,
            test_reset,
        })
    }

    /// Serve one request from the internet.
    ///
    /// # Errors
    /// A JavaScript error while building the response.
    pub async fn fetch(&self, req: worker::Request) -> worker::Result<worker::Response> {
        // Test hook: drop the in-memory parts of an instance object, as a new
        // object starts. It is enabled only by the `AGENT_RPC_TEST_RESET` var.
        if self.test_reset && req.path() == "/__test/reset" {
            let name = req
                .headers()
                .get("x-ewe-instance")
                .ok()
                .flatten()
                .unwrap_or_default();
            if name.is_empty() {
                return worker::Response::error("missing x-ewe-instance", 400)
                    .map_err(|error| worker::Error::RustError(format!("the reply: {error}")));
            }
            let Some(registry) = self.registry.as_ref() else {
                return worker::Response::error("this host has no instance index", 404)
                    .map_err(|error| worker::Error::RustError(format!("the reply: {error}")));
            };
            let scope = req.headers().get("x-ewe-instance-scope")?;
            let object_name = match registry.object_key_for_reset(&name, scope.as_deref()).await {
                Ok(key) => key,
                Err(error)
                    if matches!(error.current_context(), AgentRpcError::InstanceNotFound(_)) =>
                {
                    return worker::Response::error("no unique instance for reset", 404);
                }
                Err(error) => return Err(worker::Error::RustError(error.to_string())),
            };
            InstanceStub::new(&self.env, &object_name, "reset")
                .map_err(|error| worker::Error::RustError(error.to_string()))?
                .reset()
                .await
                .map_err(|error| worker::Error::RustError(error.to_string()))?;
            return worker::Response::ok("reset")
                .map_err(|error| worker::Error::RustError(format!("the reply: {error}")));
        }
        let origin = req
            .headers()
            .get("origin")
            .ok()
            .flatten()
            .unwrap_or_default();
        if req.method() == worker::Method::Options {
            return preflight(&self.config.cors, &origin)
                .map_err(|error| worker::Error::RustError(format!("the preflight: {error}")));
        }

        let mut incoming = incoming_from_web_request(req.inner(), &self.limits, true)
            .map_err(|error| worker::Error::RustError(format!("the request: {error:?}")))?;
        if let Some(tls) = req.cf().and_then(worker::Cf::tls_client_auth) {
            let facts = tls_client_auth(&tls);
            if let Some(extensions) = incoming.extensions.as_mut() {
                extensions.insert(facts);
            }
        }
        let response = self
            .app
            .dispatch(self.ctx.fork(), incoming)
            .await
            .map_err(|error| worker::Error::RustError(format!("dispatch failed: {error:?}")))?;
        decorate(&response, &self.config.cors, &origin);
        Ok(worker::Response::from(response))
    }

    /// Serve one request from a caller inside this isolate.
    ///
    /// The caller passes the checked [`Principal`] that it built itself, so no
    /// request header carries an identity and none can be forged. The method
    /// removes every incoming `ewe-forwarded-*` header and the auth
    /// interceptors of the public path do not run; the principal goes into the
    /// call context directly (issue #1367).
    ///
    /// The response body stays a `ReadableStream`, so a turn streams exactly as
    /// it does on the public path.
    ///
    /// # Errors
    /// A JavaScript error while building the response.
    pub async fn dispatch_local(
        &self,
        req: worker::Request,
        principal: Principal,
    ) -> worker::Result<worker::Response> {
        let mut incoming = incoming_from_web_request(req.inner(), &self.limits, true)
            .map_err(|error| worker::Error::RustError(format!("the request: {error:?}")))?;
        let info = local_auth_info(incoming.request_uri.path(), principal);
        incoming
            .extensions
            .get_or_insert_with(Default::default)
            .insert(info);
        let response = self
            .app
            .dispatch(self.ctx.fork(), incoming)
            .await
            .map_err(|error| worker::Error::RustError(format!("dispatch failed: {error:?}")))?;
        Ok(worker::Response::from(response))
    }
}

/// Refuse a Worker that asks to serve enrollment.
///
/// The browser enrollment flow needs a host that signs server proofs; that is
/// the native host or the separate enrollment feature, not this Worker entry.
fn reject_enrollment(config: &WorkerHostConfig) -> AgentRpcResult<()> {
    if config.enrollment.is_some() {
        return Err(AgentRpcError::Unsupported(
            "enrollment on a Worker is not implemented; serve BootstrapService from the \
             native host or leave `enrollment` off"
                .to_string(),
        )
        .into());
    }
    Ok(())
}

/// The remote and decision model catalogs of this Worker.
///
/// The keys are Worker secrets or Secrets Store secrets. A missing secret
/// stops the start with an error that names the secret, never a value.
pub(crate) async fn build_catalogs(
    env: &worker::Env,
    config: &WorkerHostConfig,
    ctx: &Ctx,
) -> AgentRpcResult<(Arc<dyn ModelCatalog>, Option<Arc<dyn DecisionCatalog>>)> {
    let keys = read_api_keys(env, &config.models).await?;
    let http = HttpClientBuilder::new().build();
    let remote = Arc::new(RemoteCatalog::from_config(
        &config.models,
        &|name| keys.get(name).map(|key| key.as_str().to_owned()),
        &http,
        ctx,
    )?);
    let decision_catalog = build_worker_decision_catalog(env, config, Arc::clone(&remote))?;
    let remote_models: Arc<dyn ModelCatalog> = remote;
    let Some(model) = config.binding_model.clone() else {
        return Ok((remote_models, decision_catalog));
    };
    // A Worker `AI` binding is a model provider with no URL and no token. The
    // host reads the binding here and gives the provider the small adapter.
    let ai = env.ai(&config.ai_binding).map_err(|error| {
        AgentRpcError::Config(format!(
            "the Worker AI binding {} is missing: {error}",
            config.ai_binding
        ))
    })?;
    let provider = BindingAiProvider::new(Arc::new(WorkerAiBinding { ai }), ctx.clone());
    let router = ProviderRouter::single(Box::new(RoutableProviderBox::new(provider)));
    let handle = ModelHandle::from_router(
        config.binding_name.clone(),
        ModelKind::Api,
        Device::Remote,
        ModelId::Name(model, None),
        router,
    );
    Ok((
        Arc::new(BindingCatalog {
            remote: remote_models,
            name: config.binding_name.clone(),
            handle,
        }),
        decision_catalog,
    ))
}

fn build_worker_decision_catalog(
    env: &worker::Env,
    config: &WorkerHostConfig,
    remote: Arc<RemoteCatalog>,
) -> AgentRpcResult<Option<Arc<dyn DecisionCatalog>>> {
    let has_remote = !remote.list_decision_models().is_empty();
    let binding_catalog = match env.ai(&config.ai_binding) {
        Ok(ai) => {
            let mut models = BindingClefConfig::default().models;
            if let Some(model) = &config.binding_model {
                if !models.contains(model) {
                    models.push(model.clone());
                }
            }
            Some(BindingClefCatalog::new(ai, models)?)
        }
        Err(_) => None,
    };

    match (binding_catalog, has_remote) {
        (Some(binding), true) => Ok(Some(Arc::new(CompositeWorkerDecisionCatalog {
            binding,
            remote,
        }))),
        (Some(binding), false) => Ok(Some(Arc::new(binding))),
        (None, true) => Ok(Some(remote)),
        (None, false) => Ok(None),
    }
}

struct CompositeWorkerDecisionCatalog {
    binding: BindingClefCatalog,
    remote: Arc<RemoteCatalog>,
}

impl DecisionCatalog for CompositeWorkerDecisionCatalog {
    fn resolve_decision(&self, model_id: &ModelId) -> AgentRpcResult<BoxDecisionModel> {
        match self.remote.resolve_decision(model_id) {
            Ok(model) => Ok(model),
            Err(_) => self.binding.resolve_decision(model_id),
        }
    }

    fn list_decision_models(&self) -> Vec<ModelDescriptor> {
        let mut models = self.remote.list_decision_models();
        models.extend(self.binding.list_decision_models());
        models
    }
}

/// The small [`AiBinding`] adapter over one `worker::Ai`.
struct WorkerAiBinding {
    ai: worker::Ai,
}

#[async_trait::async_trait]
impl AiBinding for WorkerAiBinding {
    async fn run(&self, model: &str, input: AiBindingInput) -> Result<String, String> {
        let output: serde_json::Value = self
            .ai
            .run(model, input)
            .await
            .map_err(|error| error.to_string())?;
        output
            .get("response")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| format!("the Workers AI model {model} returned no text"))
    }
}

/// The remote catalog plus one Worker `AI` binding model.
struct BindingCatalog {
    remote: Arc<dyn ModelCatalog>,
    name: String,
    handle: ModelHandle,
}

impl ModelCatalog for BindingCatalog {
    fn capabilities(&self) -> ModelCapabilities {
        let mut capabilities = self.remote.capabilities();
        capabilities.kinds.push(KindSupport {
            kind: ModelKind::Api,
            devices: vec![Device::Remote],
        });
        capabilities.models.push(ModelDescriptor {
            name: self.name.clone(),
            kind: ModelKind::Api,
            device: Device::Remote,
            state: LoadState::Loaded,
        });
        capabilities
    }

    fn resolve<'a>(&'a self, request: &'a ModelRequest) -> AgentRpcFuture<'a, ModelHandle> {
        if request.name.as_deref() == Some(self.name.as_str()) {
            let handle = self.handle.clone();
            return Box::pin(async move { Ok(handle) });
        }
        self.remote.resolve(request)
    }
}

/// The small [`DecisionAiBinding`] adapter over one `worker::Ai`.
struct WorkerDecisionAiBinding {
    ai: worker::Ai,
}

/// Wrapper that marks a single-threaded wasm `JsFuture` as `Send` for `async_trait`.
struct WasmSendFuture<F>(F);

// SAFETY: Cloudflare Workers run on a single-threaded wasm32 isolate.
unsafe impl<F> Send for WasmSendFuture<F> {}

impl<F: std::future::Future> std::future::Future for WasmSendFuture<F> {
    type Output = F::Output;

    fn poll(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        // SAFETY: `WasmSendFuture` only projects the inner future without moving it.
        unsafe { self.map_unchecked_mut(|this| &mut this.0) }.poll(cx)
    }
}

#[async_trait::async_trait]
impl DecisionAiBinding for WorkerDecisionAiBinding {
    async fn run_decision(&self, model: &str, input: ClefBindingInput) -> Result<String, String> {
        // Serialize via JSON and `js_sys::JSON::parse` so nested maps (`assets`,
        // `questions`) reach Workers AI as plain JavaScript objects instead of JS `Map`s.
        let json = serde_json::to_string(&input).map_err(|error| error.to_string())?;
        let js_input = js_sys::JSON::parse(&json)
            .map_err(|error| format!("failed to build Workers AI input object: {error:?}"))?;
        let ai_sys: &worker::worker_sys::Ai = self.ai.as_ref().unchecked_ref();
        let promise = ai_sys.run(model, js_input);
        let output = WasmSendFuture(wasm_bindgen_futures::JsFuture::from(promise))
            .await
            .map_err(|error| format!("{error:?}"))?;
        let serialized = js_sys::JSON::stringify(&output)
            .map_err(|error| format!("failed to stringify Workers AI response: {error:?}"))?;
        serialized
            .as_string()
            .ok_or_else(|| format!("Workers AI model {model} returned a non-JSON response"))
    }
}

/// Cloudflare Worker `AI` binding catalog for Clef decision models.
pub struct BindingClefCatalog {
    provider: BindingClefProvider<WorkerDecisionAiBinding>,
    models: Vec<String>,
}

impl BindingClefCatalog {
    /// Build a binding-backed Clef decision catalog over `ai`.
    ///
    /// # Errors
    /// Returns [`AgentRpcError::Config`] when configuration validation fails.
    pub fn new(ai: worker::Ai, models: Vec<String>) -> AgentRpcResult<Self> {
        let config = BindingClefConfig::new().with_models(models.clone());
        let provider = BindingClefProvider::new(Arc::new(WorkerDecisionAiBinding { ai }))
            .create(Some(config))
            .map_err(|err| AgentRpcError::Config(err.to_string()))?;
        Ok(Self { provider, models })
    }
}

impl DecisionCatalog for BindingClefCatalog {
    fn resolve_decision(&self, model_id: &ModelId) -> AgentRpcResult<BoxDecisionModel> {
        let model = self
            .provider
            .get_model(model_id.clone())
            .map_err(|err| crate::core::model::decision::map_decision_error(err))?;
        Ok(Box::new(model))
    }

    fn list_decision_models(&self) -> Vec<ModelDescriptor> {
        self.models
            .iter()
            .map(|name| ModelDescriptor {
                name: name.clone(),
                kind: ModelKind::Decision,
                device: Device::Remote,
                state: LoadState::Loaded,
            })
            .collect()
    }
}

/// Read the public keys of the bearer-secret verifier.
fn access_verifier(
    env: &worker::Env,
    config: &WorkerHostConfig,
    ctx: &Ctx,
) -> AgentRpcResult<SecretVerifier> {
    let text = env
        .var(PUBLIC_KEYS_VAR)
        .map(|value| value.to_string())
        .map_err(|_| {
            AgentRpcError::Config(format!("the Worker var {PUBLIC_KEYS_VAR} is missing"))
        })?;
    let entries: Vec<KeyEntry> = serde_json::from_str(&text).map_err(|error| {
        AgentRpcError::Config(format!("{PUBLIC_KEYS_VAR} is not a JSON key list: {error}"))
    })?;
    let mut keys = Vec::with_capacity(entries.len());
    for entry in entries {
        let algorithm = match entry.alg.as_str() {
            "ed25519" => SigningAlgorithm::Ed25519,
            "rsa-pss-sha256" => SigningAlgorithm::RsaPssSha256,
            other => {
                return Err(AgentRpcError::Config(format!(
                    "{PUBLIC_KEYS_VAR} names the unknown algorithm {other:?}"
                ))
                .into())
            }
        };
        let key = VerifyingKey::from_base64url(algorithm, &entry.public_key, entry.kid)
            .map_err(|error| AgentRpcError::Auth(error.to_string()))?;
        keys.push(key);
    }
    if keys.is_empty() {
        return Err(AgentRpcError::Config(format!("{PUBLIC_KEYS_VAR} holds no key")).into());
    }
    Ok(SecretVerifier::new(
        SecretDomain::AGENT_RPC,
        keys,
        ctx.clone(),
        VerifyPolicy::access(config.public_url.clone()),
    ))
}

#[derive(serde::Deserialize)]
struct KeyEntry {
    #[serde(default)]
    kid: Option<String>,
    alg: String,
    public_key: String,
}

/// The CORS preflight answer.
fn preflight(config: &CorsConfig, origin: &str) -> Result<worker::Response, String> {
    let headers = config.preflight_headers(origin);
    let init = web_sys::ResponseInit::new();
    init.set_status(204);
    let web_headers = web_sys::Headers::new().map_err(|error| format!("{error:?}"))?;
    for (name, value) in &headers {
        let _ = web_headers.append(name, value);
    }
    init.set_headers(&web_headers);
    let response = web_sys::Response::new_with_opt_str_and_init(None, &init)
        .map_err(|error| format!("{error:?}"))?;
    Ok(worker::Response::from(response))
}

/// Add the CORS headers of `origin` to a response.
fn decorate(response: &web_sys::Response, config: &CorsConfig, origin: &str) {
    let headers = response.headers();
    for (name, value) in config.response_headers(origin) {
        let _ = headers.append(&name, &value);
    }
}

/// Copy the Cloudflare client-certificate facts for `CfMtlsAuth`.
fn tls_client_auth(tls: &worker::TlsClientAuth) -> CfTlsClientAuth {
    let presented = matches!(tls.cert_presented().as_str(), "1" | "true");
    CfTlsClientAuth {
        cert_presented: presented,
        cert_verified: tls.cert_verified(),
        cert_fingerprint_sha256: tls.cert_fingerprint_sha256(),
        cert_subject_dn: tls.cert_subject_dn(),
        cert_not_after: tls.cert_not_after(),
        cert_serial: tls.cert_serial(),
    }
}
