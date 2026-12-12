//! The `SandboxService` server and client on a real socket (feature 06).
//!
//! These tests use the simulation driver and the scripted slave of feature 02,
//! so they need no microVM. They prove invariants I1, I2, I3 and I4 and the two
//! fault rows of a Unix domain socket.
#![allow(
    clippy::assert_is_empty,
    reason = "the test reads clearer as an empty check on the listed sandboxes"
)]

#[cfg(feature = "workload-delivery")]
mod workload_cancel;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use foundation_context::Ctx;
use foundation_core::env;
use foundation_http::ShutdownSignal;

use foundation_sandbox::native::connect::ConnectAddr;
use foundation_sandbox::native::serve::{ServeConfig, ServeError, bind_control, serve_bound};
use foundation_sandbox::shared::Secret;
use foundation_sandbox::shared::command::{Command, ExecEvent, ExitStatus};
use foundation_sandbox::shared::control::testing::{
    ScriptedSlave, SimDriver, in_memory_connector, spec,
};
use foundation_sandbox::shared::control::{
    ManagerConfig, MemoryRecordStore, SandboxManager, SandboxProvider, SandboxRpcClient,
};
use foundation_sandbox::shared::driver::SandboxDriver;
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::ids::{DriverId, SandboxId};
use foundation_sandbox::shared::limits::SandboxLimits;
use foundation_sandbox::shared::listen::ListenAddress;
use foundation_sandbox::shared::rpc::messages::ExecEventKind;
use futures::StreamExt;

/// A socket file that this test removes on drop.
struct SocketPath(PathBuf);

impl SocketPath {
    /// A short path below `/tmp`, because the kernel caps the path length.
    fn new(tag: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        Self(PathBuf::from(format!(
            "/tmp/ewe-f06-{tag}-{}-{id}.sock",
            std::process::id()
        )))
    }
}

impl Drop for SocketPath {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// A context with the host clock and the host environment.
///
/// These tests run a real socket and a real server thread, so its keep-alive
/// and drain timers follow real time. A simulated clock that no thread
/// advances does not fit a server that waits on a real connection.
fn ctx(_seed: u64) -> Ctx {
    crate::pool::pool();
    let ctx = Ctx::host();
    let env = env::system(&ctx).expect("the host environment builds");
    ctx.store(env);
    ctx
}

/// The time a serve test may take before the watchdog fails it.
const WATCHDOG: Duration = Duration::from_secs(30);

/// Runs `body` on this test thread and fails the run when it hangs.
///
/// A hung test otherwise holds the continuous integration (CI) runner until
/// the job is cancelled (issue #1104). The body stays on the test thread, so
/// the test pool lease and the serial guard stay on one thread. A body on a
/// second thread waits for that pool and looks hung (issue #1498). The timer
/// thread exits the whole test binary when the body does not finish.
fn with_watchdog(body: impl FnOnce()) {
    let (sender, receiver) = std::sync::mpsc::channel();
    let watchdog = std::thread::spawn(move || {
        if receiver.recv_timeout(WATCHDOG).is_err() {
            eprintln!(
                "watchdog: the serve test did not finish within {WATCHDOG:?}; \
                 exiting to fail the job (issue #1104)"
            );
            std::process::exit(101);
        }
    });
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(body));
    let _ = sender.send(());
    let _ = watchdog.join();
    if let Err(payload) = result {
        std::panic::resume_unwind(payload);
    }
}

/// A manager over one simulation driver and a scripted slave.
fn manager(ctx: &Ctx, driver: SimDriver, slave: Arc<ScriptedSlave>) -> Arc<SandboxManager> {
    Arc::new(SandboxManager::new(
        ctx.clone(),
        vec![Arc::new(driver) as Arc<dyn SandboxDriver>],
        in_memory_connector(slave),
        Arc::new(MemoryRecordStore::default()),
        ManagerConfig::default(),
    ))
}

/// The limits of these tests.
///
/// A loaded continuous integration (CI) runner must not turn a local call into
/// a deadline error. The call deadline stays below the 30 s watchdog, so a
/// hung call fails its test with a clear deadline error (issue #1498).
fn client_limits() -> SandboxLimits {
    SandboxLimits::default().with_rpc_timeout(Duration::from_secs(20))
}

