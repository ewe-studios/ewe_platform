//! The instance Durable Object (spec 83 feature 05, sections 5.6 and 5.12).
//!
//! WHY: one Durable Object (DO) holds one instance: its session, its history
//! and its memory. The Worker forwards each call with the checked principal.
//! A DO may restart; the instance records and the session identifier live in
//! the DO's SQL storage, so a new object rebuilds the registry before it
//! serves the first call (issue #976).
//!
//! WHAT: [`AgentInstanceObject`] (the logic that the `#[durable_object]` type
//! forwards to) and [`DoStores`] (the session stores over the DO SQL).
//!
//! HOW: on the first request the object builds the side effects (`Env`), the
//! SQL stores, the remote catalog, the local registry and the core service.
//! It then loads the instance row of the forwarded principal and restores the
//! session. `CreateInstance` records the row; `DestroyInstance` archives the
//! history to R2 and then deletes the row.

use std::future::{ready, Future};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::core::archive::{archive_sealer_from_key, decode_archive_kek, HistoryArchive};
use crate::core::model::{Device, ModelKind, ModelRequest};
use crate::core::registry::{
    CreateHookFn, DestroyHookFn, InstanceInfo, InstanceRegistry, InstanceSpec,
    LocalInstanceRegistry, ScopePolicy, SessionStores,
};
use crate::core::service::AgentRpcService;
use crate::error::{AgentRpcError, AgentRpcResult};
use crate::host::storage::{AgentStoreProvider, DeploymentStore};
use crate::host::worker::config::{ServeLimits, WorkerHostConfig};
use crate::host::worker::do_client::FORWARDED_PRINCIPAL_HEADER;
use crate::host::worker::serve::{
    incoming_from_web_request, ConnectService, HealthCheck, ServedAgent,
};
use crate::host::worker::SERVICE_PATHS;
use crate::proto::v1::agent_service::register_agent_service;
use foundation_ai::agentic::KvMemoryStore;
use foundation_ai::types::SessionId;
use foundation_auth::client_auth::{AuthMethod, ForwardedPrincipalAuth, Principal};
use foundation_compact::ids::Id;
use foundation_compact::SendWrapper;
use foundation_connectrpc::{Interceptor, Router};
use foundation_connectrpc_auth::ClientAuthInterceptor;
use foundation_context::Ctx;
use foundation_db::wasm::bindgen::cf::R2Bucket;
use foundation_db::{
    DataValue, DoSqlStore, QueryStore, R2WasmStorage, SqlDocumentStore, WorkerDoSql,
};
use foundation_errstacks::ErrorTrace;
use foundation_http::shared::app::HttpApp;
use foundation_http::wasm::bridge::cf::CfHttpApp;
use foundation_http::wasm::serve_cf::CfServe;
use foundation_sandbox::shared::personal_host::PersonalHostKey;
use worker::wasm_bindgen::{JsCast, JsValue};

/// The Durable Object binding of the history archive.
pub const ARCHIVE_BINDING: &str = "AGENT_RPC_ARCHIVE";

/// The table of the instance records. One DO holds one instance, but the scope
/// key keeps two owners apart.
pub use crate::host::storage::INSTANCE_TABLE;

/// The Worker var that enables the test-only reset endpoint.
pub const TEST_RESET_VAR: &str = "AGENT_RPC_TEST_RESET";

/// The test-only header that makes the object drop its in-memory parts.
pub const TEST_RESET_HEADER: &str = "ewe-test-reset";

/// The two stores of one instance session, over the DO SQL database.
#[derive(Clone)]
pub struct DoStores {
    sql: DoSqlStore,
}

impl SessionStores for DoStores {
    type Doc = SqlDocumentStore<DoSqlStore>;
    type Mem = KvMemoryStore<DoSqlStore>;

    fn open(&self, _session: &SessionId) -> AgentRpcResult<(Self::Doc, Self::Mem)> {
        Ok((
            SqlDocumentStore::new(self.sql.clone()),
            KvMemoryStore::new(self.sql.clone()),
        ))
    }
}

