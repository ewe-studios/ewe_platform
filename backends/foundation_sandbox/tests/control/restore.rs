//! `restore`: finding the sandboxes of a control plane that restarted.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use foundation_sandbox::shared::control::testing::{
    spec, AttachMode, CountingStore, ScriptedSlave, SimDriver, SubstrateOp,
};
use foundation_sandbox::shared::control::{
    ProbeCall, RecordStore, SandboxProvider, SandboxState, SlaveCaller,
};
use foundation_sandbox::shared::driver::{SandboxDriver, StoredRecord};
use foundation_sandbox::shared::error::{SandboxError, SandboxResult};
use foundation_sandbox::shared::ids::{DriverId, SandboxId};
use foundation_sandbox::shared::rpc::messages::{PrepareRequest, PrepareResponse, SlaveInfo};

use super::support;

fn stored(id: &SandboxId, state: SandboxState) -> StoredRecord {
    let spec = spec();
    StoredRecord {
        id: id.clone(),
        driver: DriverId::Firecracker,
        endpoint: Some(foundation_sandbox::shared::driver::SlaveEndpoint::Unix {
            path: std::path::PathBuf::from("/tmp/sim-slave.sock"),
        }),
        spec,
        state,
        created_unix_ms: 0,
        expires_at_unix_ms: None,
        manifest: None,
    }
}

fn id() -> SandboxId {
    "aaaaaaaaaaaa".parse().expect("id")
}

#[test]
fn restore_ready_record() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(50);
    let slave = Arc::new(ScriptedSlave::new());
    slave.with_info_prepared(true);
    let driver = Arc::new(SimDriver::new(DriverId::Firecracker).with_attach(AttachMode::Found));
    let store = Arc::new(CountingStore::new());
    support::block_on(store.put(stored(&id(), SandboxState::Ready))).expect("store");
    let manager = support::manager(
        ctx,
        vec![Arc::clone(&driver) as Arc<dyn SandboxDriver>],
        Arc::clone(&slave),
        foundation_sandbox::shared::control::ManagerConfig::default(),
        Arc::clone(&store) as Arc<dyn RecordStore>,
    );
    support::block_on(manager.restore()).expect("restore");
    let handle = support::block_on(manager.get(id())).expect("get");
    assert_eq!(handle.info().state, SandboxState::Ready);
    assert_eq!(slave.call_count("info"), 1);
    assert_eq!(slave.call_count("prepare"), 0);
    assert_eq!(driver.launch_calls(), 0);
    assert_eq!(driver.attach_calls(), 1);
}

/// A caller that answers the restore `Info` and counts the calls.
struct CountingCaller {
    calls: AtomicUsize,
}

impl SlaveCaller for CountingCaller {
    fn info(
        &self,
        _call: ProbeCall,
    ) -> foundation_sandbox::shared::BoxFuture<'static, SandboxResult<SlaveInfo>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Box::pin(async move {
            Ok(SlaveInfo {
                name: None,
                slave_version: "test".to_string(),
                arch: "x86_64".to_string(),
                kernel: "test".to_string(),
                is_pid1: false,
                prepared: true,
            })
        })
    }

    fn prepare(
        &self,
        _call: ProbeCall,
        _request: PrepareRequest,
    ) -> foundation_sandbox::shared::BoxFuture<'static, SandboxResult<PrepareResponse>> {
        Box::pin(async move {
            Err(SandboxError::Io {
                op: "prepare".to_string(),
                message: "the restore does not prepare".to_string(),
            }
            .into())
        })
    }
}

