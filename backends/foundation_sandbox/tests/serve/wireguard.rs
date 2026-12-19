//! Run the same saved sandbox routes over native TCP and a `WireGuard` overlay.

use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use foundation_auth::mtls::client_config_mutual;
use foundation_connectrpc::H1Transport;
use foundation_context::Ctx;
use foundation_http::ShutdownSignal;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_netio::native::connection::{Connection, Connector};
use foundation_netio::{netcap::ssl::SSLConnector, HttpClientBuilder};
use foundation_sandbox::host_client::{
    enroll_native_https_host, register_native_https_host, FileHostCredentials, FileHostRegistry,
    HostEndpoint, HostName, HostSession, HostTransport, NamedHostClient, NamedHostError,
    NamedHostServices, NativeHttpsRegistration,
};
use foundation_sandbox::native::enrollment::{EnrollmentConfig, EnrollmentServer};
use foundation_sandbox::native::serve::{bind_control_tls_with_acceptor, start_bound, TlsControl};
use foundation_sandbox::shared::command::Command;
use foundation_sandbox::shared::control::testing::{spec, ScriptedSlave, SimDriver};
use foundation_sandbox::shared::control::{SandboxManager, SandboxRpcClient};
use foundation_sandbox::shared::host::{HostConfig, SandboxHost};
use foundation_sandbox::shared::ids::{DriverId, SandboxId, SlaveName};
use foundation_sandbox::shared::rpc::messages::ExecEventKind;
use foundation_sandbox::shared::Secret;
use foundation_wireguard::native::overlay_acceptor::OverlayAcceptor;
use foundation_wireguard::native::overlay_connector::OverlayConnector;
use foundation_wireguard::native::{WgConfig, WgHandle, WgNode};
use foundation_wireguard::WgSeed;

#[cfg(all(feature = "native-wireguard", feature = "deploy-cloudflare-cli"))]
#[path = "wireguard_saved.rs"]
mod saved;
#[path = "wireguard_terminal.rs"]
mod terminal;

const CERT: &[u8] = include_bytes!("../../../foundation_netio/tests/fixtures/quic_cert.pem");
const KEY: &[u8] = include_bytes!("../../../foundation_netio/tests/fixtures/quic_key.pem");
const CA: &str = include_str!("../../../foundation_netio/tests/fixtures/quic_ca.pem");

struct RoutedConnector {
    connector: OverlayConnector,
    peer: IpAddr,
    dials: AtomicUsize,
}

impl Connector for RoutedConnector {
    fn connect(
        &self,
        host: &str,
        port: u16,
        timeout: Option<Duration>,
    ) -> std::io::Result<Connection> {
        assert_eq!(
            host, "127.0.0.1",
            "the saved TLS endpoint remains unchanged"
        );
        self.dials.fetch_add(1, Ordering::Relaxed);
        self.connector
            .connect(&self.peer.to_string(), port, timeout)
    }
}

struct TestTransport {
    ctx: Ctx,
    route: Option<Arc<RoutedConnector>>,
}

#[async_trait]
impl HostTransport for TestTransport {
    async fn local(&self) -> Result<HostSession, NamedHostError> {
        Err(NamedHostError::ServicesMissing)
    }