/// The built parts of the object, once per DO isolate.
struct AgentInner {
    ctx: Ctx,
    app: CfHttpApp,
    limits: ServeLimits,
    registry: Arc<LocalInstanceRegistry<DoStores>>,
    sql: DoSqlStore,
    scope_policy: ScopePolicy,
}

/// The instance Durable Object logic.
pub struct AgentInstanceObject {
    state: worker::State,
    env: worker::Env,
    ctx: Ctx,
    inner: Mutex<Option<Arc<AgentInner>>>,
    plane: Option<PersonalHostKey>,
    /// Whether the instance records of this object are already restored.
    restored: AtomicBool,
    /// Whether the test-only reset endpoint is enabled.
    test_reset: bool,
}

impl AgentInstanceObject {
    /// The object for one Durable Object instance.
    pub fn new(state: worker::State, env: worker::Env) -> Self {
        // The registry reads the identifier source and the timer from the Env.
        let ctx = foundation_core::env::host();
        let test_reset = env
            .var(TEST_RESET_VAR)
            .is_ok_and(|value| value.to_string() == "1");
        Self {
            state,
            env,
            ctx,
            inner: Mutex::new(None),
            plane: None,
            restored: AtomicBool::new(false),
            test_reset,
        }
    }

    pub(super) fn bind_plane(&mut self, key: PersonalHostKey) {
        self.plane = Some(key);
    }

    /// The Durable Object state that this object owns.
    ///
    /// A host that puts this object in its own Durable Object borrows the same
    /// state for its other work. The state is not `Clone`, so the object is
    /// its one owner.
    #[must_use]
    pub fn state(&self) -> &worker::State {
        &self.state
    }

    /// Build the parts once, then reuse them.
    ///
    /// A Durable Object runs on one wasm thread. Its parts hold JavaScript
    /// handles, which are not `Send` or `Sync`; the `Arc` is shared only inside
    /// this thread (spec 83 feature 05, section 5.7).
    #[allow(
        clippy::arc_with_non_send_sync,
        reason = "one Durable Object runs on one wasm thread"
    )]
    async fn inner(&self) -> AgentRpcResult<Arc<AgentInner>> {
        if let Some(inner) = self
            .inner
            .lock()
            .ok()
            .and_then(|slot| slot.as_ref().cloned())
        {
            return Ok(inner);
        }
        let built =
            Arc::new(build(&self.state, &self.env, self.ctx.fork(), self.plane.as_ref()).await?);
        let mut slot = self
            .inner
            .lock()
            .map_err(|_| AgentRpcError::Config("the object lock is poisoned".to_string()))?;
        Ok(slot.get_or_insert_with(|| Arc::clone(&built)).clone())
    }

    /// Initialize the storage tables before a host imports instance records.
    ///
    /// # Errors
    /// Returns the configuration or storage error when initialization fails.
    pub async fn prepare(&self) -> worker::Result<()> {
        self.inner()
            .await
            .map(drop)
            .map_err(|error| worker::Error::RustError(error.to_string()))
    }

    /// Restore the records of a checked subject before serving requests.
    ///
    /// # Errors
    /// Returns the storage error when an instance cannot be restored.
    pub async fn restore_subject(&self, subject: &str) -> worker::Result<()> {
        if self.restored.load(Ordering::Acquire) {
            return Ok(());
        }
        let inner = self
            .inner()
            .await
            .map_err(|error| worker::Error::RustError(error.to_string()))?;
        restore_instances(&inner, subject)
            .await
            .map_err(|error| worker::Error::RustError(format!("restore: {error}")))?;
        self.restored.store(true, Ordering::Release);
        Ok(())
    }

    /// Serve one request from the Worker's stub.
    ///
    /// # Errors
    /// A JavaScript error while reading the request or an internal error from
    /// dispatch.
    pub async fn fetch(&self, req: worker::Request) -> worker::Result<worker::Response> {
        let inner = self
            .inner()
            .await
            .map_err(|error| worker::Error::RustError(error.to_string()))?;

        // Test hook: drop the in-memory parts, as a new object would start.
        if self.test_reset
            && req
                .headers()
                .get(TEST_RESET_HEADER)
                .ok()
                .flatten()
                .as_deref()
                == Some("1")
        {
            if let Ok(mut slot) = self.inner.lock() {
                *slot = None;
            }
            self.restored.store(false, Ordering::Release);
            return worker::Response::ok("reset")
                .map_err(|error| worker::Error::RustError(format!("the reset reply: {error}")));
        }

        // A new object rebuilds its registry from the records before it serves
        // the call, so the instance and its session survive a restart.
        if let Some(subject) = req.headers().get(FORWARDED_PRINCIPAL_HEADER)? {
            self.restore_subject(&subject).await?;
        }

        // The forwarded principal header stays: the Worker wrote it after its
        // own authentication, and `ForwardedPrincipalAuth` reads it.
        let incoming = incoming_from_web_request(req.inner(), &inner.limits, false)
            .map_err(|error| worker::Error::RustError(format!("the request: {error:?}")))?;
        let response = inner
            .app
            .dispatch(inner.ctx.fork(), incoming)
            .await
            .map_err(|error| worker::Error::RustError(format!("dispatch failed: {error:?}")))?;
        // Connect already applies the encoding in the response headers.
        Ok(worker::Response::from(response).with_encode_body(worker::EncodeBody::Manual))
    }

    /// The alarm entry.
    ///
    /// The instance idle time to live (`instance_idle_ttl`) is off by default,
    /// so no alarm is armed. This answers the runtime and keeps the door open
    /// for the idle sweep.
    ///
    /// # Errors
    /// A JavaScript error while building the empty response.
    /// # Errors
    /// A JavaScript error while building the empty response.
    pub fn alarm(&self) -> impl Future<Output = worker::Result<worker::Response>> {
        ready(worker::Response::empty().map_err(|error| {
            worker::Error::RustError(format!("the empty alarm response: {error}"))
        }))
    }
}

