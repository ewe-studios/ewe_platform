//! `SandboxManager`: the registry, the driver choice and the public control
//! plane.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;

use crate::shared::container::ContainerControl;
use crate::shared::control::probe::{ClientSlaveCaller, ProbeCall, SlaveCaller};
use crate::shared::control::record::{created_unix_ms, RecordStore, SandboxRecord};
use crate::shared::control::send_box;
use crate::shared::control::stop::{kill_record, spawn_detached, start_watcher};
use crate::shared::control::wait_until;
use crate::shared::control::{ExitReport, SandboxInfo, SandboxProvider, SandboxState};
use crate::shared::driver::{HostReport, SandboxDriver, StoredRecord, Substrate, SubstrateHandle};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::handles::CreateStream;
use crate::shared::host::SlaveConnector;
use crate::shared::ids::{DriverId, SandboxId};
use crate::shared::images::ImageResolver;
use crate::shared::limits::SandboxLimits;
use crate::shared::rpc::messages::PrepareRequest;
use crate::shared::spec::{NetworkMode, RootFs, SandboxSpec};
use crate::shared::BoxFuture;

/// What the manager does with its sandboxes when it is dropped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DropPolicy {
    /// A task kills every record. This is the default: a host program that
    /// ends must not leave a substrate behind.
    #[default]
    KillAll,
    /// Nothing. The substrates keep running, and a later manager finds them
    /// with [`SandboxManager::restore`].
    Detach,
}

/// How the manager chooses the identifier of a new sandbox.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum SandboxIdPolicy {
    /// A random identifier from the context.
    #[default]
    Random,
    /// One fixed identifier. A second create while that sandbox exists fails
    /// with `TooManySessions`.
    Fixed(SandboxId),
}

/// The configuration of one manager.
#[derive(Clone, Debug)]
pub struct ManagerConfig {
    /// The limits of a spec that keeps the default limits.
    pub limits: SandboxLimits,
    /// The most sandboxes in `Creating` or `Ready`. Default 64.
    pub max_sandboxes: usize,
    /// How a new sandbox gets its identifier.
    pub id_policy: SandboxIdPolicy,
    /// The only driver that can start a sandbox, when configured.
    pub only_driver: Option<DriverId>,
    /// What the manager does when it is dropped.
    pub on_drop: DropPolicy,
    /// The most stopped reports that the manager keeps for a later idempotent
    /// stop. Default 1024.
    pub max_stopped_reports: usize,
    /// The grace that `terminate` gives a substrate after a stop ran out of
    /// `shutdown_grace`. Default 1 s.
    pub terminate_grace: Duration,
}

impl Default for ManagerConfig {
    fn default() -> Self {
        Self {
            limits: SandboxLimits::default(),
            max_sandboxes: 64,
            id_policy: SandboxIdPolicy::Random,
            only_driver: None,
            on_drop: DropPolicy::KillAll,
            max_stopped_reports: 1024,
            terminate_grace: Duration::from_secs(1),
        }
    }
}

impl ManagerConfig {
    /// Permit only this driver when creating sandboxes.
    #[must_use]
    pub fn with_only_driver(mut self, driver: DriverId) -> Self {
        self.only_driver = Some(driver);
        self
    }

    /// A configuration with every default.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces [`Self::limits`].
    #[must_use]
    pub fn with_limits(mut self, value: SandboxLimits) -> Self {
        self.limits = value;
        self
    }

    /// Replaces [`Self::max_sandboxes`].
    #[must_use]
    pub fn with_max_sandboxes(mut self, value: usize) -> Self {
        self.max_sandboxes = value;
        self
    }

    /// Replaces [`Self::id_policy`].
    #[must_use]
    pub fn with_id_policy(mut self, value: SandboxIdPolicy) -> Self {
        self.id_policy = value;
        self
    }

    /// Replaces [`Self::on_drop`].
    #[must_use]
    pub fn with_on_drop(mut self, value: DropPolicy) -> Self {
        self.on_drop = value;
        self
    }

    /// Replaces [`Self::max_stopped_reports`].
    #[must_use]
    pub fn with_max_stopped_reports(mut self, value: usize) -> Self {
        self.max_stopped_reports = value;
        self
    }

    /// Replaces [`Self::terminate_grace`].
    #[must_use]
    pub fn with_terminate_grace(mut self, value: Duration) -> Self {
        self.terminate_grace = value;
        self
    }
}

#[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
struct NameReservation<'a> {
    names: &'a Mutex<std::collections::BTreeSet<crate::shared::ids::SlaveName>>,
    name: crate::shared::ids::SlaveName,
}

#[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
impl Drop for NameReservation<'_> {
    fn drop(&mut self) {
        self.names
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&self.name);
    }
}

