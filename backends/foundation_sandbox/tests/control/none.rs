//! `none`: a sandbox with no substrate, no container and no slave.
//!
//! The record is ready, and a command or a file call answers the typed
//! [`SandboxError::NoContainer`].

use std::sync::Arc;

use foundation_sandbox::shared::command::Command;
use foundation_sandbox::shared::control::testing::{spec, ScriptedSlave, SimDriver};
use foundation_sandbox::shared::control::{RecordStore, SandboxProvider, SandboxState};
use foundation_sandbox::shared::driver::SandboxDriver;
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::ids::DriverId;
use foundation_sandbox::shared::spec::{SandboxSpec, SubstrateKind};

use super::support;

/// The test spec with no substrate.
fn spec_none() -> SandboxSpec {
    let mut spec = spec();
    spec.substrate = SubstrateKind::None;
    spec
}

#[test]
fn create_none_starts_no_substrate() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(80);
    let driver = Arc::new(SimDriver::new(DriverId::Firecracker));
    let slave = Arc::new(ScriptedSlave::new());
    let (manager, store) = support::simple_manager(ctx, Arc::clone(&driver), Arc::clone(&slave));
    let handle = support::block_on(manager.create(spec_none())).expect("create");
    assert_eq!(handle.info().state, SandboxState::Ready);
    assert_eq!(handle.info().driver, DriverId::None);
    assert_eq!(driver.launch_calls(), 0);
    assert_eq!(driver.attach_calls(), 0);
    assert_eq!(slave.call_count("info"), 0);
    assert_eq!(store.records().len(), 1);
    assert!(support::block_on(manager.get(handle.id().clone())).is_ok());
}

#[test]
fn create_none_exec_answers_no_container() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(81);
    let driver = Arc::new(SimDriver::new(DriverId::Firecracker));
    let slave = Arc::new(ScriptedSlave::new());
    let (manager, _store) = support::simple_manager(ctx, Arc::clone(&driver), slave);
    let handle = support::block_on(manager.create(spec_none())).expect("create");
    let error = support::expect_error(
        support::block_on(handle.run(Command::new(["echo", "hi"]))),
        "a sandbox with no container runs no command",
    );
    assert!(matches!(error, SandboxError::NoContainer));
}

#[test]
fn create_none_file_answers_no_container() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(82);
    let driver = Arc::new(SimDriver::new(DriverId::Firecracker));
    let slave = Arc::new(ScriptedSlave::new());
    let (manager, _store) = support::simple_manager(ctx, Arc::clone(&driver), slave);
    let handle = support::block_on(manager.create(spec_none())).expect("create");
    let data = futures::stream::once(async {
        Ok::<Vec<u8>, foundation_errstacks::ErrorTrace<SandboxError>>(b"hi".to_vec())
    });
    let error = support::expect_error(
        support::block_on(handle.write_file("hello.txt", 0o644, data)),
        "a sandbox with no container writes no file",
    );
    assert!(matches!(error, SandboxError::NoContainer));
}

#[test]
fn restore_none_keeps_the_record() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(83);
    let driver = Arc::new(SimDriver::new(DriverId::Firecracker));
    let slave = Arc::new(ScriptedSlave::new());
    let (manager, store) = support::simple_manager(ctx, Arc::clone(&driver), slave);
    let handle = support::block_on(manager.create(spec_none())).expect("create");
    let id = handle.id().clone();

    let (ctx, _clock) = support::ctx(84);
    let driver = Arc::new(SimDriver::new(DriverId::Firecracker));
    let slave = Arc::new(ScriptedSlave::new());
    let manager = support::manager(
        ctx,
        vec![driver.clone() as Arc<dyn SandboxDriver>],
        slave,
        foundation_sandbox::shared::control::ManagerConfig::default(),
        Arc::clone(&store) as Arc<dyn RecordStore>,
    );
    support::block_on(manager.restore()).expect("restore");
    let restored = support::block_on(manager.get(id)).expect("the record survives a restore");
    assert_eq!(restored.info().state, SandboxState::Ready);
    assert_eq!(driver.launch_calls(), 0);
    assert_eq!(driver.attach_calls(), 0);
}

#[test]
fn stop_none_removes_the_record() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(85);
    let driver = Arc::new(SimDriver::new(DriverId::Firecracker));
    let slave = Arc::new(ScriptedSlave::new());
    let (manager, store) = support::simple_manager(ctx, Arc::clone(&driver), slave);
    let handle = support::block_on(manager.create(spec_none())).expect("create");
    let id = handle.id().clone();
    support::block_on(handle.stop()).expect("stop");
    assert!(store.records().is_empty());
    let error = support::expect_error(support::block_on(manager.get(id)), "the sandbox is gone");
    assert!(matches!(error, SandboxError::NotFound { .. }));
}
