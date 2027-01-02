//! Configuration types for the local Miniflare Worker test harness.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use foundation_context::Ctx;
use serde::{Deserialize, Serialize};

use crate::deploy::plan::{Binding, DeploymentPlan};
use crate::local_harness::LocalHarnessError;

/// Configuration for one local Miniflare Worker cluster.
///
/// Every timeout, poll interval, and size cap is configurable.
#[derive(Clone)]
pub struct LocalHarnessConfig {
    /// Maximum wait time for Miniflare startup and health checks.
    ///
    /// Default: 60 seconds. This allows local `workerd` cold start on first run.
    pub startup_timeout: Duration,
    /// Timeout for each HTTP request made by [`super::WorkerHttpClient`].
    ///
    /// Default: 30 seconds. This matches standard local client budgets such as Go `net/http`.
    pub request_timeout: Duration,
    /// Delay between readiness probes and shutdown exit checks.
    ///
    /// Default: 100 milliseconds. This matches `foundation_testbed` Wrangler probing.
    pub poll_interval: Duration,
    /// Grace period between `SIGTERM` and forced `SIGKILL` during shutdown.
    ///
    /// Default: 5 seconds.
    pub shutdown_timeout: Duration,
    /// Maximum byte size allowed for non-error response bodies.
    ///
    /// Default: 8 MiB. This matches `foundation_netio` `BodyLimits` and Go `net/http` defaults.
    pub max_body_bytes: usize,
    /// Maximum byte size read from error response bodies (`status >= 400`).
    ///
    /// Default: 64 KiB. This matches the bounded error helper in `deploy::wrangler`.
    pub max_error_body_bytes: usize,
    /// Maximum byte count read from the tail of Miniflare log files on error.
    ///
    /// Default: 64 KiB.
    pub max_log_tail_bytes: usize,
    /// Node.js executable name or path.
    ///
    /// Default: `"node"`.
    pub node_binary: PathBuf,
    /// Extra directories searched for a `miniflare` package before fallback locations.
    pub miniflare_search_dirs: Vec<PathBuf>,
    /// Optional persistence directory for D1 and Durable Object (DO) SQLite storage.
    ///
    /// When `None`, the harness creates an owned temporary directory and deletes it on drop.
    pub persist_dir: Option<PathBuf>,
    /// Local loopback host used by cluster listeners.
    ///
    /// Default: `"127.0.0.1"`.
    pub host: String,
    /// Maximum redirect hops followed when redirect following is enabled on a client.
    ///
    /// Default: 10. This matches Go `net/http` default redirect limits.
    pub max_redirects: u8,
    /// Whether cluster startup probes each Worker's `health_path` after readiness.
    ///
    /// Default: `true`.
    pub enable_health_check: bool,
    /// Context carrying clocks and timers for startup polling.
    pub ctx: Ctx,
}

impl fmt::Debug for LocalHarnessConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LocalHarnessConfig")
            .field("startup_timeout", &self.startup_timeout)
            .field("request_timeout", &self.request_timeout)
            .field("poll_interval", &self.poll_interval)
            .field("shutdown_timeout", &self.shutdown_timeout)
            .field("max_body_bytes", &self.max_body_bytes)
            .field("max_error_body_bytes", &self.max_error_body_bytes)
            .field("max_log_tail_bytes", &self.max_log_tail_bytes)
            .field("node_binary", &self.node_binary)
            .field("miniflare_search_dirs", &self.miniflare_search_dirs)
            .field("persist_dir", &self.persist_dir)
            .field("host", &self.host)
            .field("max_redirects", &self.max_redirects)
            .field("enable_health_check", &self.enable_health_check)
            .field("ctx", &"<Ctx>")
            .finish()
    }
}

