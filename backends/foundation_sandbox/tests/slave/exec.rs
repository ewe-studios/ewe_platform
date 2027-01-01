//! The execution scenarios: output, exit, signals and the end of the caller.

use std::sync::Arc;
use std::time::Duration;

use proptest::prelude::*;
use proptest::test_runner::RngSeed;

use foundation_sandbox::native::slave::exec::{check_executable, SessionTable};
use foundation_sandbox::shared::error::{SandboxError, SlaveErrorCode};
use foundation_sandbox::shared::ids::ExecId;
use foundation_sandbox::shared::rpc::messages::{ExecResultEvent, ExecSignalRequest};

use super::support::{
    drain, exec_request, exit_of, hex, limits, plain_prepare_work, process_exists, slave_code,
    started_pid, stderr_of, stdout_of, wait_until, SlaveProcess, TempDir,
};

/// Run a program and get its output and exit code.
#[test]
fn exec_echo() {
    let slave = SlaveProcess::start("exec-echo", None, 4);
    slave.prepare(&plain_prepare_work());
    let stream = slave
        .caller
        .exec(exec_request(&hex(10), &["/bin/echo", "hi"]))
        .expect("the program starts");
    let events = drain(stream);
    assert!(started_pid(&events) > 0);
    assert_eq!(stdout_of(&events), b"hi\n");
    assert_eq!(exit_of(&events), (Some(0), None));
    let seqs: Vec<u64> = events.iter().map(|event| event.seq).collect();
    assert_eq!(seqs, vec![0, 1, 2]);
}

/// A missing program does not start.
#[test]
fn exec_not_found() {
    let slave = SlaveProcess::start("exec-not-found", None, 4);
    slave.prepare(&plain_prepare_work());
    let error = slave
        .caller
        .exec_error(exec_request(&hex(11), &["/no/such/program"]));
    match error {
        foundation_sandbox::shared::error::SandboxError::SlaveError { code, errno, .. } => {
            assert_eq!(code, SlaveErrorCode::NotFound);
            assert_eq!(errno, Some(2));
        }
        other => panic!("not a slave error: {other:?}"),
    }
}

/// A file without an execute bit does not start.
#[test]
fn exec_not_executable() {
    let slave = SlaveProcess::start("exec-not-executable", None, 4);
    slave.prepare(&plain_prepare_work());
    let error = slave
        .caller
        .exec_error(exec_request(&hex(12), &["/etc/passwd"]));
    match error {
        foundation_sandbox::shared::error::SandboxError::SlaveError { code, errno, .. } => {
            assert_eq!(code, SlaveErrorCode::PermissionDenied);
            assert_eq!(errno, Some(13));
        }
        other => panic!("not a slave error: {other:?}"),
    }
}

/// Standard output and standard error stay separate.
#[test]
fn exec_stderr_is_separate() {
    let slave = SlaveProcess::start("exec-stderr", None, 4);
    slave.prepare(&plain_prepare_work());
    let stream = slave
        .caller
        .exec(exec_request(&hex(13), &["sh", "-c", "echo a; echo b >&2"]))
        .expect("the program starts");
    let events = drain(stream);
    assert_eq!(stdout_of(&events), b"a\n");
    assert_eq!(stderr_of(&events), b"b\n");
    assert_eq!(exit_of(&events), (Some(0), None));
}

/// The bytes of each stream are exactly what the program wrote.
#[test]
fn exec_output_is_exact() {
    let slave = SlaveProcess::start("exec-output-exact", None, 4);
    slave.prepare(&plain_prepare_work());
    let cases = [0_usize, 1, 7, 4095, 65536, 131_073];
    for (index, size) in cases.into_iter().enumerate() {
        let script = format!("yes a | head -c {size}; yes b | head -c {size} >&2");
        let stream = slave
            .caller
            .exec(exec_request(
                &hex(100 + index as u64),
                &["sh", "-c", &script],
            ))
            .expect("the program starts");
        let events = drain(stream);
        assert_eq!(
            stdout_of(&events),
            pattern(b"a\n", size),
            "stdout of {size}"
        );
        assert_eq!(
            stderr_of(&events),
            pattern(b"b\n", size),
            "stderr of {size}"
        );
        assert_eq!(exit_of(&events), (Some(0), None));
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        rng_seed: RngSeed::Fixed(0x5eed_0001),
        cases: 12,
        .. ProptestConfig::default()
    })]

    /// The `Stdout` bytes are exact for a generated size.
    #[test]
    fn exec_output_property(size in 0_usize..200_000) {
        let slave = SlaveProcess::start("exec-output-property", None, 4);
        slave.prepare(&plain_prepare_work());
        let script = format!("yes a | head -c {size}");
        let stream = slave
            .caller
            .exec(exec_request(&hex(200), &["sh", "-c", &script]))
            .expect("the program starts");
        let events = drain(stream);
        prop_assert_eq!(stdout_of(&events), pattern(b"a\n", size));
        prop_assert_eq!(exit_of(&events), (Some(0), None));
    }
}