/// Build the parts of one Durable Object.
async fn build(
    state: &worker::State,
    env: &worker::Env,
    ctx: Ctx,
    plane: Option<&PersonalHostKey>,
) -> AgentRpcResult<AgentInner> {
    let config = WorkerHostConfig::from_bindings(env)?;
    install_archive_sealer(env, &ctx, &config);
    let sql = if let Some(key) = plane {
        let principal = env
            .var("AGENT_RPC_LOCAL_PRINCIPAL")
            .map_err(|_| AgentRpcError::Config("missing agent principal".into()))?;
        let provider = AgentStoreProvider::new(
            ctx.fork(),
            key.clone(),
            &principal.to_string(),
            Arc::new(WorkerDoSql::new(state.storage().sql())),
        )
        .map_err(|error| AgentRpcError::Storage(error.to_string()))?;
        let pair = provider
            .initialize()
            .await
            .map_err(|error| AgentRpcError::Storage(error.to_string()))?;
        let records = pair.repository().clone();
        ctx.store(pair);
        records
    } else {
        let records = DoSqlStore::new(
            Arc::new(WorkerDoSql::new(state.storage().sql())),
            "agent_rpc",
        );
        records
            .init_schema()
            .await
            .map_err(|error| AgentRpcError::Storage(error.to_string()))?;
        records
    };
    if plane.is_none() {
        crate::host::storage::create_instances(&sql)
            .await
            .map_err(|error| AgentRpcError::Storage(error.to_string()))?;
        let columns = sql
            .query(
                &format!("SELECT name FROM pragma_table_info('{INSTANCE_TABLE}')"),
                &[],
            )
            .await
            .map_err(|error| AgentRpcError::Storage(error.to_string()))?
            .collect_all()
            .await
            .map_err(|error| AgentRpcError::Storage(error.to_string()))?;
        let mut has_delivery_column = false;
        for column in columns {
            let name = column
                .get_by_name::<String>("name")
                .map_err(|error| AgentRpcError::Storage(error.to_string()))?;
            has_delivery_column |= name == "text_delivery";
        }
        if !has_delivery_column {
            sql.execute(
            &format!(
                "ALTER TABLE {INSTANCE_TABLE} ADD COLUMN text_delivery TEXT NOT NULL DEFAULT 'delta'"
            ),
            &[],
        )
        .await
        .map_err(|error| AgentRpcError::Storage(error.to_string()))?;
        }
    }
    let (catalog, decision_catalog) =
        crate::host::worker::entry::build_catalogs(env, &config, &ctx).await?;

    let mut registry_config = config.registry.clone();
    registry_config.max_instances = 1;
    let scope_policy = registry_config.scope_policy;
    let stores = DoStores { sql: sql.clone() };
    let registry = LocalInstanceRegistry::new(
        Arc::clone(&catalog),
        stores,
        registry_config.clone(),
        config.turns.clone(),
        ctx.clone(),
    )?
    .with_create_hook(create_hook(sql.clone()))
    .with_destroy_hook(destroy_hook(
        sql.clone(),
        archive_target(env, &config, &ctx),
    ));
    let registry = Arc::new(registry);
    let registry_trait: Arc<dyn InstanceRegistry> = registry.clone();

    let state = SendWrapper::new(
        <worker::worker_sys::DurableObjectState as AsRef<JsValue>>::as_ref(state.as_raw()).clone(),
    );
    let mut service = AgentRpcService::new(
        registry_trait,
        Arc::clone(&catalog),
        registry_config,
        config.turns.clone(),
        vec!["connect".into(), "grpc-web".into()],
        vec!["forwarded-principal".into()],
        "worker-do",
    )
    .with_turn_spawner(Arc::new(move |future| {
        let state: worker::worker_sys::DurableObjectState = (*state).clone().unchecked_into();
        let (start, registered) = futures::channel::oneshot::channel();
        let promise =
            wasm_bindgen_futures::future_to_promise(std::panic::AssertUnwindSafe(async move {
                if registered.await.is_ok() {
                    future.await;
                }
                Ok(JsValue::UNDEFINED)
            }));
        let rejected = || AgentRpcError::Inference("cannot schedule the accepted turn".into());
        state.wait_until(&promise).map_err(|_| rejected())?;
        start.send(()).map_err(|_| rejected().into())
    }));
    if let Some(decision_catalog) = decision_catalog {
        service = service.with_decision_catalog(decision_catalog);
    }
    let service = Arc::new(service);
    let interceptor: Arc<dyn Interceptor> = Arc::new(ClientAuthInterceptor::new(Arc::new(
        ForwardedPrincipalAuth::new(),
    )));
    let mut router = Router::new().with_global_interceptors(vec![interceptor]);
    register_agent_service(&mut router, service);

    let limits = ServeLimits::from(&config);
    let mut app = HttpApp::<Arc<dyn CfServe>>::with_ctx(ctx.clone());
    app.route_any_cf::<HealthCheck>("/healthz");
    for path in SERVICE_PATHS {
        app.route_any_cf::<ConnectService>(path);
    }
    ctx.store(ServedAgent {
        handler: Arc::new(router.into_handler()),
        limits: limits.clone(),
    });
    Ok(AgentInner {
        ctx,
        app: CfHttpApp::from_app(app),
        limits,
        registry,
        sql,
        scope_policy,
    })
}