impl Default for LocalHarnessConfig {
    fn default() -> Self {
        Self {
            startup_timeout: Duration::from_secs(60),
            request_timeout: Duration::from_secs(30),
            poll_interval: Duration::from_millis(100),
            shutdown_timeout: Duration::from_secs(5),
            max_body_bytes: 8 * 1024 * 1024,
            max_error_body_bytes: 64 * 1024,
            max_log_tail_bytes: 64 * 1024,
            node_binary: PathBuf::from("node"),
            miniflare_search_dirs: Vec::new(),
            persist_dir: None,
            host: "127.0.0.1".to_string(),
            max_redirects: 10,
            enable_health_check: true,
            ctx: Ctx::host(),
        }
    }
}

impl LocalHarnessConfig {
    /// Create a default configuration backed by the host context.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Override the startup timeout.
    #[must_use]
    pub fn startup_timeout(mut self, timeout: Duration) -> Self {
        self.startup_timeout = timeout;
        self
    }

    /// Override the per-request HTTP timeout.
    #[must_use]
    pub fn request_timeout(mut self, timeout: Duration) -> Self {
        self.request_timeout = timeout;
        self
    }

    /// Override the readiness and shutdown poll interval.
    #[must_use]
    pub fn poll_interval(mut self, interval: Duration) -> Self {
        self.poll_interval = interval;
        self
    }

    /// Override the graceful shutdown timeout.
    #[must_use]
    pub fn shutdown_timeout(mut self, timeout: Duration) -> Self {
        self.shutdown_timeout = timeout;
        self
    }

    /// Override the maximum byte cap for non-error response bodies.
    #[must_use]
    pub fn max_body_bytes(mut self, limit: usize) -> Self {
        self.max_body_bytes = limit;
        self
    }

    /// Override the maximum byte cap for error response bodies.
    #[must_use]
    pub fn max_error_body_bytes(mut self, limit: usize) -> Self {
        self.max_error_body_bytes = limit;
        self
    }

    /// Override the maximum tail size read from process logs on failure.
    #[must_use]
    pub fn max_log_tail_bytes(mut self, limit: usize) -> Self {
        self.max_log_tail_bytes = limit;
        self
    }

    /// Override the Node.js binary path or command name.
    #[must_use]
    pub fn node_binary(mut self, binary: impl Into<PathBuf>) -> Self {
        self.node_binary = binary.into();
        self
    }

    /// Append a directory to search for `miniflare`.
    #[must_use]
    pub fn miniflare_search_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.miniflare_search_dirs.push(dir.into());
        self
    }

    /// Replace the `miniflare` search directories list.
    #[must_use]
    pub fn miniflare_search_dirs<I, P>(mut self, dirs: I) -> Self
    where
        I: IntoIterator<Item = P>,
        P: Into<PathBuf>,
    {
        self.miniflare_search_dirs = dirs.into_iter().map(Into::into).collect();
        self
    }

    /// Set a caller-owned persistence directory for D1 and DO storage.
    #[must_use]
    pub fn persist_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.persist_dir = Some(dir.into());
        self
    }

    /// Override the loopback bind host.
    #[must_use]
    pub fn host(mut self, host: impl Into<String>) -> Self {
        self.host = host.into();
        self
    }

    /// Override the maximum redirect hops when redirect following is enabled.
    #[must_use]
    pub fn max_redirects(mut self, max_redirects: u8) -> Self {
        self.max_redirects = max_redirects;
        self
    }

    /// Enable or disable startup HTTP health probes.
    #[must_use]
    pub fn enable_health_check(mut self, enabled: bool) -> Self {
        self.enable_health_check = enabled;
        self
    }

    /// Inject a caller-provided context for clocks and timers.
    #[must_use]
    pub fn with_ctx(mut self, ctx: Ctx) -> Self {
        self.ctx = ctx;
        self
    }

    pub(crate) fn validate(&self) -> Result<(), LocalHarnessError> {
        if self.startup_timeout.is_zero() {
            return Err(invalid("startup_timeout must be greater than zero"));
        }
        if self.request_timeout.is_zero() {
            return Err(invalid("request_timeout must be greater than zero"));
        }
        if self.poll_interval.is_zero() {
            return Err(invalid("poll_interval must be greater than zero"));
        }
        if self.max_body_bytes == 0 {
            return Err(invalid("max_body_bytes must be greater than zero"));
        }
        if self.max_error_body_bytes == 0 {
            return Err(invalid("max_error_body_bytes must be greater than zero"));
        }
        if self.host.trim().is_empty() {
            return Err(invalid("host must not be empty"));
        }
        if self.node_binary.as_os_str().is_empty() {
            return Err(invalid("node_binary must not be empty"));
        }
        Ok(())
    }
}

