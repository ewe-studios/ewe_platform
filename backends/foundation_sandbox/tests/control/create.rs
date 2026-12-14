//! The create story: progress, driver choice and the fault table.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use foundation_sandbox::shared::control::testing::{
    full_capabilities, spec, FailingStore, ScriptedSlave, SimDriver, SlaveCall, SubstrateOp,
};
use foundation_sandbox::shared::control::SandboxProvider;
use foundation_sandbox::shared::control::{
    DropPolicy, ManagerConfig, RecordStore, SandboxIdPolicy, SandboxState,
};
use foundation_sandbox::shared::driver::{Capabilities, CreateProgress, HostReport, SandboxDriver};
use foundation_sandbox::shared::error::{SandboxError, SlaveErrorCode};
use foundation_sandbox::shared::ids::DriverId;
use foundation_sandbox::shared::spec::{RootFs, RootMode, RootSetup, RootSource, SandboxSpec};

use super::drain_create;
use super::support;

fn err<T>(result: foundation_sandbox::shared::error::SandboxResult<T>, what: &str) -> SandboxError {
    support::expect_error(result, what)
}

fn driver(id: DriverId) -> Arc<SimDriver> {
    Arc::new(SimDriver::new(id))
}

#[test]
fn create_ok() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(1);
    let slave = Arc::new(ScriptedSlave::new());
    let sim = driver(support::driver_id());
    let (manager, _store) = support::simple_manager(ctx, Arc::clone(&sim), Arc::clone(&slave));
    let mut stream = manager.create_with_progress(spec());
    let (progress, result) = drain_create(&mut stream);
    let handle = result.expect("the create succeeds");
    assert_eq!(
        progress,
        vec![
            CreateProgress::Preparing,
            CreateProgress::SubstrateStarted,
            CreateProgress::SlaveConnected,
            CreateProgress::SlaveReady,
        ]
    );
    assert_eq!(handle.info().state, SandboxState::Ready);
    let calls = slave.calls();
    assert_eq!(calls.first(), Some(&SlaveCall::Info));
    match calls.get(1) {
        Some(SlaveCall::Prepare { root, .. }) => {
            assert_eq!(root.source, RootSource::Plain);
            assert_eq!(root.mode, RootMode::Overlay);
        }
        other => panic!("the second call is not Prepare: {other:?}"),
    }
    let listed = support::block_on(manager.list()).expect("list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].state, SandboxState::Ready);
}

#[test]
fn driver_choice() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(2);
    let slave = Arc::new(ScriptedSlave::new());
    let first = Arc::new(SimDriver::unusable(DriverId::Firecracker, "no kvm"));
    let second = driver(DriverId::Docker);
    let store = Arc::new(foundation_sandbox::shared::control::MemoryRecordStore::new());
    let manager = support::manager(
        ctx,
        vec![
            Arc::clone(&first) as Arc<dyn SandboxDriver>,
            Arc::clone(&second) as Arc<dyn SandboxDriver>,
        ],
        slave,
        ManagerConfig::default(),
        store,
    );
    let handle = support::block_on(manager.create(spec())).expect("create");
    assert_eq!(handle.info().driver, DriverId::Docker);
    assert_eq!(second.launch_calls(), 1);
    assert_eq!(first.launch_calls(), 0);
}

// WHY: A remote caller can omit both the driver and the root image.
// WHAT: The selected host driver supplies the root before launch.
#[test]
fn create_resolves_the_default_root_of_the_selected_driver() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(53);
    let slave = Arc::new(ScriptedSlave::new());
    let disabled = Arc::new(SimDriver::unusable(DriverId::Firecracker, "no kvm"));
    let root = RootFs::ContainerImage("alpine:3.22".to_string());
    let selected = Arc::new(SimDriver::new(DriverId::Docker).with_default_root(root.clone()));
    let store = Arc::new(foundation_sandbox::shared::control::MemoryRecordStore::new());
    let manager = support::manager(
        ctx,
        vec![
            Arc::clone(&disabled) as Arc<dyn SandboxDriver>,
            Arc::clone(&selected) as Arc<dyn SandboxDriver>,
        ],
        slave,
        ManagerConfig::default(),
        store,
    );
    let sandbox = support::block_on(manager.create(SandboxSpec::new(RootFs::HostDefault)))
        .expect("create with the host default root");
    assert_eq!(sandbox.info().driver, DriverId::Docker);
    assert_eq!(disabled.launch_calls(), 0);
    assert_eq!(selected.launch_calls(), 1);
    assert_eq!(
        selected.launch_spec().expect("read launched spec").rootfs,
        root
    );
}

