//! The stop and kill stories.

use std::future::Future;
use std::sync::Arc;

use std::task::{Context, Poll};
use std::time::Duration;

use foundation_core::valtron::{execute, from_future, StreamIteratorExt};
use foundation_sandbox::shared::control::testing::{spec, ScriptedSlave, SimDriver, SubstrateOp};
use foundation_sandbox::shared::control::{SandboxProvider, SandboxState};
use foundation_sandbox::shared::error::SandboxError;

use super::support;

#[test]
fn stop_graceful() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(40);
    let slave = Arc::new(ScriptedSlave::new());
    let driver = Arc::new(SimDriver::new(support::driver_id()));
    let substrate = driver.substrate();
    slave.with_shutdown_exit(Arc::clone(&substrate));
    let (manager, _store) = support::simple_manager(ctx, driver, Arc::clone(&slave));
    let handle = support::block_on(manager.create(spec())).expect("create");
    let report = support::block_on(handle.stop()).expect("stop");
    assert!(!report.killed);
    assert_eq!(report.substrate_exit_code, Some(0));
    assert_eq!(slave.call_count("shutdown"), 1);
    assert_eq!(substrate.op_count(SubstrateOp::Terminate), 0);
    assert!(substrate.op_count(SubstrateOp::Cleanup) >= 1);
    assert_eq!(handle.info().state, SandboxState::Stopped);
    assert!(support::block_on(manager.list()).expect("list").is_empty());
}

#[test]
fn stop_forced() {
    let _serial = support::serial();
    let (ctx, clock) = support::ctx(41);
    let slave = Arc::new(ScriptedSlave::new());
    let driver = Arc::new(SimDriver::new(support::driver_id()));
    let substrate = driver.substrate();
    let (manager, _store) = support::simple_manager(ctx, driver, Arc::clone(&slave));
    let handle = support::block_on(manager.create(spec())).expect("create");
    let limits = handle.info();
    assert_eq!(limits.state, SandboxState::Ready);
    let stopper = handle.clone();
    let task = execute(from_future(async move { stopper.stop().await }), None).expect("schedule");
    let mut attempts = 0;
    while slave.call_count("shutdown") == 0 && attempts < 10_000 {
        std::thread::yield_now();
        attempts += 1;
    }
    clock.advance(Duration::from_secs(6));
    let (result, _rest) = support::block_on(task.into_ready_future()).expect("ready");
    let report = result.expect("stop");
    assert!(report.killed);
    assert_eq!(substrate.op_count(SubstrateOp::Terminate), 1);
    assert!(substrate.op_count(SubstrateOp::Cleanup) >= 1);
}

#[test]
fn stop_twice() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(42);
    let slave = Arc::new(ScriptedSlave::new());
    let driver = Arc::new(SimDriver::new(support::driver_id()));
    let substrate = driver.substrate();
    slave.with_shutdown_exit(substrate);
    let (manager, _store) = support::simple_manager(ctx, driver, Arc::clone(&slave));
    let handle = support::block_on(manager.create(spec())).expect("create");
    let first = support::block_on(handle.stop()).expect("first");
    let second = support::block_on(handle.stop()).expect("second");
    assert_eq!(first, second);
    assert_eq!(slave.call_count("shutdown"), 1);
}

#[test]
fn stop_two_sandboxes_on_a_reused_substrate() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(44);
    let slave = Arc::new(ScriptedSlave::new());
    let driver = Arc::new(SimDriver::new(support::driver_id()).with_fresh_substrate());
    // The driver resets its one substrate at each launch, so every stop needs
    // an exit of its own. Without it the second stop waits for the grace on
    // the simulated clock and never returns.
    slave.with_repeating_shutdown_exit(driver.substrate());
    let (manager, _store) = support::simple_manager(ctx, driver, Arc::clone(&slave));
    let first = support::block_on(manager.create(spec())).expect("first create");
    let first_report = support::block_on(first.stop()).expect("first stop");
    assert!(!first_report.killed);
    let second = support::block_on(manager.create(spec())).expect("second create");
    let second_report = support::block_on(second.stop()).expect("second stop");
    assert!(!second_report.killed);
    assert_eq!(slave.call_count("shutdown"), 2);
}