/// The shared state of one manager.
pub struct Inner {
    /// The context: clock, entropy and the injected side effects.
    pub ctx: Ctx,
    /// The drivers, in preference order.
    pub drivers: Vec<Arc<dyn SandboxDriver>>,
    /// Turns a slave endpoint into a transport.
    pub connector: Arc<dyn SlaveConnector>,
    /// Where the records live outside memory.
    pub store: Arc<dyn RecordStore>,
    /// The configuration.
    pub config: ManagerConfig,
    /// The resolver of a named image. `None` refuses `RootFs::Image`.
    image_resolver: Mutex<Option<Arc<dyn ImageResolver>>>,
    /// Defers record writes to the host. `None` when the create task writes the
    /// store itself.
    record_writer: Mutex<Option<Arc<dyn crate::shared::control::RecordWriter>>>,
    /// Runs the slave `Info` and `Prepare` calls on the host. `None` when the
    /// create task calls the slave itself.
    slave_probe: Mutex<Option<Arc<dyn crate::shared::control::SlaveProbe>>>,
    /// Runs a slave call that the host must perform directly, such as the
    /// `Info` of a restore. `None` uses the typed client on this async task.
    slave_caller: Mutex<Option<Arc<dyn SlaveCaller>>>,
    /// Wraps the typed calls of a ready record for a host that must make them
    /// directly. `None` keeps the typed client.
    calls_factory: Mutex<Option<Arc<dyn crate::shared::control::CallsFactory>>>,
    /// Runs a host input/output future on the host coroutine. `None` when the
    /// caller awaits it itself, as a native host does.
    host_spawn: Mutex<Option<Arc<dyn crate::shared::control::HostSpawn>>>,
    entries: Mutex<HashMap<SandboxId, Arc<SandboxRecord>>>,
    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    pub(crate) name_changes: futures::lock::Mutex<()>,
    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    reserved_names: Mutex<std::collections::BTreeSet<crate::shared::ids::SlaveName>>,
    stopped: Mutex<Vec<(SandboxId, ExitReport)>>,
    restored: AtomicBool,
    restore_deferred: AtomicBool,
}

impl Inner {
    pub(crate) fn check_requested_driver(&self, requested: Option<DriverId>) -> SandboxResult<()> {
        if let (Some(allowed), Some(requested)) = (self.config.only_driver, requested) {
            if allowed != requested {
                return Err(SandboxError::InvalidSpec {
                    field: "driver".into(),
                    reason: format!("the service is restricted to {allowed}, but the request selects {requested}"),
                }.into());
            }
        }
        Ok(())
    }

    /// Sets the writer that defers record writes to the host.
    pub fn set_record_writer(&self, writer: Arc<dyn crate::shared::control::RecordWriter>) {
        *self
            .record_writer
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(writer);
    }

