//! The Worker-local deployment option: the sandbox control plane in one
//! Worker isolate.
//!
//! A Worker isolate has no Durable Object (DO) and no container. The driver of
//! this option starts no substrate, attaches to nothing and holds no slave. A
//! spec with [`SubstrateKind::None`](crate::shared::spec::SubstrateKind::None)
//! creates a ready record. Every command and file call answers
//! [`SandboxError::NoContainer`].
//!
//! # The isolate limit
//!
//! The manager of this option keeps its records in a
//! [`MemoryRecordStore`] inside the isolate. The library stores nothing
//! outside the isolate. Therefore:
//!
//! - A restart or a new isolate loses every record.
//! - A call that another isolate handles does not see the record.
//!
//! The library does not create a durable identity. A caller that needs a
//! stable identity supplies it through
//! [`SandboxIdPolicy::Fixed`](crate::shared::control::SandboxIdPolicy::Fixed)
//! and keeps it. A caller with several sandboxes keeps its own map from its
//! identity to the returned [`SandboxId`].

use std::sync::Arc;

use foundation_connectrpc::shared::transport::Transport;
use foundation_context::Ctx;
use foundation_core::valtron::Stream as ValtronStream;

use crate::shared::control::{
    DropPolicy, ManagerConfig, MemoryRecordStore, RecordStore, SandboxManager,
};
use crate::shared::driver::{
    Capabilities, CreateProgress, HostCheck, HostReport, LaunchStream, SandboxDriver,
    SlaveEndpoint, StoredRecord, Substrate,
};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::host::SlaveConnector;
use crate::shared::ids::{DriverId, SandboxId};
use crate::shared::limits::SandboxLimits;
use crate::shared::spec::SandboxSpec;
use crate::shared::BoxFuture;

/// A driver for a sandbox with no substrate.
///
/// It starts no substrate, attaches to nothing and holds no slave. The control
/// plane creates a ready record before it asks a driver, so this driver never
/// launches a sandbox.
pub struct WorkerLocalDriver;

impl WorkerLocalDriver {
    /// The Worker-local driver.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// What this driver can do.
    ///
    /// It supports no root file system and no network. A spec with
    /// [`SubstrateKind::None`](crate::shared::spec::SubstrateKind::None) needs
    /// neither.
    #[must_use]
    pub fn capabilities() -> Capabilities {
        Capabilities::default()
    }
}

impl Default for WorkerLocalDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl SandboxDriver for WorkerLocalDriver {
    fn id(&self) -> DriverId {
        DriverId::None
    }

    fn probe(&self, _ctx: Ctx) -> BoxFuture<'static, HostReport> {
        let report = HostReport {
            driver: DriverId::None,
            usable: true,
            checks: vec![HostCheck {
                name: "substrate".to_string(),
                ok: true,
                message: "the Worker-local control plane starts no substrate".to_string(),
            }],
            capabilities: Self::capabilities(),
        };
        Box::pin(async move { report })
    }

    fn launch(
        &self,
        _ctx: Ctx,
        _id: SandboxId,
        _spec: SandboxSpec,
        _deadline: foundation_compact::Instant,
    ) -> LaunchStream {
        // A container spec must not reach this driver. The control plane checks
        // `SubstrateKind::None` first. This answer keeps the typed error when a
        // caller asks the driver directly.
        let item: ValtronStream<SandboxResult<Substrate>, CreateProgress> =
            ValtronStream::Next(Err(SandboxError::NoContainer.into()));
        Box::new(std::iter::once(item))
    }

    fn attach(
        &self,
        _ctx: Ctx,
        _record: &StoredRecord,
    ) -> BoxFuture<'_, SandboxResult<Option<Substrate>>> {
        // There is no substrate to find. The isolate keeps the record, and a
        // new isolate starts with no record.
        Box::pin(async { Ok(None) })
    }
}

/// A slave connector for a deployment with no slave.
///
/// A Worker-local sandbox has no slave. A connection attempt answers
/// [`SandboxError::NoContainer`].
struct WorkerLocalConnector;

impl SlaveConnector for WorkerLocalConnector {
    fn connect(
        &self,
        _ctx: &Ctx,
        _endpoint: &SlaveEndpoint,
        _limits: &SandboxLimits,
    ) -> SandboxResult<Arc<dyn Transport>> {
        Err(SandboxError::NoContainer.into())
    }
}

impl SandboxManager {
    /// A manager that runs the control plane in one Worker isolate.
    ///
    /// It has no Durable Object (DO), no container and no durable storage. The
    /// records live in a [`MemoryRecordStore`] of this manager.
    ///
    /// The driver is [`WorkerLocalDriver`], so a spec must set
    /// [`SubstrateKind::None`](crate::shared::spec::SubstrateKind::None). A
    /// container spec fails validation because the driver supports no root file
    /// system.
    ///
    /// # The isolate limit
    ///
    /// The record lives in the isolate only:
    ///
    /// - A restart or a new isolate loses every record.
    /// - A call that another isolate handles does not see the record.
    ///
    /// The library does not create a durable identity. A caller that needs a
    /// stable identity supplies it through
    /// [`SandboxIdPolicy::Fixed`](crate::shared::control::SandboxIdPolicy::Fixed)
    /// and keeps it. A caller with several sandboxes keeps its own map from its
    /// identity to the returned [`SandboxId`].
    ///
    /// The manager uses [`DropPolicy::Detach`]. A Worker-local sandbox has no
    /// substrate to kill, and an isolate ends without running its tasks.
    #[must_use]
    pub fn worker_local(ctx: Ctx, config: ManagerConfig) -> Self {
        let drivers: Vec<Arc<dyn SandboxDriver>> = vec![Arc::new(WorkerLocalDriver::new())];
        let connector: Arc<dyn SlaveConnector> = Arc::new(WorkerLocalConnector);
        let store: Arc<dyn RecordStore> = Arc::new(MemoryRecordStore::new());
        let config = ManagerConfig {
            on_drop: DropPolicy::Detach,
            ..config
        };
        Self::new(ctx, drivers, connector, store, config)
    }
}