/// A signal reaches the whole process group.
#[test]
fn signal_group() {
    let slave = SlaveProcess::start("signal-group", None, 4);
    slave.prepare(&plain_prepare_work());
    let stream = slave
        .caller
        .exec(exec_request(&hex(20), &["sh", "-c", "sleep 60 & wait"]))
        .expect("the program starts");
    let (events, stream) = super::support::take_events(stream, 1);
    let pid = started_pid(&events);
    slave
        .caller
        .exec_signal(ExecSignalRequest {
            exec_id: hex(20),
            signal: 9,
        })
        .expect("the signal is accepted");
    let events = drain(stream);
    assert_eq!(exit_of(&events), (None, Some(9)));
    wait_until(|| !process_exists(pid), Duration::from_secs(2));
}

/// A signal number outside 1 to 64 is refused.
#[test]
fn signal_bad_number() {
    let slave = SlaveProcess::start("signal-bad", None, 4);
    slave.prepare(&plain_prepare_work());
    let stream = slave
        .caller
        .exec(exec_request(&hex(21), &["sleep", "60"]))
        .expect("the program starts");
    for signal in [0_i32, 65] {
        let error = slave
            .caller
            .exec_signal(ExecSignalRequest {
                exec_id: hex(21),
                signal,
            })
            .expect_err("the signal number is refused");
        assert_eq!(
            slave_code(&error).map(|(code, _)| code),
            Some(SlaveErrorCode::BadRequest.to_string())
        );
    }
    // The program sleeps for a minute; dropping the stream kills its group.
    drop(stream);
}

/// A signal after the program ended is accepted and does nothing.
#[test]
fn signal_after_exit() {
    let slave = SlaveProcess::start("signal-after", None, 4);
    slave.prepare(&plain_prepare_work());
    let stream = slave
        .caller
        .exec(exec_request(&hex(22), &["true"]))
        .expect("the program starts");
    let events = drain(stream);
    assert_eq!(exit_of(&events), (Some(0), None));
    slave
        .caller
        .exec_signal(ExecSignalRequest {
            exec_id: hex(22),
            signal: 15,
        })
        .expect("the signal is accepted");
}

/// The guest terminates a command with a deadline while the caller stays connected.
#[test]
fn exec_deadline_ends_the_process() {
    let slave = SlaveProcess::start("exec-deadline", None, 4);
    slave.prepare(&plain_prepare_work());
    let mut request = exec_request(&hex(25), &["/bin/sleep", "3"]);
    request.timeout_ms = Some(100);
    let stream = slave.caller.exec(request).expect("the program starts");
    let (events, mut stream) = super::support::take_events(stream, 1);
    let pid = started_pid(&events);
    let error = super::support::block_on(async move {
        stream.receive().await.expect_err("the command expires")
    });
    assert!(matches!(
        SandboxError::from_connect(error.current_context()),
        SandboxError::ExecTimeout
    ));
    wait_until(|| !process_exists(pid), Duration::from_secs(2));
}

/// A lost caller kills the program.
#[test]
fn stream_drop_kills() {
    let slave = SlaveProcess::start("stream-drop", None, 4);
    slave.prepare(&plain_prepare_work());
    let stream = slave
        .caller
        .exec(exec_request(&hex(30), &["sleep", "60"]))
        .expect("the program starts");
    let pid = {
        let (events, stream) = super::support::take_events(stream, 1);
        let pid = started_pid(&events);
        drop(stream);
        pid
    };
    wait_until(|| !process_exists(pid), Duration::from_secs(1));
    // The identifier is free again.
    let stream = slave
        .caller
        .exec(exec_request(&hex(30), &["true"]))
        .expect("the identifier is free");
    let _ = drain(stream);
}