// WHY: A host has one namespace for recorded sandbox names.
// WHAT: A duplicate request cannot launch a second sandbox with that name.
#[test]
fn named_sandbox_conflict_preserves_the_first_sandbox() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(51);
    let slave = Arc::new(ScriptedSlave::new());
    let sim = driver(DriverId::Docker);
    let (manager, _store) = support::simple_manager(ctx, Arc::clone(&sim), slave);
    let name = "build".parse().expect("valid sandbox name");
    let request = spec().with_name(name);
    let first = support::block_on(manager.create(request.clone())).expect("create build");
    let duplicate = err(support::block_on(manager.create(request)), "duplicate name");
    assert_eq!(
        duplicate,
        SandboxError::NameConflict {
            name: "build".to_string(),
        }
    );
    let records = support::block_on(manager.list()).expect("list sandboxes");
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].id, first.id().to_string());
    assert_eq!(sim.launch_calls(), 1);
}

// WHY: Later commands need the sandbox identifier for a saved name.
// WHAT: Name lookup returns the original container sandbox.
#[test]
fn named_sandbox_lookup_uses_the_recorded_identifier() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(52);
    let slave = Arc::new(ScriptedSlave::new());
    let (manager, _store) = support::simple_manager(ctx, driver(DriverId::Docker), slave);
    let name: foundation_sandbox::shared::ids::SlaveName =
        "build".parse().expect("valid sandbox name");
    let first =
        support::block_on(manager.create(spec().with_name(name.clone()))).expect("create build");
    let found = support::block_on(manager.get_by_name(name)).expect("find build");
    assert_eq!(found.id(), first.id());
}

#[test]
fn no_driver() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(3);
    let slave = Arc::new(ScriptedSlave::new());
    let first = Arc::new(SimDriver::unusable(DriverId::Firecracker, "no kvm"));
    let second = Arc::new(SimDriver::unusable(DriverId::Docker, "no socket"));
    let store = Arc::new(foundation_sandbox::shared::control::MemoryRecordStore::new());
    let manager = support::manager(
        ctx,
        vec![
            Arc::clone(&first) as Arc<dyn SandboxDriver>,
            Arc::clone(&second) as Arc<dyn SandboxDriver>,
        ],
        slave,
        ManagerConfig::default(),
        store,
    );
    let error = err(support::block_on(manager.create(spec())), "no driver");
    match error {
        SandboxError::NoDriver { reports } => assert_eq!(reports.len(), 2),
        other => panic!("the error is not NoDriver: {other:?}"),
    }
    assert_eq!(first.launch_calls(), 0);
    assert_eq!(second.launch_calls(), 0);
}

#[test]
fn driver_unavailable() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(4);
    let slave = Arc::new(ScriptedSlave::new());
    let sim = Arc::new(SimDriver::unusable(DriverId::Firecracker, "no kvm"));
    let fallback = Arc::new(SimDriver::new(DriverId::Docker));
    let store = Arc::new(foundation_sandbox::shared::control::MemoryRecordStore::new());
    let manager = support::manager(
        ctx,
        vec![
            Arc::clone(&sim) as Arc<dyn SandboxDriver>,
            Arc::clone(&fallback) as Arc<dyn SandboxDriver>,
        ],
        slave,
        ManagerConfig::default(),
        store,
    );
    let mut request = spec();
    request.driver = Some(DriverId::Firecracker);
    let error = err(support::block_on(manager.create(request)), "unavailable");
    match error {
        SandboxError::DriverUnavailable { driver, reason } => {
            assert_eq!(driver, DriverId::Firecracker);
            assert_eq!(reason, "no kvm");
        }
        other => panic!("the error is not DriverUnavailable: {other:?}"),
    }
    assert_eq!(sim.launch_calls(), 0);
    assert_eq!(fallback.launch_calls(), 0);
}

