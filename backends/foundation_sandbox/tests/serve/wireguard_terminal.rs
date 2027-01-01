//! Deliver the terminal Create event across the encrypted overlay during wake registration.

use super::{CA, CERT, KEY};
use foundation_connectrpc::H1Transport;
use foundation_context::{Clock, MonotonicClock};
use foundation_netio::native::connection::{
    Acceptor, ConnWaker, Connection, Connector, OverlayReadWrite,
};
use foundation_netio::native::ssl::SSLAcceptor;
use foundation_netio::{netcap::ssl::SSLConnector, HttpClientBuilder};
use foundation_sandbox::shared::control::testing::spec;
use foundation_sandbox::shared::control::{
    SandboxInfo, SandboxProvider, SandboxRpcClient, SandboxState,
};
use foundation_sandbox::shared::driver::CreateProgress;
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::ids::DriverId;
use foundation_sandbox::shared::rpc::messages::CreateEvent;
use foundation_wireguard::native::{
    overlay_acceptor::OverlayAcceptor, overlay_connector::OverlayConnector, WgConfig, WgHandle,
    WgNode,
};
use foundation_wireguard::WgSeed;
use std::collections::BTreeMap;
use std::io::{self, Read, Write};
use std::net::{IpAddr, SocketAddr};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

#[derive(Debug)]
struct Gate {
    clock: MonotonicClock,
    sending_prefix: AtomicBool,
    prefix_read: AtomicBool,
    blocked: AtomicBool,
    terminal_ready_before_registration: AtomicBool,
    wakes: AtomicUsize,
    release: Mutex<Option<mpsc::Sender<()>>>,
}

#[derive(Debug)]
struct ObservedStream {
    io: Box<dyn OverlayReadWrite>,
    gate: Arc<Gate>,
}

impl Read for ObservedStream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let result = self.io.read(buffer);
        if self.gate.sending_prefix.load(SeqCst) {
            match &result {
                Ok(n) if *n != 0 => self.gate.prefix_read.store(true, SeqCst),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    self.gate.blocked.store(true, SeqCst);
                }
                _ => {}
            }
        }
        result
    }
}

impl Write for ObservedStream {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.io.write(buffer)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.io.flush()
    }
}

impl OverlayReadWrite for ObservedStream {
    fn clone_box(&self) -> Box<dyn OverlayReadWrite> {
        Box::new(Self {
            io: self.io.clone_box(),
            gate: Arc::clone(&self.gate),
        })
    }

    fn local_addr(&self) -> SocketAddr {
        self.io.local_addr()
    }
    fn peer_addr(&self) -> SocketAddr {
        self.io.peer_addr()
    }

    fn set_read_waker(&self, callback: ConnWaker) {
        if self.gate.prefix_read.load(SeqCst) && self.gate.blocked.load(SeqCst) {
            if let Some(release) = self.gate.release.lock().unwrap().take() {
                assert!(!self.io.readable(), "the response reader was about to park");
                release.send(()).expect("release the terminal frame");
                retry(&self.gate.clock, || {
                    self.io
                        .readable()
                        .then_some(())
                        .ok_or_else(|| io::ErrorKind::WouldBlock.into())
                })
                .expect("terminal TLS bytes arrive over WireGuard before registration");
                self.gate
                    .terminal_ready_before_registration
                    .store(true, SeqCst);
                let gate = Arc::clone(&self.gate);
                self.io.set_read_waker(Arc::new(move || {
                    gate.wakes.fetch_add(1, SeqCst);
                    callback();
                }));
                return;
            }
        }
        self.io.set_read_waker(callback);
    }

    fn set_write_waker(&self, callback: ConnWaker) {
        self.io.set_write_waker(callback);
    }
    fn readable(&self) -> bool {
        self.io.readable()
    }
    fn writable(&self) -> bool {
        self.io.writable()
    }
    fn should_pool(&self) -> bool {
        false
    }
}

struct GateConnector {
    overlay: OverlayConnector,
    peer: IpAddr,
    gate: Arc<Gate>,
}

impl Connector for GateConnector {
    fn connect(
        &self,
        hostname: &str,
        port: u16,
        timeout: Option<Duration>,
    ) -> io::Result<Connection> {
        assert_eq!(hostname, "127.0.0.1", "use the test certificate authority");
        let connection = self
            .overlay
            .connect(&self.peer.to_string(), port, timeout)?;
        let Connection::Overlay(io) = connection else {
            panic!("the TLS fixture requires an overlay socket");
        };
        Ok(Connection::Overlay(Box::new(ObservedStream {
            io,
            gate: Arc::clone(&self.gate),
        })))
    }
}