/// The pending cancellation prevents the normal launch closure from running.
#[test]
fn pending_cancellation_prevents_launch() {
    let sessions = Arc::new(SessionTable::new());
    let id = hex(83).parse::<ExecId>().expect("an execution identifier");
    let reservation = sessions
        .reserve(id.clone(), 1, true)
        .expect("the reservation");

    for _ in 0..2 {
        assert!(sessions.signal(&id, libc::SIGKILL).expect("cancellation"));
    }
    let error = reservation
        .launch(|| panic!("a cancelled invocation must not launch"))
        .err()
        .expect("the cancellation prevents launch");
    assert!(matches!(
        error.current_context(),
        SandboxError::SlaveError {
            code: SlaveErrorCode::SpawnFailed,
            ..
        }
    ));

    drop(reservation);
    assert!(sessions.is_empty());
    assert!(sessions.is_recently_finished(&id));
}

/// A response disconnect preserves an accepted background command and its output pipes.
#[test]
fn background_command_survives_disconnect() {
    let dir = TempDir::new("background-continued");
    let marker = dir.join("completed");
    let slave = SlaveProcess::start("background-disconnect", None, 4);
    slave.prepare(&plain_prepare_work());
    let script = "sleep 1; printf '%064000d' 0; touch \"$1\"";
    let mut request = exec_request(
        &hex(78),
        &[
            "/bin/sh",
            "-ec",
            script,
            "sh",
            marker.to_str().expect("marker path"),
        ],
    );
    request.background = true;
    let stream = slave.caller.exec(request).expect("the invocation starts");
    let (_, stream) = super::support::take_events(stream, 1);
    drop(stream);
    wait_until(|| marker.is_file(), Duration::from_secs(5));
}

/// See the [background command guide](../../docs/guides/local/how-to-check-background-command-deadlines.md).
#[test]
fn background_command_keeps_its_execution_budget_after_request_deadline() {
    use std::os::unix::fs::PermissionsExt;

    use super::support::{plain_prepare, Caller};

    let dir = TempDir::new("background-deadline");
    let slave = SlaveProcess::start("background-deadline", None, 4);
    slave.prepare(&plain_prepare(dir.path().to_str().expect("work directory")));
    assert_eq!(
        std::fs::metadata(slave.socket_path())
            .expect("the owner socket exists")
            .permissions()
            .mode()
            & 0o777,
        0o600
    );

    let execution_budget = Duration::from_secs(20);
    let mut request = exec_request(
        &hex(84),
        &[
            "/bin/sh",
            "-ec",
            "while [ ! -f release ]; do sleep 0.05; done; \
             printf 'owner stdout'; printf 'owner stderr' >&2; \
             printf 'completed\\n' > result.tmp; mv result.tmp result; exit 19",
        ],
    );
    request.background = true;
    request.timeout_ms = Some(
        execution_budget
            .as_millis()
            .try_into()
            .expect("test budget"),
    );

    expect_background_request_deadline(slave.socket_path(), request);
    assert!(
        !dir.join("result").exists(),
        "the test still holds the command"
    );

    let owner = Caller::connect(slave.socket_path());
    assert_eq!(
        owner.exec_result(hex(84)).unwrap(),
        [ExecResultEvent::Running]
    );
    let events = drain(
        owner
            .exec(exec_request(&hex(85), &["/bin/sh", "-c", "exit 7"]))
            .expect("the owner starts a separate command"),
    );
    assert_eq!(exit_of(&events), (Some(7), None));
    std::fs::write(dir.join("release"), []).expect("release the background command");
    wait_until(|| dir.join("result").is_file(), Duration::from_secs(5));
    let chunks = owner
        .file_read("result")
        .expect("the owner reads the saved result");
    let actual: Vec<u8> = chunks.into_iter().flat_map(|chunk| chunk.data).collect();
    assert_eq!(actual, b"completed\n");

    let mut retained = Vec::new();
    wait_until(
        || {
            retained = owner
                .exec_result(hex(84))
                .expect("read the original result");
            matches!(retained.last(), Some(ExecResultEvent::Finished { .. }))
        },
        Duration::from_secs(5),
    );
    assert_eq!(
        retained.last(),
        Some(&ExecResultEvent::Finished {
            code: Some(19),
            signal: None,
            timed_out: false,
            truncated: false,
        }),
    );
    let stdout: Vec<_> = retained
        .iter()
        .filter_map(|event| match event {
            ExecResultEvent::Stdout { data } => Some(data.as_slice()),
            _ => None,
        })
        .flatten()
        .copied()
        .collect();
    let stderr: Vec<_> = retained
        .iter()
        .filter_map(|event| match event {
            ExecResultEvent::Stderr { data } => Some(data.as_slice()),
            _ => None,
        })
        .flatten()
        .copied()
        .collect();
    assert_eq!(stdout, b"owner stdout");
    assert_eq!(stderr, b"owner stderr");
    assert_concurrent_background_result_reads(slave.socket_path(), hex(84), &retained);
}

