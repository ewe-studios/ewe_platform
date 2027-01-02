//! Process lifecycle and cluster orchestration for local Miniflare Workers.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Seek, SeekFrom, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tempfile::TempDir;
use tracing::{debug, info};

use crate::local_harness::client::WorkerHttpClient;
use crate::local_harness::config::{
    resolve_build_dir, validate_specs, LocalHarnessConfig, WorkerModule, WorkerSpec,
};
use crate::local_harness::LocalHarnessError;

/// Minimal runtime boot shim written to the cluster's temporary directory.
///
/// It loads Miniflare, attaches one streaming HTTP listener per configured port,
/// writes one JSON readiness line to stdout, and exits cleanly on `SIGTERM` or
/// `SIGINT`. It contains zero test assertions.
const BOOT_SHIM_JS: &str = r"import fs from 'node:fs';
import http from 'node:http';
import { Readable } from 'node:stream';
import { createRequire } from 'node:module';

const HOP_BY_HOP_REQ = new Set([
  'connection',
  'keep-alive',
  'transfer-encoding',
  'te',
  'upgrade',
  'expect',
  'proxy-connection',
]);

const HOP_BY_HOP_RES = new Set([
  'connection',
  'keep-alive',
  'transfer-encoding',
]);

const configPath = process.argv[2];
const config = JSON.parse(fs.readFileSync(configPath, 'utf8'));
const req = createRequire(config.miniflareEntry);
const mfPkg = req(config.miniflarePath);
const { Miniflare, convertV4MiniflareOptions } = mfPkg;

const rawOptions = {
  host: config.host,
  port: 0,
  workers: config.workers,
};

let mfOptions = rawOptions;
if (typeof convertV4MiniflareOptions === 'function') {
  mfOptions = convertV4MiniflareOptions(rawOptions);
  if (config.persistDir) {
    mfOptions.resourcePersistencePath = config.persistDir;
  }
} else if (config.persistDir) {
  mfOptions = {
    ...rawOptions,
    d1Persist: config.persistDir,
    durableObjectsPersist: config.persistDir,
  };
}

const mf = new Miniflare(mfOptions);
await mf.ready;

const servers = [];
const workerUrls = {};

function buildHeaders(rawHeaders) {
  const headers = new Headers();
  for (const [key, value] of Object.entries(rawHeaders)) {
    if (value === undefined || HOP_BY_HOP_REQ.has(key.toLowerCase())) continue;
    if (Array.isArray(value)) {
      for (const item of value) headers.append(key, item);
    } else {
      headers.set(key, value);
    }
  }
  return headers;
}

function writeResponseHeaders(res, serverRes) {
  const setCookies = typeof res.headers.getSetCookie === 'function'
    ? res.headers.getSetCookie()
    : [];
  const hasEncoding = res.headers.has('content-encoding');
  for (const [key, value] of res.headers.entries()) {
    const lower = key.toLowerCase();
    if (lower === 'set-cookie' || HOP_BY_HOP_RES.has(lower)) continue;
    if (hasEncoding && (lower === 'content-encoding' || lower === 'content-length')) continue;
    serverRes.setHeader(key, value);
  }
  if (setCookies.length > 0) {
    serverRes.setHeader('set-cookie', setCookies);
  }
}

for (const listener of config.listeners) {
  const fetcher = listener.mode === 'worker'
    ? await mf.getWorker(listener.workerName)
    : null;
  const server = http.createServer(async (incoming, serverRes) => {
    try {
      const host = incoming.headers.host || `${config.host}:${listener.port}`;
      const targetUrl = `http://${host}${incoming.url || '/'}`;
      const method = incoming.method || 'GET';
      const init = {
        method,
        headers: buildHeaders(incoming.headers),
        redirect: 'manual',
      };
      if (method !== 'GET' && method !== 'HEAD') {
        init.body = Readable.toWeb(incoming);
        init.duplex = 'half';
      }
      const res = fetcher
        ? await fetcher.fetch(targetUrl, init)
        : await mf.dispatchFetch(targetUrl, init);
      serverRes.statusCode = res.status;
      writeResponseHeaders(res, serverRes);
      if (res.body && method !== 'HEAD') {
        Readable.fromWeb(res.body).pipe(serverRes);
      } else {
        serverRes.end();
      }
    } catch (err) {
      serverRes.statusCode = 502;
      serverRes.setHeader('content-type', 'text/plain; charset=utf-8');
      serverRes.end(err instanceof Error ? err.message : String(err));
    }
  });
  await new Promise((resolve, reject) => {
    server.once('error', reject);
    server.listen(listener.port, config.host, resolve);
  });
  servers.push(server);
  for (const name of listener.workers) {
    workerUrls[name] = `http://${config.host}:${listener.port}`;
  }
}