    async fn connect(
        &self,
        endpoint: &HostEndpoint,
        credential: Secret,
    ) -> Result<HostSession, NamedHostError> {
        let (url, connector, token) = match endpoint {
            HostEndpoint::HttpsMtls {
                url,
                ca_pem,
                client_cert_pem,
            } => {
                let tls =
                    client_config_mutual(ca_pem, client_cert_pem, credential.expose(), &self.ctx)
                        .map_err(|_| NamedHostError::CredentialFailure)?;
                (url, SSLConnector::with_config(tls), None)
            }
            HostEndpoint::Https { url, ca_pem } => {
                let tls = SSLConnector::from_ca_pem(ca_pem.as_bytes())
                    .map_err(|_| NamedHostError::CredentialFailure)?;
                (url, tls, Some(credential))
            }
            _ => return Err(NamedHostError::ServicesMissing),
        };
        let limits = super::client_limits();
        let mut builder = HttpClientBuilder::new()
            .with_tls_connector(connector)
            .expect_continue(false)
            .max_redirects(0)
            .read_timeout(limits.rpc_timeout);
        if let Some(route) = &self.route {
            builder = builder.with_connector(Arc::clone(route) as Arc<dyn Connector>);
        }
        let mut client = SandboxRpcClient::with_authority(
            self.ctx.clone(),
            Arc::new(H1Transport::new(builder.build())),
            limits,
            url,
        );
        if let Some(token) = token {
            client = client.with_token(token);
        }
        let probe = client.probe_info().await?;
        Ok(HostSession {
            identity: probe
                .host_identity
                .clone()
                .ok_or(NamedHostError::HostIdentityMissing)?,
            probe,
            provider: Arc::new(client),
        })
    }
}

fn client(ctx: &Ctx, files: NativeFs, route: Option<Arc<RoutedConnector>>) -> NamedHostClient {
    let application = ctx.fork();
    application.store(NamedHostServices {
        registry: Arc::new(FileHostRegistry::new(ctx, files.clone())),
        credentials: Arc::new(FileHostCredentials::new(files, &super::client_limits())),
        transport: Arc::new(TestTransport {
            ctx: ctx.clone(),
            route,
        }),
    });
    NamedHostClient::from_ctx(&application).expect("the saved host registry opens")
}

struct Running {
    signal: Arc<ShutdownSignal>,
    done: Option<futures::channel::oneshot::Receiver<()>>,
}

impl Running {
    fn start(
        ctx: Ctx,
        manager: Arc<SandboxManager>,
        acceptor: Arc<dyn foundation_netio::native::connection::Acceptor>,
        tls: TlsControl,
    ) -> Self {
        let signal = Arc::new(ShutdownSignal::new());
        let bound = bind_control_tls_with_acceptor(acceptor, Arc::clone(&signal), tls)
            .expect("the TLS address is bound");
        let done = start_bound(ctx, manager, bound, None, super::client_limits())
            .expect("the server starts");
        Self {
            signal,
            done: Some(done),
        }
    }

    async fn stop(mut self) {
        self.signal.turn_on();
        self.done
            .take()
            .expect("a completion receiver")
            .await
            .expect("the server stops");
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.signal.turn_on();
    }
}

async fn tls_control(
    ctx: &Ctx,
    state: &Path,
    endpoint: &str,
    name: &HostName,
    enroll: bool,
    tcp: TcpListener,
    manager: Arc<SandboxManager>,
) -> (Running, TlsControl) {
    let files = NativeFs::new(state).expect("open the test registry");
    if enroll {
        super::enrollment::bind_enrollment_storage(ctx, state).await;
        let server = Arc::new(
            EnrollmentServer::open(ctx.clone(), state, endpoint, EnrollmentConfig::default())
                .await
                .expect("host identity"),
        );
        let direct_tls = TlsControl::managed(Arc::clone(&server)).expect("the server key loads");
        let direct = Running::start(ctx.clone(), manager, Arc::new(tcp), direct_tls);
        let invite = server
            .issue_invite(foundation_compact::Duration::from_mins(10))
            .expect("the invite signs");
        enroll_native_https_host(
            ctx.clone(),
            files,
            name.clone(),
            &invite.encode(),
            super::client_limits(),
        )
        .await
        .expect("register the client certificate on the direct route");
        let overlay = TlsControl::managed(server).expect("reuse the same server identity");
        (direct, overlay)
    } else {
        let identity = foundation_sandbox::host_client::HostIdentity::new([23; 32]);
        let token = Secret::new("wireguard-bearer-fixture");
        let config = || {
            TlsControl::from_pem(
                CERT.to_vec(),
                zeroize::Zeroizing::new(KEY.to_vec()),
                token.clone(),
                identity.clone(),
            )
            .expect("explicit credentials load")
        };
        let direct = Running::start(ctx.clone(), manager, Arc::new(tcp), config());
        let registration = NativeHttpsRegistration {
            name: name.clone(),
            endpoint: endpoint.into(),
            ca_pem: CA.into(),
            token: token.clone(),
        };
        register_native_https_host(ctx.clone(), files, registration, super::client_limits())
            .await
            .expect("register the bearer client on the direct route");
        (direct, config())
    }
}