fn assert_concurrent_background_result_reads(
    socket: &std::path::Path,
    id: String,
    expected: &[ExecResultEvent],
) {
    use super::support::{block_on, Caller};

    let first = Caller::connect(socket);
    let second = Caller::connect(socket);
    let (first, second) = block_on(async move {
        futures::join!(
            first.exec_result_async(id.clone()),
            second.exec_result_async(id),
        )
    });
    assert_eq!(first.unwrap(), expected);
    assert_eq!(second.unwrap(), expected);
}

fn expect_background_request_deadline(
    socket: &std::path::Path,
    request: foundation_sandbox::shared::rpc::messages::ExecRequest,
) {
    use foundation_connectrpc::shared::transport::Transport;
    use foundation_connectrpc::{ClientOptions, Code, H1Transport, Request, RpcCtx};
    use foundation_netio::HttpClientBuilder;
    use foundation_sandbox::shared::rpc::SlaveServiceClient;

    use super::support::block_on;

    let transport: Arc<dyn Transport> = Arc::new(H1Transport::new(
        HttpClientBuilder::new()
            .unix_socket(socket)
            .read_timeout(Duration::from_secs(10))
            .build(),
    ));
    let client = SlaveServiceClient::new(
        transport,
        "http://slave.local",
        ClientOptions::new().with_codec("json"),
    )
    .expect("build the deadline client");

    let request_budget = Duration::from_secs(2);
    let deadline_call = block_on(async move {
        let mut stream = client
            .exec(
                RpcCtx::background().with_deadline(request_budget),
                Request::new(request),
            )
            .await
            .expect("the owner opens the invocation");
        let started = stream
            .receive()
            .await
            .expect("receive acceptance")
            .expect("started event");
        assert!(
            started_pid(&[started]) > 0,
            "the slave accepted the command"
        );
        stream
            .receive()
            .await
            .expect_err("the request expires while the command waits")
    });
    assert_eq!(
        deadline_call.current_context().code(),
        Code::DeadlineExceeded
    );
}

/// See the [background command guide](../../docs/guides/local/how-to-check-background-command-deadlines.md).
#[test]
fn background_result_reports_truncation_and_expiry() {
    let slave = SlaveProcess::start("background-result-limit", None, 4);
    let mut prepare = plain_prepare_work();
    prepare.limits.background_result_max_bytes = 128;
    prepare.limits.background_result_retention_ms = 1_000;
    slave.prepare(&prepare);
    let id = hex(86);
    let mut request = exec_request(&id, &["/bin/sh", "-c", "printf '%01000d' 0; exit 9"]);
    request.background = true;
    let events = drain(
        slave
            .caller
            .exec(request)
            .expect("start background command"),
    );
    assert_eq!(stdout_of(&events).len(), 1_000);
    assert_eq!(exit_of(&events), (Some(9), None));

    let retained = slave
        .caller
        .exec_result(id.clone())
        .expect("read retained result");
    assert!(matches!(
        retained.as_slice(),
        [ExecResultEvent::Stdout { data }, ExecResultEvent::Finished {
            code: Some(9), signal: None, timed_out: false, truncated: true,
        }] if !data.is_empty() && data.len() <= 128
    ));
    wait_until(
        || slave.caller.exec_result(id.clone()).unwrap() == [ExecResultEvent::Expired],
        Duration::from_secs(5),
    );
}