#[test]
fn validate_before_launch() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(5);
    let slave = Arc::new(ScriptedSlave::new());
    let mut capabilities: Capabilities = full_capabilities();
    capabilities.rootfs_directory = false;
    let sim = Arc::new(SimDriver::with_report(HostReport {
        driver: DriverId::Firecracker,
        usable: true,
        checks: Vec::new(),
        capabilities,
    }));
    let store = Arc::new(foundation_sandbox::shared::control::MemoryRecordStore::new());
    let manager = support::manager(
        ctx,
        vec![Arc::clone(&sim) as Arc<dyn SandboxDriver>],
        slave,
        ManagerConfig::default(),
        store,
    );
    let error = err(
        support::block_on(manager.create(spec())),
        "unsupported root",
    );
    assert!(matches!(error, SandboxError::UnsupportedRootFs));
    assert_eq!(sim.launch_calls(), 0);
}

#[test]
fn launch_error_leaves_nothing() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(6);
    let slave = Arc::new(ScriptedSlave::new());
    let sim = Arc::new(
        SimDriver::new(support::driver_id()).with_launch_error(SandboxError::Io {
            op: "launch".to_string(),
            message: "the driver failed".to_string(),
        }),
    );
    let (manager, _store) = support::simple_manager(ctx, Arc::clone(&sim), slave);
    let error = err(support::block_on(manager.create(spec())), "launch error");
    assert!(matches!(error, SandboxError::Io { .. }));
    assert!(support::block_on(manager.list()).expect("list").is_empty());
}

#[test]
fn substrate_exit_during_start() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(7);
    let slave = Arc::new(ScriptedSlave::new());
    slave.with_info_pending();
    let sim = driver(support::driver_id());
    let substrate = sim.substrate();
    substrate.exit_now(foundation_sandbox::shared::driver::SubstrateExit {
        code: Some(1),
        signal: None,
        forced: false,
    });
    let (manager, _store) = support::simple_manager(ctx, sim, slave);
    let error = err(support::block_on(manager.create(spec())), "substrate exit");
    match error {
        SandboxError::SubstrateExited { code, .. } => assert_eq!(code, Some(1)),
        other => panic!("the error is not SubstrateExited: {other:?}"),
    }
    assert_eq!(substrate.op_count(SubstrateOp::Kill), 0);
    assert!(substrate.op_count(SubstrateOp::Cleanup) >= 1);
    // A coded exit is a real failure: the create never starts the substrate
    // again (issue #1361).
    assert_eq!(substrate.restarts(), 0);
    assert!(support::block_on(manager.list()).expect("list").is_empty());
}

#[test]
fn substrate_early_exit_retries_then_succeeds() {
    let _serial = support::serial();
    let (ctx, _clock, timer) = support::recording_ctx(11);
    let slave = Arc::new(ScriptedSlave::new());
    let sim = driver(support::driver_id());
    let substrate = sim.substrate();
    slave.with_info_pending_until_restarts(Arc::clone(&substrate), 2);
    // The cold container reports two exits with no code, then stays up.
    substrate.with_early_exits(2);
    let (manager, _store) = support::simple_manager(ctx, sim, slave);

    let handle = support::block_on(manager.create(spec()))
        .expect("the create starts the substrate again and succeeds");
    assert_eq!(handle.info().state, SandboxState::Ready);
    assert_eq!(
        substrate.restarts(),
        2,
        "the create starts the substrate again on each early exit"
    );
    let short: Vec<Duration> = timer
        .waits()
        .into_iter()
        .filter(|wait| *wait <= Duration::from_secs(1))
        .collect();
    assert_eq!(
        short,
        vec![Duration::from_millis(250), Duration::from_millis(500)],
        "the start backoff doubles from the configured first backoff"
    );
}

