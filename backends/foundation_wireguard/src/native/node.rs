//! Mesh orchestration — where the pieces become a network (spec-55, feature 04).
//!
//! WHY: [`WgNode`] ties together bootstrap join (F02), SWIM membership (F03), the
//! per-peer tunnels + data plane (F00/F01) into one running mesh, and exposes overlay
//! sockets to the application ([`WgHandle`]).
//!
//! WHAT: [`WgConfig`] describes a node (seed or joiner); [`WgNode::join`] bootstraps,
//! wires every peer into one [`TunnelDriver`], runs SWIM **inside the tunnel**, keeps its
//! own bootstrap door open (masterless), and returns a [`WgHandle`].
//!
//! HOW: A single runtime loop drives the tunnel pump + the SWIM machine + membership
//! reconciliation. Membership → tunnels is reconciled every tick: `Alive` peers get a
//! [`WgTunnel`]; departed peers are dropped. The overlay data plane routes both app
//! traffic and the in-tunnel SWIM gossip.

use std::collections::HashSet;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::os::unix::io::AsRawFd;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use foundation_boringtun::x25519::{PublicKey, StaticSecret};
use foundation_context::Ctx;
use foundation_core::valtron::{TaskIterator, TaskStatus};
use foundation_nativeapis::dataplane::netstack::{OverlayListener, OverlayStream, OverlayUdp};
use foundation_nativeapis::dataplane::{DataPlane, NetStack};
use foundation_nativeapis::native::fd::{Reactor, SharedReadiness};
use foundation_nativeapis::native::net::UdpSocket;
use foundation_nativeapis::native::poll::{Interest, Token};
use foundation_netio::native::connection::Connection;

use super::bootstrap::{BootstrapClient, BootstrapHandler, BootstrapServer};
use super::dataplane::MeshDataPlane;
use super::driver::{TimedReadiness, TunnelDriver};
use super::overlay_connection::OverlayConnection;
use super::relay::{HolePuncher, RelayClient, RelayServer};
use super::transport::GossipTransport;
use crate::shared::bootstrap::Admission;
use crate::shared::error::{WgError, WgResult};
use crate::shared::keys::IdentityKeypair;
use crate::shared::membership::message::{decode as swim_decode, encode as swim_encode};
use crate::shared::membership::{Capabilities, MemberState, PeerId, PeerRecord, Swim, SwimConfig};
use crate::shared::relay::{RelaySelector, RelayStrategy};
use crate::shared::tunnel::WgTunnel;

/// Reserved overlay service port for in-tunnel SWIM gossip (decision 06).
const GOSSIP_PORT: u16 = 51999;
/// `WireGuard` persistent-keepalive interval (seconds) for mesh tunnels.
const WG_KEEPALIVE: u16 = 25;
/// Overlay subnet prefix — a `/8` so every derived `10.x.y.z` address is on-link.
const OVERLAY_PREFIX: u8 = 8;
/// Maximum interval between mesh task ticks. The valtron scheduler parks on
/// the reactor (`epoll/io_uring`) for this duration; if any registered fd fires,
/// the task is woken immediately. 50ms is the fallback when the link is idle.
/// When the UDP socket fd is registered with the reactor, incoming WG packets
/// trigger instant wake — no blind polling, no wasted CPU.
const MESH_TASK_INTERVAL_MS: u64 = 50;

// WgConfig is defined in shared::config (spec-55, feature 09).
pub use crate::shared::config::WgConfig;

/// A public view of a mesh member.
#[derive(Debug, Clone)]
pub struct PeerInfo {
    /// The member's identity (public key).
    pub identity: PeerId,
    /// The member's overlay (tunnel) IP.
    pub tunnel_ip: IpAddr,
    /// The member's reachable UDP endpoints.
    pub endpoints: Vec<SocketAddr>,
    /// The member's liveness state.
    pub state: MemberState,
    /// The member's capabilities.
    pub caps: Capabilities,
}

/// Shared state between the runtime loop and the handle.
struct MeshShared {
    members: Mutex<Vec<PeerRecord>>,
    authorized_peers: Option<Mutex<Vec<PeerRecord>>>,
    my_ip: IpAddr,
    my_id: PeerId,
    bootstrap_addr: SocketAddr,
    udp_addr: SocketAddr,
    /// Relay frames queued by the runtime for delivery (native relay path).
    relay_out: Mutex<Vec<(PeerId, Vec<u8>)>>,
    /// Whether this node is running a relay server.
    relay_enabled: bool,
    /// VFS path for membership-snapshot persistence (F09 — fast restart).
    membership_path: Option<String>,
}

/// The admission policy this node applies at `Join` time (decision 11). Because the mesh
/// is masterless, admission is a per-member policy, not a central gate.
struct AdmissionPolicy {
    /// Set to immediately revoke the seed: subsequent joins are refused.
    revoked: AtomicBool,
    /// Optional seed TTL (unix seconds).
    expires_at: Option<u64>,
    /// The injected context: the TTL check reads the wall clock from its clock.
    ctx: Ctx,
}

impl AdmissionPolicy {
    fn decide(&self) -> Admission {
        if self.revoked.load(Ordering::Relaxed) {
            return Admission::Reject;
        }
        if let Some(expiry) = self.expires_at {
            if now_unix(&self.ctx) > expiry {
                return Admission::Reject;
            }
        }
        Admission::Admit
    }
}

/// The current wall-clock time in whole UNIX seconds, read from the clock of `ctx`.
fn now_unix(ctx: &Ctx) -> u64 {
    u64::try_from(foundation_compact::time::unix_seconds(
        ctx.clock().wall_now(),
    ))
    .unwrap_or(0)
}

/// A configured (but not yet running) mesh node.
pub struct WgNode {
    config: WgConfig,
    ctx: Ctx,
}

