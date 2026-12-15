//! A closed workload call must not leave its exchange connection active.
//!
//! Issue #1838: a failed streamed workload response left the control plane
//! with an active connection after the caller closed the call.
//! The relay starts the exchange as a detached valtron task. The guard now
//! closes the socket when the call or its response body goes away.

use std::net::SocketAddrV4;
use std::sync::Arc;
use std::time::Duration;

use foundation_http::ShutdownSignal;
use foundation_sandbox::native::connect::ConnectAddr;
use foundation_sandbox::native::serve::{bind_control, ServeConfig};
use foundation_sandbox::native::workload_receive::NativeWorkloads;
use foundation_sandbox::shared::container::PortRequest;
use foundation_sandbox::shared::control::testing::SimDriver;
use foundation_sandbox::shared::control::{SandboxProvider, SandboxRpcClient};
use foundation_sandbox::shared::ids::DriverId;
use foundation_sandbox::shared::limits::ArtifactLimits;
use foundation_sandbox::shared::listen::ListenAddress;

/// A service that sends `head`, then keeps writing `body`, and reports whether
/// a later write failed.
fn streaming_service(
    head: &'static str,
    body: &'static [u8],
) -> (SocketAddrV4, std::sync::mpsc::Receiver<bool>) {
    use std::io::{Read as _, Write as _};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind the test service");
    let address = listener
        .local_addr()
        .expect("read the test service address");
    let std::net::SocketAddr::V4(address) = address else {
        panic!("the test service uses Internet Protocol version 4 (IPv4)");
    };
    let (closed_sender, closed_receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let mut buf = [0u8; 4096];
        let _ = stream.read(&mut buf);
        if stream.write_all(head.as_bytes()).is_err() {
            let _ = closed_sender.send(true);
            return;
        }
        let mut closed = false;
        for _ in 0..1000 {
            if stream.write_all(body).is_err() {
                closed = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = closed_sender.send(closed);
    });
    (address, closed_receiver)
}

/// A `404` response whose body never ends. The relay discards a non-2xx body.
fn streaming_not_found_service() -> (SocketAddrV4, std::sync::mpsc::Receiver<bool>) {
    streaming_service(
        "HTTP/1.1 404 Not Found\r\nContent-Length: 1000000\r\nConnection: close\r\n\r\n",
        b"not found",
    )
}

/// A `200` response whose chunked body never ends. The relay streams this body.
fn streaming_ok_service() -> (SocketAddrV4, std::sync::mpsc::Receiver<bool>) {
    streaming_service(
        "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n",
        b"5\r\nabcde\r\n",
    )
}

/// A running control plane and one ready sandbox with no service route.
struct Fixture {
    _directory: tempfile::TempDir,
    workloads: Arc<NativeWorkloads>,
    client: SandboxRpcClient,
    id: foundation_sandbox::shared::ids::SandboxId,
    shutdown: Arc<ShutdownSignal>,
    server: Option<std::thread::JoinHandle<()>>,
    _socket: super::SocketPath,
}

impl Fixture {
    fn start(seed: u64) -> Self {
        let ctx = super::ctx(seed);
        let directory = tempfile::tempdir().expect("create the workload directory");
        let cache = directory.path().join("cache");
        ctx.store(foundation_sandbox::native::host::native_host_file_system().unwrap());
        ctx.store(foundation_sandbox::shared::host::SandboxHost::native(
            foundation_sandbox::shared::host::HostConfig {
                state_dir: directory.path().join("state"),
                registry_dir: directory.path().join("registry"),
                cache_dir: cache.clone(),
                ..Default::default()
            },
        ));
        crate::pool::block_on(crate::native_storage::bind_fixture(&ctx));
        let workloads = Arc::new(
            NativeWorkloads::open(&cache, ArtifactLimits::default())
                .expect("open workload storage"),
        );
        drop(ctx.insert(Arc::clone(&workloads)));
        let slave = Arc::new(foundation_sandbox::shared::control::testing::ScriptedSlave::new());
        let manager = super::manager(&ctx, SimDriver::new(DriverId::Firecracker), slave);
        let socket = super::SocketPath::new("workload-cancel");
        let shutdown = Arc::new(ShutdownSignal::new());
        let listen = ListenAddress::Unix {
            path: socket.0.clone(),
        };
        let bound = bind_control(&listen, Arc::clone(&shutdown), &ServeConfig::default())
            .expect("the Unix listener binds");
        let control: Arc<dyn SandboxProvider> = Arc::clone(&manager) as Arc<dyn SandboxProvider>;
        let server = super::serve(ctx.clone(), control, bound, None);
        let client = SandboxRpcClient::connect(
            ctx,
            ConnectAddr::Unix(socket.0.clone()),
            super::client_limits(),
        )
        .expect("the client connects");
        let sandbox =
            crate::pool::block_on(client.create(super::spec())).expect("the remote create");
        Self {
            _directory: directory,
            workloads,
            client,
            id: sandbox.id().clone(),
            shutdown,
            server: Some(server),
            _socket: socket,
        }
    }

    fn register(&self, service: SocketAddrV4) {
        self.workloads
            .insert_test_service(self.id.clone(), service)
            .expect("register the test service");
    }

    fn fetch(&self) -> foundation_sandbox::shared::container::PortResponse {
        let request = PortRequest {
            method: "GET".to_string(),
            path: "/missing".to_string(),
            headers: Vec::new(),
            body: Vec::new(),
        };
        crate::pool::block_on(self.client.workload_fetch(self.id.clone(), request))
            .expect("the workload fetch returns the head")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        self.shutdown.turn_on();
        if let Some(server) = self.server.take() {
            let _ = server.join();
        }
    }
}

#[test]
fn a_closed_workload_call_closes_its_service_connection() {
    super::with_watchdog(|| {
        let _serial = crate::control::support::serial();
        let fixture = Fixture::start(95);
        let (service, closed) = streaming_not_found_service();
        fixture.register(service);

        let response = fixture.fetch();
        assert_eq!(response.status, 404, "the failure reaches the caller");
        // The caller closes the call: the response body goes away here.
        drop(response);

        assert!(
            closed.recv_timeout(Duration::from_secs(5)).unwrap_or(false),
            "the closed call must close its service connection"
        );
    });
}

#[test]
fn a_closed_streaming_call_closes_its_service_connection() {
    super::with_watchdog(|| {
        let _serial = crate::control::support::serial();
        let fixture = Fixture::start(96);
        let (service, closed) = streaming_ok_service();
        fixture.register(service);

        let response = fixture.fetch();
        assert_eq!(response.status, 200, "the stream reaches the caller");
        // The caller reads the head and leaves before the body ends.
        drop(response);

        assert!(
            closed.recv_timeout(Duration::from_secs(5)).unwrap_or(false),
            "the closed stream must close its service connection"
        );
    });
}