#[test]
fn substrate_early_exit_never_succeeds_reports_the_exit() {
    let _serial = support::serial();
    let (ctx, _clock, _timer) = support::recording_ctx(12);
    let slave = Arc::new(ScriptedSlave::new());
    slave.with_info_pending();
    let sim = driver(support::driver_id());
    let substrate = sim.substrate();
    substrate.with_early_exits(10);
    let (manager, _store) = support::simple_manager(ctx, sim, slave);

    let error = err(
        support::block_on(manager.create(spec())),
        "the substrate never stays up",
    );
    match error {
        SandboxError::SubstrateExited { code, .. } => assert_eq!(code, None),
        other => panic!("the error is not SubstrateExited: {other:?}"),
    }
    assert_eq!(
        substrate.restarts(),
        2,
        "the retry stops at the configured attempt count"
    );
    assert_eq!(substrate.op_count(SubstrateOp::Kill), 0);
    assert!(substrate.op_count(SubstrateOp::Cleanup) >= 1);
    assert!(support::block_on(manager.list()).expect("list").is_empty());
}

#[test]
fn prepare_error_stops_create() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(8);
    let slave = Arc::new(ScriptedSlave::new());
    slave.with_prepare_error(SandboxError::SlaveError {
        code: SlaveErrorCode::RootSetupFailed,
        errno: None,
        message: "the root failed".to_string(),
    });
    let sim = driver(support::driver_id());
    let substrate = sim.substrate();
    let (manager, _store) = support::simple_manager(ctx, sim, slave);
    let error = err(support::block_on(manager.create(spec())), "prepare error");
    match error {
        SandboxError::SlaveError { code, .. } => {
            assert_eq!(code, SlaveErrorCode::RootSetupFailed);
        }
        other => panic!("the error is not SlaveError: {other:?}"),
    }
    assert!(substrate.op_count(SubstrateOp::Kill) >= 1);
    assert!(substrate.op_count(SubstrateOp::Cleanup) >= 1);
    assert!(support::block_on(manager.list()).expect("list").is_empty());
}

#[test]
fn boot_timeout_leaves_nothing() {
    let _serial = support::serial();
    let (ctx, _clock, _timer) = support::recording_ctx_resolve_long(9);
    let slave = Arc::new(ScriptedSlave::new());
    slave.with_info_pending();
    let sim = driver(support::driver_id());
    let substrate = sim.substrate();
    let (manager, _store) = support::simple_manager(ctx, sim, slave);
    let error = err(support::block_on(manager.create(spec())), "boot timeout");
    match error {
        SandboxError::BootTimeout { stage, .. } => assert_eq!(stage, "slave"),
        other => panic!("the error is not BootTimeout: {other:?}"),
    }
    assert!(substrate.op_count(SubstrateOp::Kill) >= 1);
    assert!(substrate.op_count(SubstrateOp::Cleanup) >= 1);
    assert!(support::block_on(manager.list()).expect("list").is_empty());
}

#[test]
fn await_slave_backoff() {
    let _serial = support::serial();
    let (ctx, _clock, timer) = support::recording_ctx(10);
    let slave = Arc::new(ScriptedSlave::new());
    slave.with_info_refusals(4);
    let sim = driver(support::driver_id());
    let (manager, _store) = support::simple_manager(ctx, sim, slave);
    let handle = support::block_on(manager.create(spec())).expect("create");
    assert_eq!(handle.info().state, SandboxState::Ready);
    let short: Vec<Duration> = timer
        .waits()
        .into_iter()
        .filter(|wait| *wait <= Duration::from_millis(200))
        .collect();
    assert_eq!(
        short,
        vec![
            Duration::from_millis(5),
            Duration::from_millis(10),
            Duration::from_millis(20),
            Duration::from_millis(40),
        ]
    );
}