/// A local D1 database binding attached to a Worker.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct D1Binding {
    /// Environment binding name (for example `"DB"`).
    pub binding: String,
    /// Stable local database identifier used for persistence.
    pub database_id: String,
}

impl D1Binding {
    /// Create a D1 binding with its environment name and database identifier.
    #[must_use]
    pub fn new(binding: impl Into<String>, database_id: impl Into<String>) -> Self {
        Self {
            binding: binding.into(),
            database_id: database_id.into(),
        }
    }
}

/// A local Durable Object (DO) binding attached to a Worker.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DurableObjectBinding {
    /// Environment binding name (for example `"AUTH_STATE"`).
    pub binding: String,
    /// Exported Durable Object class name.
    pub class_name: String,
    /// Optional owning Worker name for cross-Worker Durable Object bindings.
    pub script_name: Option<String>,
    /// Enable SQLite-backed Durable Object storage.
    pub use_sqlite: bool,
}

impl DurableObjectBinding {
    /// Create a Durable Object binding with SQLite storage enabled.
    #[must_use]
    pub fn sqlite(binding: impl Into<String>, class_name: impl Into<String>) -> Self {
        Self {
            binding: binding.into(),
            class_name: class_name.into(),
            script_name: None,
            use_sqlite: true,
        }
    }

    /// Create a Durable Object binding with SQLite storage disabled by default.
    #[must_use]
    pub fn new(binding: impl Into<String>, class_name: impl Into<String>) -> Self {
        Self {
            binding: binding.into(),
            class_name: class_name.into(),
            script_name: None,
            use_sqlite: false,
        }
    }

    /// Set the owning Worker name for a cross-Worker Durable Object reference.
    #[must_use]
    pub fn script_name(mut self, script_name: impl Into<String>) -> Self {
        self.script_name = Some(script_name.into());
        self
    }

    /// Toggle SQLite-backed Durable Object storage.
    #[must_use]
    pub fn use_sqlite(mut self, enabled: bool) -> Self {
        self.use_sqlite = enabled;
        self
    }
}

/// A local Service Binding linking one Worker to another Worker in the cluster.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceBinding {
    /// Environment binding name (for example `"AUTH_CORE"`).
    pub binding: String,
    /// Target Worker name in the same cluster.
    pub service: String,
}

impl ServiceBinding {
    /// Create a service binding pointing to `service`.
    #[must_use]
    pub fn new(binding: impl Into<String>, service: impl Into<String>) -> Self {
        Self {
            binding: binding.into(),
            service: service.into(),
        }
    }
}

/// Miniflare module kind for multi-module Worker bundles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkerModuleType {
    /// ECMAScript module (`ESModule`).
    #[serde(rename = "ESModule")]
    EsModule,
    /// `CommonJS` module (`CommonJS`).
    #[serde(rename = "CommonJS")]
    CommonJs,
    /// Compiled WebAssembly module (`CompiledWasm`).
    #[serde(rename = "CompiledWasm")]
    CompiledWasm,
    /// Plain text module (`Text`).
    #[serde(rename = "Text")]
    Text,
    /// Raw binary module (`Data`).
    #[serde(rename = "Data")]
    Data,
}

/// One module entry inside a multi-module Worker bundle.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerModule {
    /// Miniflare module kind.
    #[serde(rename = "type")]
    pub module_type: WorkerModuleType,
    /// Path to the module file on disk.
    pub path: PathBuf,
}

impl WorkerModule {
    /// Create a Worker module definition.
    #[must_use]
    pub fn new(module_type: WorkerModuleType, path: impl Into<PathBuf>) -> Self {
        Self {
            module_type,
            path: path.into(),
        }
    }
}