/// See the [background command guide](../../docs/guides/local/how-to-check-background-command-deadlines.md).
#[test]
fn background_result_retains_its_owner_through_a_new_host_connection() {
    use foundation_connectrpc::Code;
    use foundation_sandbox::shared::rpc::messages::ExecInputRequest;

    use super::support::{plain_prepare, Caller};

    let directory = TempDir::new("background-owner");
    let slave = SlaveProcess::start("background-owner", None, 4);
    slave.prepare(&plain_prepare(directory.path().to_str().unwrap()));
    let id = hex(87);
    let original = Caller::connect_owned(slave.socket_path(), "fixture-owner");
    let mut request = exec_request(
        &id,
        &[
            "/bin/sh",
            "-c",
            "while [ ! -f release ]; do sleep 0.05; done; printf 'owner only'; exit 16",
        ],
    );
    request.background = true;
    request.stdin = true;
    let (_, stream) = super::support::take_events(original.exec(request).unwrap(), 1);
    drop(stream);
    drop(original);

    let foreign = Caller::connect_owned(slave.socket_path(), "fixture-foreign");
    assert_eq!(
        foreign
            .exec_result(id.clone())
            .unwrap_err()
            .current_context()
            .code(),
        Code::Unauthenticated
    );
    assert_eq!(
        foreign
            .exec_input(ExecInputRequest {
                exec_id: id.clone(),
                seq: 0,
                data: b"x".to_vec(),
                eof: false
            })
            .unwrap_err()
            .current_context()
            .code(),
        Code::Unauthenticated
    );
    assert_eq!(
        foreign
            .exec_signal(ExecSignalRequest {
                exec_id: id.clone(),
                signal: libc::SIGKILL
            })
            .unwrap_err()
            .current_context()
            .code(),
        Code::Unauthenticated
    );

    let owner = Caller::connect_owned(slave.socket_path(), "fixture-owner");
    assert_eq!(
        owner.exec_result(id.clone()).unwrap(),
        [ExecResultEvent::Running]
    );
    std::fs::write(directory.join("release"), []).unwrap();
    let mut events = Vec::new();
    wait_until(
        || {
            events = owner.exec_result(id.clone()).unwrap();
            matches!(events.last(), Some(ExecResultEvent::Finished { .. }))
        },
        Duration::from_secs(5),
    );
    assert_eq!(
        events,
        [
            ExecResultEvent::Stdout {
                data: b"owner only".to_vec()
            },
            ExecResultEvent::Finished {
                code: Some(16),
                signal: None,
                timed_out: false,
                truncated: false
            },
        ]
    );
    assert_eq!(
        foreign
            .exec_result(id.clone())
            .unwrap_err()
            .current_context()
            .code(),
        Code::Unauthenticated
    );
    assert_eq!(owner.exec_result(id.clone()).unwrap(), events);

    drop(slave);
    let replacement = SlaveProcess::start("background-owner-replacement", None, 4);
    replacement.prepare(&plain_prepare_work());
    let owner = Caller::connect_owned(replacement.socket_path(), "fixture-owner");
    assert_eq!(
        owner.exec_result(id).unwrap_err().current_context().code(),
        Code::NotFound
    );
}

/// An explicit cancellation uses the selected invocation in this guest.
#[test]
fn background_cancellation_keeps_the_other_command_running() {
    let slave = SlaveProcess::start("background-cancel", None, 4);
    slave.prepare(&plain_prepare_work());
    let selected = hex(79);
    let mut request = exec_request(&selected, &["/bin/sh", "-ec", "sleep 60 & echo $!; wait"]);
    request.background = true;
    let stream = slave.caller.exec(request).expect("the selected invocation");
    let (events, stream) = super::support::take_events(stream, 2);
    let selected_pid = started_pid(&events);
    let child_pid = String::from_utf8(stdout_of(&events))
        .expect("shell prints a process identifier")
        .trim()
        .parse()
        .expect("the descendant's identifier");

    let other = slave
        .caller
        .exec(exec_request(&hex(80), &["sleep", "60"]))
        .expect("the independent invocation");
    let (events, other) = super::support::take_events(other, 1);
    let other_pid = started_pid(&events);

    for _ in 0..2 {
        slave
            .caller
            .exec_signal(ExecSignalRequest {
                exec_id: selected.clone(),
                signal: libc::SIGKILL,
            })
            .expect("the cancellation is accepted");
    }
    assert_eq!(exit_of(&drain(stream)), (None, Some(libc::SIGKILL)));
    let result = slave
        .caller
        .exec_result(selected)
        .expect("read the cancelled command result");
    assert_eq!(
        result.last(),
        Some(&ExecResultEvent::Finished {
            code: None,
            signal: Some(libc::SIGKILL),
            timed_out: false,
            truncated: false,
        }),
    );
    wait_until(
        || !process_exists(selected_pid) && !process_exists(child_pid),
        Duration::from_secs(2),
    );
    assert!(process_exists(other_pid));
    drop(other);
}

struct ReleaseGate(std::path::PathBuf);

impl Drop for ReleaseGate {
    fn drop(&mut self) {
        if let Err(error) = std::fs::write(&self.0, []) {
            eprintln!("Cannot release the test gate: {error}");
        }
    }
}