process.stdout.write(`${JSON.stringify({ ready: true, workers: workerUrls })}\n`);

let shuttingDown = false;
async function shutdown() {
  if (shuttingDown) return;
  shuttingDown = true;
  await Promise.allSettled(
    servers.map((server) => new Promise((resolve) => server.close(() => resolve()))),
  );
  await mf.dispose().catch(() => {});
  process.exit(0);
}

process.on('SIGTERM', () => { void shutdown(); });
process.on('SIGINT', () => { void shutdown(); });
";

/// Metadata for one running Worker inside a [`WorkerCluster`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunningWorker {
    /// Worker name.
    pub name: String,
    /// Bound loopback port.
    pub port: u16,
    /// Base HTTP URL (`http://<host>:<port>`).
    pub url: String,
    /// Optional startup health check path.
    pub health_path: Option<String>,
    /// Route patterns registered for this Worker.
    pub routes: Vec<String>,
}

/// Running local Miniflare cluster managing one or more Workers.
///
/// Dropping the cluster stops its Node.js process group and removes any
/// harness-owned temporary persistence directory.
pub struct WorkerCluster {
    config: LocalHarnessConfig,
    workers: Vec<WorkerSpec>,
    running: Vec<RunningWorker>,
    running_by_name: BTreeMap<String, usize>,
    miniflare_path: PathBuf,
    persist_dir: PathBuf,
    _owned_persist_dir: Option<TempDir>,
    runtime_dir: TempDir,
    child: Option<Child>,
    log_path: PathBuf,
}

impl WorkerCluster {
    /// Start a local Miniflare cluster with the given configuration and Workers.
    ///
    /// # Errors
    /// Returns [`LocalHarnessError`] if validation fails, `miniflare` is missing,
    /// Node.js fails to start, or any Worker fails startup readiness checks.
    pub async fn start(
        config: LocalHarnessConfig,
        workers: Vec<WorkerSpec>,
    ) -> Result<Self, LocalHarnessError> {
        config.validate()?;
        validate_specs(&workers)?;
        let miniflare_path = resolve_miniflare_path(&config)?;

        let runtime_dir = TempDir::new().map_err(|err| io_err("create runtime dir", &err))?;
        let (persist_dir, owned_persist_dir) = if let Some(path) = &config.persist_dir {
            fs::create_dir_all(path).map_err(|err| io_err("create persist dir", &err))?;
            (path.clone(), None)
        } else {
            let temp = TempDir::new().map_err(|err| io_err("create persist temp dir", &err))?;
            (temp.path().to_path_buf(), Some(temp))
        };

        let running = allocate_worker_ports(&config.host, &workers)?;
        let running_by_name = running
            .iter()
            .enumerate()
            .map(|(index, worker)| (worker.name.clone(), index))
            .collect();
        let log_path = runtime_dir.path().join("miniflare.log");

        let mut cluster = Self {
            config,
            workers,
            running,
            running_by_name,
            miniflare_path,
            persist_dir,
            _owned_persist_dir: owned_persist_dir,
            runtime_dir,
            child: None,
            log_path,
        };

        if let Err(err) = cluster.boot_and_verify().await {
            cluster.shutdown();
            return Err(err);
        }
        Ok(cluster)
    }

    /// Return the base HTTP URL for `name` when the Worker exists in this cluster.
    #[must_use]
    pub fn worker_url(&self, name: &str) -> Option<&str> {
        self.worker(name).map(|worker| worker.url.as_str())
    }