/// Description of one Worker started inside a [`super::WorkerCluster`].
#[derive(Clone)]
pub struct WorkerSpec {
    /// Unique Worker name inside the cluster.
    pub name: String,
    /// Single ESM script file path.
    pub script_path: Option<PathBuf>,
    /// Worker crate root or `build/` directory resolved to Miniflare modules.
    pub build_dir: Option<PathBuf>,
    /// Optional explicit root directory for `modules`.
    pub modules_root: Option<PathBuf>,
    /// Optional explicit list of modules for multi-module Workers.
    pub modules: Vec<WorkerModule>,
    /// Cloudflare Workers compatibility date.
    pub compatibility_date: String,
    /// Cloudflare Workers compatibility flags.
    pub compatibility_flags: Vec<String>,
    /// D1 database bindings.
    pub d1_databases: Vec<D1Binding>,
    /// Durable Object bindings.
    pub durable_objects: Vec<DurableObjectBinding>,
    /// Service bindings to other Workers in the cluster.
    pub service_bindings: Vec<ServiceBinding>,
    /// Plain-text environment variable bindings.
    pub env_vars: BTreeMap<String, String>,
    /// Secret bindings. Values are redacted in `Debug` output.
    pub secrets: BTreeMap<String, String>,
    /// Optional route patterns used when multiple Workers share one port.
    pub routes: Vec<String>,
    /// Optional health check path polled during startup. Default: `Some("/health")`.
    pub health_path: Option<String>,
    /// Optional fixed loopback port. When `None`, the harness picks a free port.
    pub port: Option<u16>,
}

impl fmt::Debug for WorkerSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let redacted_secrets: BTreeMap<&str, &str> = self
            .secrets
            .keys()
            .map(|key| (key.as_str(), "<redacted>"))
            .collect();
        f.debug_struct("WorkerSpec")
            .field("name", &self.name)
            .field("script_path", &self.script_path)
            .field("build_dir", &self.build_dir)
            .field("modules_root", &self.modules_root)
            .field("modules", &self.modules)
            .field("compatibility_date", &self.compatibility_date)
            .field("compatibility_flags", &self.compatibility_flags)
            .field("d1_databases", &self.d1_databases)
            .field("durable_objects", &self.durable_objects)
            .field("service_bindings", &self.service_bindings)
            .field("env_vars", &self.env_vars)
            .field("secrets", &redacted_secrets)
            .field("routes", &self.routes)
            .field("health_path", &self.health_path)
            .field("port", &self.port)
            .finish()
    }
}