#[test]
fn restore_uses_the_injected_slave_caller() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(52);
    let slave = Arc::new(ScriptedSlave::new());
    let driver = Arc::new(SimDriver::new(DriverId::Firecracker).with_attach(AttachMode::Found));
    let store = Arc::new(CountingStore::new());
    support::block_on(store.put(stored(&id(), SandboxState::Ready))).expect("store");
    let manager = support::manager(
        ctx,
        vec![driver as Arc<dyn SandboxDriver>],
        slave,
        foundation_sandbox::shared::control::ManagerConfig::default(),
        Arc::clone(&store) as Arc<dyn RecordStore>,
    );
    let caller = Arc::new(CountingCaller {
        calls: AtomicUsize::new(0),
    });
    manager.set_slave_caller(Arc::clone(&caller) as Arc<dyn SlaveCaller>);
    support::block_on(manager.restore()).expect("restore");
    let handle = support::block_on(manager.get(id())).expect("get");
    assert_eq!(handle.info().state, SandboxState::Ready);
    // The restore asked the host caller once, not the typed client.
    assert_eq!(caller.calls.load(Ordering::SeqCst), 1);
}

#[test]
fn restore_dead_substrate() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(51);
    let slave = Arc::new(ScriptedSlave::new());
    let driver = Arc::new(SimDriver::new(DriverId::Firecracker));
    let store = Arc::new(CountingStore::new());
    support::block_on(store.put(stored(&id(), SandboxState::Ready))).expect("store");
    let manager = support::manager(
        ctx,
        vec![driver as Arc<dyn SandboxDriver>],
        slave,
        foundation_sandbox::shared::control::ManagerConfig::default(),
        Arc::clone(&store) as Arc<dyn RecordStore>,
    );
    support::block_on(manager.restore()).expect("restore");
    let error = support::expect_error(support::block_on(manager.get(id())), "gone");
    assert!(matches!(
        error,
        foundation_sandbox::shared::error::SandboxError::NotFound { .. }
    ));
    assert!(store.records().is_empty());
}

#[test]
fn restore_unprepared_slave() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(52);
    let slave = Arc::new(ScriptedSlave::new());
    let driver = Arc::new(SimDriver::new(DriverId::Firecracker).with_attach(AttachMode::Found));
    let store = Arc::new(CountingStore::new());
    support::block_on(store.put(stored(&id(), SandboxState::Ready))).expect("store");
    let manager = support::manager(
        ctx,
        vec![driver as Arc<dyn SandboxDriver>],
        Arc::clone(&slave),
        foundation_sandbox::shared::control::ManagerConfig::default(),
        Arc::clone(&store) as Arc<dyn RecordStore>,
    );
    support::block_on(manager.restore()).expect("restore");
    // A container that started again lost Prepare. The restore prepares it
    // before it reports the sandbox ready (#1321).
    let handle = support::block_on(manager.get(id())).expect("the restore prepares the slave");
    assert_eq!(handle.info().state, SandboxState::Ready);
    assert_eq!(slave.call_count("prepare"), 1);
    assert!(!store.records().is_empty());
}

#[test]
fn restore_unfinished_record() {
    let _serial = support::serial();
    for state in [SandboxState::Creating, SandboxState::Stopping] {
        let (ctx, _clock) = support::ctx(53);
        let slave = Arc::new(ScriptedSlave::new());
        let driver = Arc::new(SimDriver::new(DriverId::Firecracker).with_attach(AttachMode::Found));
        let substrate = driver.substrate();
        let store = Arc::new(CountingStore::new());
        support::block_on(store.put(stored(&id(), state))).expect("store");
        let manager = support::manager(
            ctx,
            vec![driver as Arc<dyn SandboxDriver>],
            slave,
            foundation_sandbox::shared::control::ManagerConfig::default(),
            Arc::clone(&store) as Arc<dyn RecordStore>,
        );
        support::block_on(manager.restore()).expect("restore");
        assert!(support::block_on(manager.get(id())).is_err());
        assert!(store.records().is_empty());
        assert!(substrate.op_count(SubstrateOp::Kill) >= 1);
        assert!(substrate.op_count(SubstrateOp::Cleanup) >= 1);
    }
}