/// Starts the server on `bound` and returns its thread.
fn serve(
    ctx: Ctx,
    control: Arc<dyn SandboxProvider>,
    bound: foundation_sandbox::native::serve::Bound,
    auth: Option<Secret>,
) -> std::thread::JoinHandle<()> {
    let limits = client_limits();
    std::thread::spawn(move || serve_bound(ctx, control, &bound, auth, &limits))
}

#[test]
fn rpc_parity_uds() {
    let _serial = crate::control::support::serial();
    let ctx = ctx(80);
    let slave = Arc::new(ScriptedSlave::new());
    let driver = SimDriver::new(DriverId::Firecracker);
    // A stop must not wait the whole shutdown grace: the driver's substrate
    // exits at once when the slave receives `Shutdown`.
    slave.with_shutdown_exit(driver.substrate());
    slave.with_exec_events(vec![
        ExecEventKind::Started { pid: 7 },
        ExecEventKind::Stdout {
            data: b"hi\n".to_vec(),
        },
        ExecEventKind::Exit {
            code: Some(0),
            signal: None,
        },
    ]);
    let manager = manager(&ctx, driver, Arc::clone(&slave));
    let socket = SocketPath::new("parity");
    let shutdown = Arc::new(ShutdownSignal::new());
    let listen = ListenAddress::Unix {
        path: socket.0.clone(),
    };
    let bound = bind_control(&listen, Arc::clone(&shutdown), &ServeConfig::default())
        .expect("the Unix listener binds");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = std::fs::metadata(&socket.0)
            .expect("the socket file")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "invariant I4: the socket file has mode 0600");
    }
    let control: Arc<dyn SandboxProvider> = Arc::clone(&manager) as Arc<dyn SandboxProvider>;
    let server = serve(ctx.clone(), control, bound, None);

    let limits = client_limits();
    let client = SandboxRpcClient::connect(
        ctx.clone(),
        ConnectAddr::Unix(socket.0.clone()),
        limits.clone(),
    )
    .expect("the client connects");
    let sandbox = crate::pool::block_on(client.create(spec())).expect("the remote create");
    let output =
        crate::pool::block_on(sandbox.run(Command::new(["echo", "hi"]))).expect("the remote run");
    assert_eq!(output.stdout, b"hi\n");
    assert_eq!(output.status.exit_code(), Some(0));
    let sandboxes = crate::pool::block_on(client.list()).expect("the remote list");
    assert_eq!(sandboxes.len(), 1);
    crate::pool::block_on(sandbox.stop()).expect("the remote stop");

    shutdown.turn_on();
    server.join().expect("the server thread ends");
    assert!(!socket.0.exists(), "the server removes its socket file");
}

#[test]
fn rpc_error_variants() {
    let _serial = crate::control::support::serial();
    let ctx = ctx(81);
    let slave = Arc::new(ScriptedSlave::new());
    let manager = manager(&ctx, SimDriver::new(DriverId::Firecracker), slave);
    let socket = SocketPath::new("error");
    let shutdown = Arc::new(ShutdownSignal::new());
    let bound = bind_control(
        &ListenAddress::Unix {
            path: socket.0.clone(),
        },
        Arc::clone(&shutdown),
        &ServeConfig::default(),
    )
    .expect("the Unix listener binds");
    let control: Arc<dyn SandboxProvider> = Arc::clone(&manager) as Arc<dyn SandboxProvider>;
    let server = serve(ctx.clone(), control, bound, None);

    let client = SandboxRpcClient::connect(
        ctx.clone(),
        ConnectAddr::Unix(socket.0.clone()),
        // The test maps two error variants. A deadline error is a third, so
        // the client deadline is wider than the five-second default.
        client_limits(),
    )
    .expect("the client connects");
    let missing: SandboxId = "aaaaaaaaaaaa".parse().expect("id");
    let Err(error) = crate::pool::block_on(client.get(missing.clone())) else {
        panic!("get must fail");
    };
    assert!(matches!(
        error.current_context(),
        SandboxError::NotFound { .. }
    ));
    let Err(error) = crate::pool::block_on(client.stop(missing)) else {
        panic!("stop must fail");
    };
    assert!(matches!(
        error.current_context(),
        SandboxError::NotFound { .. }
    ));

    shutdown.turn_on();
    server.join().expect("the server thread ends");
}