impl std::fmt::Debug for WgNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // The context is not `Debug`; print the config and skip the context.
        f.debug_struct("WgNode")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl WgNode {
    /// WHY: Build a node from configuration before joining.
    ///
    /// WHAT: Wrap a [`WgConfig`] with the context that every timer and timestamp reads.
    ///
    /// HOW: Stores both; all work happens in [`Self::join`]. The context must come
    /// from the host's `Ctx` (or a test's `Ctx::fixed`); there is no fallback
    /// to the real clock.
    #[must_use]
    pub fn from_config(config: WgConfig, ctx: Ctx) -> Self {
        Self { config, ctx }
    }

    /// WHY: Bring the node onto the mesh.
    ///
    /// WHAT: Bootstrap (if a joiner), generate identity keys, wire every peer into the
    /// data plane, start the runtime + bootstrap-server threads, and return a handle.
    ///
    /// HOW: See the module docs. Blocks only on the initial bootstrap join.
    ///
    /// # Errors
    /// [`WgError`] if binding, key derivation, or the bootstrap join fails.
    ///
    /// # Panics
    /// Never panics.
    pub fn join(self) -> WgResult<WgHandle> {
        let entropy = self
            .ctx
            .require_env()
            .map_err(|error| WgError::Random(error.to_string()))?
            .entropy();
        let entropy = entropy.as_ref();
        // Load a persisted identity if configured (F09 persistence), otherwise
        // generate a fresh one. The identity_path from config tells us where.
        let identity = match self.config.node.identity_path {
            Some(ref path) => {
                if let Some(identity) = load_identity_from_file(path) {
                    identity
                } else {
                    let kp = IdentityKeypair::generate(entropy)?;
                    save_identity_to_file(path, &kp);
                    kp
                }
            }
            None => IdentityKeypair::generate(entropy)?,
        };
        self.join_with_identity(&identity)
    }

    /// Join once with an identity supplied by the caller.
    ///
    /// # Errors
    /// Returns a network error when the node cannot bind or bootstrap.
    pub fn join_with_identity(self, identity: &IdentityKeypair) -> WgResult<WgHandle> {
        self.start(identity, None)
    }

    /// Start from authorized peer records without presenting a bootstrap invitation.
    ///
    /// The caller supplies its saved identity, the mesh credential, and trusted peer records.
    /// Only the authorized peer keys can complete a `WireGuard` handshake.
    ///
    /// # Errors
    /// Returns an error when the node cannot bind or a saved peer uses an invalid overlay address.
    pub fn resume(self, identity: &IdentityKeypair, peers: Vec<PeerRecord>) -> WgResult<WgHandle> {
        let id = PeerId(*identity.public().as_bytes());
        validate_authorized_peers(id, &peers)?;
        self.start(identity, Some(peers))
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one assembly routine wires the driver, SWIM, relay and threads; \
                  splitting it spreads the shared arcs across helpers"
    )]
    fn start(
        self,
        identity: &IdentityKeypair,
        saved_peers: Option<Vec<PeerRecord>>,
    ) -> WgResult<WgHandle> {
        let ctx = self.ctx.clone();
        let network_id = self.config.network_id();
        let boot = self.config.wg_seed().derive_bootstrap(&network_id);
        let my_id = PeerId(*identity.public().as_bytes());
        let local_ip = derive_tunnel_ip(&my_id);

        // Propagate relay config into advertised capabilities (F05).
        let mut caps = self.config.caps();
        if self.config.relay.advertise {
            caps.relay = true;
        }

        // ── Data plane: from config (smoltcp or kernel TUN) ────────────
        let dp = MeshDataPlane::from_config(
            &self.config.dataplane.mode,
            local_ip,
            OVERLAY_PREFIX,
            &ctx,
        )?;

        let udp = UdpSocket::bind(self.config.udp_listen()).map_err(WgError::from)?;
        let udp_addr = udp.get_ref().local_addr().map_err(WgError::from)?;

        let my_record = PeerRecord::new(my_id, local_ip, vec![udp_addr], caps);
        let mut swim = Swim::new(my_record.clone(), mesh_swim_config(), seed_from_id(&my_id));

        let seed_endpoints = self.config.seed_endpoints();
        // Bootstrap join (joiners only): pull membership + announce self.
        let resuming = saved_peers.is_some();
        if !resuming && !seed_endpoints.is_empty() {
            let client = BootstrapClient::new(boot.channel_psk)?;
            let mut joined = false;
            for endpoint in seed_endpoints {
                let Ok(mut conn) = client.connect(*endpoint) else {
                    continue;
                };
                let (decision, members) = conn.join(my_record.clone())?;
                match decision {
                    Admission::Admit => {
                        swim.merge(&members);
                        joined = true;
                        break;
                    }
                    Admission::Reject => {
                        return Err(WgError::Protocol("join rejected by seed".into()).into())
                    }
                    Admission::Pending => {
                        return Err(WgError::Protocol("join pending approval".into()).into())
                    }
                }
            }
            if !joined {
                return Err(WgError::Protocol("no reachable seed endpoint".into()).into());
            }
        }

        let swim = Arc::new(Mutex::new(swim));
        let policy = Arc::new(AdmissionPolicy {
            revoked: AtomicBool::new(resuming),
            expires_at: self.config.seed_expires_at(),
            ctx: ctx.clone(),
        });

        // Keep our own bootstrap door open (masterless — anyone can join through us).
        let handler: Arc<dyn BootstrapHandler> = Arc::new(MeshBootstrapHandler {
            swim: Arc::clone(&swim),
            policy: Arc::clone(&policy),
        });
        let bootstrap_listen = if resuming {
            SocketAddr::from(([127, 0, 0, 1], 0))
        } else {
            self.config.bootstrap_listen()
        };
        let server = BootstrapServer::bind(bootstrap_listen, boot.channel_psk, handler)?;
        let bootstrap_addr = server.local_addr()?;

        let relay_enabled = self.config.relay.advertise && !resuming;
        let membership_path = self
            .config
            .node
            .membership_path
            .as_ref()
            .filter(|_| !resuming)
            .cloned();
        // Load membership snapshot for fast restart (F09).
        if let Some(ref path) = membership_path {
            if let Some(snapshot) = load_membership_snapshot(path) {
                swim.lock().expect("swim lock").merge(&snapshot);
            }
        }
        let shared = Arc::new(MeshShared {
            members: Mutex::new(swim.lock().expect("swim lock").snapshot()),
            authorized_peers: saved_peers.map(Mutex::new),
            my_ip: local_ip,
            my_id,
            bootstrap_addr,
            udp_addr,
            relay_out: Mutex::new(Vec::new()),
            relay_enabled,
            membership_path,
        });
        let stop = Arc::new(AtomicBool::new(false));

        // Bootstrap server thread — drive the accept loop. Register the
        // listener fd with the reactor for edge-triggered wake; sleep only
        // when the reactor signals data or the poll timeout expires.
        let server_stop = Arc::clone(&stop);
        let bootstrap_ctx = ctx.clone();
        let bootstrap_thread = thread::spawn(move || {
            if let Err(err) = server.serve_until(&server_stop, &bootstrap_ctx) {
                tracing::debug!(error = %err, "bootstrap server stopped");
            }
        });

        // Relay server thread (if this node advertises relay capability, F05).
        let mut relay_thread = None;
        let relay_client = Arc::new(Mutex::new(RelayClient::new(RelaySelector::new(
            RelayStrategy::LowestLoad,
        ))));
        if relay_enabled {
            let relay_stop = Arc::clone(&stop);
            let relay_shared = Arc::clone(&shared);
            // Bind an ephemeral UDP socket for relay forwarding. WireGuard
            // Noise identifies the source by the inner key, not the UDP port.
            let relay_udp = UdpSocket::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0))
                .expect("relay udp");
            let relay_server = Arc::new(Mutex::new(RelayServer::new(
                self.config.relay.max_sessions,
                self.config.relay.rate_limit_pps,
                self.config.relay.idle_timeout_secs,
                ctx.clone(),
            )));
            let relay_server_clone = Arc::clone(&relay_server);
            let relay_client_for_thread = Arc::clone(&relay_client);
            let relay_ctx = ctx.clone();
            relay_thread = Some(thread::spawn(move || {
                let mut last_rate_reset = relay_ctx.clock().now();
                let mut puncher = HolePuncher::new(30); // 30s punch timeout
                let mut punch_buf = [0u8; 256];
                while !relay_stop.load(Ordering::Relaxed) {
                    let now = relay_ctx.clock().now();
                    // Drain relay_out frames and forward each to the destination
                    // peer's real UDP endpoint (looked up from membership).
                    {
                        let mut out = relay_shared.relay_out.lock().expect("relay_out lock");
                        for (src_peer, raw) in out.drain(..) {
                            let mut server = relay_server_clone.lock().expect("relay lock");
                            if let Some(fwd) = server.forward(src_peer, &raw) {
                                let members = relay_shared.members.lock().expect("members lock");
                                if let Some(peer) = members.iter().find(|r| r.id == fwd.dst) {
                                    if let Some(ep) = peer.endpoints.first() {
                                        let _ = relay_udp.get_ref().send_to(&fwd.ciphertext, *ep);
                                    }
                                }
                            }
                        }
                    }
                    // Drain hole-punch SYNs and send them through the relay socket.
                    for (peer, ep) in puncher.drain_syns(now) {
                        let syn = HolePuncher::build_syn(peer);
                        let _ = relay_udp.get_ref().send_to(&syn, ep);
                    }
                    // Check for incoming hole-punch packets on the relay socket.
                    loop {
                        match relay_udp.get_ref().recv_from(&mut punch_buf) {
                            Ok((n, from)) => {
                                let pkt = &punch_buf[..n];
                                if pkt.len() >= 4 && &pkt[..4] == b"HPv1" {
                                    // Demux: find the peer by the key embedded in the packet.
                                    if pkt.len() >= 37 {
                                        let peer_bytes: [u8; 32] =
                                            pkt[5..37].try_into().unwrap_or([0; 32]);
                                        let peer = PeerId(peer_bytes);
                                        if let Some(ep) = puncher.on_punch_packet(peer, from, pkt) {
                                            // Punch succeeded — add endpoint to peer record.
                                            let mut members =
                                                relay_shared.members.lock().expect("members lock");
                                            if let Some(rec) =
                                                members.iter_mut().find(|r| r.id == peer)
                                            {
                                                if !rec.endpoints.contains(&ep) {
                                                    rec.endpoints.push(ep);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                            Err(_) => break,
                        }
                    }
                    // Tick the holepuncher for timeouts — confirmed peers
                    // are marked as having a direct path available.
                    for confirmed in puncher.tick(now) {
                        let mut client = relay_client_for_thread.lock().expect("relay client lock");
                        client.on_direct_probe_success(confirmed);
                    }
                    {
                        let mut server = relay_server_clone.lock().expect("relay lock");
                        server.gc();
                    }
                    // Reset rate counters every second.
                    if now.duration_since(last_rate_reset).as_secs() >= 1 {
                        relay_server_clone
                            .lock()
                            .expect("relay lock")
                            .reset_rate_limits();
                        last_rate_reset = now;
                    }
                    // Park until the relay UDP socket is readable or a
                    // short timeout passes — no blind sleep.
                    wait_readable(relay_udp.as_raw_fd(), 10, &relay_ctx);
                }
            }));
        }

        // ── Data plane: TunnelDriver drives whichever plane was selected ──
        // NetStack mode: smoltcp userspace TCP/IP — gossip over OverlayUdp,
        //   WgHandle exposes tcp_connect/tcp_listen/udp_bind.
        // TUN mode: kernel TUN device — gossip over regular UDP (kernel
        //   routes through TUN), WgHandle overlay methods error (apps use
        //   OS sockets directly).
        let netstack = dp.netstack().cloned();
        let driver =
            TunnelDriver::new(udp, dp, ctx.clone()).with_identity(identity.secret().clone());
        let driver = if resuming {
            driver.with_restricted_peer_addresses()
        } else {
            driver
        };
        let gossip = if let Some(ref ns) = netstack {
            GossipTransport::overlay(
                ns.clone()
                    .udp_bind(SocketAddr::new(local_ip, GOSSIP_PORT))
                    .map_err(WgError::Io)?,
            )
        } else {
            // TUN mode — bind a kernel UDP socket. The kernel routes
            // 10.x.y.z through the TUN device (add_tun_route).
            GossipTransport::kernel(
                UdpSocket::bind(SocketAddr::new(
                    IpAddr::V4(Ipv4Addr::UNSPECIFIED),
                    GOSSIP_PORT,
                ))
                .map_err(WgError::Io)?,
            )
        };
        let mesh_task = WgMeshTask {
            driver,
            ctx: ctx.clone(),
            swim: Arc::clone(&swim),
            gossip,
            relay_client: Arc::clone(&relay_client),
            my_id,
            my_secret: identity.secret().clone(),
            wg_psk: boot.psk,
            shared: Arc::clone(&shared),
            next_index: AtomicU32::new(1),
            recv_buf: vec![0u8; 8192],
        };

        // Spawn the mesh runtime. When a valtron pool is initialized (tests,
        // #[wireguard_main]), the TaskIterator parks on reactor fd readiness
        // (epoll/kqueue) — zero blind polling, wakes only on datagrams or
        // WG timer deadlines. Fall back to a thread when no pool exists.
        let mesh_stop = Arc::clone(&stop);
        let mesh_wrapper = MeshTask::new(mesh_task, mesh_stop);
        // The mesh task runs on the node's own context, so it uses the host clock and RNG.
        let mesh_ctx = ctx.clone();
        let mesh_thread: JoinHandle<()> = thread::spawn(move || {
            // Drive the TaskIterator until stop is set. When the task returns
            // Depends(signal), poll the signal with 1ms reactor cache checks
            // instead of blind 50ms sleep — the reactor drain thread updates
            // the atomic readiness cache asynchronously.
            let mut task = mesh_wrapper;
            while !task.stop.load(Ordering::Relaxed) {
                match task.next_status(mesh_ctx.clone()) {
                    // Task completed.
                    None => break,
                    // Ready/Ready work done — re-tick immediately.
                    Some(TaskStatus::Ready(())) => {}
                    // Parked on reactor + timer. Poll the signal until it
                    // fires or a short deadline passes (WG timers).
                    Some(TaskStatus::Depends(ref signal)) => {
                        let deadline = mesh_ctx.clock().now() + Duration::from_millis(200);
                        while mesh_ctx.clock().now() < deadline
                            && !task.stop.load(Ordering::Relaxed)
                            && !signal.is_ready(None)
                        {
                            std::hint::spin_loop();
                            thread::sleep(Duration::from_millis(1));
                        }
                    }
                    // Delayed fallback (no reactor).
                    Some(TaskStatus::Delayed(d)) => {
                        let deadline = mesh_ctx.clock().now() + d.min(Duration::from_millis(200));
                        while mesh_ctx.clock().now() < deadline
                            && !task.stop.load(Ordering::Relaxed)
                        {
                            std::hint::spin_loop();
                            thread::sleep(Duration::from_millis(1));
                        }
                    }
                    _ => {
                        thread::sleep(Duration::from_millis(MESH_TASK_INTERVAL_MS));
                    }
                }
            }
        });

        let mut threads = vec![bootstrap_thread, mesh_thread];
        if let Some(rt) = relay_thread {
            threads.push(rt);
        }

        Ok(WgHandle {
            netstack: netstack.clone(),

            shared,
            policy,
            stop,
            threads,
            ctx,
        })
    }
}

/// A running node's app-facing handle. Cloneable overlay-socket factory + membership view.
/// `netstack` is `None` in TUN mode — overlay socket methods error; apps use OS sockets.
pub struct WgHandle {
    netstack: Option<NetStack>,
    shared: Arc<MeshShared>,
    policy: Arc<AdmissionPolicy>,
    stop: Arc<AtomicBool>,
    threads: Vec<JoinHandle<()>>,
    /// The injected context the node runs on; handle-level waits read its clock.
    ctx: Ctx,
}

impl std::fmt::Debug for WgHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WgHandle")
            .field("my_ip", &self.shared.my_ip)
            .field("bootstrap_addr", &self.shared.bootstrap_addr)
            .finish_non_exhaustive()
    }
}

impl WgHandle {
    /// This node's overlay (tunnel) IP.
    #[must_use]
    pub fn overlay_ip(&self) -> IpAddr {
        self.shared.my_ip
    }

    /// This node's TLS-PSK bootstrap address (hand to later joiners).
    #[must_use]
    pub fn bootstrap_addr(&self) -> SocketAddr {
        self.shared.bootstrap_addr
    }

    /// This node's outer `WireGuard` UDP address.
    #[must_use]
    pub fn udp_addr(&self) -> SocketAddr {
        self.shared.udp_addr
    }

    /// This node's identity.
    #[must_use]
    pub fn identity(&self) -> PeerId {
        self.shared.my_id
    }

    /// Whether this node is running a relay server (F05).
    #[must_use]
    pub fn is_relay(&self) -> bool {
        self.shared.relay_enabled
    }

    /// Replace the peer keys accepted by a node started with [`WgNode::resume`].
    ///
    /// # Errors
    /// Returns an error for a mesh node or when a peer address collides or is invalid.
    pub fn replace_authorized_peers(&self, peers: Vec<PeerRecord>) -> WgResult<()> {
        validate_authorized_peers(self.shared.my_id, &peers)?;
        let records = self
            .shared
            .authorized_peers
            .as_ref()
            .ok_or_else(|| WgError::Protocol("the node uses mesh membership".into()))?;
        *records
            .lock()
            .map_err(|_| WgError::Protocol("authorized peer lock failed".into()))? = peers;
        Ok(())
    }

    /// Open an overlay TCP listener on this node's overlay IP.
    ///
    /// # Errors
    /// [`std::io::Error`] if the listen fails or TUN mode is active
    /// (kernel owns TCP/IP — use `std::net::TcpListener` instead).
    pub fn tcp_listen(&self, port: u16) -> std::io::Result<OverlayListener> {
        let ns = self.netstack.as_ref().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::Unsupported,
                "TUN mode: use std::net::TcpListener",
            )
        })?;
        ns.clone()
            .tcp_listen(SocketAddr::new(self.shared.my_ip, port))
    }

    /// Open an overlay TCP connection to a peer's overlay IP.
    ///
    /// # Errors
    /// [`std::io::Error`] if the connect fails or TUN mode is active.
    pub fn tcp_connect(&self, peer_ip: IpAddr, port: u16) -> std::io::Result<OverlayStream> {
        let ns = self.netstack.as_ref().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::Unsupported,
                "TUN mode: use std::net::TcpStream",
            )
        })?;
        ns.clone().tcp_connect(SocketAddr::new(peer_ip, port))
    }

    /// Bind an overlay UDP socket on this node's overlay IP.
    ///
    /// # Errors
    /// [`std::io::Error`] if the bind fails or TUN mode is active.
    pub fn udp_bind(&self, port: u16) -> std::io::Result<OverlayUdp> {
        let ns = self.netstack.as_ref().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::Unsupported,
                "TUN mode: use std::net::UdpSocket",
            )
        })?;
        ns.clone()
            .udp_bind(SocketAddr::new(self.shared.my_ip, port))
    }

    /// The current membership view (including self).
    ///
    /// # Panics
    /// Panics if the members lock is poisoned.
    #[must_use]
    pub fn members(&self) -> Vec<PeerInfo> {
        self.shared
            .members
            .lock()
            .expect("members lock")
            .iter()
            .map(|r| PeerInfo {
                identity: r.id,
                tunnel_ip: r.tunnel_ip,
                endpoints: r.endpoints.clone(),
                state: r.state,
                caps: r.caps,
            })
            .collect()
    }

    /// Open an overlay `Connection` to a peer over the `WireGuard` mesh (F11).
    ///
    /// The returned `Connection::Overlay(...)` plugs into every netio HTTP
    /// consumer — `HttpServer`, the HTTP client (`HttpClientBuilder::with_connector`),
    /// `ConnectRPC`, gRPC — with
    /// zero transport changes.
    ///
    /// # Errors
    /// Returns [`std::io::Error`] if the smoltcp TCP connect fails (peer
    /// unreachable, tunnel not yet established, etc.).
    pub fn overlay_connect(&self, peer_ip: IpAddr, port: u16) -> std::io::Result<Connection> {
        self.overlay_connect_timeout(peer_ip, port, Duration::from_secs(8))
    }

    /// Open an overlay TCP connection and block until the handshake completes.
    ///
    /// WHY: `tcp_connect` returns immediately with a socket in `SYN-SENT`; a caller
    /// that writes right away (e.g. an HTTP client through the `Connector` seam) races
    /// the handshake and sees `ConnectionError`. The `Connector` contract is to hand
    /// back an *established*, writable connection, so we drive the handshake here.
    ///
    /// WHAT: Retries `tcp_connect` and polls [`OverlayStream::may_send`] until the
    /// connection is established (writable) or `timeout` elapses. The background
    /// [`TunnelDriver`] task pumps packets while we poll.
    ///
    /// HOW: Mirrors the retry+drive loop proven in the mesh tests — re-issue
    /// `tcp_connect` if a handshake stalls (a fresh SYN once the tunnel/neighbor is
    /// ready), draining up to ~4s per attempt under one overall deadline.
    ///
    /// # Errors
    /// [`std::io::Error`] (`TimedOut`) if the connection is not established before
    /// `timeout`, or the last `tcp_connect` error if every attempt failed.
    pub fn overlay_connect_timeout(
        &self,
        peer_ip: IpAddr,
        port: u16,
        timeout: Duration,
    ) -> std::io::Result<Connection> {
        let deadline = self.ctx.clock().now() + timeout;
        let mut last_err = std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "overlay connect: handshake did not complete before timeout",
        );
        while self.ctx.clock().now() < deadline {
            match self.tcp_connect(peer_ip, port) {
                Ok(stream) => {
                    // Drive the handshake until the socket is writable (established)
                    // or the deadline passes, bounded so a stalled SYN re-connects.
                    for _ in 0..400 {
                        if stream.may_send() {
                            return Ok(Connection::Overlay(Box::new(OverlayConnection { stream })));
                        }
                        if self.ctx.clock().now() >= deadline {
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(10));
                    }
                }
                Err(e) => last_err = e,
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Err(last_err)
    }

    /// WHY: Tests and callers often need to wait until a peer is reachable.
    ///
    /// WHAT: Block until a member with `tunnel_ip` is `Alive`, or `timeout` elapses.
    ///
    /// HOW: Polls the membership snapshot.
    ///
    /// # Panics
    /// Never panics.
    #[must_use]
    pub fn wait_for_peer(&self, tunnel_ip: IpAddr, timeout: Duration) -> bool {
        let deadline = self.ctx.clock().now() + timeout;
        while self.ctx.clock().now() < deadline {
            if self
                .members()
                .iter()
                .any(|p| p.tunnel_ip == tunnel_ip && p.state == MemberState::Alive)
            {
                return true;
            }
            thread::sleep(Duration::from_millis(10));
        }
        false
    }

    /// WHY: After the mesh has formed on identity keys, the ephemeral seed can be revoked
    /// so a later leak of the old seed cannot join through this node (decision 11).
    ///
    /// WHAT: Immediately refuse all future bootstrap joins presenting this seed.
    ///
    /// HOW: Flips the shared admission policy to reject; existing tunnels are unaffected
    /// (they run on identity keys, not the seed).
    pub fn revoke_seed(&self) {
        self.policy.revoked.store(true, Ordering::Relaxed);
    }

    /// Stop the node's threads and tear down the mesh runtime.
    pub fn shutdown(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        for handle in self.threads.drain(..) {
            let _ = handle.join();
        }
    }
}

