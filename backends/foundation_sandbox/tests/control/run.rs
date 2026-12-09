//! The public create, execute, and cleanup operation.

use std::sync::Arc;

use foundation_sandbox::shared::command::{Command, ExecEvent, ExitStatus};
use foundation_sandbox::shared::control::run::{RunEnd, SandboxRun};
use foundation_sandbox::shared::control::testing::{spec, ScriptedSlave, SimDriver, SubstrateOp};
use foundation_sandbox::shared::control::SandboxProvider;
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::rpc::messages::ExecEventKind;
use futures::StreamExt as _;

use super::support;

// WHY: The caller needs the command stream and its exit before the run ends.
// WHAT: A nonzero exit remains available after the sandbox stops normally.
#[test]
fn run_streams_command_and_stops_after_exit() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(186);
    let slave = Arc::new(ScriptedSlave::new());
    slave.with_exec_events(vec![
        ExecEventKind::Started { pid: 42 },
        ExecEventKind::Stdout {
            data: b"hello".to_vec(),
        },
        ExecEventKind::Exit {
            code: Some(7),
            signal: None,
        },
    ]);
    let driver = Arc::new(SimDriver::new(support::driver_id()));
    slave.with_shutdown_exit(driver.substrate());
    let (manager, _store) = support::simple_manager(ctx, driver, Arc::clone(&slave));

    support::block_on(async {
        let run = SandboxRun::create(&manager, spec(), |_| {})
            .await
            .expect("create the run");
        let report = run
            .execute(Command::new(["prog"]), async |mut handle| {
                let mut events = handle.events();
                assert_eq!(
                    events.next().await.expect("output").expect("event"),
                    ExecEvent::Stdout(b"hello".to_vec())
                );
                let ExecEvent::Exit(status) = events.next().await.expect("exit").expect("event")
                else {
                    panic!("the command did not send its exit status");
                };
                RunEnd::Exited(status)
            })
            .await
            .expect("execute the command");
        assert!(matches!(report.end, RunEnd::Exited(status) if status == ExitStatus::code(7)));
        assert!(!report.cleanup.expect("stop the sandbox").killed);
        assert_eq!(slave.call_count("shutdown"), 1);
        assert!(manager.list().await.expect("list the sandboxes").is_empty());
    });
}

// WHY: A failed command startup must not leave the new sandbox running.
// WHAT: The operation reports the startup error and kills the sandbox once.
#[test]
fn run_kills_sandbox_when_exec_cannot_start() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(187);
    let slave = Arc::new(ScriptedSlave::new());
    slave.with_exec_error(SandboxError::Rpc {
        code: "unavailable".to_string(),
        message: "the command cannot start".to_string(),
    });
    let driver = Arc::new(SimDriver::new(support::driver_id()));
    let substrate = driver.substrate();
    let (manager, _store) = support::simple_manager(ctx, driver, slave);

    support::block_on(async {
        let run = SandboxRun::create(&manager, spec(), |_| {})
            .await
            .expect("create the run");
        let result = run
            .execute(Command::new(["prog"]), async |_| -> RunEnd<()> {
                panic!("the command stream did not open");
            })
            .await;
        let Err(failure) = result else {
            panic!("the run did not report the startup error");
        };
        assert!(failure
            .cause
            .to_string()
            .contains("the command cannot start"));
        assert!(failure.cleanup.expect("kill the sandbox").killed);
        assert_eq!(substrate.op_count(SubstrateOp::Kill), 1);
        assert!(manager.list().await.expect("list the sandboxes").is_empty());
    });
}

// WHY: An interrupted stream must release the sandbox without waiting for an exit.
// WHAT: The caller requests forced cleanup after reading one output event.
#[test]
fn run_kills_sandbox_when_caller_aborts() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(188);
    let slave = Arc::new(ScriptedSlave::new());
    slave.with_exec_events(vec![
        ExecEventKind::Started { pid: 42 },
        ExecEventKind::Stdout {
            data: b"partial".to_vec(),
        },
    ]);
    let driver = Arc::new(SimDriver::new(support::driver_id()));
    let substrate = driver.substrate();
    let (manager, _store) = support::simple_manager(ctx, driver, slave);

    support::block_on(async {
        let run = SandboxRun::create(&manager, spec(), |_| {})
            .await
            .expect("create the run");
        let report = run
            .execute(Command::new(["prog"]), async |mut handle| {
                let output = handle
                    .events()
                    .next()
                    .await
                    .expect("output")
                    .expect("event");
                RunEnd::Aborted(output)
            })
            .await
            .expect("execute the command");
        assert!(
            matches!(report.end, RunEnd::Aborted(ExecEvent::Stdout(data)) if data == b"partial")
        );
        assert!(report.cleanup.expect("kill the sandbox").killed);
        assert_eq!(substrate.op_count(SubstrateOp::Kill), 1);
        assert!(manager.list().await.expect("list the sandboxes").is_empty());
    });
}