#[test]
fn tcp_needs_token() {
    with_watchdog(|| {
        let _serial = crate::control::support::serial();
        let ctx = ctx(82);
        let slave = Arc::new(ScriptedSlave::new());
        let manager = manager(&ctx, SimDriver::new(DriverId::Firecracker), slave);
        let shutdown = Arc::new(ShutdownSignal::new());
        let bound = bind_control(
            &ListenAddress::Tcp {
                addr: "127.0.0.1:0".parse().expect("the address"),
            },
            Arc::clone(&shutdown),
            &ServeConfig::default(),
        )
        .expect("the TCP listener binds");
        let port = bound.local_addr().expect("the TCP address").port();
        let control: Arc<dyn SandboxProvider> = Arc::clone(&manager) as Arc<dyn SandboxProvider>;
        let server = serve(
            ctx.clone(),
            control,
            bound,
            Some(Secret::new("correct-token")),
        );

        let connect = || {
            SandboxRpcClient::connect(
                ctx.clone(),
                ConnectAddr::Tcp {
                    host: "127.0.0.1".to_string(),
                    port,
                },
                client_limits(),
            )
            .expect("the client connects")
        };
        let client = connect();
        let error = crate::pool::block_on(client.list()).expect_err("no token must fail");
        assert_eq!(error.current_context(), &SandboxError::Unauthorized);
        let wrong = client.with_token(Secret::new("wrong-token"));
        let error = crate::pool::block_on(wrong.list()).expect_err("a wrong token must fail");
        assert_eq!(error.current_context(), &SandboxError::Unauthorized);

        #[cfg(feature = "workload-delivery")]
        {
            use foundation_sandbox::shared::guest_deploy::{WorkloadKind, WorkloadRequirements};
            let requirements = WorkloadRequirements {
                firecracker_launch:
                    foundation_sandbox::shared::spec::FirecrackerLaunch::HostDefault,
                expected_id: None,
                runtime: None,
                preset: None,
                name: "auth-proof".parse().expect("sandbox name"),
                kind: WorkloadKind::Program {
                    arch: foundation_sandbox::shared::spec::GuestArch::host(),
                },
            };
            let error = crate::pool::block_on(wrong.workload_preflight(requirements))
                .expect_err("preflight requires control-plane authentication");
            assert_eq!(error.current_context(), &SandboxError::Unauthorized);
            let id = "aaaaaaaaaaaa".parse().expect("sandbox id");
            let request = foundation_sandbox::shared::container::PortRequest {
                method: "GET".to_string(),
                path: "/".to_string(),
                headers: vec![],
                body: vec![],
            };
            let Err(error) = crate::pool::block_on(wrong.workload_fetch(id, request)) else {
                panic!("workload fetch requires control-plane authentication");
            };
            assert_eq!(error.current_context(), &SandboxError::Unauthorized);
            let error =
                crate::pool::block_on(wrong.workload_upload(Box::pin(futures::stream::empty())))
                    .expect_err("upload requires control-plane authentication");
            assert_eq!(error.current_context(), &SandboxError::Unauthorized);
            let error = crate::pool::block_on(wrong.list())
                .expect_err("List still requires authentication after a rejected upload");
            assert!(
                matches!(error.current_context(), SandboxError::Unauthorized),
                "the reused client must preserve the authentication error: {error:?}"
            );

            let error = crate::pool::block_on(
                wrong.workload_stage(Box::pin(futures::stream::empty()), None),
            )
            .expect_err("staging requires control-plane authentication");
            assert_eq!(error.current_context(), &SandboxError::Unauthorized);
            let error = crate::pool::block_on(wrong.list())
                .expect_err("List still requires authentication after a rejected stage");
            assert!(
                matches!(error.current_context(), SandboxError::Unauthorized),
                "the reused client must preserve the authentication error: {error:?}"
            );
        }

        // Close the keep-alive connection before the drain, so the shutdown
        // does not wait for an idle connection. `with_token` moved `client`
        // into `wrong`, so this drop closes the one transport.
        drop(wrong);
        shutdown.turn_on();
        server.join().expect("the server thread ends");
    });
}