async fn exercise_mode(
    ctx: &Ctx,
    state: &Path,
    wireguard: &WgHandle,
    connector: Arc<RoutedConnector>,
    enroll: bool,
) {
    let tcp = TcpListener::bind("127.0.0.1:0").expect("bind the direct route");
    let addr = tcp.local_addr().expect("direct route address");
    let endpoint = format!("https://{addr}");
    let name: HostName = if enroll {
        "managed-peer"
    } else {
        "bearer-peer"
    }
    .parse()
    .expect("host name");
    let sandbox_name: SlaveName = "saved-box".parse().expect("sandbox name");
    let files = NativeFs::new(state).expect("private sandbox registry");
    let driver = SimDriver::new(DriverId::Firecracker);
    let slave = Arc::new(ScriptedSlave::new());
    slave.with_shutdown_exit(driver.substrate());
    slave.with_exec_events(vec![
        ExecEventKind::Started { pid: 7 },
        ExecEventKind::Stdout {
            data: b"over-wireguard\n".to_vec(),
        },
        ExecEventKind::Exit {
            code: Some(0),
            signal: None,
        },
    ]);
    let manager = super::manager(ctx, driver, slave);
    let (direct, overlay) = tls_control(
        ctx,
        state,
        &endpoint,
        &name,
        enroll,
        tcp,
        Arc::clone(&manager),
    )
    .await;
    let direct_client = client(ctx, files.clone(), None);
    direct_client
        .create(name.clone(), sandbox_name.clone(), spec())
        .await
        .expect("create through TCP");
    drop(direct_client);
    direct.stop().await;
    assert!(
        TcpStream::connect_timeout(&addr, Duration::from_millis(100)).is_err(),
        "the direct TCP path is disabled"
    );

    let port = addr.port();
    let listener = wireguard
        .tcp_listen(port)
        .expect("bind the overlay route at the same port");
    let acceptor = OverlayAcceptor::new(listener, wireguard.overlay_ip(), port);
    let service = Running::start(ctx.clone(), manager, Arc::new(acceptor), overlay);
    let dials_before = connector.dials.load(Ordering::Relaxed);
    let routed_client = client(ctx, files, Some(Arc::clone(&connector)));
    let sandbox = routed_client
        .lookup(Some(&name), &sandbox_name)
        .await
        .expect("resolve the saved name over the tunnel");
    let output = sandbox
        .run(Command::new(["echo", "over-wireguard"]))
        .await
        .expect("the output streams over the tunnel");
    assert_eq!(output.stdout, b"over-wireguard\n");
    assert_eq!(output.status.exit_code(), Some(0));
    routed_client
        .stop(Some(&name), &sandbox_name)
        .await
        .expect("stop the same named sandbox");
    assert!(
        connector.dials.load(Ordering::Relaxed) > dials_before,
        "the request requires an overlay dial"
    );
    service.stop().await;
}