/// The create hook: record the instance and its session.
fn create_hook(sql: DoSqlStore) -> CreateHookFn {
    Arc::new(move |caller, info, session, spec: InstanceSpec| {
        let sql = sql.clone();
        Box::pin(async move {
            let sql_text = format!(
                "INSERT INTO {INSTANCE_TABLE} \
                 (scope, name, model, session_id, system_prompt, max_tokens, temperature, \
                  created_ms, turns, text_delivery) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
            );
            sql.execute(
                &sql_text,
                &[
                    DataValue::Text(caller.scope.as_key().to_string()),
                    DataValue::Text(info.name),
                    DataValue::Text(info.model),
                    DataValue::Text(session.to_string()),
                    optional_text(spec.system_prompt.as_deref()),
                    optional_integer(spec.max_tokens),
                    optional_real(spec.temperature),
                    DataValue::Integer(i64::try_from(info.created_unix_ms).unwrap_or(0)),
                    DataValue::Integer(i64::try_from(info.turns).unwrap_or(0)),
                    DataValue::Text(spec.text_delivery.as_str().to_string()),
                ],
            )
            .await
            .map(|_| ())
            .map_err(|error| ErrorTrace::new(AgentRpcError::Storage(error.to_string())))
        })
    })
}

/// The destroy hook: archive the history, then delete the record.
fn destroy_hook(sql: DoSqlStore, archive: Option<Arc<HistoryArchive>>) -> DestroyHookFn {
    Arc::new(move |caller, info, session: SessionId| {
        let sql = sql.clone();
        let archive = archive.clone();
        Box::pin(async move {
            if let Some(archive) = archive {
                let documents = SqlDocumentStore::new(sql.clone());
                let session_id = session.to_string();
                archive
                    .archive(
                        Arc::new(documents),
                        &session_id,
                        &caller.scope,
                        &info.name,
                        &session_id,
                        &info.model,
                    )
                    .await
                    .map_err(|error| {
                        ErrorTrace::new(AgentRpcError::Transport(format!(
                            "the history archive failed: {}",
                            error.current_context()
                        )))
                    })?;
            }
            sql.execute(
                &format!("DELETE FROM {INSTANCE_TABLE} WHERE scope = ? AND name = ?"),
                &[
                    DataValue::Text(caller.scope.as_key().to_string()),
                    DataValue::Text(info.name),
                ],
            )
            .await
            .map(|_| ())
            .map_err(|error| ErrorTrace::new(AgentRpcError::Storage(error.to_string())))
        })
    })
}

