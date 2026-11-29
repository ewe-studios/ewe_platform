//! The Worker-local deployment option of the demo (spec 92 feature 06, issue
//! #1370).
//!
//! WHY: the Worker-only row is a `foundation_sandbox` deployment option, not a
//! bespoke list in the demo. The records live in this isolate, no Durable
//! Object (DO) and no container start, and a command or a file call answers the
//! typed [`SandboxError::NoContainer`].
//!
//! WHAT: the one [`SandboxManager`] of this isolate and its create, list, get
//! and command calls.
//!
//! HOW: the manager is a `SandboxManager::worker_local` over an in-memory
//! record store. A restart or a new isolate loses every record; the API says so
//! in its answer.

use std::cell::RefCell;
use std::sync::Arc;

use foundation_sandbox::shared::cloudflare::SandboxIndex;
use foundation_sandbox::shared::command::Command;
use foundation_sandbox::shared::control::{
    ManagerConfig, SandboxHandle, SandboxInfo, SandboxManager, SandboxProvider,
};
use foundation_sandbox::shared::ids::SandboxId;
use foundation_sandbox::shared::spec::{RootFs, SandboxSpec, SubstrateKind};
use worker::Env;

use crate::config::DemoConfig;

/// The label that names the deployment option of a record.
pub const DEPLOYMENT_LABEL: &str = "deployment";
/// The value of [`DEPLOYMENT_LABEL`] for this option.
pub const DEPLOYMENT_VALUE: &str = "worker-local";

thread_local! {
    /// The manager of this isolate. A Worker isolate reuses it across requests
    /// and loses it on a restart.
    static MANAGER: RefCell<Option<Arc<SandboxManager>>> = const { RefCell::new(None) };
}

/// The manager of this isolate.
fn manager(config: &DemoConfig) -> Arc<SandboxManager> {
    MANAGER.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.is_none() {
            let manager_config = ManagerConfig::default().with_max_sandboxes(config.max_sandboxes);
            *slot = Some(Arc::new(SandboxManager::worker_local(
                crate::ctx(),
                manager_config,
            )));
        }
        Arc::clone(slot.as_ref().expect("the manager is built"))
    })
}

/// The spec of one Worker-local sandbox.
fn spec() -> SandboxSpec {
    let mut spec = SandboxSpec::new(RootFs::ContainerImage("none".to_string()));
    spec.substrate = SubstrateKind::None;
    spec.labels
        .insert(DEPLOYMENT_LABEL.to_string(), DEPLOYMENT_VALUE.to_string());
    // Row 5 runs the Workers AI binding in the Worker.
    spec.labels.insert(
        crate::sandbox::MODEL_PATH_LABEL.to_string(),
        "workers-ai".to_string(),
    );
    spec
}

/// Creates one Worker-local sandbox.
///
/// # Errors
/// The error text of the create.
pub async fn create(env: &Env, config: &DemoConfig) -> Result<SandboxInfo, String> {
    let manager = manager(config);
    let handle = manager
        .create(spec())
        .await
        .map_err(|error| format!("the Worker-local create: {error}"))?;
    let info = handle.info();
    // The record itself is in this isolate. The shared index keeps the entry,
    // so a later request in another isolate still lists the row. There is no
    // Durable Object for this sandbox.
    let index = sandbox_worker::WorkerSandboxIndex::new(env.clone());
    index
        .put(info.clone())
        .await
        .map_err(|error| format!("the Worker-local index put: {error}"))?;
    Ok(info)
}

/// Every Worker-local sandbox of this isolate.
///
/// # Errors
/// The error text of the list.
pub async fn list(config: &DemoConfig) -> Result<Vec<SandboxInfo>, String> {
    manager(config)
        .list()
        .await
        .map_err(|error| format!("the Worker-local list: {error}"))
}

/// One Worker-local sandbox, by identifier.
///
/// # Errors
/// The error text of the get.
pub async fn get(config: &DemoConfig, id: &SandboxId) -> Result<SandboxInfo, String> {
    manager(config)
        .get(id.clone())
        .await
        .map(|handle| handle.info())
        .map_err(|error| format!("the Worker-local get: {error}"))
}

/// Stops one Worker-local sandbox and removes its record.
///
/// # Errors
/// The error text of the get or the stop.
pub async fn stop(env: &Env, config: &DemoConfig, id: &SandboxId) -> Result<(), String> {
    // The manager record exists only in the isolate that created it.
    if let Ok(handle) = manager(config).get(id.clone()).await {
        handle
            .stop()
            .await
            .map_err(|error| format!("the Worker-local stop: {error}"))?;
    }
    // The index entry is the durable part; remove it.
    let index = sandbox_worker::WorkerSandboxIndex::new(env.clone());
    index
        .remove(id)
        .await
        .map_err(|error| format!("the Worker-local index remove: {error}"))
}

/// The proof of one Worker-local sandbox, done inside one request.
///
/// A Worker may answer two requests in two isolates, and the second isolate
/// does not see the first record. One request creates the record, reads it back
/// and runs a command, so the result is the same on every run.
#[derive(Debug)]
pub struct RoundTrip {
    /// The record that the create wrote.
    pub created: SandboxInfo,
    /// The same record, read back by the identifier.
    pub read_back: SandboxInfo,
    /// The typed answer of one command. It is `Some("...")` on a substrate with
    /// no container.
    pub command_error: Option<String>,
}

/// Creates, reads back and runs one command in this isolate.
///
/// # Errors
/// The error text of the create or the read back.
pub async fn roundtrip(config: &DemoConfig) -> Result<RoundTrip, String> {
    let manager = manager(config);
    let handle = manager
        .create(spec())
        .await
        .map_err(|error| format!("the Worker-local create: {error}"))?;
    let created = handle.info();
    let id = handle.id().clone();
    let read_back = manager
        .get(id)
        .await
        .map(|held| held.info())
        .map_err(|error| format!("the Worker-local read back: {error}"))?;
    let command_error = handle
        .run(Command::new(["echo", "hi"]))
        .await
        .err()
        .map(|error| error.current_context().to_string());
    Ok(RoundTrip {
        created,
        read_back,
        command_error,
    })
}

/// Runs one command in a Worker-local sandbox. The substrate has no container,
/// so the call answers [`SandboxError::NoContainer`].
///
/// # Errors
/// The typed [`SandboxError::NoContainer`] as text, or the error of the get.
pub async fn run_command(
    config: &DemoConfig,
    id: &SandboxId,
    argv: Vec<String>,
) -> Result<(), String> {
    let handle: SandboxHandle = manager(config)
        .get(id.clone())
        .await
        .map_err(|error| format!("the Worker-local get: {error}"))?;
    match handle.run(Command::new(argv)).await {
        Ok(_) => Ok(()),
        Err(error) => Err(error.current_context().to_string()),
    }
}