#[test]
fn tcp_accepts_the_token() {
    with_watchdog(|| {
        let _serial = crate::control::support::serial();
        let ctx = ctx(83);
        let slave = Arc::new(ScriptedSlave::new());
        let manager = manager(&ctx, SimDriver::new(DriverId::Firecracker), slave);
        let shutdown = Arc::new(ShutdownSignal::new());
        let bound = bind_control(
            &ListenAddress::Tcp {
                addr: "127.0.0.1:0".parse().expect("the address"),
            },
            Arc::clone(&shutdown),
            &ServeConfig::default(),
        )
        .expect("the TCP listener binds");
        let port = bound.local_addr().expect("the TCP address").port();
        let control: Arc<dyn SandboxProvider> = Arc::clone(&manager) as Arc<dyn SandboxProvider>;
        let server = serve(
            ctx.clone(),
            control,
            bound,
            Some(Secret::new("correct-token")),
        );

        let client = SandboxRpcClient::connect(
            ctx.clone(),
            ConnectAddr::Tcp {
                host: "127.0.0.1".to_string(),
                port,
            },
            client_limits(),
        )
        .expect("the client connects")
        .with_token(Secret::new("correct-token"));
        let sandboxes = crate::pool::block_on(client.list()).expect("a correct token passes");
        assert!(sandboxes.is_empty());

        // Close the keep-alive connection before the drain.
        drop(client);
        shutdown.turn_on();
        server.join().expect("the server thread ends");
    });
}

#[test]
fn unix_stale_socket_removed() {
    let socket = SocketPath::new("stale");
    let listener = std::os::unix::net::UnixListener::bind(&socket.0).expect("the stale listener");
    drop(listener);
    assert!(
        socket.0.exists(),
        "the stale socket file stays after the drop"
    );
    let shutdown = Arc::new(ShutdownSignal::new());
    let bound = bind_control(
        &ListenAddress::Unix {
            path: socket.0.clone(),
        },
        shutdown,
        &ServeConfig::default(),
    );
    assert!(bound.is_ok(), "a stale socket file is removed");
}

#[test]
fn unix_live_socket_refused() {
    let socket = SocketPath::new("live");
    let listener = std::os::unix::net::UnixListener::bind(&socket.0).expect("the live listener");
    let shutdown = Arc::new(ShutdownSignal::new());
    let bound = bind_control(
        &ListenAddress::Unix {
            path: socket.0.clone(),
        },
        shutdown,
        &ServeConfig::default(),
    );
    assert!(matches!(bound, Err(ServeError::AddressInUse)));
    assert!(socket.0.exists(), "a live socket file is not removed");
    drop(listener);
}

// WHY: An existing file can hold other user data.
// WHAT: The listener reports a conflict and preserves that file.
#[test]
fn unix_listener_preserves_existing_regular_file() {
    let socket = SocketPath::new("regular");
    std::fs::write(&socket.0, b"existing data").expect("write existing file");
    let bound = bind_control(
        &ListenAddress::Unix {
            path: socket.0.clone(),
        },
        Arc::new(ShutdownSignal::new()),
        &ServeConfig::default(),
    );
    assert!(matches!(bound, Err(ServeError::AddressInUse)));
    assert_eq!(
        std::fs::read(&socket.0).expect("read existing file"),
        b"existing data"
    );
}