/// A container that is still starting can miss one `Info` call deadline. The
/// readiness wait retries until the boot deadline, so the create succeeds.
///
/// Fails on the old code: a `deadline_exceeded` answer ended the create at once.
#[test]
fn await_slave_retries_an_info_timeout() {
    let _serial = support::serial();
    let (ctx, _clock, _timer) = support::recording_ctx(11);
    let slave = Arc::new(ScriptedSlave::new());
    slave.with_info_timeouts(1);
    let sim = driver(support::driver_id());
    let (manager, _store) = support::simple_manager(ctx, sim, slave);
    let handle = support::block_on(manager.create(spec())).expect("create");
    assert_eq!(handle.info().state, SandboxState::Ready);
}

#[test]
fn store_error_in_create_fails() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(11);
    let slave = Arc::new(ScriptedSlave::new());
    let sim = driver(support::driver_id());
    let store: Arc<dyn RecordStore> = Arc::new(FailingStore::new(1));
    let manager = support::manager(
        ctx,
        vec![sim as Arc<dyn SandboxDriver>],
        slave,
        ManagerConfig::default(),
        store,
    );
    let error = err(support::block_on(manager.create(spec())), "store error");
    assert!(matches!(error, SandboxError::Io { .. }));
    assert!(support::block_on(manager.list()).expect("list").is_empty());
}

#[test]
fn store_error_after_ready_is_logged() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(19);
    let slave = Arc::new(ScriptedSlave::new());
    let sim = Arc::new(SimDriver::new(support::driver_id()));
    slave.with_shutdown_exit(sim.substrate());
    let store = Arc::new(support::SwitchStore::new());
    let manager = support::manager(
        ctx,
        vec![Arc::clone(&sim) as Arc<dyn SandboxDriver>],
        slave,
        ManagerConfig::default(),
        Arc::clone(&store) as Arc<dyn RecordStore>,
    );
    let handle = support::block_on(manager.create(spec())).expect("create");
    assert_eq!(store.records().len(), 1);
    store.fail();
    let report = support::block_on(handle.stop())
        .expect("a store error after Ready does not change the stop result");
    assert!(!report.killed);
    assert_eq!(handle.info().state, SandboxState::Stopped);
    assert!(support::block_on(manager.list()).expect("list").is_empty());
    // The failed remove is logged and leaves the record in the store.
    assert_eq!(store.records().len(), 1);
    // The manager stays usable after the logged error.
    store.recover();
    sim.substrate().reset();
    let again = support::block_on(manager.create(spec())).expect("a later create");
    assert_eq!(again.info().state, SandboxState::Ready);
    support::block_on(again.kill()).expect("kill");
}

#[test]
fn max_sandboxes() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(12);
    let slave = Arc::new(ScriptedSlave::new());
    let sim = driver(support::driver_id());
    let store = Arc::new(foundation_sandbox::shared::control::MemoryRecordStore::new());
    let config = ManagerConfig::default().with_max_sandboxes(1);
    let manager = support::manager(
        ctx,
        vec![Arc::clone(&sim) as Arc<dyn SandboxDriver>],
        slave,
        config,
        store,
    );
    let _first = support::block_on(manager.create(spec())).expect("first");
    let error = err(support::block_on(manager.create(spec())), "limit");
    assert!(matches!(error, SandboxError::TooManySessions));
}

#[test]
fn fixed_id() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(13);
    let slave = Arc::new(ScriptedSlave::new());
    let sim = driver(support::driver_id());
    slave.with_shutdown_exit(sim.substrate());
    let store = Arc::new(foundation_sandbox::shared::control::MemoryRecordStore::new());
    let id: foundation_sandbox::shared::ids::SandboxId = "aaaaaaaaaaaa".parse().expect("id");
    let config = ManagerConfig::default().with_id_policy(SandboxIdPolicy::Fixed(id.clone()));
    let manager = support::manager(
        ctx,
        vec![Arc::clone(&sim) as Arc<dyn SandboxDriver>],
        slave,
        config,
        store,
    );
    let handle = support::block_on(manager.create(spec())).expect("first");
    assert_eq!(handle.id(), &id);
    let error = err(support::block_on(manager.create(spec())), "second");
    assert!(matches!(error, SandboxError::TooManySessions));
    support::block_on(handle.stop()).expect("stop");
    sim.substrate().reset();
    let again = support::block_on(manager.create(spec())).expect("after stop");
    assert_eq!(again.id(), &id);
}