/// See the [background command guide](../../docs/guides/local/how-to-check-background-command-deadlines.md).
#[cfg(feature = "testing")]
#[test]
fn background_cancellation_during_launch_reaps_the_child() {
    use super::support::{plain_prepare, Caller};

    let dir = TempDir::new("background-launch-race");
    let slave = SlaveProcess::start_with_launch_gate(dir.path());
    slave.prepare(&plain_prepare(dir.path().to_str().unwrap()));

    let id = hex(92);
    let mut request = exec_request(&id, &["/bin/sleep", "60"]);
    request.background = true;
    request.timeout_ms = Some(20_000);
    let client = Caller::connect(slave.socket_path());
    let signaler = Caller::connect(slave.socket_path());
    let release = ReleaseGate(dir.join("release-launch"));
    let marker = dir.join("child-pid");
    super::support::block_on(async move {
        let invocation = async {
            let mut stream = client.exec_async(request).await.unwrap();
            let mut events = Vec::new();
            while let Some(event) = stream.receive().await.unwrap() {
                events.push(event);
            }
            events
        };
        let cancel = async {
            let ctx = foundation_context::Ctx::host();
            let clock = ctx.clock();
            let deadline = clock.now() + Duration::from_secs(5);
            while !marker.is_file() {
                assert!(
                    clock.now() < deadline,
                    "the guest must publish the launch marker"
                );
                foundation_core::valtron::timer::sleep_until(
                    clock.now() + Duration::from_millis(5),
                    &ctx,
                )
                .await;
            }
            let pid = std::fs::read_to_string(marker).unwrap().parse().unwrap();
            assert!(
                process_exists(pid),
                "the guest has installed a live process"
            );
            assert_eq!(
                signaler.exec_result_async(id.clone()).await.unwrap(),
                [ExecResultEvent::Running]
            );
            signaler
                .exec_signal_async(ExecSignalRequest {
                    exec_id: id.clone(),
                    signal: libc::SIGKILL,
                })
                .await
                .expect("cancel the invocation while the launch reply is held");
            let deadline = clock.now() + Duration::from_secs(2);
            while process_exists(pid) {
                assert!(clock.now() < deadline, "the guest must reap the process");
                foundation_core::valtron::timer::sleep_until(
                    clock.now() + Duration::from_millis(5),
                    &ctx,
                )
                .await;
            }
            drop(release);
            pid
        };
        let (events, pid) = futures::join!(invocation, cancel);
        assert_eq!(started_pid(&events), pid);
        assert_eq!(exit_of(&events), (None, Some(libc::SIGKILL)));
        assert_eq!(
            signaler.exec_result_async(id.clone()).await.unwrap(),
            [ExecResultEvent::Finished {
                code: None,
                signal: Some(libc::SIGKILL),
                timed_out: false,
                truncated: false,
            }]
        );
    });
}

/// See the [background command guide](../../docs/guides/local/how-to-check-background-command-deadlines.md).
#[test]
fn background_cancellation_during_terminal_drain_preserves_normal_exit() {
    use super::support::{plain_prepare, take_events};

    let dir = TempDir::new("background-terminal-race");
    let slave = SlaveProcess::start("background-terminal-race", None, 4);
    let release = ReleaseGate(dir.join("release-output"));
    let mut prepare = plain_prepare(dir.path().to_str().unwrap());
    prepare.limits.output_drain_timeout_ms = 10_000;
    slave.prepare(&prepare);
    let id = hex(93);
    let mut request = exec_request(
        &id,
        &[
            "/bin/sh",
            "-c",
            "(printf holding; while [ ! -f release-output ]; do sleep 0.02; done) & exit 23",
        ],
    );
    request.background = true;
    request.timeout_ms = Some(20_000);
    let stream = slave
        .caller
        .exec(request)
        .expect("start the background command");
    let (mut events, stream) = take_events(stream, 2);
    let pid = started_pid(&events);
    assert_eq!(stdout_of(&events), b"holding");
    wait_until(|| !process_exists(pid), Duration::from_secs(2));
    assert_eq!(
        slave.caller.exec_result(id.clone()).unwrap(),
        [ExecResultEvent::Running]
    );

    slave
        .caller
        .exec_signal(ExecSignalRequest {
            exec_id: id.clone(),
            signal: libc::SIGKILL,
        })
        .expect("the signal arrives before the terminal result");
    drop(release);
    events.extend(drain(stream));
    assert_eq!(exit_of(&events), (Some(23), None));
    let retained = [
        ExecResultEvent::Stdout {
            data: b"holding".to_vec(),
        },
        ExecResultEvent::Finished {
            code: Some(23),
            signal: None,
            timed_out: false,
            truncated: false,
        },
    ];
    assert_eq!(slave.caller.exec_result(id.clone()).unwrap(), retained);
    assert_eq!(slave.caller.exec_result(id).unwrap(), retained);
}