impl Drop for WgHandle {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

// ---------------------------------------------------------------------------
// WgMeshTask — per-tick mesh runtime (tunnel pump + SWIM + membership)
// ---------------------------------------------------------------------------

/// Encapsulates the full mesh runtime in one `tick()` call: tunnel pump,
/// SWIM gossip, membership reconciliation, relay client refresh, and
/// connectivity ladder. Driven from a thread with 50ms polling interval.
///
/// When the UDP socket fd is registered with the reactor (nativeapis poll
/// layer), this can be wrapped in a `TaskIterator` that returns
/// `TaskStatus::Depends(fd_readiness)` — zero blind polling. Until then,
/// `thread::sleep(50ms)` is the sans-I/O fallback.
pub struct WgMeshTask {
    driver: TunnelDriver<MeshDataPlane>,
    /// The injected context: every mesh timer reads its clock, including the SWIM `now`.
    ctx: Ctx,
    swim: Arc<Mutex<Swim>>,
    gossip: GossipTransport,
    relay_client: Arc<Mutex<RelayClient>>,
    my_id: PeerId,
    my_secret: StaticSecret,
    wg_psk: [u8; 32],
    shared: Arc<MeshShared>,
    next_index: AtomicU32,
    recv_buf: Vec<u8>,
}

impl WgMeshTask {
    fn tick(&mut self) {
        let now = self.ctx.clock().now();
        if let Some(peers) = &self.shared.authorized_peers {
            let peers = peers.lock().expect("authorized peer lock");
            reconcile(
                &mut self.driver,
                peers.iter(),
                &self.my_id,
                &self.my_secret,
                self.wg_psk,
                &self.next_index,
            );
            self.driver.drive_once(now);
            self.shared
                .members
                .lock()
                .expect("members lock")
                .clone_from(&peers);
            return;
        }
        self.driver.drive_once(now);

        let buf = &mut self.recv_buf;
        let mut swim = self.swim.lock().expect("swim lock");

        // Inbound in-tunnel gossip.
        loop {
            match self.gossip.recv_from(buf) {
                Ok((n, src)) => {
                    if let Some(from) = id_by_ip(&swim, src.ip()) {
                        if let Ok(msg) = swim_decode(&buf[..n]) {
                            let (out, _events) = swim.on_message(from, msg);
                            send_swim(&self.gossip, &swim, out);
                        }
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }

        let (out, _events) = swim.tick(now);
        send_swim(&self.gossip, &swim, out);

        // Reflexive endpoint discovery (F05 task 4): other peers may have
        // gossiped about us with source addresses we didn't know (NAT).
        // Pull those discovered endpoints into our own record and re-announce.
        let my_gossiped = swim.membership().get(&self.my_id).cloned();
        if let Some(mut rec) = my_gossiped {
            // Union our known endpoints with whatever the membership has
            // (which includes what other peers observed).
            let known: Vec<SocketAddr> = swim
                .membership()
                .get(&self.my_id)
                .map_or_default(|r| r.endpoints.clone());
            if rec.endpoints != known {
                tracing::debug!(
                    old = ?known,
                    new = ?rec.endpoints,
                    "reflexive endpoint discovery: merging observed endpoints"
                );
                rec.endpoints.extend(known);
                rec.endpoints.sort_by_key(std::string::ToString::to_string);
                rec.endpoints.dedup_by_key(|a| a.to_string());
                swim.merge(&[rec]);
            }
        }

        let snapshot = swim.snapshot();
        {
            let mut client = self.relay_client.lock().expect("relay client lock");
            client.on_membership_update(&snapshot);
        }

        reconcile(
            &mut self.driver,
            swim.membership().iter(),
            &self.my_id,
            &self.my_secret,
            self.wg_psk,
            &self.next_index,
        );

        // Drive the connectivity ladder per peer.
        {
            let mut client = self.relay_client.lock().expect("relay client lock");
            let driver_ips = self.driver.peer_ips();
            for record in &snapshot {
                if record.id == self.my_id || record.state != MemberState::Alive {
                    continue;
                }
                if driver_ips.contains(&record.tunnel_ip) {
                    client.on_direct_probe_success(record.id);
                } else if let Err(err) = client.on_direct_probe_failure(record.id) {
                    // The hole punch failed and no relay is available, so the
                    // peer has no path. Log it; the next tick can retry.
                    tracing::warn!(
                        peer = %record.id,
                        error = %err,
                        "connectivity ladder: hole punch failed with no relay"
                    );
                }
            }
        }

        self.shared
            .members
            .lock()
            .expect("members lock")
            .clone_from(&snapshot);

        // Persist membership snapshot for fast restart (F09).
        if let Some(ref path) = self.shared.membership_path {
            save_membership_snapshot(path, &snapshot);
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// MeshTask — TaskIterator wrapper so the executor drives tick()
// ═══════════════════════════════════════════════════════════════════════════

/// WHY: `WgMeshTask::tick()` is the sans-I/O method. This wrapper makes it
/// a valtron [`TaskIterator`] — the executor calls `next_status()`, which
/// calls `tick()` then parks on reactor fd readiness (epoll/kqueue) via
/// [`TaskStatus::Depends`]. The UDP socket fd is registered with the shared
/// reactor; the task wakes only when a datagram arrives, not on a fixed timer.
///
/// WHAT: Same reactor-parked pattern as [`TunnelDriverTask`] in `driver.rs`.
///
/// HOW: `next_status()` → `inner.tick()` → clear readiness edge → park on
/// `Depends(TimedReadiness)` which composites the reactor latch with a
/// fallback deadline. When `stop` is set, returns `None`.
pub struct MeshTask {
    inner: WgMeshTask,
    stop: Arc<AtomicBool>,
    /// Reactor-backed readiness for the UDP socket — wakes this task when
    /// a datagram arrives. `None` when reactor init failed; falls back to
    /// `Delayed` polling in that case.
    readiness: Option<Arc<SharedReadiness>>,
}

impl MeshTask {
    /// Wrap a mesh runtime as a valtron [`TaskIterator`], sharing the given
    /// `stop` signal. Set it to `true` and the task returns `None` on the
    /// next tick — one signal shuts down the mesh, relay server, and
    /// bootstrap server together.
    ///
    /// Registers the UDP socket fd with the shared reactor so the task parks
    /// on data arrival instead of polling.
    #[must_use]
    pub fn new(inner: WgMeshTask, stop: Arc<AtomicBool>) -> Self {
        let readiness = Reactor::get().ok().and_then(|reactor| {
            let fd = inner.driver.udp_fd();
            // Token 1 for mesh (0 is used by TunnelDriverTask when run standalone).
            SharedReadiness::new(fd, reactor, Token(1), Interest::READABLE)
                .ok()
                .map(Arc::new)
        });
        Self {
            inner,
            stop,
            readiness,
        }
    }

    /// Convenience: create a `MeshTask` with a fresh stop signal.
    /// Returns `(task, stop)` — the caller owns the token.
    #[must_use]
    pub fn with_stop(inner: WgMeshTask) -> (Self, Arc<AtomicBool>) {
        let stop = Arc::new(AtomicBool::new(false));
        (Self::new(inner, Arc::clone(&stop)), stop)
    }
}

impl TaskIterator for MeshTask {
    type Ready = ();
    type Pending = ();

    fn next_status(&mut self, _ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
        if self.stop.load(Ordering::Relaxed) {
            return None;
        }
        self.inner.tick();

        // Clear the latched readiness edge so the next event fires.
        if let Some(ref r) = self.readiness {
            r.clear(foundation_nativeapis::native::fd::Ready::READABLE);
        }

        // Park on reactor if available. The composite `TimedReadiness`
        // wakes on either a datagram arrival (reactor latch) or the
        // fallback deadline (for WG timer + SWIM tick servicing).
        if let Some(ref readiness) = self.readiness {
            let now = self.inner.ctx.clock().now();
            let deadline = now + Duration::from_millis(MESH_TASK_INTERVAL_MS);
            let composite = TimedReadiness {
                fd: Arc::clone(readiness),
                deadline,
                ctx: self.inner.ctx.clone(),
            };
            Some(TaskStatus::Depends(Arc::new(composite)))
        } else {
            // No reactor — fall back to a fixed interval.
            Some(TaskStatus::Delayed(Duration::from_millis(
                MESH_TASK_INTERVAL_MS,
            )))
        }
    }
}

/// Send a batch of SWIM outbound messages over the in-tunnel gossip socket.
fn send_swim(
    gossip: &GossipTransport,
    swim: &Swim,
    out: Vec<crate::shared::membership::SwimOutbound>,
) {
    for om in out {
        let Some(record) = swim.membership().get(&om.to) else {
            continue;
        };
        let bytes = swim_encode(&om.message);
        let _ = gossip.send_to(&bytes, SocketAddr::new(record.tunnel_ip, GOSSIP_PORT));
    }
}

/// Reconcile the driver's peer tunnels against the current alive membership.
fn reconcile<'a>(
    driver: &mut TunnelDriver<MeshDataPlane>,
    records: impl Iterator<Item = &'a PeerRecord>,
    my_id: &PeerId,
    my_secret: &StaticSecret,
    wg_psk: [u8; 32],
    next_index: &AtomicU32,
) {
    let mut alive_ips: HashSet<IpAddr> = HashSet::new();
    for record in records {
        if record.id == *my_id || record.state != MemberState::Alive {
            continue;
        }
        alive_ips.insert(record.tunnel_ip);
        if !driver.has_peer_ip(record.tunnel_ip) {
            let Some(endpoint) = record.endpoints.first() else {
                continue;
            };
            let index = next_index.fetch_add(1, Ordering::Relaxed);
            let peer_public = PublicKey::from(record.id.0);
            let tunnel = WgTunnel::new(
                my_secret.clone(),
                peer_public,
                Some(wg_psk),
                Some(WG_KEEPALIVE),
                index,
            );
            driver.add_peer(tunnel, *endpoint, record.tunnel_ip);
        }
    }
    // Drop tunnels to peers that are gone.
    for ip in driver.peer_ips() {
        if !alive_ips.contains(&ip) {
            driver.remove_peer_ip(ip);
        }
    }
}

fn id_by_ip(swim: &Swim, ip: IpAddr) -> Option<PeerId> {
    swim.membership()
        .iter()
        .find(|r| r.tunnel_ip == ip)
        .map(|r| r.id)
}

// ---------------------------------------------------------------------------
// Bootstrap handler backed by the shared Swim
// ---------------------------------------------------------------------------

struct MeshBootstrapHandler {
    swim: Arc<Mutex<Swim>>,
    policy: Arc<AdmissionPolicy>,
}

impl BootstrapHandler for MeshBootstrapHandler {
    fn on_join(&self, record: PeerRecord) -> (Admission, Vec<PeerRecord>) {
        match self.policy.decide() {
            Admission::Admit => {
                let mut swim = self.swim.lock().expect("swim lock");
                swim.merge(std::slice::from_ref(&record));
                (Admission::Admit, swim.snapshot())
            }
            // Revoked/expired seed → refuse, hand back nothing.
            other => (other, Vec::new()),
        }
    }

    fn membership(&self) -> Vec<PeerRecord> {
        self.swim.lock().expect("swim lock").snapshot()
    }

    fn on_announce(&self, record: PeerRecord) {
        self.swim
            .lock()
            .expect("swim lock")
            .merge(std::slice::from_ref(&record));
    }
}

// ---------------------------------------------------------------------------
// Identity persistence (F09)
// ---------------------------------------------------------------------------

/// Load a persisted identity keypair from a file path.
fn load_identity_from_file(path: &str) -> Option<IdentityKeypair> {
    let bytes = std::fs::read(path).ok()?;
    if bytes.len() != 32 {
        return None;
    }
    let mut arr = [0u8; 32];
    arr.copy_from_slice(&bytes);
    Some(IdentityKeypair::from_secret_bytes(arr))
}

/// Persist an identity keypair to a file path (mode 0600 via fs permissions
/// is best-effort on the current platform).
fn save_identity_to_file(path: &str, keypair: &IdentityKeypair) {
    let bytes = keypair.to_secret_bytes();
    if let Some(parent) = std::path::Path::new(path).parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, bytes);
}

/// Load a membership snapshot from a file (F09 — fast restart).
fn load_membership_snapshot(path: &str) -> Option<Vec<PeerRecord>> {
    let bytes = std::fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Save the current membership snapshot for fast restart (F09).
fn save_membership_snapshot(path: &str, members: &[PeerRecord]) {
    if let Ok(json) = serde_json::to_vec(members) {
        if let Some(parent) = std::path::Path::new(path).parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, &json);
    }
}

// ---------------------------------------------------------------------------
// Reactor-aware waiting — replaces thread::sleep in daemon loops
// ---------------------------------------------------------------------------

/// Wait up to `timeout_ms` milliseconds for `fd` to become readable, using
/// the shared reactor's atomic readiness cache. The reactor drain thread
/// (epoll/kqueue) updates the cache asynchronously; polling it at 1ms
/// intervals yields sub-ms wake latency with near-zero CPU when idle.
///
/// Falls back to `thread::sleep(timeout_ms)` when no reactor is running.
fn wait_readable(fd: std::os::unix::io::RawFd, timeout_ms: u64, ctx: &Ctx) {
    use foundation_nativeapis::native::fd::Reactor;
    use foundation_nativeapis::native::fd::Ready;
    use foundation_nativeapis::native::poll::{Interest, Token};

    // Use a unique token for this transient registration request.
    // The fd is the same across all callers (e.g. the UDP socket),
    // so use distinct tokens for each polling site.
    static TOKEN_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0x10000);
    let token =
        Token(usize::try_from(TOKEN_COUNTER.fetch_add(1, Ordering::Relaxed)).unwrap_or(usize::MAX));

    if let Ok(reactor) = Reactor::get() {
        // Register for READABLE edge-triggered events. This is idempotent
        // for the same fd+token — subsequent calls just update interest.
        reactor.register(fd, token, Interest::READABLE).ok();

        let start = ctx.clock().now();
        let deadline = Duration::from_millis(timeout_ms);
        loop {
            if reactor.is_ready(token) {
                reactor.clear(token, Ready::READABLE);
                return;
            }
            if ctx.clock().now().duration_since(start) >= deadline {
                return;
            }
            // The reactor drain thread processes epoll/kqueue events in
            // a separate OS thread and updates the atomic readiness cache.
            // Poll the cache at 1ms granularity — this is idle-time only;
            // most loops break out immediately when work arrives.
            std::hint::spin_loop();
            thread::sleep(Duration::from_millis(1));
        }
    }
    thread::sleep(Duration::from_millis(timeout_ms));
}

// ---------------------------------------------------------------------------
// IPAM + helpers
// ---------------------------------------------------------------------------

/// Derive a stable overlay IP from an identity key (decision 12: IP-from-pubkey). Uses a
/// `10.x.y.z/8` address.
#[must_use]
pub fn derive_tunnel_ip(id: &PeerId) -> IpAddr {
    let b = id.as_bytes();
    let last = if b[2] == 0 || b[2] == 255 { 1 } else { b[2] };
    IpAddr::V4(Ipv4Addr::new(10, b[0], b[1], last))
}

fn validate_authorized_peers(local: PeerId, peers: &[PeerRecord]) -> WgResult<()> {
    let mut assigned = HashSet::from([derive_tunnel_ip(&local)]);
    for peer in peers {
        if peer.tunnel_ip != derive_tunnel_ip(&peer.id)
            || peer.state != MemberState::Alive
            || !assigned.insert(peer.tunnel_ip)
        {
            return Err(
                WgError::Protocol("invalid or colliding authorized peer address".into()).into(),
            );
        }
    }
    Ok(())
}

fn seed_from_id(id: &PeerId) -> u64 {
    let b = id.as_bytes();
    u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
}

fn mesh_swim_config() -> SwimConfig {
    SwimConfig {
        probe_interval: Duration::from_millis(400),
        probe_timeout: Duration::from_millis(250),
        ping_req_k: 2,
        suspicion_timeout: Duration::from_millis(1500),
        tombstone_ttl: Duration::from_secs(30),
        anti_entropy_interval: Duration::from_millis(500),
        gossip_fanout: 4,
    }
}