    /// The writer that defers record writes to the host.
    #[must_use]
    pub fn record_writer(&self) -> Option<Arc<dyn crate::shared::control::RecordWriter>> {
        self.record_writer
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Sets the probe that runs the slave calls on the host.
    pub fn set_slave_probe(&self, probe: Arc<dyn crate::shared::control::SlaveProbe>) {
        *self
            .slave_probe
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(probe);
    }

    /// The probe that runs the slave calls on the host.
    #[must_use]
    pub fn slave_probe(&self) -> Option<Arc<dyn crate::shared::control::SlaveProbe>> {
        self.slave_probe
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Sets the spawner that runs a host input/output future on the host
    /// coroutine.
    pub fn set_host_spawn(&self, spawn: Arc<dyn crate::shared::control::HostSpawn>) {
        *self
            .host_spawn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(spawn);
    }

    /// The spawner that runs a host input/output future on the host coroutine.
    ///
    /// `None` on a host with no foreign promise, as every native host is.
    #[must_use]
    pub fn host_spawn(&self) -> Option<Arc<dyn crate::shared::control::HostSpawn>> {
        self.host_spawn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Sets the caller that runs a slave call on the host.
    pub fn set_slave_caller(&self, caller: Arc<dyn SlaveCaller>) {
        *self
            .slave_caller
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(caller);
    }

    /// The caller that runs a slave call on the host.
    ///
    /// The default awaits the typed client on the calling async task. A host
    /// whose promises settle only on its own coroutine injects the direct
    /// caller.
    #[must_use]
    pub fn slave_caller(&self) -> Arc<dyn SlaveCaller> {
        self.slave_caller
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
            .unwrap_or_else(|| Arc::new(ClientSlaveCaller))
    }

    /// Sets the factory that wraps the typed calls of a ready record.
    pub fn set_calls_factory(&self, factory: Arc<dyn crate::shared::control::CallsFactory>) {
        *self
            .calls_factory
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(factory);
    }

    /// The factory that wraps the typed calls of a ready record.
    #[must_use]
    pub fn calls_factory(&self) -> Option<Arc<dyn crate::shared::control::CallsFactory>> {
        self.calls_factory
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Adds one record to the registry.
    pub fn insert(&self, record: Arc<SandboxRecord>) {
        self.entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(record.id.clone(), record);
    }

    /// Insert a fresh record without replacing another record with its name.
    pub(crate) fn insert_new(&self, record: Arc<SandboxRecord>) -> SandboxResult<()> {
        let host_slave = record.driver == crate::shared::ids::DriverId::Host;
        if host_slave {
            record.spec.host_slave_name()?;
        }
        let Some(name) = record.spec.sandbox_name()? else {
            self.insert(record);
            return Ok(());
        };
        let mut entries = self
            .entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
        if self
            .reserved_names
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains(&name)
        {
            return Err(SandboxError::NameConflict {
                name: name.to_string(),
            }
            .into());
        }
        if entries.contains_key(&record.id)
            || entries
                .values()
                .any(|existing| existing.public_name().ok().flatten().as_ref() == Some(&name))
        {
            let error = if host_slave {
                SandboxError::InvalidSpec {
                    field: "name".to_string(),
                    reason: format!("a host slave already uses {name}"),
                }
            } else {
                SandboxError::NameConflict { name: name.into() }
            };
            return Err(error.into());
        }
        if entries.len() >= self.config.max_sandboxes {
            return Err(SandboxError::TooManySessions.into());
        }
        entries.insert(record.id.clone(), record);
        Ok(())
    }

    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    fn workload_candidate(
        &self,
        name: &crate::shared::ids::SlaveName,
        expected: Option<&SandboxId>,
        candidate: &SandboxId,
    ) -> SandboxResult<(
        NameReservation<'_>,
        Option<Arc<SandboxRecord>>,
        Arc<SandboxRecord>,
    )> {
        let records = self
            .entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let current = records
            .values()
            .find(|record| record.public_name().ok().flatten().as_ref() == Some(name));
        let conflict = || SandboxError::NameConflict {
            name: name.to_string(),
        };
        if current.map(|record| &record.id) != expected {
            return Err(conflict().into());
        }
        let ready = records.get(candidate).ok_or_else(conflict)?;
        if ready.public_name()?.is_some() || ready.info().state != SandboxState::Ready {
            return Err(conflict().into());
        }
        let mut names = self
            .reserved_names
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !names.insert(name.clone()) {
            return Err(conflict().into());
        }
        let reservation = NameReservation {
            names: &self.reserved_names,
            name: name.clone(),
        };
        Ok((reservation, current.cloned(), Arc::clone(ready)))
    }

    /// The record of one sandbox.
    pub fn record(&self, id: &SandboxId) -> Option<Arc<SandboxRecord>> {
        self.entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(id)
            .cloned()
    }

    /// Removes the record of one sandbox.
    pub fn remove(&self, id: &SandboxId) -> Option<Arc<SandboxRecord>> {
        self.entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(id)
    }

    /// Every live record.
    pub fn records(&self) -> Vec<Arc<SandboxRecord>> {
        self.entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .values()
            .cloned()
            .collect()
    }

    /// The number of records in `Creating` or `Ready`.
    pub fn live_count(&self) -> usize {
        self.records()
            .iter()
            .filter(|record| {
                matches!(
                    record
                        .state
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .state,
                    SandboxState::Creating | SandboxState::Ready
                )
            })
            .count()
    }

    /// Keeps the report of a stopped sandbox for a later idempotent stop.
    pub fn remember_exit(&self, id: SandboxId, report: ExitReport) {
        let mut stopped = self
            .stopped
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        stopped.retain(|(stopped_id, _)| stopped_id != &id);
        stopped.push((id, report));
        let max = self.config.max_stopped_reports;
        while stopped.len() > max {
            stopped.remove(0);
        }
    }

    /// The kept report of a stopped sandbox.
    pub fn exit_report(&self, id: &SandboxId) -> Option<ExitReport> {
        self.stopped
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .find(|(stopped_id, _)| stopped_id == id)
            .map(|(_, report)| *report)
    }

    /// Writes the record to the store. A failure is logged and does not
    /// change the result of the caller.
    pub async fn persist(&self, record: &SandboxRecord) {
        if let Err(error) = self.store.put(record.stored()).await {
            tracing::warn!(error = %error, id = %record.id, "the record store did not keep the record");
        }
    }

    /// Sets the resolver of a named image.
    pub fn set_image_resolver(&self, resolver: Arc<dyn ImageResolver>) {
        *self
            .image_resolver
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(resolver);
    }

    /// The resolver of a named image, when the manager has one.
    pub fn image_resolver(&self) -> Option<Arc<dyn ImageResolver>> {
        self.image_resolver
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// The driver with this identifier.
    pub fn driver(&self, id: DriverId) -> Option<Arc<dyn SandboxDriver>> {
        self.drivers
            .iter()
            .find(|driver| driver.id() == id)
            .cloned()
    }
}

/// The control plane, local to this process.
pub struct SandboxManager {
    inner: Arc<Inner>,
}

impl SandboxManager {
    /// A manager over the drivers and the store.
    ///
    /// `drivers` is in preference order. `connector` turns an endpoint into a
    /// transport.
    #[must_use]
    pub fn new(
        ctx: Ctx,
        drivers: Vec<Arc<dyn SandboxDriver>>,
        connector: Arc<dyn SlaveConnector>,
        store: Arc<dyn RecordStore>,
        config: ManagerConfig,
    ) -> Self {
        // The default writer writes to this manager's own store when the host
        // flushes it. A host with a foreign store replaces it.
        let record_writer: Arc<dyn crate::shared::control::RecordWriter> = Arc::new(
            crate::shared::control::StoreRecordWriter::new(Arc::clone(&store)),
        );
        Self {
            inner: Arc::new(Inner {
                ctx,
                drivers,
                connector,
                store,
                config,
                image_resolver: Mutex::new(None),
                record_writer: Mutex::new(Some(record_writer)),
                slave_probe: Mutex::new(None),
                slave_caller: Mutex::new(None),
                calls_factory: Mutex::new(None),
                host_spawn: Mutex::new(None),
                entries: Mutex::new(HashMap::new()),
                #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
                name_changes: futures::lock::Mutex::new(()),
                #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
                reserved_names: Mutex::new(std::collections::BTreeSet::new()),
                stopped: Mutex::new(Vec::new()),
                restored: AtomicBool::new(false),
                restore_deferred: AtomicBool::new(false),
            }),
        }
    }

    /// The shared state, for the create task and the handles.
    #[must_use]
    pub fn inner(&self) -> Arc<Inner> {
        Arc::clone(&self.inner)
    }

    /// Sets the resolver that turns a named image into a root file and a
    /// manifest (feature 12).
    ///
    /// A manager with no resolver refuses `RootFs::Image` with
    /// `InvalidSpec { field: "rootfs" }`.
    #[must_use]
    pub fn with_image_resolver(self, resolver: Arc<dyn ImageResolver>) -> Self {
        self.inner.set_image_resolver(resolver);
        self
    }

    /// The lifecycle policy that this manager applies when the host ends.
    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    #[must_use]
    pub fn workload_recovery_policy(&self) -> DropPolicy {
        self.inner.config.on_drop
    }

    /// Loads the stored records and finds their substrates again.
    ///
    /// Call it one time, before the first request, in a control plane that can
    /// restart while its sandboxes live. A later call retries deferred guests.
    ///
    /// # Errors
    /// The error of the record store.
    pub async fn restore(&self) -> SandboxResult<()> {
        if self.inner.restored.swap(true, Ordering::SeqCst) {
            return Ok(());
        }
        self.inner.restore_deferred.store(false, Ordering::SeqCst);
        let stored = match self.inner.store.list().await {
            Ok(records) => records,
            Err(error) => {
                self.inner.restored.store(false, Ordering::SeqCst);
                return Err(error);
            }
        };
        for record in stored {
            if self.inner.record(&record.id).is_none() {
                self.restore_one(record).await;
            }
        }
        if self.inner.restore_deferred.load(Ordering::SeqCst) {
            self.inner.restored.store(false, Ordering::SeqCst);
        }
        Ok(())
    }

    async fn retry_deferred(&self, id: &SandboxId) -> SandboxResult<()> {
        if self.inner.restore_deferred.load(Ordering::SeqCst) && self.inner.record(id).is_none() {
            self.restore().await?;
        }
        Ok(())
    }

    async fn restore_one(&self, stored: StoredRecord) {
        if stored.state == SandboxState::Stopped {
            self.remove_stored(&stored.id).await;
            return;
        }
        let Some(driver) = self.inner.driver(stored.driver) else {
            // A sandbox with no substrate has no driver and no slave. Its record
            // is the truth: a `Ready` record is rebuilt without a launch or an
            // attach.
            if stored.driver == crate::shared::ids::DriverId::None {
                let now = created_unix_ms(&self.inner.ctx);
                let expired = stored
                    .expires_at_unix_ms
                    .is_some_and(|expires| now >= expires);
                if stored.state == SandboxState::Ready && !expired {
                    let mut rebuilt = SandboxRecord::new(
                        stored.id.clone(),
                        stored.driver,
                        stored.spec.clone(),
                        stored.created_unix_ms,
                        stored.expires_at_unix_ms,
                    );
                    rebuilt.manifest.clone_from(&stored.manifest);
                    {
                        let mut state = rebuilt
                            .state
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        state.state = SandboxState::Ready;
                    }
                    self.inner.insert(Arc::new(rebuilt));
                } else {
                    self.remove_stored(&stored.id).await;
                }
                return;
            }
            self.remove_stored(&stored.id).await;
            return;
        };
        // The lifetime deadline is fixed at create. A restore that finds it in
        // the past destroys the sandbox, as a `Creating` record is today.
        let now = created_unix_ms(&self.inner.ctx);
        let expired = stored
            .expires_at_unix_ms
            .is_some_and(|expires| now >= expires);
        let substrate = match driver.attach(self.inner.ctx.clone(), &stored).await {
            Ok(Some(substrate)) => substrate,
            Err(error) if Self::has_published_firecracker(&stored) => {
                self.defer_publication(&stored, &error);
                return;
            }
            Ok(None) | Err(_) => {
                self.remove_stored(&stored.id).await;
                return;
            }
        };
        if expired || stored.state != SandboxState::Ready {
            if !Self::has_published_firecracker(&stored) {
                let _ = substrate.handle.kill().await;
            }
            self.discard_attached(&stored, substrate.handle.as_ref())
                .await;
            return;
        }
        self.restore_ready(stored, substrate).await;
    }

    fn has_published_firecracker(stored: &StoredRecord) -> bool {
        stored.driver == crate::shared::ids::DriverId::Firecracker
            && stored.spec.network == NetworkMode::Host
            && !stored.spec.published_tcp.is_empty()
    }

    fn defer_publication(&self, stored: &StoredRecord, reason: &dyn std::fmt::Display) {
        self.inner.restore_deferred.store(true, Ordering::SeqCst);
        tracing::warn!(%reason, id = %stored.id, "defer published Firecracker recovery");
    }

    async fn discard_attached(&self, stored: &StoredRecord, handle: &dyn SubstrateHandle) {
        if Self::has_published_firecracker(stored) {
            let deadline = self.inner.ctx.clock().now() + stored.spec.limits.shutdown_grace;
            match futures::future::select(
                handle.cleanup(),
                Box::pin(wait_until(deadline, &self.inner.ctx)),
            )
            .await
            {
                futures::future::Either::Left((Ok(()), _)) => {}
                futures::future::Either::Left((Err(error), _)) => {
                    self.defer_publication(stored, &error);
                    return;
                }
                futures::future::Either::Right(_) => {
                    self.defer_publication(
                        stored,
                        &"cleanup did not confirm guest exit and port release",
                    );
                    return;
                }
            }
        } else {
            let _ = handle.cleanup().await;
        }
        self.remove_stored(&stored.id).await;
    }

    async fn defer_or_discard_ready(&self, stored: &StoredRecord, handle: &dyn SubstrateHandle) {
        if Self::has_published_firecracker(stored) {
            self.defer_publication(stored, &"the guest control service is unavailable");
        } else {
            self.discard_attached(stored, handle).await;
        }
    }

    #[allow(
        clippy::too_many_lines,
        reason = "the restore of one record is one ordered transaction; splitting it hides the order"
    )]
    async fn restore_ready(&self, stored: StoredRecord, substrate: Substrate) {
        let endpoint = substrate.endpoint.clone();
        let root = substrate.root.clone();
        let mounts = substrate.mounts.clone();
        let handle: Arc<dyn SubstrateHandle> = Arc::from(substrate.handle);
        let limits = stored.spec.limits.clone();
        let persistent = Self::has_published_firecracker(&stored);
        let Ok(transport) = self
            .inner
            .connector
            .connect(&self.inner.ctx, &endpoint, &limits)
        else {
            self.defer_or_discard_ready(&stored, handle.as_ref()).await;
            return;
        };
        let Ok(client) = crate::shared::control::SlaveClient::new(
            self.inner.ctx.clone(),
            transport,
            limits.clone(),
        ) else {
            self.defer_or_discard_ready(&stored, handle.as_ref()).await;
            return;
        };
        let client = Arc::new(client);
        let calls: Arc<dyn crate::shared::handles::ExecFileCalls> =
            match self.inner.calls_factory() {
                Some(factory) => factory
                    .calls(Arc::clone(&client) as Arc<dyn crate::shared::handles::ExecFileCalls>),
                None => Arc::clone(&client) as Arc<dyn crate::shared::handles::ExecFileCalls>,
            };
        // The restore `Info` is the same call that the create makes before it
        // reports ready. A Cloudflare container fetch is a JavaScript promise;
        // the typed client drives it through valtron, and the promise wake does
        // not reach the valtron queue (#1301). A host with that rule injects a
        // direct caller. The default caller awaits the typed client.
        //
        // A container that slept is started again by `attach`, so the first
        // call can fail until the slave listens. Retry a retryable error until
        // the boot deadline, as the create does.
        let deadline = self.inner.ctx.clock().now() + self.inner.config.limits.boot_timeout;
        let info = loop {
            let call = ProbeCall {
                client: Arc::clone(&client),
                endpoint: endpoint.clone(),
                timeout: self.inner.config.limits.rpc_timeout,
            };
            match self.inner.slave_caller().info(call).await {
                Ok(info) => break Ok(info),
                Err(error)
                    if !persistent
                        && Self::retryable_restore_info(&error)
                        && self.inner.ctx.clock().now() < deadline =>
                {
                    let next = self.inner.ctx.clock().now() + Duration::from_millis(100);
                    if wait_until(next, &self.inner.ctx).await.is_err() {
                        break Err(error);
                    }
                }
                Err(error) => break Err(error),
            }
        };
        if let Ok(mut info) = info {
            if persistent && !info.prepared {
                self.defer_publication(
                    &stored,
                    &"the published guest has no prepared control state",
                );
                return;
            }
            if !info.prepared {
                // A container that slept and started again lost the
                // Prepare of its create. Prepare it again before the record
                // is ready; without this, the restore deletes a live
                // sandbox (#1321).
                let request = PrepareRequest {
                    root,
                    workdir: stored.spec.effective_workdir().to_string(),
                    env: stored.spec.env.clone(),
                    mounts,
                    dns: crate::shared::control::create::guest_dns(&stored.spec, handle.as_ref()),
                    limits: crate::shared::control::create::slave_limits(&stored.spec.limits),
                };
                let call = ProbeCall {
                    client: Arc::clone(&client),
                    endpoint: endpoint.clone(),
                    timeout: self.inner.config.limits.rpc_timeout,
                };
                if self
                    .inner
                    .slave_caller()
                    .prepare(call, request)
                    .await
                    .is_err()
                {
                    self.defer_or_discard_ready(&stored, handle.as_ref()).await;
                    return;
                }
                info.prepared = true;
            }
            let mut rebuilt = SandboxRecord::new(
                stored.id.clone(),
                stored.driver,
                stored.spec.clone(),
                stored.created_unix_ms,
                stored.expires_at_unix_ms,
            );
            rebuilt.manifest.clone_from(&stored.manifest);
            let record = Arc::new(rebuilt);
            {
                let mut state = record
                    .state
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                state.state = SandboxState::Ready;
                state.endpoint = Some(endpoint);
                state.substrate = Some(handle);
                state.client = Some(client);
                state.host_calls = Some(calls);
                state.slave = Some(info);
            }
            self.inner.insert(Arc::clone(&record));
            start_watcher(Arc::clone(&self.inner), record);
        } else {
            self.defer_or_discard_ready(&stored, handle.as_ref()).await;
        }
    }

    /// Whether a restore `Info` error is retryable while the slave boots.
    fn retryable_restore_info(error: &ErrorTrace<SandboxError>) -> bool {
        matches!(
            error.current_context(),
            SandboxError::Rpc { code, .. } if code == "unavailable" || code == "deadline_exceeded"
        ) || matches!(error.current_context(), SandboxError::Io { .. })
    }

    async fn remove_stored(&self, id: &SandboxId) {
        self.inner.remove(id);
        let _ = self.inner.store.remove(id).await;
    }

    /// Sets the writer that defers record writes to the host.
    ///
    /// A host with a store whose writes settle only on its own async task
    /// injects one. The create task then defers its record writes and the host
    /// flushes them.
    pub fn set_record_writer(&self, writer: Arc<dyn crate::shared::control::RecordWriter>) {
        self.inner.set_record_writer(writer);
    }

    /// Sets the probe that runs the slave `Info` and `Prepare` calls on the
    /// host.
    ///
    /// A host whose slave calls settle only on its own async task injects one.
    /// The host path of the create then asks the host for each call, and the
    /// create task awaits no host promise.
    pub fn set_slave_probe(&self, probe: Arc<dyn crate::shared::control::SlaveProbe>) {
        self.inner.set_slave_probe(probe);
    }

    /// Sets the spawner that runs a host input/output future on the host
    /// coroutine.
    ///
    /// A native host installs none and awaits the future itself.
    pub fn set_host_spawn(&self, spawn: Arc<dyn crate::shared::control::HostSpawn>) {
        self.inner.set_host_spawn(spawn);
    }

    /// Sets the caller that runs a slave call on the host, for a restore that
    /// the host must make itself.
    pub fn set_slave_caller(&self, caller: Arc<dyn SlaveCaller>) {
        self.inner.set_slave_caller(caller);
    }

    /// Sets the factory that wraps the typed calls of a ready record.
    pub fn set_calls_factory(&self, factory: Arc<dyn crate::shared::control::CallsFactory>) {
        self.inner.set_calls_factory(factory);
    }

    /// Removes one record from the registry and the store.
    ///
    /// It runs on the caller's async task, so a host flushes it where its
    /// store writes settle. It also queues one removal, so a later flush does
    /// not write the operation of a failed flush and its record again.
    #[cfg(feature = "cloudflare")]
    pub(crate) async fn discard(&self, id: &SandboxId) {
        self.remove_stored(id).await;
        if let Some(writer) = self.inner.record_writer() {
            writer.defer_remove(id.clone());
        }
    }

    /// The container control of the first driver in `drivers` that has one.
    #[must_use]
    pub fn containers(&self) -> Option<Arc<dyn ContainerControl>> {
        self.inner
            .drivers
            .iter()
            .find_map(|driver| driver.containers())
    }

    async fn do_create(
        &self,
        spec: SandboxSpec,
    ) -> SandboxResult<crate::shared::control::SandboxHandle> {
        crate::shared::control::create::create_ready(Arc::clone(&self.inner), spec).await
    }
}

/// Check the name again before using a registered endpoint.
async fn prepare_external_slave(
    record: &SandboxRecord,
    client: &crate::shared::control::SlaveClient,
) -> SandboxResult<crate::shared::rpc::messages::SlaveInfo> {
    use crate::shared::spec::{RootMode, RootSetup, RootSource};
    let timeout = record.spec.limits.rpc_timeout;
    let mut info = client.info(timeout).await?;
    if info.name.as_ref() != Some(&record.spec.host_slave_name()?) {
        return Err(SandboxError::Unauthorized.into());
    }
    if !info.prepared {
        client
            .prepare(
                PrepareRequest {
                    root: RootSetup {
                        source: RootSource::Plain,
                        mode: RootMode::Overlay,
                    },
                    workdir: "/".to_string(),
                    env: Vec::new(),
                    mounts: Vec::new(),
                    dns: Vec::new(),
                    limits: crate::shared::control::create::slave_limits(&record.spec.limits),
                },
                timeout,
            )
            .await?;
        info.prepared = true;
    }
    Ok(info)
}

#[cfg(not(target_family = "wasm"))]
impl SandboxManager {
    pub(crate) async fn register_host_slave(
        &self,
        name: crate::shared::ids::SlaveName,
        client: Arc<crate::shared::control::SlaveClient>,
    ) -> SandboxResult<crate::shared::control::SandboxHandle> {
        let mut spec = SandboxSpec::named_host(name);
        spec.limits = client.limits().clone();
        let id = SandboxId::generate(&self.inner.ctx);
        let mut record = SandboxRecord::new(
            id.clone(),
            crate::shared::ids::DriverId::Host,
            spec,
            created_unix_ms(&self.inner.ctx),
            None,
        );
        record.external_slave = true;
        let info = prepare_external_slave(&record, &client).await?;
        {
            let mut state = record
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            state.state = SandboxState::Ready;
            state.client = Some(client);
            state.slave = Some(info);
        }
        let record = Arc::new(record);
        self.inner.insert_new(Arc::clone(&record))?;
        Ok(handle_record(&self.inner, record))
    }
}

impl Drop for SandboxManager {
    fn drop(&mut self) {
        if self.inner.config.on_drop != DropPolicy::KillAll {
            return;
        }
        for record in self.inner.records() {
            let inner = Arc::clone(&self.inner);
            let kill = async move {
                let _ = kill_record(inner, record).await;
            };
            // The kill and its record removal are host input/output. On a host
            // they run on its coroutine; a native host runs them on the pool.
            match self.inner.host_spawn() {
                Some(spawn) => spawn.spawn(Box::pin(kill)),
                None => spawn_detached(kill),
            }
        }
    }
}

fn handle_record(
    inner: &Arc<Inner>,
    record: Arc<SandboxRecord>,
) -> crate::shared::control::SandboxHandle {
    let id = record.id.clone();
    let ops = crate::shared::control::LocalSandboxOps::new(
        Arc::clone(inner),
        record,
        inner.ctx.clone(),
        inner.config.limits.clone(),
    );
    crate::shared::control::SandboxHandle::new(id, Arc::new(ops))
}

impl SandboxProvider for SandboxManager {
    fn probe(&self) -> BoxFuture<'_, SandboxResult<Vec<HostReport>>> {
        let inner = Arc::clone(&self.inner);
        send_box(async move {
            let mut reports = Vec::with_capacity(inner.drivers.len());
            for driver in &inner.drivers {
                if inner
                    .config
                    .only_driver
                    .is_none_or(|allowed| driver.id() == allowed)
                {
                    reports.push(driver.probe(inner.ctx.clone()).await);
                }
            }
            Ok(reports)
        })
    }

    fn create(
        &self,
        spec: SandboxSpec,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::control::SandboxHandle>> {
        let manager = self;
        send_box(async move { manager.do_create(spec).await })
    }

    fn create_with_progress(&self, spec: SandboxSpec) -> CreateStream {
        crate::shared::control::create::create_stream(Arc::clone(&self.inner), spec)
    }

    fn create_on_host(
        &self,
        spec: SandboxSpec,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::control::create::HostCreate>> {
        let inner = Arc::clone(&self.inner);
        send_box(
            async move { crate::shared::control::create::create_on_host(inner, spec, None).await },
        )
    }

    fn create_on_host_with_progress(
        &self,
        spec: SandboxSpec,
        mut progress: futures::channel::mpsc::Sender<crate::shared::driver::CreateProgress>,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::control::create::HostCreate>> {
        let inner = Arc::clone(&self.inner);
        send_box(async move {
            crate::shared::control::create::create_on_host(inner, spec, Some(&mut progress)).await
        })
    }

    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    fn uses_verified_guest_storage(&self, id: &SandboxId, root: &std::path::Path) -> bool {
        use crate::shared::spec::{KernelSource, RootFs};

        let Some(record) = self.inner.record(id) else {
            return false;
        };
        let (RootFs::Ext4Image(disk), Some(KernelSource::Path(kernel))) =
            (&record.spec.rootfs, &record.spec.kernel)
        else {
            return false;
        };
        let Some(directory) = disk.parent() else {
            return false;
        };
        directory.parent() == Some(root)
            && directory
                .file_name()
                .and_then(std::ffi::OsStr::to_str)
                .and_then(|name| name.strip_prefix("upload-"))
                .is_some_and(|suffix| suffix.parse::<SandboxId>().is_ok())
            && disk == &directory.join("guest.ext4")
            && kernel == &directory.join("vmlinux")
    }

    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    fn commit_workload_name(
        &self,
        name: crate::shared::ids::SlaveName,
        expected: Option<SandboxId>,
        candidate: SandboxId,
        durable: BoxFuture<'static, SandboxResult<()>>,
    ) -> BoxFuture<'static, SandboxResult<()>> {
        let inner = Arc::clone(&self.inner);
        send_box(async move {
            use crate::shared::control::record::WorkloadName;

            let _exclusive = inner.name_changes.lock().await;
            let (_reservation, current, ready) =
                inner.workload_candidate(&name, expected.as_ref(), &candidate)?;
            durable.await?;

            // Keep the name change atomic with respect to list and new named creates.
            let _entries = inner
                .entries
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(old) = current {
                old.set_workload_name(WorkloadName::Unnamed);
            }
            ready.set_workload_name(WorkloadName::Selected(name));
            Ok(())
        })
    }

    fn get(
        &self,
        id: SandboxId,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::control::SandboxHandle>> {
        let inner = Arc::clone(&self.inner);
        send_box(async move {
            self.retry_deferred(&id).await?;
            let record = inner.record(&id).ok_or_else(|| SandboxError::NotFound {
                what: "sandbox".to_string(),
            })?;
            if record.persistent_publication() && record.info().state == SandboxState::Creating {
                return Err(SandboxError::SandboxStopped.into());
            }
            if record.external_slave {
                let client = record
                    .state
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .client
                    .clone()
                    .ok_or(SandboxError::SlaveHandshake)?;
                prepare_external_slave(&record, &client).await?;
            }
            Ok(handle_record(&inner, record))
        })
    }

    fn list(&self) -> BoxFuture<'_, SandboxResult<Vec<SandboxInfo>>> {
        let inner = Arc::clone(&self.inner);
        send_box(async move {
            let records = inner
                .entries
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            Ok(records.values().map(|record| record.info()).collect())
        })
    }

    fn stop(&self, id: SandboxId) -> BoxFuture<'_, SandboxResult<ExitReport>> {
        let inner = Arc::clone(&self.inner);
        send_box(async move {
            self.retry_deferred(&id).await?;
            if let Some(record) = inner.record(&id) {
                return super::stop::explicit_stop(inner, record, false).await;
            }
            inner.exit_report(&id).ok_or_else(|| {
                SandboxError::NotFound {
                    what: "sandbox".to_string(),
                }
                .into()
            })
        })
    }

    fn kill(&self, id: SandboxId) -> BoxFuture<'_, SandboxResult<ExitReport>> {
        let inner = Arc::clone(&self.inner);
        send_box(async move {
            self.retry_deferred(&id).await?;
            if let Some(record) = inner.record(&id) {
                return super::stop::explicit_stop(inner, record, true).await;
            }
            inner.exit_report(&id).ok_or_else(|| {
                SandboxError::NotFound {
                    what: "sandbox".to_string(),
                }
                .into()
            })
        })
    }
}

/// Chooses the driver of one spec, with the rules of section 6.2.
///
/// # Errors
/// [`SandboxError::InvalidSpec`] for an unknown driver,
/// [`SandboxError::DriverUnavailable`] for a named driver that cannot run,
/// [`SandboxError::NoDriver`] when no driver is usable, or the validation
/// error of the first usable driver.
pub async fn choose_driver(
    inner: &Inner,
    spec: &SandboxSpec,
) -> SandboxResult<(Arc<dyn SandboxDriver>, HostReport)> {
    let (driver, report, _) = choose_launch_driver(inner, spec.clone(), None).await?;
    Ok((driver, report))
}

pub(crate) async fn choose_launch_driver(
    inner: &Inner,
    spec: SandboxSpec,
    mut progress: Option<
        &mut futures::channel::mpsc::Sender<crate::shared::driver::CreateProgress>,
    >,
) -> SandboxResult<(Arc<dyn SandboxDriver>, HostReport, SandboxSpec)> {
    inner.check_requested_driver(spec.driver)?;
    if let Some(id) = spec.driver.or(inner.config.only_driver) {
        let driver = inner.driver(id).ok_or_else(|| SandboxError::InvalidSpec {
            field: "driver".to_string(),
            reason: format!("the driver {id} is not registered"),
        })?;
        let report = driver.probe(inner.ctx.clone()).await;
        if !report.usable {
            return Err(SandboxError::DriverUnavailable {
                driver: id,
                reason: first_failed_check(&report),
            }
            .into());
        }
        let spec = launch_spec(&inner.ctx, driver.as_ref(), &report, spec, progress).await?;
        return Ok((driver, report, spec));
    }

    let mut reports = Vec::with_capacity(inner.drivers.len());
    for driver in &inner.drivers {
        reports.push(driver.probe(inner.ctx.clone()).await);
    }
    let mut first_error = None;
    let mut chosen = None;
    for (driver, report) in inner.drivers.iter().zip(reports.iter()) {
        // The host driver needs a name, so the automatic choice never picks it.
        if driver.id() == DriverId::Host {
            continue;
        }
        if !report.usable {
            continue;
        }
        match launch_spec(
            &inner.ctx,
            driver.as_ref(),
            report,
            spec.clone(),
            progress.as_deref_mut(),
        )
        .await
        {
            Ok(spec) => {
                chosen = Some((Arc::clone(driver), report.clone(), spec));
                break;
            }
            Err(error) => {
                if first_error.is_none() {
                    first_error = Some(error);
                }
            }
        }
    }
    if let Some(chosen) = chosen {
        return Ok(chosen);
    }
    if let Some(error) = first_error {
        return Err(error);
    }
    Err(SandboxError::NoDriver { reports }.into())
}

async fn launch_spec(
    ctx: &Ctx,
    driver: &dyn SandboxDriver,
    report: &HostReport,
    mut spec: SandboxSpec,
    mut progress: Option<
        &mut futures::channel::mpsc::Sender<crate::shared::driver::CreateProgress>,
    >,
) -> SandboxResult<SandboxSpec> {
    if spec.rootfs == RootFs::HostDefault {
        spec.rootfs = match progress.as_deref_mut() {
            Some(progress) => {
                driver
                    .default_root_with_progress(ctx.clone(), progress)
                    .await?
            }
            None => driver.default_root(ctx.clone()).await?,
        };
    }
    spec.validate(&report.capabilities)?;
    match progress {
        Some(progress) => {
            driver
                .check_kernel_with_progress(ctx.clone(), spec.kernel.clone(), progress)
                .await?;
        }
        None => {
            driver
                .check_kernel(ctx.clone(), spec.kernel.clone())
                .await?;
        }
    }
    Ok(spec)
}

/// The reason of an unusable driver: the message of the first failed check.
fn first_failed_check(report: &HostReport) -> String {
    report.checks.iter().find(|check| !check.ok).map_or_else(
        || "the driver is not usable on this host".to_string(),
        |check| check.message.clone(),
    )
}

/// The spec with the manager defaults where the caller kept the defaults.
#[must_use]
pub fn apply_default_limits(spec: &SandboxSpec, limits: &SandboxLimits) -> SandboxSpec {
    let mut spec = spec.clone();
    if spec.limits == SandboxLimits::default() {
        spec.limits = limits.clone();
    }
    spec
}

/// The creation time of a new record.
#[must_use]
pub fn record_created(ctx: &Ctx) -> u64 {
    created_unix_ms(ctx)
}