#[test]
fn stop_when_slave_gone() {
    let _serial = support::serial();
    let (ctx, clock) = support::ctx(43);
    let slave = Arc::new(ScriptedSlave::new());
    slave.with_shutdown_error(SandboxError::Rpc {
        code: "unavailable".to_string(),
        message: "the slave is gone".to_string(),
    });
    let driver = Arc::new(SimDriver::new(support::driver_id()));
    let substrate = driver.substrate();
    let (manager, _store) = support::simple_manager(ctx, driver, Arc::clone(&slave));
    let handle = support::block_on(manager.create(spec())).expect("create");
    let stopper = handle.clone();
    let task = execute(from_future(async move { stopper.stop().await }), None).expect("schedule");
    let mut attempts = 0;
    while slave.call_count("shutdown") == 0 && attempts < 10_000 {
        std::thread::yield_now();
        attempts += 1;
    }
    clock.advance(Duration::from_secs(6));
    let (result, _rest) = support::block_on(task.into_ready_future()).expect("ready");
    let report = result.expect("the failed Shutdown is not an error");
    assert!(report.killed);
    assert!(substrate.op_count(SubstrateOp::Terminate) >= 1);
}

#[test]
fn kill() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(44);
    let slave = Arc::new(ScriptedSlave::new());
    let driver = Arc::new(SimDriver::new(support::driver_id()));
    let substrate = driver.substrate();
    let (manager, _store) = support::simple_manager(ctx, driver, Arc::clone(&slave));
    let handle = support::block_on(manager.create(spec())).expect("create");
    let report = support::block_on(handle.kill()).expect("kill");
    assert!(report.killed);
    assert_eq!(substrate.op_count(SubstrateOp::Kill), 1);
    assert!(substrate.op_count(SubstrateOp::Cleanup) >= 1);
    assert_eq!(handle.info().state, SandboxState::Stopped);
}

#[test]
fn stop_on_manager_after_handle_stop() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(45);
    let slave = Arc::new(ScriptedSlave::new());
    let driver = Arc::new(SimDriver::new(support::driver_id()));
    let substrate = driver.substrate();
    slave.with_shutdown_exit(substrate);
    let (manager, _store) = support::simple_manager(ctx, driver, slave);
    let handle = support::block_on(manager.create(spec())).expect("create");
    let report = support::block_on(handle.stop()).expect("stop");
    let again = support::block_on(manager.stop(handle.id().clone())).expect("manager stop");
    assert_eq!(report, again);
}

#[test]
fn stop_of_a_creating_sandbox_refuses() {
    let _serial = support::serial();
    let (ctx, clock) = support::ctx(46);
    let slave = Arc::new(ScriptedSlave::new());
    slave.with_info_pending();
    let driver = Arc::new(SimDriver::new(support::driver_id()));
    let (manager, _store) = support::simple_manager(ctx, driver, slave);
    let mut stream = manager.create_with_progress(spec());
    let id = {
        // The first step adds the record in `Creating`.
        let mut attempts = 0;
        loop {
            match stream.next() {
                Some(foundation_core::valtron::Stream::Pending(_)) => break,
                Some(_) => {
                    attempts += 1;
                    assert!(attempts < 100);
                }
                None => panic!("the create ended"),
            }
        }
        let listed = support::block_on(manager.list()).expect("list");
        listed.first().expect("one record").id.clone()
    };
    let id = id.parse().expect("id");
    let error = support::expect_error(support::block_on(manager.stop(id)), "creating");
    assert!(matches!(error, SandboxError::SandboxStopped));
    // Let the create task reach its deadline, so it leaves no worker behind.
    clock.advance(Duration::from_secs(11));
    drop(stream);
    std::thread::yield_now();
}