#[test]
fn record_created_time_is_set() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(14);
    let slave = Arc::new(ScriptedSlave::new());
    let sim = driver(support::driver_id());
    let (manager, _store) = support::simple_manager(ctx, sim, slave);
    let handle = support::block_on(manager.create(spec())).expect("create");
    assert_eq!(handle.info().created_unix_ms, 0);
}

#[test]
fn drop_policy_detach_leaves_the_substrate() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(15);
    let slave = Arc::new(ScriptedSlave::new());
    let sim = driver(support::driver_id());
    let substrate = sim.substrate();
    let store = Arc::new(foundation_sandbox::shared::control::MemoryRecordStore::new());
    let config = ManagerConfig::default().with_on_drop(DropPolicy::Detach);
    let manager = support::manager(
        ctx,
        vec![Arc::clone(&sim) as Arc<dyn SandboxDriver>],
        slave,
        config,
        store,
    );
    let _handle = support::block_on(manager.create(spec())).expect("create");
    drop(manager);
    std::thread::yield_now();
    assert_eq!(substrate.op_count(SubstrateOp::Kill), 0);
    // End the watcher too: it holds the detached sandbox until it exits.
    substrate.exit_now(foundation_sandbox::shared::driver::SubstrateExit {
        code: Some(0),
        signal: None,
        forced: false,
    });
    let mut attempts = 0;
    while substrate.op_count(SubstrateOp::Cleanup) == 0 && attempts < 10_000 {
        std::thread::yield_now();
        attempts += 1;
    }
}

#[test]
fn drop_policy_kill_all_kills_the_substrate() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(16);
    let slave = Arc::new(ScriptedSlave::new());
    let sim = driver(support::driver_id());
    let substrate = sim.substrate();
    let store = Arc::new(foundation_sandbox::shared::control::MemoryRecordStore::new());
    let manager = support::manager(
        ctx,
        vec![Arc::clone(&sim) as Arc<dyn SandboxDriver>],
        slave,
        ManagerConfig::default(),
        store,
    );
    let _handle = support::block_on(manager.create(spec())).expect("create");
    drop(manager);
    let mut attempts = 0;
    while (substrate.op_count(SubstrateOp::Kill) == 0
        || substrate.op_count(SubstrateOp::Cleanup) == 0)
        && attempts < 10_000
    {
        std::thread::yield_now();
        attempts += 1;
    }
    assert_eq!(substrate.op_count(SubstrateOp::Kill), 1);
    assert!(substrate.op_count(SubstrateOp::Cleanup) >= 1);
}

#[test]
fn root_and_mounts_come_from_the_driver() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(17);
    let slave = Arc::new(ScriptedSlave::new());
    let root = RootSetup {
        source: RootSource::VirtioFs {
            tag: "root".to_string(),
        },
        mode: RootMode::ReadOnly,
    };
    let sim = Arc::new(
        SimDriver::new(support::driver_id())
            .with_root(root.clone())
            .with_mounts(vec![foundation_sandbox::shared::spec::GuestMount {
                tag: "work".to_string(),
                guest_path: "/work".to_string(),
                read_only: false,
            }]),
    );
    let (manager, _store) = support::simple_manager(ctx, sim, slave.clone());
    support::block_on(manager.create(spec())).expect("create");
    match &slave.calls()[1] {
        SlaveCall::Prepare { root: prepared, .. } => assert_eq!(prepared, &root),
        other => panic!("the second call is not Prepare: {other:?}"),
    }
}