#[test]
fn unix_listener_preserves_the_file_that_replaces_its_socket() {
    let _serial = crate::control::support::serial();
    with_watchdog(|| {
        let ctx = ctx(81);
        let driver = SimDriver::new(DriverId::Firecracker);
        let control = manager(&ctx, driver, Arc::new(ScriptedSlave::new()));
        let socket = SocketPath::new("replacement");
        let shutdown = Arc::new(ShutdownSignal::new());
        let listen = ListenAddress::Unix {
            path: socket.0.clone(),
        };
        let bound = bind_control(&listen, Arc::clone(&shutdown), &ServeConfig::default())
            .expect("the Unix listener binds");
        std::fs::remove_file(&socket.0).expect("unlink the original socket");
        std::fs::write(&socket.0, b"replacement data").expect("write the replacement file");

        let server = serve(ctx, control, bound, None);
        shutdown.turn_on();
        server.join().expect("the Unix listener stops");
        let data = std::fs::read(&socket.0).expect("the replacement file remains");
        assert_eq!(data, b"replacement data");
    });
}

/// `Shutdown` does not cut a streaming `Exec` response that the caller reads
/// later (issue #2027).
///
/// The host control plane writes a server-streaming `Exec` response. The caller
/// does not read, so the response writer parks between two chunks. `Shutdown`
/// runs, then the caller drains the stream. The stream must carry its terminal
/// event, not a transport error. Before the fix the drain checkpoint dropped
/// the parked response and cut the body.
#[test]
fn shutdown_does_not_cut_a_stream_the_caller_reads_later() {
    with_watchdog(|| {
        let _serial = crate::control::support::serial();
        let ctx = ctx(84);
        let slave = Arc::new(ScriptedSlave::new());
        // More unread output than the event queue and both socket buffers hold.
        // Split it into small events, below the 4 MiB response frame limit. The
        // writer parks between two chunks.
        let chunk = vec![b'x'; 32 * 1024];
        let mut events = vec![ExecEventKind::Started { pid: 7 }];
        events.extend((0..128).map(|_| ExecEventKind::Stdout {
            data: chunk.clone(),
        }));
        events.push(ExecEventKind::Exit {
            code: Some(0),
            signal: None,
        });
        slave.with_exec_events(events);
        let manager = manager(&ctx, SimDriver::new(DriverId::Firecracker), slave);
        let socket = SocketPath::new("late-reader");
        let shutdown = Arc::new(ShutdownSignal::new());
        let listen = ListenAddress::Unix {
            path: socket.0.clone(),
        };
        let bound = bind_control(&listen, Arc::clone(&shutdown), &ServeConfig::default())
            .expect("the Unix listener binds");
        let control: Arc<dyn SandboxProvider> = Arc::clone(&manager) as Arc<dyn SandboxProvider>;
        let server = serve(ctx.clone(), control, bound, None);

        let client = SandboxRpcClient::connect(
            ctx.clone(),
            ConnectAddr::Unix(socket.0.clone()),
            client_limits(),
        )
        .expect("the client connects");
        let sandbox = crate::pool::block_on(client.create(spec())).expect("the remote create");
        let mut exec = crate::pool::block_on(sandbox.exec(Command::new(["prog"])))
            .expect("the program starts");
        // Let the writer fill both socket buffers and park between two chunks.
        std::thread::sleep(Duration::from_millis(500));
        shutdown.turn_on();
        // Drain after the shutdown. A transport error or a missing `Exit` event
        // proves that the shutdown cut the body.
        let events = crate::pool::block_on(async move {
            let mut stream = exec.events();
            let mut events = Vec::new();
            while let Some(item) = stream.next().await {
                events.push(item.expect("the stream carries an event"));
            }
            events
        });
        assert_eq!(
            events.last(),
            Some(&ExecEvent::Exit(ExitStatus::code(0))),
            "the stream ends with its terminal event, not a truncation"
        );

        drop(client);
        server.join().expect("the server thread ends");
    });
}

#[test]
fn unix_path_too_long() {
    let path = format!("/tmp/{}", "a".repeat(200));
    let shutdown = Arc::new(ShutdownSignal::new());
    let bound = bind_control(
        &ListenAddress::Unix {
            path: PathBuf::from(path),
        },
        shutdown,
        &ServeConfig::default(),
    );
    assert!(matches!(bound, Err(ServeError::SocketPathTooLong { .. })));
}