/// A second stop of a dropped stop receives the report.
///
/// The stop work runs as a manager task. It completes the stop gate even when
/// the caller drops its future. A second stop therefore finishes with the
/// report, and the substrate stops (issues #1838, #2074).
#[test]
fn a_second_stop_of_a_dropped_stop_finishes() {
    let _serial = support::serial();
    let (ctx, clock) = support::ctx(45);
    let slave = Arc::new(ScriptedSlave::new());
    let driver = Arc::new(SimDriver::new(support::driver_id()));
    let substrate = driver.substrate();
    let (manager, _store) = support::simple_manager(ctx, driver, Arc::clone(&slave));
    let handle = support::block_on(manager.create(spec())).expect("create");
    let id = handle.id().clone();

    // Start the first stop and drop it after its Shutdown call. No substrate
    // exit is configured, so the stop waits for the grace deadline.
    let waker = futures::task::noop_waker();
    let mut context = Context::from_waker(&waker);
    let mut first = manager.stop(id.clone());
    for _ in 0..10_000 {
        if slave.call_count("shutdown") > 0 {
            break;
        }
        assert!(
            !first.as_mut().poll(&mut context).is_ready(),
            "the first stop finished before it was abandoned"
        );
        std::thread::yield_now();
    }
    assert!(
        slave.call_count("shutdown") > 0,
        "the first stop sends Shutdown"
    );
    drop(first);
    let id_text = id.to_string();
    let listed = support::block_on(manager.list()).expect("list");
    assert_eq!(
        listed
            .iter()
            .find(|info| info.id == id_text)
            .map(|info| info.state),
        Some(SandboxState::Stopping),
        "the abandoned stop leaves the record stopping"
    );

    // The manager task owns the stop. Past the grace deadline it forces the
    // substrate down, and the second stop reads the report.
    clock.advance(Duration::from_secs(6));
    let mut second = manager.stop(id);
    for _ in 0..10_000 {
        match second.as_mut().poll(&mut context) {
            Poll::Ready(result) => {
                let report = result.expect("the stop work completes the gate");
                assert!(report.killed);
                assert_eq!(handle.info().state, SandboxState::Stopped);
                assert!(substrate.op_count(SubstrateOp::Terminate) >= 1);
                return;
            }
            Poll::Pending => std::thread::yield_now(),
        }
    }
    panic!("the second stop did not finish");
}

/// A dropped stop future must not leave the substrate running.
///
/// The stop work runs as a manager task. It completes the stop gate and forces
/// the substrate down at the grace deadline even when the caller future is
/// dropped (issue #2074).
#[test]
fn dropped_stop_future_still_stops_the_substrate() {
    let _serial = support::serial();
    let (ctx, clock) = support::ctx(47);
    let slave = Arc::new(ScriptedSlave::new());
    let driver = Arc::new(SimDriver::new(support::driver_id()));
    let substrate = driver.substrate();
    // No `Shutdown` exit: the substrate stays up until the grace deadline.
    let (manager, _store) = support::simple_manager(ctx, driver, Arc::clone(&slave));
    let handle = support::block_on(manager.create(spec())).expect("create");

    // Start the stop, then drop its future before the substrate exits.
    let stopper = handle.clone();
    let mut stop = Box::pin(async move { stopper.stop().await });
    let waker = futures::task::noop_waker();
    let mut context = Context::from_waker(&waker);
    for _ in 0..10_000 {
        if slave.call_count("shutdown") > 0 {
            break;
        }
        assert!(
            !stop.as_mut().poll(&mut context).is_ready(),
            "the stop finished before the substrate exited"
        );
        std::thread::yield_now();
    }
    assert!(slave.call_count("shutdown") > 0, "the stop sends Shutdown");
    assert_eq!(handle.info().state, SandboxState::Stopping);
    drop(stop);

    // The manager task owns the stop. The grace deadline forces the substrate.
    clock.advance(Duration::from_secs(6));
    let mut attempts = 0;
    while handle.info().state != SandboxState::Stopped && attempts < 10_000 {
        std::thread::yield_now();
        attempts += 1;
    }
    assert_eq!(handle.info().state, SandboxState::Stopped);
    assert!(substrate.op_count(SubstrateOp::Terminate) >= 1);
    assert!(substrate.op_count(SubstrateOp::Cleanup) >= 1);
    assert!(support::block_on(manager.list()).expect("list").is_empty());

    // A later stop reads the stored report, so the record can stop it.
    let report = support::block_on(manager.stop(handle.id().clone())).expect("later stop");
    assert!(report.killed);
}