impl WorkerSpec {
    /// Start defining a Worker with the given unique name.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            script_path: None,
            build_dir: None,
            modules_root: None,
            modules: Vec::new(),
            compatibility_date: "2026-05-12".to_string(),
            compatibility_flags: Vec::new(),
            d1_databases: Vec::new(),
            durable_objects: Vec::new(),
            service_bindings: Vec::new(),
            env_vars: BTreeMap::new(),
            secrets: BTreeMap::new(),
            routes: Vec::new(),
            health_path: Some("/health".to_string()),
            port: None,
        }
    }

    /// Build a [`WorkerSpec`] from a [`DeploymentPlan`].
    ///
    /// D1 databases, Durable Objects (with SQLite migration flags), service
    /// bindings, plain-text variables, and route patterns are copied into the
    /// spec. Secret values are never stored in [`DeploymentPlan`], so callers
    /// add them with [`Self::secret`].
    #[must_use]
    pub fn from_deployment_plan(plan: &DeploymentPlan) -> Self {
        let mut spec = Self::new(plan.worker.name.clone())
            .compatibility_date(plan.worker.compatibility_date.clone());

        let main = &plan.worker.main;
        if main.is_dir() {
            spec = spec.build_dir(main.clone());
        } else if main
            .extension()
            .and_then(std::ffi::OsStr::to_str)
            .is_some_and(|ext| ext.eq_ignore_ascii_case("mjs") || ext.eq_ignore_ascii_case("js"))
        {
            spec = spec.script_path(main.clone());
        } else if let Some(parent) = main.parent() {
            if !parent.as_os_str().is_empty() {
                spec = spec.build_dir(parent.to_path_buf());
            }
        }

        let sqlite_classes = collect_sqlite_classes(plan);
        for binding in &plan.bindings {
            match binding {
                Binding::D1 { name, database_id } => {
                    spec = spec.d1_database(D1Binding::new(name.clone(), database_id.clone()));
                }
                Binding::DurableObject { name, class_name } => {
                    let use_sqlite = sqlite_classes.contains(class_name.as_str());
                    spec = spec.durable_object(
                        DurableObjectBinding::new(name.clone(), class_name.clone())
                            .use_sqlite(use_sqlite),
                    );
                }
                Binding::Service { name, service } => {
                    spec = spec.service_binding(ServiceBinding::new(name.clone(), service.clone()));
                }
                Binding::PlainText { name, value } => {
                    spec = spec.env_var(name.clone(), value.clone());
                }
                Binding::Kv { .. }
                | Binding::R2 { .. }
                | Binding::Ai { .. }
                | Binding::SendEmail { .. } => {}
            }
        }
        for route in &plan.routes {
            spec = spec.route(route.pattern.clone());
        }
        spec
    }

    /// Configure a single ESM Worker script file.
    #[must_use]
    pub fn script_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.script_path = Some(path.into());
        self
    }

    /// Configure a `worker-build` directory or its parent Worker crate directory.
    #[must_use]
    pub fn build_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.build_dir = Some(dir.into());
        self
    }

    /// Set an explicit root directory for [`Self::modules`].
    #[must_use]
    pub fn modules_root(mut self, dir: impl Into<PathBuf>) -> Self {
        self.modules_root = Some(dir.into());
        self
    }

    /// Append one module entry to a multi-module Worker definition.
    #[must_use]
    pub fn module(mut self, module: WorkerModule) -> Self {
        self.modules.push(module);
        self
    }

    /// Override the Worker compatibility date.
    #[must_use]
    pub fn compatibility_date(mut self, date: impl Into<String>) -> Self {
        self.compatibility_date = date.into();
        self
    }

    /// Append a Cloudflare Workers compatibility flag.
    #[must_use]
    pub fn compatibility_flag(mut self, flag: impl Into<String>) -> Self {
        self.compatibility_flags.push(flag.into());
        self
    }

    /// Replace all compatibility flags.
    #[must_use]
    pub fn compatibility_flags<I, S>(mut self, flags: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.compatibility_flags = flags.into_iter().map(Into::into).collect();
        self
    }

    /// Attach a D1 database binding.
    #[must_use]
    pub fn d1_database(mut self, binding: D1Binding) -> Self {
        self.d1_databases.push(binding);
        self
    }

    /// Attach a Durable Object binding.
    #[must_use]
    pub fn durable_object(mut self, binding: DurableObjectBinding) -> Self {
        self.durable_objects.push(binding);
        self
    }

    /// Attach a Service Binding pointing to another Worker in the cluster.
    #[must_use]
    pub fn service_binding(mut self, binding: ServiceBinding) -> Self {
        self.service_bindings.push(binding);
        self
    }

    /// Add a plain-text environment variable binding.
    #[must_use]
    pub fn env_var(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.env_vars.insert(name.into(), value.into());
        self
    }

    /// Add a secret binding value for the local test run.
    #[must_use]
    pub fn secret(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.secrets.insert(name.into(), value.into());
        self
    }

    /// Append a route pattern for shared-port routing.
    #[must_use]
    pub fn route(mut self, pattern: impl Into<String>) -> Self {
        self.routes.push(pattern.into());
        self
    }

    /// Override the startup health probe path.
    #[must_use]
    pub fn health_path(mut self, path: impl Into<String>) -> Self {
        self.health_path = Some(path.into());
        self
    }

    /// Disable the startup health probe for this Worker.
    #[must_use]
    pub fn without_health_check(mut self) -> Self {
        self.health_path = None;
        self
    }

    /// Bind this Worker to a fixed local port instead of allocating one automatically.
    #[must_use]
    pub fn port(mut self, port: u16) -> Self {
        self.port = Some(port);
        self
    }
}