fn retry<T>(clock: &impl Clock, mut step: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let deadline = clock.now() + Duration::from_secs(8);
    loop {
        match step() {
            Err(error) if error.kind() == io::ErrorKind::WouldBlock && clock.now() < deadline => {
                std::thread::sleep(Duration::from_millis(1));
            }
            result => return result,
        }
    }
}

fn send_bytes(clock: &impl Clock, stream: &mut impl Write, mut bytes: &[u8]) {
    while !bytes.is_empty() {
        let written = retry(clock, || stream.write(bytes)).expect("write encrypted response");
        assert!(written > 0);
        bytes = &bytes[written..];
    }
    retry(clock, || stream.flush()).expect("flush encrypted response");
}

fn frame(flag: u8, body: &[u8]) -> Vec<u8> {
    let mut bytes = vec![flag];
    bytes.extend_from_slice(
        &u32::try_from(body.len())
            .expect("frame length fits")
            .to_be_bytes(),
    );
    bytes.extend_from_slice(body);
    bytes
}

fn peers() -> (WgHandle, WgHandle) {
    let ctx = super::super::ctx(1808);
    let seed = WgSeed::from_bytes(&[0x18; 32]).expect("fixture seed");
    let network = seed.derive_network_id();
    let loopback = "127.0.0.1:0".parse().unwrap();
    let config = || {
        WgConfig::builder()
            .seed(seed.clone())
            .network_id(network)
            .udp_listen(loopback)
            .bootstrap_listen(loopback)
            .dataplane_smoltcp()
    };
    let server = WgNode::from_config(config().build().unwrap(), ctx.clone())
        .join()
        .unwrap();
    let client = WgNode::from_config(
        config()
            .seed_endpoints(vec![server.bootstrap_addr()])
            .build()
            .unwrap(),
        ctx,
    )
    .join()
    .unwrap();
    assert!(client.wait_for_peer(server.overlay_ip(), Duration::from_secs(8)));
    (server, client)
}

/// See [Connect to a host over `WireGuard`](../../docs/guides/hosts/how-to-connect-over-wireguard.md).
#[test]
fn encrypted_overlay_delivers_late_create_terminal_update() {
    check_create(true);
}

/// See [Connect to a host over `WireGuard`](../../docs/guides/hosts/how-to-connect-over-wireguard.md).
#[test]
#[ignore = "manual WireGuard proof keeps the original 30-second silence deadline"]
fn encrypted_overlay_reports_the_create_silence_deadline() {
    check_create(false);
}