#[test]
fn saved_sandbox_credentials_work_over_wireguard_in_both_modes() {
    let _serial = crate::control::support::serial();
    let ctx = super::ctx(91);
    ctx.store(SandboxHost::native(HostConfig::default()));
    ctx.store(
        foundation_sandbox::native::host::native_host_file_system()
            .expect("open fixture filesystem"),
    );
    let directory =
        std::env::temp_dir().join(format!("ewe-sandbox-overlay-{}", SandboxId::generate(&ctx)));
    std::fs::create_dir_all(&directory).expect("fixture directory");
    let seed = WgSeed::from_bytes(&[0x69; 32]).expect("test seed");
    let network = seed.derive_network_id();
    let local: SocketAddr = "127.0.0.1:0".parse().expect("loopback");
    let seed_config = WgConfig::builder()
        .seed(seed.clone())
        .network_id(network)
        .udp_listen(local)
        .bootstrap_listen(local)
        .dataplane_smoltcp()
        .build()
        .expect("server peer config");
    let server = WgNode::from_config(seed_config, ctx.clone())
        .join()
        .expect("server peer");
    let client_config = WgConfig::builder()
        .seed(seed)
        .network_id(network)
        .seed_endpoints(vec![server.bootstrap_addr()])
        .udp_listen(local)
        .bootstrap_listen(local)
        .dataplane_smoltcp()
        .build()
        .expect("client peer config");
    let client = WgNode::from_config(client_config, ctx.clone())
        .join()
        .expect("client peer");
    assert!(client.wait_for_peer(server.overlay_ip(), Duration::from_secs(8)));
    let route = Arc::new(RoutedConnector {
        connector: OverlayConnector::new(Arc::new(client)),
        peer: server.overlay_ip(),
        dials: AtomicUsize::new(0),
    });
    super::with_watchdog(|| {
        crate::pool::block_on(async {
            for managed in [true, false] {
                exercise_mode(&ctx, &directory, &server, Arc::clone(&route), managed).await;
            }
        });
    });
    drop(server);
    drop(route);
    std::fs::remove_dir_all(directory).expect("remove the test state");
}

#[cfg(feature = "native-wireguard")]
#[test]
fn shared_device_name_must_select_one_public_key() {
    use foundation_sandbox::native::wireguard::WireGuardHost;
    use std::io::Write as _;
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};

    let ctx = super::ctx(94);
    let directory =
        std::env::temp_dir().join(format!("ewe-sandbox-revoke-{}", SandboxId::generate(&ctx)));
    let storage = directory.join("wireguard");
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&storage)
        .expect("create private fixture");
    let file = storage.join("host.toml");
    let keys = [[11; 32], [22; 32]];
    let peers = keys.map(foundation_wireguard::PeerId);
    let mut value = serde_json::json!({
        "keys": {"identity": vec![3; 32], "mesh_seed": vec![4; 32]},
        "bindings": [],
        "endpoint": "https://127.0.0.1:7070"
    });
    for (index, peer) in peers.iter().enumerate() {
        let addr = foundation_wireguard::native::node::derive_tunnel_ip(peer);
        let record = foundation_wireguard::PeerRecord::new(
            *peer,
            addr,
            Vec::new(),
            foundation_wireguard::Capabilities::default(),
        );
        value["bindings"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({
                "fingerprint": index.to_string(),
                "client_name": "shared-alias",
                "revoked": false,
                "peer": record,
            }));
    }
    std::fs::OpenOptions::new()
        .mode(0o600)
        .create_new(true)
        .write(true)
        .open(&file)
        .unwrap()
        .write_all(toml::to_string(&value).unwrap().as_bytes())
        .unwrap();
    let files = NativeFs::new(&directory).expect("open isolated filesystem");
    let before = std::fs::read(&file).unwrap();
    crate::pool::block_on(async {
        let error = WireGuardHost::revoke_device(&ctx, files.clone(), "shared-alias")
            .await
            .expect_err("a shared alias is ambiguous");
        for peer in &peers {
            assert!(error.to_string().contains(&peer.to_base64()));
        }
        assert_eq!(std::fs::read(&file).unwrap(), before);
        WireGuardHost::revoke_peer(&ctx, files, &peers[0].to_base64())
            .await
            .expect("select one public key");
    });
    let after: toml::Value = toml::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
    assert_eq!(after["bindings"][0]["revoked"].as_bool(), Some(true));
    assert_eq!(after["bindings"][1]["revoked"].as_bool(), Some(false));
    std::fs::remove_dir_all(directory).expect("remove private test state");
}