/// Inject the archive sealer from the Worker secret that names the key.
///
/// A missing or malformed secret leaves the context without a sealer. The
/// archive then answers `AgentRpcError::ArchiveSealerMissing`; it never writes
/// plain records. The error names the secret, never a value.
fn install_archive_sealer(env: &worker::Env, ctx: &Ctx, config: &WorkerHostConfig) {
    if !config.archive.enabled {
        return;
    }
    let Some(bundle) = ctx.env() else {
        worker::console_error!("the archive has no effect bundle; the host cannot seal an archive");
        return;
    };
    let secret = match env.secret(&config.archive_kek_secret) {
        Ok(secret) => secret,
        Err(_) => {
            worker::console_error!(
                "the Worker secret {} is missing; the history archive has no sealer",
                config.archive_kek_secret
            );
            return;
        }
    };
    let Some(key) = decode_archive_kek(&secret.to_string()) else {
        worker::console_error!(
            "the Worker secret {} is not a 32-byte key in hex or base64; \
             the history archive has no sealer",
            config.archive_kek_secret
        );
        return;
    };
    let kek_id = config
        .archive_kek_id
        .clone()
        .unwrap_or_else(|| config.archive_kek_secret.clone());
    let sealer = archive_sealer_from_key(&kek_id, key, bundle.as_ref().clone());
    ctx.insert(Arc::new(sealer));
}

/// The archive target, when the archive is on and the R2 binding exists.
fn archive_target(
    env: &worker::Env,
    config: &WorkerHostConfig,
    ctx: &Ctx,
) -> Option<Arc<HistoryArchive>> {
    if !config.archive.enabled {
        return None;
    }
    let env_js = wasm_bindgen::JsValue::from(env.clone());
    let bucket = R2Bucket::from_env(&env_js, ARCHIVE_BINDING).ok()?;
    Some(Arc::new(HistoryArchive::new(
        Arc::new(R2WasmStorage::new(bucket, "archives").with_part_size(config.archive.part_size)),
        config.archive.clone(),
        ctx,
    )))
}