/// Resolve a `worker-build` directory (or parent crate directory) into Miniflare modules.
///
/// # Errors
/// Returns [`LocalHarnessError::InvalidConfig`] when no supported entry module exists.
pub(crate) fn resolve_build_dir(
    build_dir: &Path,
) -> Result<(PathBuf, Vec<WorkerModule>), LocalHarnessError> {
    let candidate = if build_dir.join("worker").join("shim.mjs").exists()
        || build_dir.join("index.js").exists()
    {
        build_dir.to_path_buf()
    } else {
        build_dir.join("build")
    };

    let shim = candidate.join("worker").join("shim.mjs");
    let index_js = candidate.join("index.js");
    let wasm = candidate.join("index_bg.wasm");

    let mut modules = Vec::new();
    if shim.exists() {
        modules.push(WorkerModule::new(WorkerModuleType::EsModule, shim));
        if index_js.exists() {
            modules.push(WorkerModule::new(WorkerModuleType::EsModule, index_js));
        }
    } else if index_js.exists() {
        modules.push(WorkerModule::new(WorkerModuleType::EsModule, index_js));
    } else {
        return Err(invalid(format!(
            "build directory {} contains neither build/worker/shim.mjs nor build/index.js",
            build_dir.display()
        )));
    }

    if wasm.exists() {
        modules.push(WorkerModule::new(WorkerModuleType::CompiledWasm, wasm));
    }
    Ok((candidate, modules))
}

/// Validate a full cluster specification before spawning Miniflare.
///
/// # Errors
/// Returns [`LocalHarnessError::InvalidConfig`] on the first broken rule.
pub(crate) fn validate_specs(workers: &[WorkerSpec]) -> Result<(), LocalHarnessError> {
    if workers.is_empty() {
        return Err(invalid("cluster requires at least one WorkerSpec"));
    }

    let mut worker_names = BTreeSet::new();
    for spec in workers {
        if spec.name.trim().is_empty() {
            return Err(invalid("worker name must not be empty"));
        }
        if !worker_names.insert(spec.name.as_str()) {
            return Err(invalid(format!("duplicate worker name: {}", spec.name)));
        }
        if spec.compatibility_date.trim().is_empty() {
            return Err(invalid(format!(
                "worker {} has an empty compatibility_date",
                spec.name
            )));
        }
        let source_count = usize::from(spec.script_path.is_some())
            + usize::from(spec.build_dir.is_some())
            + usize::from(!spec.modules.is_empty());
        if source_count == 0 {
            return Err(invalid(format!(
                "worker {} requires script_path, build_dir, or modules",
                spec.name
            )));
        }
        if source_count > 1 {
            return Err(invalid(format!(
                "worker {} must set only one of script_path, build_dir, or modules",
                spec.name
            )));
        }
        validate_worker_bindings(spec)?;
        if let Some(script_path) = &spec.script_path {
            if !script_path.is_file() {
                return Err(invalid(format!(
                    "worker {} script_path does not exist: {}",
                    spec.name,
                    script_path.display()
                )));
            }
        }
        if let Some(build_dir) = &spec.build_dir {
            let _ = resolve_build_dir(build_dir)?;
        }
        for module in &spec.modules {
            if !module.path.is_file() {
                return Err(invalid(format!(
                    "worker {} module does not exist: {}",
                    spec.name,
                    module.path.display()
                )));
            }
        }
        if let Some(health_path) = &spec.health_path {
            if !health_path.starts_with('/') {
                return Err(invalid(format!(
                    "worker {} health_path must start with '/': {health_path}",
                    spec.name
                )));
            }
        }
    }

    validate_cluster_links(workers, &worker_names)?;
    Ok(())
}