    /// Return metadata for one Worker in this cluster.
    #[must_use]
    pub fn worker(&self, name: &str) -> Option<&RunningWorker> {
        let index = *self.running_by_name.get(name)?;
        self.running.get(index)
    }

    /// Return metadata for all Workers in this cluster.
    #[must_use]
    pub fn workers(&self) -> &[RunningWorker] {
        &self.running
    }

    /// Return the persistence directory used by D1 and Durable Object SQLite storage.
    #[must_use]
    pub fn persist_dir(&self) -> &Path {
        &self.persist_dir
    }

    /// Create an isolated [`WorkerHttpClient`] targeting `name`.
    ///
    /// # Errors
    /// Returns [`LocalHarnessError::UnknownWorker`] if `name` is not registered,
    /// or [`LocalHarnessError::ClusterStopped`] after shutdown.
    pub fn client(&self, name: &str) -> Result<WorkerHttpClient, LocalHarnessError> {
        if self.child.is_none() {
            return Err(LocalHarnessError::ClusterStopped);
        }
        let worker = self
            .worker(name)
            .ok_or_else(|| LocalHarnessError::UnknownWorker {
                name: name.to_string(),
            })?;
        Ok(WorkerHttpClient::new(worker.url.clone(), &self.config))
    }

    /// Stop Miniflare cleanly, keep persistence storage and ports, and start it again.
    ///
    /// # Errors
    /// Returns [`LocalHarnessError`] if restarting or health verification fails.
    pub async fn restart(&mut self) -> Result<(), LocalHarnessError> {
        self.shutdown();
        if let Err(err) = self.boot_and_verify().await {
            self.shutdown();
            return Err(err);
        }
        Ok(())
    }

    /// Stop the Node.js and `workerd` process group cleanly.
    ///
    /// Calling this method multiple times is safe.
    pub fn shutdown(&mut self) {
        if let Some(mut child) = self.child.take() {
            stop_process_group(
                &mut child,
                self.config.shutdown_timeout,
                self.config.poll_interval,
            );
        }
    }

    async fn boot_and_verify(&mut self) -> Result<(), LocalHarnessError> {
        let shim_path = self.runtime_dir.path().join("boot.mjs");
        fs::write(&shim_path, BOOT_SHIM_JS).map_err(|err| io_err("write boot.mjs", &err))?;

        let cluster_json_path = self.runtime_dir.path().join("cluster.json");
        let payload = build_cluster_json(
            &self.config,
            &self.workers,
            &self.running,
            &self.miniflare_path,
            &self.persist_dir,
        )?;
        let encoded = serde_json::to_vec_pretty(&payload).map_err(|err| LocalHarnessError::Json {
            message: err.to_string(),
        })?;
        fs::write(&cluster_json_path, encoded).map_err(|err| io_err("write cluster.json", &err))?;

        let log_file =
            File::create(&self.log_path).map_err(|err| io_err("create miniflare log", &err))?;
        let drain_log = log_file
            .try_clone()
            .map_err(|err| io_err("clone miniflare log", &err))?;

        let mut command = Command::new(&self.config.node_binary);
        command
            .arg(&shim_path)
            .arg(&cluster_json_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::from(log_file));
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }

        let mut child = command.spawn().map_err(|err| LocalHarnessError::NodeSpawnFailed {
            binary: self.config.node_binary.clone(),
            message: err.to_string(),
        })?;

        let stdout = child.stdout.take().ok_or_else(|| LocalHarnessError::Protocol {
            message: "node process stdout pipe was not captured".to_string(),
        })?;
        let ready_rx = spawn_stdout_reader(stdout, drain_log);
        self.child = Some(child);