fn send_create_response(
    stream: &mut (impl Read + Write),
    gate: &Gate,
    ready: &CreateEvent,
    terminal: &mpsc::Receiver<()>,
    deliver_terminal: bool,
) {
    let mut request = Vec::new();
    while !request.windows(4).any(|window| window == b"\r\n\r\n") {
        let mut buffer = [0_u8; 4096];
        let got = retry(&gate.clock, || stream.read(&mut buffer)).expect("read Create request");
        assert!(got > 0 && request.len() + got <= 64 * 1024);
        request.extend_from_slice(&buffer[..got]);
    }
    assert!(request.starts_with(b"POST ") && request.windows(7).any(|window| window == b"/Create"));
    let mut body = Vec::new();
    for progress in [
        CreateProgress::Accepted,
        CreateProgress::SelectingDriver,
        CreateProgress::Preparing,
    ] {
        body.extend(frame(
            0,
            &serde_json::to_vec(&CreateEvent::Progress(progress)).unwrap(),
        ));
    }
    let mut final_frames = frame(
        0,
        &serde_json::to_vec(&CreateEvent::Progress(CreateProgress::SlaveReady)).unwrap(),
    );
    final_frames.extend(frame(0, &serde_json::to_vec(ready).unwrap()));
    final_frames.extend(frame(2, b"{}"));
    let mut prefix = format!("HTTP/1.1 200 OK\r\nContent-Type: application/connect+json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len() + final_frames.len()).into_bytes();
    prefix.extend(body);
    gate.sending_prefix.store(true, SeqCst);
    send_bytes(&gate.clock, stream, &prefix);
    if deliver_terminal {
        terminal
            .recv_timeout(Duration::from_secs(8))
            .expect("client reaches the registration gap");
        send_bytes(&gate.clock, stream, &final_frames);
    } else {
        terminal
            .recv_timeout(Duration::from_secs(40))
            .expect("client reaches the original silence deadline");
    }
}

fn create_client(
    ctx: foundation_context::Ctx,
    client: WgHandle,
    peer: IpAddr,
    port: u16,
    gate: &Arc<Gate>,
) -> SandboxRpcClient {
    let connector = GateConnector {
        overlay: OverlayConnector::new(Arc::new(client)),
        peer,
        gate: Arc::clone(gate),
    };
    let limits = super::super::client_limits();
    assert_eq!(limits.create_silence_timeout, Duration::from_secs(30));
    let http = HttpClientBuilder::new()
        .with_tls_connector(SSLConnector::from_ca_pem(CA.as_bytes()).unwrap())
        .with_connector(Arc::new(connector))
        .expect_continue(false)
        .read_timeout(
            limits
                .rpc_timeout
                .max(limits.create_silence_timeout)
                .max(limits.create_idle_timeout),
        )
        .build();
    SandboxRpcClient::with_authority(
        ctx,
        Arc::new(H1Transport::new(http)),
        limits,
        &format!("https://127.0.0.1:{port}"),
    )
}

fn check_create(deliver_terminal: bool) {
    let _serial = crate::control::support::serial();
    let ctx = super::super::ctx(1808);
    let (server, client) = peers();
    let port = 5808;
    let peer = server.overlay_ip();
    let acceptor = OverlayAcceptor::new(server.tcp_listen(port).unwrap(), peer, port);
    let (release, terminal) = mpsc::channel();
    let (race_release, idle_release) = if deliver_terminal {
        (Some(release), None)
    } else {
        (None, Some(release))
    };
    let gate = Arc::new(Gate {
        clock: MonotonicClock::new(),
        sending_prefix: AtomicBool::new(false),
        prefix_read: AtomicBool::new(false),
        blocked: AtomicBool::new(false),
        terminal_ready_before_registration: AtomicBool::new(false),
        wakes: AtomicUsize::new(0),
        release: Mutex::new(race_release),
    });
    let expected = SandboxInfo {
        id: "0123456789ab".into(),
        driver: DriverId::Firecracker,
        state: SandboxState::Ready,
        created_unix_ms: 1,
        expires_at_unix_ms: None,
        slave: None,
        labels: BTreeMap::default(),
        manifest: None,
    };
    let ready = CreateEvent::Created(expected.clone());
    let server_gate = Arc::clone(&gate);
    let server_thread = std::thread::spawn(move || {
        let tls =
            SSLAcceptor::from_pem(CERT.to_vec(), zeroize::Zeroizing::new(KEY.to_vec())).unwrap();
        let (connection, _) = retry(&server_gate.clock, || acceptor.accept_connection())
            .expect("accept the encrypted overlay session");
        let mut stream = tls
            .accept(connection)
            .expect("establish TLS over the overlay");
        send_create_response(
            &mut stream,
            &server_gate,
            &ready,
            &terminal,
            deliver_terminal,
        );
        (server, stream)
    });
    let client = create_client(ctx, client, peer, port, &gate);
    let updates = Arc::new(Mutex::new(Vec::new()));
    let observed = Arc::clone(&updates);
    let result = crate::pool::block_on(
        client
            .create_with_progress(spec())
            .finish(move |event| observed.lock().unwrap().push(event)),
    );
    if let Some(release) = idle_release {
        release
            .send(())
            .expect("stop the intentionally silent response");
    }
    let _server = server_thread
        .join()
        .expect("the gated TLS response completes");
    let mut expected_updates = vec![
        CreateProgress::Accepted,
        CreateProgress::SelectingDriver,
        CreateProgress::Preparing,
    ];
    if deliver_terminal {
        expected_updates.push(CreateProgress::SlaveReady);
    }
    assert_eq!(*updates.lock().unwrap(), expected_updates);
    if deliver_terminal {
        assert!(gate.terminal_ready_before_registration.load(SeqCst));
        assert_eq!(gate.wakes.load(SeqCst), 1);
        assert_eq!(
            result
                .expect("terminal Ready arrives over TLS and WireGuard")
                .info(),
            expected
        );
    } else {
        let error = result.err().expect("silence cannot complete Create");
        println!("{error}");
        assert!(
            matches!(error.current_context(), SandboxError::CreateStalled { silence: true, elapsed_ms, .. } if *elapsed_ms >= 30_000)
        );
    }
}
