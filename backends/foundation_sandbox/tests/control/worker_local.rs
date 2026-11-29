//! `worker_local`: the control plane in one Worker isolate.
//!
//! The manager starts no substrate, keeps its records in process memory, and
//! answers [`SandboxError::NoContainer`] for a command and a file call. A new
//! manager starts with no record, which is the isolate limit (issue #1370).

use foundation_sandbox::shared::command::Command;
use foundation_sandbox::shared::control::testing::spec;
use foundation_sandbox::shared::control::{
    ManagerConfig, SandboxManager, SandboxProvider, SandboxState,
};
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
fn worker_local_create_reads_back_the_record() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(90);
    let manager = SandboxManager::worker_local(ctx, ManagerConfig::default());
    let handle = support::block_on(manager.create(spec_none())).expect("create");
    let id = handle.id().clone();

    assert_eq!(handle.info().state, SandboxState::Ready);
    assert_eq!(handle.info().driver, DriverId::None);

    let read = support::block_on(manager.get(id.clone())).expect("the record reads back");
    assert_eq!(read.info().id, id.to_string());
    assert_eq!(read.info().driver, DriverId::None);

    let listed = support::block_on(manager.list()).expect("the list reads");
    assert_eq!(listed.len(), 1, "one record in this isolate");
    assert_eq!(listed[0].id, id.to_string());
}

#[test]
fn worker_local_exec_answers_no_container() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(91);
    let manager = SandboxManager::worker_local(ctx, ManagerConfig::default());
    let handle = support::block_on(manager.create(spec_none())).expect("create");
    let error = support::expect_error(
        support::block_on(handle.run(Command::new(["echo", "hi"]))),
        "a Worker-local sandbox runs no command",
    );
    assert!(matches!(error, SandboxError::NoContainer));
}

#[test]
fn worker_local_restart_loses_the_record() {
    // Oracle: the store is the manager's own memory. A new isolate starts with
    // no record, and the library does not pretend otherwise.
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(92);
    let manager = SandboxManager::worker_local(ctx, ManagerConfig::default());
    let handle = support::block_on(manager.create(spec_none())).expect("create");
    let id = handle.id().clone();
    drop(manager);

    let (ctx, _clock) = support::ctx(93);
    let restarted = SandboxManager::worker_local(ctx, ManagerConfig::default());
    let error = support::expect_error(
        support::block_on(restarted.get(id)),
        "a new isolate does not see the record",
    );
    assert!(matches!(error, SandboxError::NotFound { .. }));
}

#[test]
fn worker_local_probe_reports_a_usable_driver() {
    // Oracle: the driver list holds the Worker-local driver, and its probe says
    // that it starts no substrate.
    use foundation_sandbox::shared::driver::SandboxDriver;
    use foundation_sandbox::shared::drivers::worker_local::WorkerLocalDriver;

    let driver = WorkerLocalDriver::new();
    let report = support::block_on(driver.probe(foundation_context::Ctx::host()));
    assert_eq!(report.driver, DriverId::None);
    assert!(report.usable);
    assert_eq!(report.checks.len(), 1);
}