        self.wait_for_ready(ready_rx).await?;
        if self.config.enable_health_check {
            self.wait_for_health().await?;
        }
        info!("local Miniflare cluster ready with {} worker(s)", self.running.len());
        Ok(())
    }

    async fn wait_for_ready(&mut self, ready_rx: Receiver<Option<String>>) -> Result<(), LocalHarnessError> {
        let clock = self.config.ctx.clock();
        let deadline = clock.now() + self.config.startup_timeout;
        loop {
            match ready_rx.try_recv() {
                Ok(Some(line)) => {
                    let message: ReadyMessage =
                        serde_json::from_str(&line).map_err(|err| LocalHarnessError::Protocol {
                            message: format!("failed to parse readiness line {line:?}: {err}"),
                        })?;
                    if !message.ready {
                        return Err(LocalHarnessError::Protocol {
                            message: format!("boot shim reported ready=false: {line}"),
                        });
                    }
                    for worker in &mut self.running {
                        if let Some(url) = message.workers.get(&worker.name) {
                            worker.url.clone_from(url);
                        }
                    }
                    return Ok(());
                }
                Ok(None) => {
                    let status = self
                        .child
                        .as_mut()
                        .and_then(|child| child.try_wait().ok().flatten())
                        .map_or_else(|| "eof".to_string(), |s| s.to_string());
                    return Err(LocalHarnessError::WorkerExitedEarly {
                        status,
                        log_tail: read_log_tail(&self.log_path, self.config.max_log_tail_bytes),
                    });
                }
                Err(TryRecvError::Disconnected) => {
                    let status = self
                        .child
                        .as_mut()
                        .and_then(|child| child.try_wait().ok().flatten())
                        .map_or_else(|| "disconnected".to_string(), |s| s.to_string());
                    return Err(LocalHarnessError::WorkerExitedEarly {
                        status,
                        log_tail: read_log_tail(&self.log_path, self.config.max_log_tail_bytes),
                    });
                }
                Err(TryRecvError::Empty) => {}
            }

            if let Some(status) = self
                .child
                .as_mut()
                .and_then(|child| child.try_wait().ok().flatten())
            {
                return Err(LocalHarnessError::WorkerExitedEarly {
                    status: status.to_string(),
                    log_tail: read_log_tail(&self.log_path, self.config.max_log_tail_bytes),
                });
            }

            let now = clock.now();
            if now >= deadline {
                return Err(LocalHarnessError::StartupTimeout {
                    timeout: self.config.startup_timeout,
                    log_tail: read_log_tail(&self.log_path, self.config.max_log_tail_bytes),
                });
            }
            let wait = self.config.poll_interval.min(deadline - now);
            foundation_context::timer::sleep_for(wait, &self.config.ctx).await;
        }
    }

    async fn wait_for_health(&mut self) -> Result<(), LocalHarnessError> {
        let clock = self.config.ctx.clock();
        let deadline = clock.now() + self.config.startup_timeout;
        let workers: Vec<RunningWorker> = self.running.clone();

        for worker in workers {
            let Some(health_path) = worker.health_path.as_deref() else {
                continue;
            };
            let client = WorkerHttpClient::new(worker.url.clone(), &self.config)
                .follow_redirects(false);
            let probe_url = format!("{}{health_path}", worker.url);
            loop {
                if let Some(status) = self
                    .child
                    .as_mut()
                    .and_then(|child| child.try_wait().ok().flatten())
                {
                    return Err(LocalHarnessError::WorkerExitedEarly {
                        status: status.to_string(),
                        log_tail: read_log_tail(&self.log_path, self.config.max_log_tail_bytes),
                    });
                }

                match client.get(health_path).await {
                    Ok(response) if response.is_success() => break,
                    Ok(response) if clock.now() >= deadline => {
                        return Err(LocalHarnessError::HealthCheckFailed {
                            worker: worker.name,
                            url: probe_url,
                            message: format!("status {}", response.status),
                            log_tail: read_log_tail(&self.log_path, self.config.max_log_tail_bytes),
                        });
                    }
                    Err(err) if clock.now() >= deadline => {
                        return Err(LocalHarnessError::HealthCheckFailed {
                            worker: worker.name,
                            url: probe_url,
                            message: err.to_string(),
                            log_tail: read_log_tail(&self.log_path, self.config.max_log_tail_bytes),
                        });
                    }
                    _ => {
                        debug!(worker = %worker.name, url = %probe_url, "worker health check retrying");
                        let now = clock.now();
                        if now >= deadline {
                            return Err(LocalHarnessError::StartupTimeout {
                                timeout: self.config.startup_timeout,
                                log_tail: read_log_tail(
                                    &self.log_path,
                                    self.config.max_log_tail_bytes,
                                ),
                            });
                        }
                        let wait = self.config.poll_interval.min(deadline - now);
                        foundation_context::timer::sleep_for(wait, &self.config.ctx).await;
                    }
                }
            }
        }
        Ok(())
    }
}