/// Rebuild every instance record of `subject`.
async fn restore_instances(inner: &AgentInner, subject: &str) -> AgentRpcResult<()> {
    let principal = Principal {
        subject: subject.to_string(),
        method: AuthMethod::Forwarded,
        roles: Vec::new(),
    };
    let caller = inner.scope_policy.caller(principal);
    let rows = inner
        .sql
        .query(
            &format!(
                "SELECT name, model, session_id, system_prompt, max_tokens, temperature, \
                 created_ms, turns, text_delivery FROM {INSTANCE_TABLE} WHERE scope = ?"
            ),
            &[DataValue::Text(caller.scope.as_key().to_string())],
        )
        .await
        .map_err(|error| AgentRpcError::Storage(error.to_string()))?
        .collect_all()
        .await
        .map_err(|error| AgentRpcError::Storage(error.to_string()))?;
    for row in rows {
        let name = row
            .get_by_name::<String>("name")
            .map_err(|error| AgentRpcError::Storage(error.to_string()))?;
        let model = row
            .get_by_name::<String>("model")
            .map_err(|error| AgentRpcError::Storage(error.to_string()))?;
        let session_text = row
            .get_by_name::<String>("session_id")
            .map_err(|error| AgentRpcError::Storage(error.to_string()))?;
        let session_id = session_text.parse::<Id>().map_err(|error| {
            AgentRpcError::Storage(format!("the recorded session id is bad: {error}"))
        })?;
        let spec = InstanceSpec {
            name: name.clone(),
            model: ModelRequest {
                name: Some(model.clone()),
                kind: None,
                device: None,
            },
            system_prompt: row
                .get_by_name::<Option<String>>("system_prompt")
                .ok()
                .flatten(),
            max_tokens: row
                .get_by_name::<Option<i64>>("max_tokens")
                .ok()
                .flatten()
                .and_then(|tokens| usize::try_from(tokens).ok()),
            temperature: row
                .get_by_name::<Option<f64>>("temperature")
                .ok()
                .flatten()
                .map(temperature_to_f32),
            text_delivery: match row
                .get_by_name::<String>("text_delivery")
                .unwrap_or_else(|_| "delta".to_string())
                .as_str()
            {
                "complete" => foundation_ai::agentic::TextDelivery::Complete,
                "final" => foundation_ai::agentic::TextDelivery::Final,
                _ => foundation_ai::agentic::TextDelivery::Delta,
            },
        };
        let info = InstanceInfo {
            name,
            model,
            kind: ModelKind::Api,
            device: Device::Remote,
            created_unix_ms: u64::try_from(row.get_by_name::<i64>("created_ms").unwrap_or(0))
                .unwrap_or(0),
            turns: u64::try_from(row.get_by_name::<i64>("turns").unwrap_or(0)).unwrap_or(0),
        };
        inner
            .registry
            .restore(&caller, &info, SessionId::from_id(session_id), &spec)
            .await?;
    }
    Ok(())
}

fn optional_text(value: Option<&str>) -> DataValue {
    value.map_or(DataValue::Null, |text| DataValue::Text(text.to_string()))
}

fn optional_integer(value: Option<usize>) -> DataValue {
    value
        .and_then(|number| i64::try_from(number).ok())
        .map_or(DataValue::Null, DataValue::Integer)
}

fn optional_real(value: Option<f32>) -> DataValue {
    value.map_or(DataValue::Null, |number| DataValue::Real(f64::from(number)))
}

/// A stored temperature as a 32-bit float.
///
/// A temperature is a small value, so the cast cannot overflow; it can only
/// round. The session stores and reads it as a 32-bit float.
#[allow(
    clippy::cast_possible_truncation,
    reason = "a temperature is a small value, so the cast only rounds"
)]
fn temperature_to_f32(value: f64) -> f32 {
    value as f32
}