#[test]
fn published_guest_retries_unconfirmed_cleanup() {
    use foundation_sandbox::shared::control::{RecordStore, SandboxRecord};
    use foundation_sandbox::shared::driver::{SubstrateExit, SubstrateHandle};
    use foundation_sandbox::shared::error::SandboxResult;
    use foundation_sandbox::shared::ids::DriverId;
    use foundation_sandbox::shared::spec::{NetworkMode, PublishedTcpPort};
    use foundation_sandbox::shared::BoxFuture;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct RetryCleanup(AtomicUsize);

    impl SubstrateHandle for RetryCleanup {
        fn exited(&self) -> BoxFuture<'_, SubstrateExit> {
            Box::pin(std::future::pending())
        }

        fn terminate(&self, _: Duration) -> BoxFuture<'_, SandboxResult<SubstrateExit>> {
            panic!("published stop must confirm host resource cleanup")
        }

        fn kill(&self) -> BoxFuture<'_, SandboxResult<SubstrateExit>> {
            panic!("published kill must confirm host resource cleanup")
        }

        fn log_tail(&self, _: usize) -> BoxFuture<'_, Vec<u8>> {
            Box::pin(async { Vec::new() })
        }

        fn cleanup(&self) -> BoxFuture<'_, SandboxResult<()>> {
            let attempt = self.0.fetch_add(1, Ordering::SeqCst);
            Box::pin(async move {
                if attempt == 0 {
                    return Err(SandboxError::Io {
                        op: "cleanup".into(),
                        message: "guest exit is unconfirmed".into(),
                    }
                    .into());
                }
                Ok(())
            })
        }
    }

    let _serial = support::serial();
    let (ctx, _) = support::ctx(43);
    let driver = Arc::new(SimDriver::new(DriverId::Firecracker));
    let (manager, store) = support::simple_manager(ctx, driver, Arc::new(ScriptedSlave::new()));
    let mut settings = spec();
    settings.network = NetworkMode::Host;
    settings.published_tcp.push(PublishedTcpPort {
        host: "127.0.0.1:12345".parse().expect("host address"),
        guest_port: 8080,
    });
    let record = Arc::new(SandboxRecord::new(
        "aaaaaaaaaaaa".parse().expect("id"),
        DriverId::Firecracker,
        settings,
        0,
        None,
    ));
    let substrate = Arc::new(RetryCleanup(AtomicUsize::new(0)));
    {
        let mut state = record.state.lock().expect("state");
        state.state = SandboxState::Ready;
        state.substrate = Some(Arc::clone(&substrate) as Arc<dyn SubstrateHandle>);
    }
    manager.inner().insert(Arc::clone(&record));
    assert!(support::block_on(manager.kill(record.id.clone())).is_err());
    assert_eq!(
        support::block_on(store.list()).expect("stored records")[0].state,
        SandboxState::Stopping
    );
    assert!(
        support::block_on(manager.kill(record.id.clone()))
            .expect("retry")
            .killed
    );
    assert_eq!(substrate.0.load(Ordering::SeqCst), 2);
    assert!(support::block_on(store.list())
        .expect("stored records")
        .is_empty());
}