impl Drop for WorkerCluster {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[derive(Deserialize)]
struct ReadyMessage {
    ready: bool,
    workers: BTreeMap<String, String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ClusterConfigJson {
    host: String,
    miniflare_path: String,
    miniflare_entry: String,
    persist_dir: String,
    workers: Vec<WorkerConfigJson>,
    listeners: Vec<ListenerConfigJson>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ListenerConfigJson {
    port: u16,
    mode: String,
    worker_name: Option<String>,
    workers: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WorkerConfigJson {
    name: String,
    compatibility_date: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    compatibility_flags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    modules: Option<ModulesField>,
    #[serde(skip_serializing_if = "Option::is_none")]
    script_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    modules_root: Option<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    d1_databases: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    durable_objects: BTreeMap<String, DurableObjectJson>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    service_bindings: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    bindings: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    routes: Vec<String>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum ModulesField {
    Flag(bool),
    List(Vec<WorkerModule>),
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DurableObjectJson {
    class_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    script_name: Option<String>,
    use_sqlite: bool,
}

fn build_cluster_json(
    config: &LocalHarnessConfig,
    workers: &[WorkerSpec],
    running: &[RunningWorker],
    miniflare_path: &Path,
    persist_dir: &Path,
) -> Result<ClusterConfigJson, LocalHarnessError> {
    let worker_configs = workers
        .iter()
        .map(build_worker_config_json)
        .collect::<Result<Vec<_>, LocalHarnessError>>()?;
    let listeners = build_listeners_json(running);

    let entry_path = if miniflare_path.join("package.json").is_file() {
        miniflare_path.join("package.json")
    } else {
        miniflare_path.to_path_buf()
    };

    Ok(ClusterConfigJson {
        host: config.host.clone(),
        miniflare_path: canonical_string(miniflare_path)?,
        miniflare_entry: canonical_string(&entry_path)?,
        persist_dir: canonical_string(persist_dir)?,
        workers: worker_configs,
        listeners,
    })
}

fn build_worker_config_json(spec: &WorkerSpec) -> Result<WorkerConfigJson, LocalHarnessError> {
    let mut bindings = spec.env_vars.clone();
    bindings.extend(spec.secrets.clone());

    let d1_databases = spec
        .d1_databases
        .iter()
        .map(|d1| (d1.binding.clone(), d1.database_id.clone()))
        .collect();
    let durable_objects = spec
        .durable_objects
        .iter()
        .map(|durable| {
            (
                durable.binding.clone(),
                DurableObjectJson {
                    class_name: durable.class_name.clone(),
                    script_name: durable.script_name.clone(),
                    use_sqlite: durable.use_sqlite,
                },
            )
        })
        .collect();
    let service_bindings = spec
        .service_bindings
        .iter()
        .map(|service| (service.binding.clone(), service.service.clone()))
        .collect();

    let source = resolve_worker_source(spec)?;

    Ok(WorkerConfigJson {
        name: spec.name.clone(),
        compatibility_date: spec.compatibility_date.clone(),
        compatibility_flags: spec.compatibility_flags.clone(),
        modules: source.modules,
        script_path: source.script_path,
        modules_root: source.modules_root,
        d1_databases,
        durable_objects,
        service_bindings,
        bindings,
        routes: spec.routes.clone(),
    })
}

struct WorkerSourceJson {
    modules: Option<ModulesField>,
    script_path: Option<String>,
    modules_root: Option<String>,
}

fn resolve_worker_source(spec: &WorkerSpec) -> Result<WorkerSourceJson, LocalHarnessError> {
    if let Some(path) = &spec.script_path {
        let canonical = canonical_path(path)?;
        let root = match &spec.modules_root {
            Some(dir) => Some(canonical_string(dir)?),
            None => canonical.parent().map(|p| p.to_string_lossy().into_owned()),
        };
        return Ok(WorkerSourceJson {
            modules: Some(ModulesField::Flag(true)),
            script_path: Some(canonical.to_string_lossy().into_owned()),
            modules_root: root,
        });
    }
    if let Some(build_dir) = &spec.build_dir {
        let (root, resolved_modules) = resolve_build_dir(build_dir)?;
        let modules = canonicalize_modules(&resolved_modules)?;
        return Ok(WorkerSourceJson {
            modules: Some(ModulesField::List(modules)),
            script_path: None,
            modules_root: Some(canonical_string(&root)?),
        });
    }
    let modules = canonicalize_modules(&spec.modules)?;
    let root = match &spec.modules_root {
        Some(path) => Some(canonical_string(path)?),
        None => spec
            .modules
            .first()
            .and_then(|module| module.path.parent())
            .map(canonical_string)
            .transpose()?,
    };
    Ok(WorkerSourceJson {
        modules: Some(ModulesField::List(modules)),
        script_path: None,
        modules_root: root,
    })
}

fn canonicalize_modules(modules: &[WorkerModule]) -> Result<Vec<WorkerModule>, LocalHarnessError> {
    modules
        .iter()
        .map(|module| {
            Ok(WorkerModule {
                module_type: module.module_type,
                path: canonical_path(&module.path)?,
            })
        })
        .collect()
}

fn build_listeners_json(running: &[RunningWorker]) -> Vec<ListenerConfigJson> {
    let mut listeners_by_port: BTreeMap<u16, Vec<String>> = BTreeMap::new();
    for worker in running {
        listeners_by_port
            .entry(worker.port)
            .or_default()
            .push(worker.name.clone());
    }
    listeners_by_port
        .into_iter()
        .map(|(port, names)| {
            if names.len() == 1 {
                let worker_name = names[0].clone();
                ListenerConfigJson {
                    port,
                    mode: "worker".to_string(),
                    worker_name: Some(worker_name),
                    workers: names,
                }
            } else {
                ListenerConfigJson {
                    port,
                    mode: "dispatch".to_string(),
                    worker_name: None,
                    workers: names,
                }
            }
        })
        .collect()
}

fn allocate_worker_ports(
    host: &str,
    workers: &[WorkerSpec],
) -> Result<Vec<RunningWorker>, LocalHarnessError> {
    let mut running = Vec::with_capacity(workers.len());
    for spec in workers {
        let port = match spec.port {
            Some(port) => port,
            None => allocate_free_port(host)?,
        };
        running.push(RunningWorker {
            name: spec.name.clone(),
            port,
            url: format!("http://{host}:{port}"),
            health_path: spec.health_path.clone(),
            routes: spec.routes.clone(),
        });
    }
    Ok(running)
}

fn allocate_free_port(host: &str) -> Result<u16, LocalHarnessError> {
    let listener =
        TcpListener::bind((host, 0)).map_err(|err| io_err("bind ephemeral localhost port", &err))?;
    let port = listener
        .local_addr()
        .map_err(|err| io_err("read allocated port", &err))?
        .port();
    Ok(port)
}

fn resolve_miniflare_path(config: &LocalHarnessConfig) -> Result<PathBuf, LocalHarnessError> {
    let mut searched = Vec::new();

    if let Ok(explicit) = std::env::var("MINIFLARE_PATH") {
        let path = PathBuf::from(explicit);
        if is_miniflare_package(&path) {
            return Ok(path);
        }
        searched.push(path);
    }

    for dir in &config.miniflare_search_dirs {
        for candidate in miniflare_candidates_in(dir) {
            if is_miniflare_package(&candidate) {
                return Ok(candidate);
            }
            searched.push(candidate);
        }
    }

    if let Ok(node_path) = std::env::var("NODE_PATH") {
        for entry in std::env::split_paths(&node_path) {
            for candidate in [entry.clone(), entry.join("miniflare")] {
                if is_miniflare_package(&candidate) {
                    return Ok(candidate);
                }
                searched.push(candidate);
            }
        }
    }

    let mut roots = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        roots.push(cwd);
    }
    roots.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")));

    let relative_candidates = [
        "backends/foundation_secrets/worker/node_modules/miniflare",
        "backends/foundation_auth/examples/cf-hybrid-auth-stack/node_modules/miniflare",
        "backends/foundation_auth/examples/cf-multitenant-auth-app/node_modules/miniflare",
        "../../foundation_secrets/worker/node_modules/miniflare",
        "../../foundation_auth/examples/cf-hybrid-auth-stack/node_modules/miniflare",
        "../../foundation_auth/examples/cf-multitenant-auth-app/node_modules/miniflare",
    ];
    for root in roots {
        for relative in relative_candidates {
            let candidate = root.join(relative);
            if is_miniflare_package(&candidate) {
                return Ok(candidate);
            }
            searched.push(candidate);
        }
    }

    Err(LocalHarnessError::MiniflareNotFound { searched })
}

fn miniflare_candidates_in(dir: &Path) -> [PathBuf; 3] {
    [
        dir.to_path_buf(),
        dir.join("miniflare"),
        dir.join("node_modules").join("miniflare"),
    ]
}

fn is_miniflare_package(path: &Path) -> bool {
    if path.is_file() {
        return true;
    }
    let package_json = path.join("package.json");
    if !package_json.is_file() {
        return false;
    }
    fs::read_to_string(package_json)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|value| value.get("name").and_then(serde_json::Value::as_str).map(str::to_owned))
        .is_some_and(|name| name == "miniflare")
}

fn spawn_stdout_reader(stdout: std::process::ChildStdout, mut log_file: File) -> Receiver<Option<String>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        let mut sent_ready = false;
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => {
                    if !sent_ready {
                        let _ = tx.send(None);
                    }
                    break;
                }
                Ok(_) => {
                    let trimmed = line.trim();
                    if !sent_ready && trimmed.starts_with('{') && trimmed.contains("\"ready\"") {
                        sent_ready = true;
                        let _ = tx.send(Some(trimmed.to_string()));
                    } else {
                        let _ = log_file.write_all(line.as_bytes());
                    }
                }
            }
        }
    });
    rx
}