#[test]
fn prepare_workdir_is_the_spec_workdir() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(18);
    let slave = Arc::new(ScriptedSlave::new());
    let sim = driver(support::driver_id());
    let (manager, _store) = support::simple_manager(ctx, sim, slave.clone());
    let mut request = spec();
    request.workdir = "/custom".to_string();
    support::block_on(manager.create(request)).expect("create");
    match &slave.calls()[1] {
        SlaveCall::Prepare { workdir, .. } => assert_eq!(workdir, "/custom"),
        other => panic!("the second call is not Prepare: {other:?}"),
    }
}

/// Issue #1031: an empty workdir creates and `Prepare` carries the default.
#[test]
fn empty_workdir_uses_the_default() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(19);
    let slave = Arc::new(ScriptedSlave::new());
    let sim = driver(support::driver_id());
    let (manager, _store) = support::simple_manager(ctx, sim, slave.clone());
    let mut request = spec();
    request.workdir = String::new();
    support::block_on(manager.create(request)).expect("the create succeeds");
    match &slave.calls()[1] {
        SlaveCall::Prepare { workdir, .. } => assert_eq!(workdir, "/workspace"),
        other => panic!("the second call is not Prepare: {other:?}"),
    }
}

#[test]
fn default_spec_uses_directory_root() {
    let _serial = support::serial();
    let request = spec();
    assert!(matches!(
        request.rootfs,
        foundation_sandbox::shared::spec::RootFs::Directory(ref path)
            if path == &PathBuf::from("/tmp/root")
    ));
}

#[test]
fn typed_create_target_rejects_conflicts() {
    let mut request = spec();
    request.driver = Some(DriverId::Docker);
    let conflict = request
        .select_creation_target(Some(DriverId::Firecracker))
        .expect_err("the explicit drivers disagree");
    assert!(
        matches!(conflict.current_context(), SandboxError::InvalidSpec { field, .. } if field == "driver")
    );
    assert_eq!(request.driver, Some(DriverId::Docker));

    let mut cloudflare = spec();
    cloudflare
        .select_creation_target(Some(DriverId::CloudflareContainer))
        .expect("the request selects a container");
    assert_eq!(cloudflare.driver, Some(DriverId::CloudflareContainer));
}

#[test]
fn restricted_manager_rejects_other_drivers_and_uses_the_allowed_default() {
    let _serial = support::serial();
    let (ctx, _) = support::ctx(151);
    let docker = driver(DriverId::Docker);
    let firecracker = driver(DriverId::Firecracker);
    let store = Arc::new(foundation_sandbox::shared::control::MemoryRecordStore::new());
    let manager = support::manager(
        ctx,
        vec![firecracker.clone(), docker.clone()],
        Arc::new(ScriptedSlave::new()),
        ManagerConfig::default().with_only_driver(DriverId::Docker),
        store,
    );
    let mut wanted = spec();
    wanted.driver = Some(DriverId::Firecracker);
    let rejected = err(
        support::block_on(manager.create(wanted)),
        "reject Firecracker",
    );
    assert!(matches!(rejected, SandboxError::InvalidSpec { field, .. } if field == "driver"));
    let mut no_substrate = spec();
    no_substrate.substrate = foundation_sandbox::shared::spec::SubstrateKind::None;
    assert!(support::block_on(manager.create(no_substrate)).is_err());
    assert!(support::block_on(manager.list()).expect("list").is_empty());

    let sandbox = support::block_on(manager.create(spec())).expect("use the allowed driver");
    assert_eq!(sandbox.info().driver, DriverId::Docker);
    assert_eq!(firecracker.launch_calls(), 0);
    assert_eq!(docker.launch_calls(), 1);
}