#[cfg(feature = "cli")]
#[test]
fn cli_exec_leaves_existing_sandbox_running() {
    with_watchdog(|| {
        use std::process::{Command as Process, Stdio};

        let _serial = crate::control::support::serial();
        let ctx = ctx(89);
        let slave = Arc::new(ScriptedSlave::new());
        let driver = SimDriver::new(DriverId::Firecracker);
        slave.with_shutdown_exit(driver.substrate());
        for _ in 0..2 {
            slave.with_exec_events(vec![
                ExecEventKind::Started { pid: 7 },
                ExecEventKind::Stdout {
                    data: b"hi\n".to_vec(),
                },
                ExecEventKind::Exit {
                    code: Some(0),
                    signal: None,
                },
            ]);
        }
        let manager = manager(&ctx, driver, slave);
        let socket = SocketPath::new("cli-exec");
        let shutdown = Arc::new(ShutdownSignal::new());
        let listen = ListenAddress::Unix {
            path: socket.0.clone(),
        };
        let bound = bind_control(&listen, Arc::clone(&shutdown), &ServeConfig::default())
            .expect("the Unix listener binds");
        let control: Arc<dyn SandboxProvider> = Arc::clone(&manager) as Arc<dyn SandboxProvider>;
        let server = serve(ctx.clone(), control, bound, None);
        let sandbox = crate::pool::block_on(manager.create(spec())).expect("the sandbox starts");
        let address = format!("unix:{}", socket.0.display());
        let id = sandbox.id().as_str();

        let outputs = [0, 1].map(|_| {
            Process::new(env!("CARGO_BIN_EXE_agent_sandbox"))
                .env_remove("EWE_SANDBOX_TOKEN")
                .args(["exec", "--connect", &address, id, "--", "echo", "hi"])
                .stdin(Stdio::null())
                .output()
                .expect("the CLI process starts")
        });
        let live = crate::pool::block_on(manager.list()).expect("the sandbox list");
        crate::pool::block_on(sandbox.stop()).expect("explicit stop");
        shutdown.turn_on();
        server.join().expect("the server thread ends");

        assert_eq!(live.len(), 1, "both exec calls leave the sandbox running");
        for output in outputs {
            assert!(
                output.status.success(),
                "the command failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(output.stdout, b"hi\n");
        }
    });
}

#[cfg(feature = "native-lan")]
#[test]
fn https_authenticates_and_returns_identity() {
    use foundation_sandbox::host_client::{HostIdentity, connect_native_https_host};
    use foundation_sandbox::native::serve::{TlsControl, bind_control_tls, start_bound};
    use zeroize::Zeroizing;

    let _serial = crate::control::support::serial();
    with_watchdog(|| {
        let ctx = ctx(82);
        let manager = manager(
            &ctx,
            SimDriver::new(DriverId::Firecracker),
            Arc::new(ScriptedSlave::new()),
        );
        let identity = HostIdentity::new([7; 32]);
        let token = Secret::new("test-lan-token");
        let ca = include_str!("../../../foundation_netio/tests/fixtures/quic_ca.pem");
        let tls = TlsControl::from_pem(
            include_bytes!("../../../foundation_netio/tests/fixtures/quic_cert.pem").to_vec(),
            Zeroizing::new(
                include_bytes!("../../../foundation_netio/tests/fixtures/quic_key.pem").to_vec(),
            ),
            token.clone(),
            identity.clone(),
        )
        .expect("the listener accepts the certificate and key");
        let shutdown = Arc::new(ShutdownSignal::new());
        let bound = bind_control_tls(
            std::net::SocketAddr::from(([127, 0, 0, 1], 0)),
            Arc::clone(&shutdown),
            tls,
        )
        .expect("the HTTPS listener binds");
        let endpoint = format!("https://{}", bound.local_addr().expect("a TCP address"));
        let limits = client_limits();
        let done = start_bound(ctx.clone(), manager, bound, None, limits.clone())
            .expect("the HTTPS listener starts");

        let correct = crate::pool::block_on(connect_native_https_host(
            ctx.clone(),
            &endpoint,
            ca,
            token,
            limits.clone(),
        ));
        let wrong = crate::pool::block_on(connect_native_https_host(
            ctx,
            &endpoint,
            ca,
            Secret::new("incorrect-token"),
            limits,
        ));

        shutdown.turn_on();
        crate::pool::block_on(done).expect("the HTTPS listener stops");
        assert_eq!(
            correct.expect("the authenticated probe succeeds").identity,
            identity
        );
        assert!(wrong.is_err(), "the listener rejects the wrong token");
    });
}

mod create_progress;

#[cfg(all(
    feature = "workload-delivery",
    any(target_os = "linux", target_os = "macos")
))]
mod workload_staging;