fn stop_process_group(child: &mut Child, shutdown_timeout: Duration, poll_interval: Duration) {
    #[cfg(unix)]
    {
        let pid = child.id().cast_signed();
        let _ = unsafe { libc::kill(-pid, libc::SIGTERM) };
        let deadline = std::time::Instant::now() + shutdown_timeout;
        while std::time::Instant::now() < deadline {
            if matches!(child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(poll_interval);
        }
        let _ = unsafe { libc::kill(-pid, libc::SIGKILL) };
    }
    #[cfg(not(unix))]
    {
        let _ = shutdown_timeout;
        let _ = poll_interval;
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn read_log_tail(path: &Path, max_bytes: usize) -> String {
    let Ok(mut file) = File::open(path) else {
        return String::new();
    };
    let Ok(metadata) = file.metadata() else {
        return String::new();
    };
    let file_len = metadata.len();
    let start = file_len.saturating_sub(max_bytes as u64);
    if file.seek(SeekFrom::Start(start)).is_err() {
        return String::new();
    }
    let mut bytes = Vec::new();
    let mut bounded = std::io::Read::take(file, max_bytes as u64);
    if std::io::Read::read_to_end(&mut bounded, &mut bytes).is_err() {
        return String::new();
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

fn canonical_path(path: &Path) -> Result<PathBuf, LocalHarnessError> {
    fs::canonicalize(path).map_err(|err| {
        io_err(
            &format!("canonicalize path {}", path.display()),
            &err,
        )
    })
}

fn canonical_string(path: &Path) -> Result<String, LocalHarnessError> {
    Ok(canonical_path(path)?.to_string_lossy().into_owned())
}

fn io_err(op: &str, err: &std::io::Error) -> LocalHarnessError {
    LocalHarnessError::Io {
        op: op.to_string(),
        message: err.to_string(),
    }
}