#[test]
fn create_progress_orders_root_before_kernel() {
    use foundation_sandbox::shared::driver::{CreateArtifact, CreateArtifactStage, CreatePhase};

    let work = |artifact, stage, done| {
        CreateProgress::Artifact {
            artifact,
            stage,
            done,
            total: Some(100),
        }
        .advancement()
        .expect("artifact events carry progress")
    };
    let root_ready = work(
        CreateArtifact::RootFileSystem,
        CreateArtifactStage::Ready,
        100,
    );
    let kernel_fetch = work(CreateArtifact::Kernel, CreateArtifactStage::Fetching, 0);
    let kernel_bytes = |done| {
        work(
            CreateArtifact::Kernel,
            CreateArtifactStage::Downloading,
            done,
        )
    };
    assert!(root_ready < kernel_fetch);
    assert!(kernel_fetch < kernel_bytes(1));
    assert!(kernel_bytes(1) < kernel_bytes(2));
    let duplicate = CreateProgress::Artifact {
        artifact: CreateArtifact::Kernel,
        stage: CreateArtifactStage::Downloading,
        done: 2,
        total: None,
    };
    assert_eq!(duplicate.advancement(), Some(kernel_bytes(2)));
    assert!(root_ready < kernel_bytes(2));
    assert_eq!(
        serde_json::to_value(CreateArtifact::Kernel).expect("serialize kernel"),
        "kernel"
    );
    assert_eq!(
        serde_json::to_value(CreateArtifact::RootFileSystem).expect("serialize root file system"),
        "root_file_system"
    );
    assert_eq!(
        CreateProgress::Heartbeat {
            phase: CreatePhase::Artifact {
                artifact: CreateArtifact::Kernel,
                stage: CreateArtifactStage::Downloading,
            },
            elapsed_ms: 100,
        }
        .advancement(),
        None,
    );
}

#[test]
fn published_guest_is_not_visible_as_ready_during_its_durable_write() {
    use foundation_sandbox::shared::control::manager::Inner;
    use foundation_sandbox::shared::control::testing::CountingStore;
    use foundation_sandbox::shared::driver::StoredRecord;
    use foundation_sandbox::shared::error::SandboxResult;
    use foundation_sandbox::shared::ids::SandboxId;
    use foundation_sandbox::shared::spec::{NetworkMode, PublishedTcpPort};
    use foundation_sandbox::shared::BoxFuture;
    use std::sync::{Mutex, Weak};

    #[derive(Default)]
    struct ObserveReady {
        store: CountingStore,
        manager: Mutex<Weak<Inner>>,
    }

    impl RecordStore for ObserveReady {
        fn put(&self, record: StoredRecord) -> BoxFuture<'_, SandboxResult<()>> {
            if record.state == SandboxState::Ready {
                let inner = self
                    .manager
                    .lock()
                    .expect("manager")
                    .upgrade()
                    .expect("inner");
                assert_eq!(
                    inner
                        .record(&record.id)
                        .expect("active record")
                        .info()
                        .state,
                    SandboxState::Creating,
                );
            }
            self.store.put(record)
        }

        fn remove(&self, id: &SandboxId) -> BoxFuture<'_, SandboxResult<()>> {
            self.store.remove(id)
        }

        fn list(&self) -> BoxFuture<'_, SandboxResult<Vec<StoredRecord>>> {
            self.store.list()
        }
    }

    let _serial = support::serial();
    let (ctx, _) = support::ctx(5);
    let store = Arc::new(ObserveReady::default());
    let manager = support::manager(
        ctx,
        vec![driver(DriverId::Firecracker)],
        Arc::new(ScriptedSlave::new()),
        ManagerConfig::default(),
        Arc::clone(&store) as Arc<dyn RecordStore>,
    );
    *store.manager.lock().expect("manager") = Arc::downgrade(&manager.inner());
    let mut settings = spec();
    settings.driver = Some(DriverId::Firecracker);
    settings.network = NetworkMode::Host;
    settings.published_tcp.push(PublishedTcpPort {
        host: "127.0.0.1:12345".parse().expect("host address"),
        guest_port: 8080,
    });
    let handle = support::block_on(manager.create(settings)).expect("create");
    assert_eq!(handle.info().state, SandboxState::Ready);
    assert_eq!(
        support::block_on(store.list()).expect("records")[0].state,
        SandboxState::Ready
    );
}