#[test]
fn restore_twice_does_nothing_the_second_time() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(54);
    let slave = Arc::new(ScriptedSlave::new());
    slave.with_info_prepared(true);
    let driver = Arc::new(SimDriver::new(DriverId::Firecracker).with_attach(AttachMode::Found));
    let store = Arc::new(CountingStore::new());
    support::block_on(store.put(stored(&id(), SandboxState::Ready))).expect("store");
    let manager = support::manager(
        ctx,
        vec![driver as Arc<dyn SandboxDriver>],
        Arc::clone(&slave),
        foundation_sandbox::shared::control::ManagerConfig::default(),
        store,
    );
    support::block_on(manager.restore()).expect("restore");
    support::block_on(manager.restore()).expect("restore again");
    assert_eq!(slave.call_count("info"), 1);
}

#[test]
fn restore_removes_a_stopped_record() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(55);
    let slave = Arc::new(ScriptedSlave::new());
    let store = Arc::new(CountingStore::new());
    support::block_on(store.put(stored(&id(), SandboxState::Stopped))).expect("store");
    let manager = support::manager(
        ctx,
        Vec::new(),
        slave,
        foundation_sandbox::shared::control::ManagerConfig::default(),
        Arc::clone(&store) as Arc<dyn RecordStore>,
    );
    support::block_on(manager.restore()).expect("restore");
    assert!(store.records().is_empty());
}

struct RefuseFirstInfo(CountingCaller);

impl SlaveCaller for RefuseFirstInfo {
    fn info(
        &self,
        call: ProbeCall,
    ) -> foundation_sandbox::shared::BoxFuture<'static, SandboxResult<SlaveInfo>> {
        if self.0.calls.load(Ordering::SeqCst) == 0 {
            self.0.calls.fetch_add(1, Ordering::SeqCst);
            Box::pin(async { Err(SandboxError::SlaveHandshake.into()) })
        } else {
            self.0.info(call)
        }
    }

    fn prepare(
        &self,
        call: ProbeCall,
        request: PrepareRequest,
    ) -> foundation_sandbox::shared::BoxFuture<'static, SandboxResult<PrepareResponse>> {
        self.0.prepare(call, request)
    }
}

#[test]
fn published_guest_remains_owned_when_reattach_cannot_reach_the_slave() {
    let _serial = support::serial();
    let (ctx, _) = support::ctx(50);
    let slave = Arc::new(ScriptedSlave::new());
    let driver = Arc::new(SimDriver::new(DriverId::Firecracker).with_attach(AttachMode::Found));
    let store = Arc::new(CountingStore::new());
    let mut guest = stored(&id(), SandboxState::Ready);
    guest.spec.network = foundation_sandbox::shared::spec::NetworkMode::Host;
    guest
        .spec
        .published_tcp
        .push(foundation_sandbox::shared::spec::PublishedTcpPort {
            host: "127.0.0.1:12345".parse().expect("host address"),
            guest_port: 8080,
        });
    support::block_on(store.put(guest)).expect("store");
    let manager = support::manager(
        ctx,
        vec![Arc::clone(&driver) as Arc<dyn SandboxDriver>],
        slave,
        foundation_sandbox::shared::control::ManagerConfig::default(),
        Arc::clone(&store) as Arc<dyn RecordStore>,
    );
    manager.set_slave_caller(Arc::new(RefuseFirstInfo(CountingCaller {
        calls: AtomicUsize::new(0),
    })));
    support::block_on(manager.restore()).expect("defer restore");
    assert_eq!(driver.substrate().op_count(SubstrateOp::Cleanup), 0);
    assert_eq!(
        support::block_on(store.list())
            .expect("stored records")
            .len(),
        1
    );
    support::block_on(manager.restore()).expect("retry restore");
    assert_eq!(driver.attach_calls(), 2);
    assert_eq!(
        support::block_on(manager.get(id()))
            .expect("guest")
            .info()
            .state,
        SandboxState::Ready,
    );
}