/// Completion preserves the exit event when cancellation arrives afterward.
#[test]
fn background_completion_keeps_its_exit_and_identifier() {
    let slave = SlaveProcess::start("background-completed", None, 4);
    slave.prepare(&plain_prepare_work());
    let id = hex(81);
    let mut request = exec_request(&id, &["/bin/sh", "-c", "exit 7"]);
    request.background = true;
    let events = drain(slave.caller.exec(request.clone()).expect("the invocation"));
    assert_eq!(exit_of(&events), (Some(7), None));

    for _ in 0..2 {
        slave
            .caller
            .exec_signal(ExecSignalRequest {
                exec_id: id.clone(),
                signal: libc::SIGKILL,
            })
            .expect("a completed invocation acknowledges cancellation");
    }
    let error = slave.caller.exec_error(request);
    assert!(matches!(
        error,
        SandboxError::SlaveError {
            code: SlaveErrorCode::AlreadyExists,
            ..
        }
    ));
}

/// An invocation identifier has scope only inside its own sandbox.
#[test]
fn background_cancellation_cannot_cross_sandbox_boundaries() {
    let first = SlaveProcess::start("background-owner", None, 4);
    first.prepare(&plain_prepare_work());
    let second = SlaveProcess::start("background-foreign", None, 4);
    second.prepare(&plain_prepare_work());
    let id = hex(82);
    let mut request = exec_request(&id, &["sleep", "60"]);
    request.background = true;
    let stream = first.caller.exec(request).expect("the owner's invocation");
    let (events, stream) = super::support::take_events(stream, 1);
    let pid = started_pid(&events);
    let cancellation = ExecSignalRequest {
        exec_id: id,
        signal: libc::SIGKILL,
    };

    let error = second
        .caller
        .exec_signal(cancellation.clone())
        .expect_err("a different sandbox rejects the invocation");
    assert_eq!(
        slave_code(&error),
        Some((SlaveErrorCode::NotFound.to_string(), None))
    );
    assert!(process_exists(pid));

    first
        .caller
        .exec_signal(cancellation)
        .expect("the owner can cancel");
    assert_eq!(exit_of(&drain(stream)), (None, Some(libc::SIGKILL)));
}

/// The identifier is free after the program ended.
#[test]
fn exec_id_reuse_after_end() {
    let slave = SlaveProcess::start("exec-id-reuse", None, 4);
    slave.prepare(&plain_prepare_work());
    let events = drain(
        slave
            .caller
            .exec(exec_request(&hex(31), &["true"]))
            .expect("the first run"),
    );
    assert_eq!(exit_of(&events), (Some(0), None));
    let events = drain(
        slave
            .caller
            .exec(exec_request(&hex(31), &["true"]))
            .expect("the second run"),
    );
    assert_eq!(exit_of(&events), (Some(0), None));
}

/// Two sessions with one identifier never run at the same time.
#[test]
fn exec_id_conflict() {
    let slave = SlaveProcess::start("exec-id-conflict", None, 4);
    slave.prepare(&plain_prepare_work());
    let stream = slave
        .caller
        .exec(exec_request(&hex(32), &["sleep", "60"]))
        .expect("the first run");
    let error = slave.caller.exec_error(exec_request(&hex(32), &["true"]));
    assert!(matches!(
        error,
        foundation_sandbox::shared::error::SandboxError::SlaveError {
            code: SlaveErrorCode::AlreadyExists,
            ..
        }
    ));
    drop(stream);
}

/// A background child does not hold the exit.
#[test]
fn drain_timeout() {
    let slave = SlaveProcess::start("drain-timeout", None, 4);
    let mut prepare = plain_prepare_work();
    prepare.limits.output_drain_timeout_ms = 500;
    slave.prepare(&prepare);
    let clock = foundation_context::Ctx::host();
    let start = clock.clock().now();
    let stream = slave
        .caller
        .exec(exec_request(&hex(40), &["sh", "-c", "sleep 30 & echo x"]))
        .expect("the program starts");
    let events = drain(stream);
    let elapsed = clock.clock().now().saturating_duration_since(start);
    assert!(
        elapsed < Duration::from_secs(2),
        "the Exit event took {elapsed:?}"
    );
    assert_eq!(stdout_of(&events), b"x\n");
    assert_eq!(exit_of(&events), (Some(0), None));
}