#[cfg(feature = "native-lan")]
mod enrollment;

#[cfg(feature = "native-lan")]
mod wireguard;

#[test]
fn log_records_a_rejected_create_without_request_payload() {
    use foundation_sandbox::native::diagnostics::{ServerLog, ServerLogConfig};

    let _serial = crate::control::support::serial();
    let ctx = ctx(81);
    let root = SocketPath::new("log");
    std::fs::create_dir(&root.0).expect("create the fixture root");
    let files = foundation_nativeapis::native::vfs::NativeFs::for_host(&root.0)
        .expect("open fixture filesystem");
    ctx.store(
        crate::pool::block_on({
            let root = root.0.clone();
            async move { ServerLog::open(&files, &root, ServerLogConfig::default()).await }
        })
        .expect("open diagnostic log"),
    );
    let socket = SocketPath::new("log-listen");
    let shutdown = Arc::new(ShutdownSignal::new());
    let listen = ListenAddress::Unix {
        path: socket.0.clone(),
    };
    let bound = bind_control(&listen, Arc::clone(&shutdown), &ServeConfig::default())
        .expect("bind a test listener");
    let control = Arc::new(foundation_sandbox::shared::control::testing::DisabledControl);
    let server = serve(ctx.clone(), control, bound, None);
    let client =
        SandboxRpcClient::connect(ctx, ConnectAddr::Unix(socket.0.clone()), client_limits())
            .expect("connect a separate client");
    let mut request = spec().with_name("diagnostic-fixture".parse().expect("valid name"));
    request
        .env
        .push(("PRIVATE_TEST_VALUE".into(), "redacted-input".into()));
    let result = crate::pool::block_on(client.create(request));
    shutdown.turn_on();
    server.join().expect("stop the test listener");
    let log = std::fs::read_to_string(ServerLog::path(&root.0)).expect("read the file directly");
    std::fs::remove_dir_all(&root.0).expect("remove the log fixture");
    assert!(result.is_err());
    assert!(log.contains("accepted"), "{log}");
    assert!(log.contains("NotFound"), "{log}");
    assert!(log.contains("diagnostic-fixture"), "{log}");
    assert!(!log.contains("redacted-input"), "{log}");
}

#[test]
fn private_log_rotates_or_truncates_at_its_configured_limit() {
    use foundation_core::valtron::block_on_future_scoped;
    use foundation_nativeapis::native::vfs::NativeFs;
    use foundation_sandbox::native::diagnostics::{ServerLog, ServerLogConfig};

    crate::pool::pool();
    for keep_previous in [true, false] {
        let root = SocketPath::new("rotation");
        std::fs::create_dir(&root.0).expect("log root");
        let files = NativeFs::for_host(&root.0).expect("log filesystem");
        let log = block_on_future_scoped(ServerLog::open(
            &files,
            &root.0,
            ServerLogConfig {
                max_bytes: 1,
                keep_previous,
                ..ServerLogConfig::default()
            },
        ))
        .expect("open log");
        block_on_future_scoped(async {
            log.event(tracing::Level::INFO, "test", "before-rotation")
                .await;
            log.event(tracing::Level::INFO, "test", "after-rotation")
                .await;
        });
        let path = ServerLog::path(&root.0);
        let contents = std::fs::read_to_string(&path).expect("current log");
        assert!(contents.contains("after-rotation"));
        assert!(!contents.contains("before-rotation"));
        let previous = path.with_extension("log.1");
        if keep_previous {
            assert!(
                std::fs::read_to_string(previous)
                    .expect("previous log")
                    .contains("before-rotation")
            );
        } else {
            assert!(!previous.exists());
        }
        std::fs::remove_dir_all(&root.0).expect("remove the log fixture");
    }
}