fn validate_worker_bindings(spec: &WorkerSpec) -> Result<(), LocalHarnessError> {
    let mut binding_names = BTreeSet::new();
    for d1 in &spec.d1_databases {
        if d1.binding.trim().is_empty() || d1.database_id.trim().is_empty() {
            return Err(invalid(format!(
                "worker {} has an empty D1 binding or database_id",
                spec.name
            )));
        }
        if !binding_names.insert(d1.binding.as_str()) {
            return Err(invalid(format!(
                "worker {} has duplicate binding name {}",
                spec.name, d1.binding
            )));
        }
    }
    for durable in &spec.durable_objects {
        if durable.binding.trim().is_empty() || durable.class_name.trim().is_empty() {
            return Err(invalid(format!(
                "worker {} has an empty Durable Object binding or class_name",
                spec.name
            )));
        }
        if !binding_names.insert(durable.binding.as_str()) {
            return Err(invalid(format!(
                "worker {} has duplicate binding name {}",
                spec.name, durable.binding
            )));
        }
    }
    for service in &spec.service_bindings {
        if service.binding.trim().is_empty() || service.service.trim().is_empty() {
            return Err(invalid(format!(
                "worker {} has an empty service binding or target service",
                spec.name
            )));
        }
        if !binding_names.insert(service.binding.as_str()) {
            return Err(invalid(format!(
                "worker {} has duplicate binding name {}",
                spec.name, service.binding
            )));
        }
    }
    for name in spec.env_vars.keys() {
        if name.trim().is_empty() {
            return Err(invalid(format!(
                "worker {} has an empty env_var name",
                spec.name
            )));
        }
        if !binding_names.insert(name.as_str()) {
            return Err(invalid(format!(
                "worker {} has duplicate binding name {name}",
                spec.name
            )));
        }
    }
    for name in spec.secrets.keys() {
        if name.trim().is_empty() {
            return Err(invalid(format!(
                "worker {} has an empty secret name",
                spec.name
            )));
        }
        if !binding_names.insert(name.as_str()) {
            return Err(invalid(format!(
                "worker {} has duplicate binding name {name}",
                spec.name
            )));
        }
    }
    Ok(())
}

fn validate_cluster_links(
    workers: &[WorkerSpec],
    worker_names: &BTreeSet<&str>,
) -> Result<(), LocalHarnessError> {
    let mut workers_by_port: BTreeMap<u16, Vec<&WorkerSpec>> = BTreeMap::new();
    for spec in workers {
        for service in &spec.service_bindings {
            if !worker_names.contains(service.service.as_str()) {
                return Err(invalid(format!(
                    "worker {} service binding {} targets unknown worker {}",
                    spec.name, service.binding, service.service
                )));
            }
        }
        for durable in &spec.durable_objects {
            if let Some(script_name) = &durable.script_name {
                if !worker_names.contains(script_name.as_str()) {
                    return Err(invalid(format!(
                        "worker {} Durable Object {} targets unknown script_name {}",
                        spec.name, durable.binding, script_name
                    )));
                }
            }
        }
        if let Some(port) = spec.port {
            workers_by_port.entry(port).or_default().push(spec);
        }
    }

    for (port, group) in workers_by_port {
        if group.len() > 1 && group.iter().any(|spec| spec.routes.is_empty()) {
            return Err(invalid(format!(
                "workers sharing fixed port {port} must each declare routes"
            )));
        }
    }
    Ok(())
}

fn collect_sqlite_classes(plan: &DeploymentPlan) -> BTreeSet<String> {
    let mut classes = BTreeSet::new();
    for migration in &plan.migrations {
        classes.extend(migration.new_sqlite_classes.iter().cloned());
        for (from, to) in &migration.renamed_classes {
            if classes.remove(from) {
                classes.insert(to.clone());
            }
        }
    }
    classes
}

fn invalid(message: impl Into<String>) -> LocalHarnessError {
    LocalHarnessError::InvalidConfig {
        message: message.into(),
    }
}