/// A slow reader loses nothing.
#[test]
fn slow_reader_exact() {
    let slave = SlaveProcess::start("slow-reader", None, 4);
    slave.prepare(&plain_prepare_work());
    let mut stream = slave
        .caller
        .exec(exec_request(
            &hex(41),
            &["head", "-c", "1048576", "/dev/zero"],
        ))
        .expect("the program starts");
    let mut total = 0_usize;
    let mut events = Vec::new();
    loop {
        std::thread::sleep(Duration::from_millis(50));
        let (next, rest) = super::support::take_events(stream, 1);
        stream = rest;
        if next.is_empty() {
            break;
        }
        total += stdout_of(&next).len();
        events.extend(next);
        if total >= 1_048_576 {
            let rest = drain(stream);
            total += stdout_of(&rest).len();
            events.extend(rest);
            break;
        }
    }
    assert_eq!(total, 1_048_576);
    assert_eq!(exit_of(&events), (Some(0), None));
}

/// Too many sessions are refused.
#[test]
fn too_many_sessions() {
    let slave = SlaveProcess::start("too-many", None, 4);
    let mut prepare = plain_prepare_work();
    prepare.limits = limits();
    prepare.limits.max_exec_sessions = 2;
    slave.prepare(&prepare);
    let first = slave
        .caller
        .exec(exec_request(&hex(50), &["sleep", "60"]))
        .expect("the first session");
    let second = slave
        .caller
        .exec(exec_request(&hex(51), &["sleep", "60"]))
        .expect("the second session");
    let error = slave.caller.exec_error(exec_request(&hex(52), &["true"]));
    assert_eq!(
        error,
        foundation_sandbox::shared::error::SandboxError::TooManySessions
    );
    // The two sessions continue.
    let (events, _) = super::support::take_events(first, 1);
    assert!(started_pid(&events) > 0);
    let (events, _) = super::support::take_events(second, 1);
    assert!(started_pid(&events) > 0);
}

/// A guest program that an absolute link names resolves inside the guest root.
///
/// A distribution such as Alpine names an applet by an absolute link
/// (`/bin/echo -> /bin/busybox`). A host open would resolve that link against
/// the host root and report a missing program (issue #1445).
#[test]
fn a_guest_absolute_link_resolves_inside_the_root() {
    use std::os::unix::fs::PermissionsExt as _;

    let root = TempDir::new("exec-link");
    let bin = root.join("bin");
    std::fs::create_dir_all(&bin).expect("the guest bin directory");
    let tool = bin.join("guest-tool");
    std::fs::write(&tool, b"#!/bin/true\n").expect("the guest program");
    std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755))
        .expect("the execute bit");
    let link = bin.join("echo");
    std::os::unix::fs::symlink("/bin/guest-tool", &link).expect("the guest link");

    check_executable(root.path(), "/bin/echo").expect("the guest link resolves inside the root");
}

/// A link that leaves the guest root cannot name a host program.
///
/// With `RESOLVE_IN_ROOT`, a `..` path stays inside the root. The test makes a
/// link that would reach the host `/bin/sh` under a plain open, and checks
/// that the guest path is refused with a typed error (issue #1445).
#[test]
fn a_link_that_leaves_the_guest_root_is_refused() {
    let root = TempDir::new("exec-escape");
    let bin = root.join("bin");
    std::fs::create_dir_all(&bin).expect("the guest bin directory");
    std::os::unix::fs::symlink("../../../../../../bin/sh", bin.join("escape"))
        .expect("the escaping link");

    let error = check_executable(root.path(), "/bin/escape").expect_err("the escape is refused");
    match error.current_context() {
        SandboxError::SlaveError { code, .. } => assert!(
            matches!(
                code,
                SlaveErrorCode::NotFound | SlaveErrorCode::PermissionDenied
            ),
            "the escape gives a typed refusal, not {code}"
        ),
        other => panic!("the escape gives an unexpected error: {other:?}"),
    }
}

/// The bytes of `pattern` repeated to `size` bytes.
fn pattern(pattern: &[u8], size: usize) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(size);
    while bytes.len() < size {
        let take = (size - bytes.len()).min(pattern.len());
        bytes.extend_from_slice(&pattern[..take]);
    }
    bytes
}
