//! The Firecracker guest network (spec 92, feature 02, task T11).
//!
//! WHY: A Firecracker guest sends Ethernet frames through a virtio-net device, and a
//! TAP device carries those frames on the host. A TAP device has one holder, so the
//! Firecracker process cannot share it with a user-space stack. The guest network
//! therefore has two parts. The `agent_sandbox fc_net` role creates a private user and
//! network namespace, makes the TAP device there, and bridges its frames to this
//! process over a Unix datagram pair with an `AF_PACKET` socket. This process runs the
//! smoltcp stack from `foundation_nativeapis` in Ethernet mode.
//! It relays guest traffic to the host and published loopback connections to the guest.
//! The relay needs no host routing or firewall rule.
//!
//! WHAT: [`GuestNetworkConfig`] holds every value of the link. [`NetworkRuntime`]
//! runs the stack and the relays in the control plane. [`run_helper`] is the entry
//! point of the helper program.
//!
//! HOW: The control plane spawns the helper with the Firecracker program after `--`.
//! The helper calls `unshare(2)` for a user namespace and a network namespace, makes
//! the TAP device, opens an `AF_PACKET` socket on it, starts Firecracker, and copies
//! frames between the packet socket and descriptor 3, which is one end of the Unix
//! datagram pair. It runs no `ip` command. The control plane copies frames between its
//! end and the stack. The namespace ends when its last holder ends: the helper, which
//! Firecracker's parent-death signal ends with it. The control plane stops the runtime
//! by its own thread handle and kills the helper by its saved process handle; it never
//! runs a command such as `pkill`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{Read as _, Write as _};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::os::fd::AsRawFd as _;
#[cfg(feature = "cli")]
use std::os::fd::FromRawFd as _;
use std::os::unix::net::UnixDatagram;
#[cfg(feature = "cli")]
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use foundation_context::Ctx;
use foundation_core::valtron::{from_future, send};
use foundation_nativeapis::dataplane::netstack::{
    ethernet_tcp_destination, NetStackConfig, OverlayListener, OverlayStream, OverlayUdp,
    ETHERNET_HEADER_LEN,
};
use foundation_nativeapis::dataplane::tap::{FrameIo, TapDataPlane, DEFAULT_TAP_MTU};
use foundation_nativeapis::dataplane::{DataPlane, NetStack, WakeFn};
use foundation_nativeapis::native::vfs::NativeFs;
use futures::channel::{mpsc, oneshot};
use futures::future::{BoxFuture, FutureExt as _, Shared};
use futures::StreamExt as _;

use crate::native::driver_files::{file_error, files};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::spec::PublishedTcpPort;

/// The default guest interface name. `net.ifnames=0` makes the kernel use it.
pub const DEFAULT_INTERFACE: &str = "eth0";

/// The default TAP interface name. It lives in the private network namespace, so
/// two sandboxes can use the same name.
pub const DEFAULT_TAP_NAME: &str = "fc-tap0";

/// The default MAC address of the stack on the TAP side. The first byte has the
/// locally administered bit, so it never collides with a vendor address.
pub const DEFAULT_HOST_MAC: [u8; 6] = [0x06, 0x00, 0xac, 0x10, 0x00, 0x01];

/// The default MAC address of the guest interface. The first byte has the locally
/// administered bit, so it never collides with a vendor address.
pub const DEFAULT_GUEST_MAC: [u8; 6] = [0x06, 0x00, 0xac, 0x10, 0x00, 0x02];

/// The default address of the stack on the TAP link. It is a link-local address
/// (169.254.0.0/16), so it never collides with a host route.
pub const DEFAULT_HOST_IP: Ipv4Addr = Ipv4Addr::new(169, 254, 169, 1);

/// The default address of the guest interface. It is in the same /30 as
/// [`DEFAULT_HOST_IP`].
pub const DEFAULT_GUEST_IP: Ipv4Addr = Ipv4Addr::new(169, 254, 169, 2);

/// The default prefix length. A /30 holds exactly the two link addresses.
pub const DEFAULT_PREFIX_LEN: u8 = 30;

/// The type of an `ioctl` request number. The C libraries disagree: the GNU C library
/// takes an unsigned long, and musl takes an int. Only a musl build shows the
/// difference.
#[cfg(all(feature = "cli", target_env = "musl"))]
type IoctlRequest = libc::c_int;
#[cfg(all(feature = "cli", not(target_env = "musl")))]
type IoctlRequest = libc::c_ulong;

/// The descriptor number that carries frames between the helper and this process.
pub const FRAME_DESCRIPTOR: i32 = 3;

/// The largest Ethernet frame that the frame channel can carry.
///
/// A guest that negotiates segmentation offload sends one large frame instead of many
/// small ones. The largest IPv4 packet (65 535 bytes) plus its link header is 65 549
/// bytes, so this buffer never truncates a frame. This is a protocol bound, not a
/// tuning value.
const MAX_FRAME_BYTES: usize = 65_535 + 14;

/// One guest TCP port that the host answers.
#[cfg_attr(feature = "cli", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TcpForward {
    /// The port on the guest-facing stack address.
    pub guest_port: u16,
    /// The host service that receives the connection.
    pub host: SocketAddr,
}

/// One guest UDP port that the host answers.
#[cfg_attr(feature = "cli", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UdpForward {
    /// The port on the guest-facing stack address.
    pub guest_port: u16,
    /// The host service that receives the datagrams.
    pub host: SocketAddr,
}

/// Every value of the Firecracker guest link.
///
/// Build a value with [`GuestNetworkConfig::default`] and change what matters
/// with the `with_` methods. The driver enables the guest network only when the
/// caller passes this value to
/// [`FirecrackerDriver::with_network`](super::firecracker::driver::FirecrackerDriver::with_network).
#[cfg_attr(feature = "cli", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuestNetworkConfig {
    /// The guest interface name. Default [`DEFAULT_INTERFACE`].
    pub interface: String,
    /// The TAP interface name in the private namespace. Default [`DEFAULT_TAP_NAME`].
    pub tap: String,
    /// The MAC address of the stack on the TAP side. Default [`DEFAULT_HOST_MAC`].
    pub host_mac: [u8; 6],
    /// The MAC address of the guest interface. Default [`DEFAULT_GUEST_MAC`].
    pub guest_mac: [u8; 6],
    /// The stack address on the link. Default [`DEFAULT_HOST_IP`].
    pub host_ip: Ipv4Addr,
    /// The guest address on the link. Default [`DEFAULT_GUEST_IP`].
    pub guest_ip: Ipv4Addr,
    /// The link prefix length. Default [`DEFAULT_PREFIX_LEN`].
    pub prefix_len: u8,
    /// The link MTU in bytes, without the Ethernet header. Default [`DEFAULT_TAP_MTU`].
    pub mtu: usize,
    /// The most frames that one service call moves in each direction. Default 64.
    pub max_frames_per_service: usize,
    /// The DNS servers. The first one becomes a UDP forward of guest port 53 to its
    /// port 53; the guest resolver names [`Self::host_ip`]. Further servers are not
    /// forwarded, because one guest port has one forward. Default empty.
    pub dns: Vec<Ipv4Addr>,
    /// The guest TCP ports that the host answers. Default empty.
    pub tcp_forwards: Vec<TcpForward>,
    /// Whether to relay TCP to public IPv4 addresses. Default false.
    pub public_tcp_egress: bool,
    /// Host loopback listeners that connect to guest TCP ports. Default empty.
    pub published_tcp: Vec<PublishedTcpPort>,
    /// The guest UDP ports that the host answers. Default empty.
    pub udp_forwards: Vec<UdpForward>,
    /// The longest wait between two services of the link, and between two reads of a
    /// relay. It is also the wait of the helper between two frame checks. Default
    /// 10 ms.
    pub poll_interval: Duration,
    /// The connect deadline to a host service. Default 2 s.
    pub connect_timeout: Duration,
    /// The idle time of a UDP relay peer. Default 30 s, the Linux conntrack timeout.
    pub udp_idle_timeout: Duration,
    /// The most relay threads that one sandbox holds at the same time. Default 64.
    pub max_connections: usize,
    /// The bytes that one relay reads at a time. Default 8 KiB, one pipe page.
    pub relay_buffer_bytes: usize,
}

impl Default for GuestNetworkConfig {
    fn default() -> Self {
        Self {
            interface: DEFAULT_INTERFACE.to_string(),
            tap: DEFAULT_TAP_NAME.to_string(),
            host_mac: DEFAULT_HOST_MAC,
            guest_mac: DEFAULT_GUEST_MAC,
            host_ip: DEFAULT_HOST_IP,
            guest_ip: DEFAULT_GUEST_IP,
            prefix_len: DEFAULT_PREFIX_LEN,
            mtu: DEFAULT_TAP_MTU,
            max_frames_per_service: 64,
            dns: Vec::new(),
            tcp_forwards: Vec::new(),
            public_tcp_egress: false,
            published_tcp: Vec::new(),
            udp_forwards: Vec::new(),
            poll_interval: Duration::from_millis(10),
            connect_timeout: Duration::from_secs(2),
            udp_idle_timeout: Duration::from_secs(30),
            max_connections: 64,
            relay_buffer_bytes: 8 * 1024,
        }
    }
}

impl GuestNetworkConfig {
    pub(crate) fn dns_proxy_address(&self) -> Option<IpAddr> {
        (!self.dns.is_empty()
            || self
                .udp_forwards
                .iter()
                .any(|forward| forward.guest_port == 53))
        .then_some(self.host_ip.into())
    }

    /// Override the guest interface name.
    #[must_use]
    pub fn with_interface(mut self, interface: impl Into<String>) -> Self {
        self.interface = interface.into();
        self
    }

    /// Override the TAP interface name.
    #[must_use]
    pub fn with_tap(mut self, tap: impl Into<String>) -> Self {
        self.tap = tap.into();
        self
    }

    /// Override the stack and guest MAC addresses.
    #[must_use]
    pub fn with_macs(mut self, host_mac: [u8; 6], guest_mac: [u8; 6]) -> Self {
        self.host_mac = host_mac;
        self.guest_mac = guest_mac;
        self
    }

    /// Override the stack address, the guest address and the prefix length.
    #[must_use]
    pub fn with_addresses(mut self, host_ip: Ipv4Addr, guest_ip: Ipv4Addr, prefix_len: u8) -> Self {
        self.host_ip = host_ip;
        self.guest_ip = guest_ip;
        self.prefix_len = prefix_len;
        self
    }

    /// Override the link MTU.
    #[must_use]
    pub fn with_mtu(mut self, mtu: usize) -> Self {
        self.mtu = mtu;
        self
    }

    /// Override the most frames that one service call moves in each direction.
    #[must_use]
    pub fn with_max_frames_per_service(mut self, frames: usize) -> Self {
        self.max_frames_per_service = frames.max(1);
        self
    }

    /// Add one DNS server.
    #[must_use]
    pub fn with_dns(mut self, server: Ipv4Addr) -> Self {
        self.dns.push(server);
        self
    }

    /// Add one guest TCP port that the host answers.
    #[must_use]
    pub fn with_tcp_forward(mut self, guest_port: u16, host: SocketAddr) -> Self {
        self.tcp_forwards.push(TcpForward { guest_port, host });
        self
    }

    /// Allow the guest to open TCP connections to public IPv4 addresses.
    #[must_use]
    pub fn with_public_tcp_egress(mut self, enabled: bool) -> Self {
        self.public_tcp_egress = enabled;
        self
    }

    /// Add one guest UDP port that the host answers.
    #[must_use]
    pub fn with_udp_forward(mut self, guest_port: u16, host: SocketAddr) -> Self {
        self.udp_forwards.push(UdpForward { guest_port, host });
        self
    }

    /// Override the longest wait between two services.
    #[must_use]
    pub fn with_poll_interval(mut self, interval: Duration) -> Self {
        self.poll_interval = interval.max(Duration::from_millis(1));
        self
    }

    /// Override the connect deadline to a host service.
    #[must_use]
    pub fn with_connect_timeout(mut self, timeout: Duration) -> Self {
        self.connect_timeout = timeout;
        self
    }

    /// Override the most relay threads of one sandbox.
    #[must_use]
    pub fn with_max_connections(mut self, connections: usize) -> Self {
        self.max_connections = connections.max(1);
        self
    }

    /// Override the idle time before a UDP relay peer is removed.
    #[must_use]
    pub fn with_udp_idle_timeout(mut self, timeout: Duration) -> Self {
        self.udp_idle_timeout = timeout;
        self
    }

    /// Override the bytes that one relay reads at a time.
    #[must_use]
    pub fn with_relay_buffer_bytes(mut self, bytes: usize) -> Self {
        self.relay_buffer_bytes = bytes.max(1024);
        self
    }

    /// The guest MAC address in the form that the Firecracker API takes.
    #[must_use]
    pub fn guest_mac_address(&self) -> String {
        format!(
            "{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
            self.guest_mac[0],
            self.guest_mac[1],
            self.guest_mac[2],
            self.guest_mac[3],
            self.guest_mac[4],
            self.guest_mac[5]
        )
    }

    /// The kernel arguments that configure the guest interface.
    ///
    /// `net.ifnames=0` keeps the kernel names simple (`eth0`). `ewe.iface` names the
    /// interface and `ewe.net` names the guest address, the prefix and the gateway; the
    /// slave applies both at boot. The guest resolver must name [`Self::host_ip`]; the
    /// configured DNS server is a UDP forward of guest port 53 on it.
    #[must_use]
    pub fn boot_args(&self) -> String {
        format!(
            "net.ifnames=0 ewe.iface={} ewe.net={}/{},{}",
            self.interface, self.guest_ip, self.prefix_len, self.host_ip
        )
    }

    /// The arguments of the helper, without the Firecracker program and its arguments.
    #[must_use]
    pub(crate) fn helper_args(&self) -> Vec<String> {
        vec![
            "--tap".to_string(),
            self.tap.clone(),
            "--mtu".to_string(),
            self.mtu.to_string(),
            "--poll".to_string(),
            self.poll_interval.as_millis().to_string(),
            // The parent-death signal names the process that started the helper.
            // The helper sets it again after its own exec (see `helper_main`).
            "--parent".to_string(),
            std::process::id().to_string(),
            "--".to_string(),
        ]
    }
}

// ---------------------------------------------------------------------------
// The control-plane side
// ---------------------------------------------------------------------------

/// Counts of one guest link, so a failure report names how far a frame went.
///
/// The service thread writes `frames_in`, `frames_out` and `accepted` to the
/// run directory when they change. A guest that resolves no address shows
/// `frames_in=0` (its frames never reached the control plane), `frames_out=0`
/// (the stack answered nothing) or both above zero with no `accepted` (the
/// stack answered and the guest ignored it). The first frames in each direction
/// carry their media access control (MAC) addresses and their address
/// resolution protocol (ARP) fields.
#[derive(Debug, Default)]
pub struct NetworkCounters {
    frames_in: AtomicU64,
    frames_out: AtomicU64,
    accepted: AtomicU64,
    first_in: std::sync::Mutex<Vec<String>>,
    first_out: std::sync::Mutex<Vec<String>>,
}

/// How many frames of each direction the failure report keeps.
const FIRST_FRAMES: usize = 4;

impl NetworkCounters {
    /// The three counts: frames from the guest, frames to the guest and accepted
    /// relay connections.
    #[must_use]
    pub fn snapshot(&self) -> (u64, u64, u64) {
        (
            self.frames_in.load(Ordering::Relaxed),
            self.frames_out.load(Ordering::Relaxed),
            self.accepted.load(Ordering::Relaxed),
        )
    }

    fn record_in(&self, frame: &[u8]) {
        record_frame(&self.first_in, frame);
    }

    fn record_out(&self, frame: &[u8]) {
        record_frame(&self.first_out, frame);
    }

    fn first_frames(&self) -> (Vec<String>, Vec<String>) {
        let inbound = self
            .first_in
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        let outbound = self
            .first_out
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        (inbound, outbound)
    }
}

/// Keeps the first [`FIRST_FRAMES`] summaries of one direction.
fn record_frame(slot: &std::sync::Mutex<Vec<String>>, frame: &[u8]) {
    let mut frames = slot
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if frames.len() < FIRST_FRAMES {
        frames.push(describe_ethernet_frame(frame));
    }
}

/// One Ethernet frame as one line: both MAC addresses, the type and, for ARP,
/// the operation and the protocol addresses.
#[must_use]
pub fn describe_ethernet_frame(frame: &[u8]) -> String {
    if frame.len() < 14 {
        return format!("{} bytes (short)", frame.len());
    }
    let mut text = format!(
        "dst={} src={} type=0x{:02x}{:02x}",
        mac_text(&frame[0..6]),
        mac_text(&frame[6..12]),
        frame[12],
        frame[13]
    );
    if frame[12] == 0x08 && frame[13] == 0x06 && frame.len() >= 42 {
        let arp = &frame[14..];
        let operation = u16::from_be_bytes([arp[6], arp[7]]);
        let _ = write!(
            text,
            " arp op={operation} sha={} spa={} tha={} tpa={}",
            mac_text(&arp[8..14]),
            ipv4_text(&arp[14..18]),
            mac_text(&arp[18..24]),
            ipv4_text(&arp[24..28])
        );
    }
    if frame[12] == 0x08 && frame[13] == 0x00 {
        text.push_str(&ipv4_summary(&frame[14..]));
    }
    text
}

/// One IPv4 packet as a line: the addresses, the protocol and, for TCP, the
/// ports, the flags and the state of the transport checksum.
fn ipv4_summary(ip: &[u8]) -> String {
    if ip.len() < 20 || ip[0] >> 4 != 4 {
        return format!(" ipv4 (truncated: {} bytes)", ip.len());
    }
    let header = usize::from(ip[0] & 0x0f) * 4;
    let total = usize::from(u16::from_be_bytes([ip[2], ip[3]]));
    if header < 20 || total < header || ip.len() < total {
        return format!(" ipv4 (bad length: {} bytes, length {total})", ip.len());
    }
    let protocol = ip[9];
    let mut text = format!(
        " ipv4 {} -> {} proto={protocol}",
        ipv4_text(&ip[12..16]),
        ipv4_text(&ip[16..20])
    );
    if protocol == 6 && total >= header + 20 {
        let tcp = &ip[header..total];
        let source = u16::from_be_bytes([tcp[0], tcp[1]]);
        let destination = u16::from_be_bytes([tcp[2], tcp[3]]);
        let flags = tcp[13];
        let checksum = u16::from_be_bytes([tcp[16], tcp[17]]);
        let state = if tcp_checksum_is_valid(ip, header, total) {
            "valid"
        } else {
            "invalid"
        };
        let _ = write!(
            text,
            " tcp {source}->{destination} flags=0x{flags:02x} csum=0x{checksum:04x} {state}"
        );
    }
    text
}

/// Whether the transport checksum of one TCP segment is valid.
///
/// The pseudo header is the two addresses, a zero byte, the protocol and the
/// segment length. A valid checksum makes the ones-complement sum 0xffff.
fn tcp_checksum_is_valid(ip: &[u8], header: usize, total: usize) -> bool {
    let tcp = &ip[header..total];
    let mut sum: u32 = 0;
    for word in [&ip[12..14], &ip[14..16], &ip[16..18], &ip[18..20]] {
        sum += u32::from(u16::from_be_bytes([word[0], word[1]]));
    }
    sum += 6;
    sum += u32::try_from(tcp.len()).unwrap_or(u32::MAX);
    let mut index = 0;
    while index + 1 < tcp.len() {
        sum += u32::from(u16::from_be_bytes([tcp[index], tcp[index + 1]]));
        index += 2;
    }
    if index < tcp.len() {
        sum += u32::from(u16::from_be_bytes([tcp[index], 0]));
    }
    while sum >> 16 != 0 {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    sum == 0xffff
}

/// A MAC address as six hexadecimal pairs.
fn mac_text(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(17);
    for (index, byte) in bytes.iter().take(6).enumerate() {
        if index > 0 {
            text.push(':');
        }
        let _ = write!(text, "{byte:02x}");
    }
    text
}

/// An IPv4 address as four decimal octets.
fn ipv4_text(bytes: &[u8]) -> String {
    if bytes.len() < 4 {
        return "?".to_string();
    }
    format!("{}.{}.{}.{}", bytes[0], bytes[1], bytes[2], bytes[3])
}

type NetworkLogCompletion = Shared<BoxFuture<'static, Result<(), SandboxError>>>;

#[derive(Clone)]
pub(crate) struct NetworkLogShutdown {
    stop: Arc<AtomicBool>,
    completion: NetworkLogCompletion,
}

impl NetworkLogShutdown {
    pub(crate) async fn finish(&self) -> Result<(), SandboxError> {
        self.stop.store(true, Ordering::SeqCst);
        self.completion.clone().await
    }
}

struct NetworkLog {
    updates: mpsc::Sender<Vec<u8>>,
    final_snapshot: oneshot::Sender<Vec<u8>>,
}

impl NetworkLog {
    fn start(
        ctx: &Ctx,
        path: Option<PathBuf>,
    ) -> SandboxResult<Option<(Self, NetworkLogCompletion)>> {
        let Some(path) = path else {
            return Ok(None);
        };
        let files = files(ctx)?;
        let (updates, mut receiver) = mpsc::channel(0);
        let (final_snapshot, final_value) = oneshot::channel();
        let (done, completion) = oneshot::channel();
        send(from_future(async move {
            // The frame loop can leave only one pending periodic snapshot.
            while let Some(snapshot) = receiver.next().await {
                let _ = write_network_log(&files, &path, snapshot).await;
            }
            let result = match final_value.await {
                Ok(snapshot) => write_network_log(&files, &path, snapshot).await,
                Err(_) => Ok(()),
            };
            let _ = done.send(result);
        }))
        .map_err(|error| file_error("schedule the Firecracker network log writer", error))?;
        let completion = async move {
            completion
                .await
                .map_err(|error| file_error("finish the Firecracker network log writer", error))?
        }
        .boxed()
        .shared();
        Ok(Some((
            Self {
                updates,
                final_snapshot,
            },
            completion,
        )))
    }
}

async fn write_network_log(
    files: &NativeFs,
    path: &Path,
    snapshot: Vec<u8>,
) -> Result<(), SandboxError> {
    let result = async {
        let file = files.replace_path_async(path.to_owned(), 0o600).await?;
        file.write_all_at_async(snapshot, 0).await
    }
    .await;
    result.map_err(|error| {
        tracing::warn!(%error, path = %path.display(), "cannot write the Firecracker network log");
        file_error("write the Firecracker network log", error)
    })
}

/// One running guest link: the stack, the relays and their thread.
pub struct NetworkRuntime {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
    dns_proxy: Option<IpAddr>,
    diagnostics: Option<NetworkLogCompletion>,
}

impl std::fmt::Debug for NetworkRuntime {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("NetworkRuntime")
            .field("stopped", &self.stop.load(Ordering::SeqCst))
            .finish_non_exhaustive()
    }
}

impl NetworkRuntime {
    /// Put the Ethernet stack on the frame channel and start the service thread.
    ///
    /// `frames` is one end of the Unix datagram pair. The helper holds the other end
    /// and moves TAP frames across it.
    ///
    /// # Errors
    /// [`SandboxError::Io`] when a listener cannot bind on the stack address or the
    /// channel cannot become non-blocking.
    /// Diagnostics also require the injected filesystem and a running task pool.
    pub fn start(
        config: &GuestNetworkConfig,
        frames: UnixDatagram,
        ctx: &Ctx,
        stats: Option<PathBuf>,
    ) -> SandboxResult<Self> {
        let published = bind_published(config, ctx)?;
        Self::start_with_listeners(config, frames, ctx, stats, published)
    }

    pub(crate) fn start_with_listeners(
        config: &GuestNetworkConfig,
        frames: UnixDatagram,
        ctx: &Ctx,
        stats: Option<PathBuf>,
        published: Vec<(TcpListener, SocketAddr)>,
    ) -> SandboxResult<Self> {
        frames
            .set_nonblocking(true)
            .map_err(|error| SandboxError::Io {
                op: "set the frame channel non-blocking".to_string(),
                message: error.to_string(),
            })?;
        let counters = Arc::new(NetworkCounters::default());
        let mut stack_config = NetStackConfig::new(IpAddr::V4(config.host_ip), config.prefix_len)
            .with_ethernet(config.host_mac)
            .with_mtu(config.mtu);
        if config.public_tcp_egress {
            stack_config = stack_config.with_gateway(config.host_ip).with_routed_ipv4();
        }
        let mut plane = TapDataPlane::new(
            SocketFrames {
                socket: frames,
                // The stack sends frames of its own MTU; the receive buffer holds the
                // largest frame that the guest can send.
                mtu: MAX_FRAME_BYTES.saturating_sub(ETHERNET_HEADER_LEN),
                counters: Arc::clone(&counters),
                egress: None,
            },
            stack_config,
            config.max_frames_per_service,
            ctx,
        );
        let mut stack = plane.stack().clone();

        if config.public_tcp_egress {
            plane.io_mut().egress = Some(Egress::new(stack.clone(), config, ctx.clone()));
        }

        let mut tcp_targets = BTreeMap::new();
        for forward in &config.tcp_forwards {
            tcp_targets.insert(forward.guest_port, forward.host);
        }
        if let Some(server) = config.dns.first() {
            tcp_targets
                .entry(53)
                .or_insert_with(|| SocketAddr::new((*server).into(), 53));
        }
        let mut listeners = Vec::new();
        for (port, target) in tcp_targets {
            let address = SocketAddr::new(IpAddr::V4(config.host_ip), port);
            let listener = stack
                .tcp_listen(address)
                .map_err(|error| SandboxError::Io {
                    op: format!("listen on the guest address {address}"),
                    message: error.to_string(),
                })?;
            listeners.push((listener, target));
        }

        // One guest port has one forward. An explicit forward wins over the DNS
        // default, and the first DNS server is the resolver.
        let mut udp_targets: std::collections::BTreeMap<u16, SocketAddr> =
            std::collections::BTreeMap::new();
        for forward in &config.udp_forwards {
            udp_targets
                .entry(forward.guest_port)
                .or_insert(forward.host);
        }
        if let Some(server) = config.dns.first() {
            udp_targets
                .entry(53)
                .or_insert_with(|| SocketAddr::new(IpAddr::V4(*server), 53));
        }
        let dns_proxy = config.dns_proxy_address();
        let mut datagrams: Vec<UdpRelay> = Vec::new();
        for (guest_port, host) in udp_targets {
            datagrams.push(UdpRelay::bind(&mut stack, config, guest_port, host)?);
        }

        let (stats, diagnostics) = NetworkLog::start(ctx, stats)?.unzip();

        let stop = Arc::new(AtomicBool::new(false));
        let live = Arc::new(AtomicUsize::new(0));
        let thread_stop = Arc::clone(&stop);
        let thread_ctx = ctx.clone();
        let thread_config = config.clone();
        let thread = std::thread::Builder::new()
            .name("ewe-fc-network".to_string())
            .spawn(move || {
                service_loop(
                    plane,
                    listeners,
                    published,
                    datagrams,
                    thread_config,
                    thread_ctx,
                    thread_stop,
                    live,
                    counters,
                    stats,
                );
            })
            .map_err(|error| SandboxError::Io {
                op: "start the guest network thread".to_string(),
                message: error.to_string(),
            })?;
        Ok(Self {
            stop,
            thread: Some(thread),
            dns_proxy,
            diagnostics,
        })
    }

    /// Stop the guest link and wait for its last diagnostic write.
    ///
    /// # Errors
    /// Returns an error if the final diagnostic write fails.
    pub async fn shutdown(self) -> SandboxResult<()> {
        let diagnostics = self.diagnostics();
        drop(self);
        if let Some(done) = diagnostics {
            done.finish().await?;
        }
        Ok(())
    }

    pub(crate) fn diagnostics(&self) -> Option<NetworkLogShutdown> {
        self.diagnostics
            .clone()
            .map(|completion| NetworkLogShutdown {
                stop: Arc::clone(&self.stop),
                completion,
            })
    }

    pub(crate) fn dns_proxy(&self) -> Option<IpAddr> {
        self.dns_proxy
    }
}

impl Drop for NetworkRuntime {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            // The thread wakes from `poll` within one poll interval and ends.
            let _ = thread.join();
        }
    }
}

/// The control-plane end of the frame channel.
struct SocketFrames {
    socket: UnixDatagram,
    mtu: usize,
    counters: Arc<NetworkCounters>,
    egress: Option<Egress>,
}

impl FrameIo for SocketFrames {
    fn read_frame(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self.socket.recv(buf) {
            // A datagram socket reports the closed peer as a zero-length read.
            Ok(0) => Err(std::io::Error::new(
                std::io::ErrorKind::ConnectionAborted,
                "the guest network helper closed the frame channel",
            )),
            Ok(len) => {
                self.counters.frames_in.fetch_add(1, Ordering::Relaxed);
                self.counters.record_in(&buf[..len]);
                if let Some(egress) = &mut self.egress {
                    egress.prepare(&buf[..len]);
                }
                Ok(len)
            }
            other => other,
        }
    }

    fn write_frame(&mut self, frame: &[u8]) -> std::io::Result<usize> {
        let sent = self.socket.send(frame)?;
        self.counters.frames_out.fetch_add(1, Ordering::Relaxed);
        self.counters.record_out(frame);
        Ok(sent)
    }

    fn mtu(&self) -> usize {
        self.mtu
    }
}

/// Listeners for outbound TCP requests. Each expires if the guest handshake stalls.
struct Egress {
    stack: NetStack,
    ctx: Ctx,
    guest_ip: Ipv4Addr,
    capacity: usize,
    timeout: Duration,
    listeners: BTreeMap<SocketAddr, (OverlayListener, foundation_compact::Instant)>,
}

impl Egress {
    fn new(stack: NetStack, config: &GuestNetworkConfig, ctx: Ctx) -> Self {
        Self {
            stack,
            ctx,
            guest_ip: config.guest_ip,
            capacity: config.max_connections,
            timeout: config.connect_timeout,
            listeners: BTreeMap::new(),
        }
    }

    fn prepare(&mut self, frame: &[u8]) {
        let Some(address) = ethernet_tcp_destination(frame, self.guest_ip) else {
            return;
        };
        let IpAddr::V4(ip) = address.ip() else {
            return;
        };
        if !is_public_ipv4(ip) || self.listeners.len() >= self.capacity {
            return;
        }
        if let std::collections::btree_map::Entry::Vacant(entry) = self.listeners.entry(address) {
            match self.stack.tcp_listen(address) {
                Ok(listener) => {
                    entry.insert((listener, self.ctx.clock().now() + self.timeout));
                }
                Err(error) => tracing::debug!(%error, %address, "the guest TCP listener failed"),
            }
        }
    }
}

fn is_public_ipv4(address: Ipv4Addr) -> bool {
    let [a, b, c, _] = address.octets();
    !address.is_private()
        && !address.is_loopback()
        && !address.is_link_local()
        && !address.is_documentation()
        && !matches!(
            (a, b, c),
            (0 | 224..=255, _, _) | (100, 64..=127, _) | (192, 0, 0) | (198, 18..=19, _)
        )
}

pub(crate) fn bind_published(
    config: &GuestNetworkConfig,
    ctx: &Ctx,
) -> SandboxResult<Vec<(TcpListener, SocketAddr)>> {
    #[cfg(not(feature = "workload-delivery"))]
    let _ = ctx;
    config
        .published_tcp
        .iter()
        .map(|port| {
            if !port.host.ip().is_loopback() || port.host.port() == 0 || port.guest_port == 0 {
                return Err(SandboxError::InvalidSpec {
                    field: "published_tcp".to_string(),
                    reason: "a published port needs a loopback address and two nonzero ports"
                        .to_string(),
                }
                .into());
            }
            #[cfg(feature = "workload-delivery")]
            let reserved = ctx
                .get::<crate::native::workload_receive::PortReservations>()
                .map(|ports| ports.claim(port.host))
                .transpose()?
                .flatten();
            #[cfg(not(feature = "workload-delivery"))]
            let reserved = None;
            let bind = || {
                let listener = reserved.map_or_else(|| TcpListener::bind(port.host), Ok)?;
                listener.set_nonblocking(true)?;
                Ok::<_, std::io::Error>(listener)
            };
            let listener = bind().map_err(|error| SandboxError::Io {
                op: format!("bind the host TCP port {}", port.host),
                message: error.to_string(),
            })?;
            Ok((
                listener,
                SocketAddr::new(config.guest_ip.into(), port.guest_port),
            ))
        })
        .collect()
}

/// One UDP forward with a separate reply socket for each guest source.
struct UdpRelay {
    overlay: OverlayUdp,
    target: SocketAddr,
    guest_ip: Ipv4Addr,
    capacity: usize,
    idle_timeout: Duration,
    budget: usize,
    peers: BTreeMap<SocketAddr, UdpPeer>,
}

struct UdpPeer {
    socket: UdpSocket,
    expires: foundation_compact::Instant,
}

impl UdpRelay {
    fn bind(
        stack: &mut NetStack,
        config: &GuestNetworkConfig,
        guest_port: u16,
        target: SocketAddr,
    ) -> SandboxResult<Self> {
        let address = SocketAddr::new(IpAddr::V4(config.host_ip), guest_port);
        let overlay = stack.udp_bind(address).map_err(|error| SandboxError::Io {
            op: format!("bind the guest UDP address {address}"),
            message: error.to_string(),
        })?;
        Ok(Self {
            overlay,
            target,
            guest_ip: config.guest_ip,
            capacity: config.max_connections,
            idle_timeout: config.udp_idle_timeout,
            budget: config.max_frames_per_service,
            peers: BTreeMap::new(),
        })
    }

    fn relay(&mut self, buffer: &mut [u8], now: foundation_compact::Instant) {
        self.peers.retain(|_, peer| now < peer.expires);
        for _ in 0..self.budget {
            let Ok((len, from)) = self.overlay.recv_from(buffer) else {
                break;
            };
            if from.ip() != IpAddr::V4(self.guest_ip) {
                continue;
            }
            if !self.peers.contains_key(&from) && self.peers.len() < self.capacity {
                match connect_udp(self.target) {
                    Ok(socket) => {
                        self.peers.insert(
                            from,
                            UdpPeer {
                                socket,
                                expires: now + self.idle_timeout,
                            },
                        );
                    }
                    Err(error) => {
                        tracing::debug!(%error, target = %self.target, "the UDP relay connect failed");
                    }
                }
            }
            if let Some(peer) = self.peers.get_mut(&from) {
                peer.expires = now + self.idle_timeout;
                if let Err(error) = peer.socket.send(&buffer[..len]) {
                    tracing::debug!(%error, "the UDP relay dropped a guest datagram");
                }
            }
        }

        for (guest, peer) in &mut self.peers {
            for _ in 0..self.budget {
                let Ok(len) = peer.socket.recv(buffer) else {
                    break;
                };
                peer.expires = now + self.idle_timeout;
                if let Err(error) = self.overlay.send_to(&buffer[..len], *guest) {
                    tracing::debug!(%error, "the UDP relay dropped a host datagram");
                }
            }
        }
    }
}

fn connect_udp(target: SocketAddr) -> std::io::Result<UdpSocket> {
    let bind = if target.is_ipv4() {
        "0.0.0.0:0"
    } else {
        "[::]:0"
    };
    let socket = UdpSocket::bind(bind)?;
    socket.set_nonblocking(true)?;
    socket.connect(target)?;
    Ok(socket)
}

/// Service the frame channel and every relay until `stop` is set.
#[allow(
    clippy::needless_pass_by_value,
    clippy::too_many_arguments,
    reason = "the thread owns the poll handles, config, counters and diagnostic sender"
)]
fn service_loop(
    mut plane: TapDataPlane<SocketFrames>,
    mut listeners: Vec<(OverlayListener, SocketAddr)>,
    published: Vec<(TcpListener, SocketAddr)>,
    mut datagrams: Vec<UdpRelay>,
    config: GuestNetworkConfig,
    ctx: Ctx,
    stop: Arc<AtomicBool>,
    live: Arc<AtomicUsize>,
    counters: Arc<NetworkCounters>,
    mut stats: Option<NetworkLog>,
) {
    let channel_fd = plane.io().socket.as_raw_fd();
    let mut buffer = vec![0u8; config.relay_buffer_bytes];
    let mut reported = (u64::MAX, u64::MAX, u64::MAX);
    while !stop.load(Ordering::SeqCst) {
        for (listener, target) in &mut listeners {
            accept_egress(listener, *target, &config, &stop, &live, &counters);
        }
        let now = ctx.clock().now();
        if let Some(egress) = &mut plane.io_mut().egress {
            egress.listeners.retain(|target, (listener, deadline)| {
                accept_egress(listener, *target, &config, &stop, &live, &counters);
                now < *deadline
            });
        }
        let mut stack = plane.stack().clone();
        for (listener, guest) in &published {
            while live.load(Ordering::SeqCst) < config.max_connections {
                let Ok((host, _)) = listener.accept() else {
                    break;
                };
                match stack.tcp_connect(*guest) {
                    Ok(stream) => spawn_relay(
                        stream,
                        RelayHost::Accepted(host),
                        &config,
                        Arc::clone(&stop),
                        Arc::clone(&live),
                    ),
                    Err(error) => tracing::debug!(%error, %guest, "the guest TCP connect failed"),
                }
            }
        }
        for relay in &mut datagrams {
            relay.relay(&mut buffer, now);
        }

        if let Err(error) = plane.service(now) {
            tracing::debug!(error = %error, "the guest network stopped");
            break;
        }

        if let Some(log) = &mut stats {
            let snapshot = counters.snapshot();
            if snapshot != reported
                && log
                    .updates
                    .try_send(network_snapshot(&counters, snapshot))
                    .is_ok()
            {
                reported = snapshot;
            }
        }

        let poll_ms = i32::try_from(config.poll_interval.as_millis()).unwrap_or(i32::MAX);
        let mut descriptor = libc::pollfd {
            fd: channel_fd,
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: one valid descriptor and a bounded timeout.
        let _ = unsafe { libc::poll(std::ptr::addr_of_mut!(descriptor), 1, poll_ms) };
    }
    if let Some(log) = stats {
        let _ = log
            .final_snapshot
            .send(network_snapshot(&counters, counters.snapshot()));
    }
}

fn network_snapshot(counters: &NetworkCounters, snapshot: (u64, u64, u64)) -> Vec<u8> {
    let (first_in, first_out) = counters.first_frames();
    let mut text = format!(
        "frames_in={} frames_out={} accepted={}\n",
        snapshot.0, snapshot.1, snapshot.2
    );
    for (index, frame) in first_in.iter().enumerate() {
        let _ = writeln!(text, "in[{index}]={frame}");
    }
    for (index, frame) in first_out.iter().enumerate() {
        let _ = writeln!(text, "out[{index}]={frame}");
    }
    text.into_bytes()
}

fn accept_egress(
    listener: &mut OverlayListener,
    target: SocketAddr,
    config: &GuestNetworkConfig,
    stop: &Arc<AtomicBool>,
    live: &Arc<AtomicUsize>,
    counters: &NetworkCounters,
) {
    while let Ok(stream) = listener.accept() {
        counters.accepted.fetch_add(1, Ordering::Relaxed);
        if live.load(Ordering::SeqCst) < config.max_connections {
            spawn_relay(
                stream,
                RelayHost::Connect(target),
                config,
                Arc::clone(stop),
                Arc::clone(live),
            );
        }
    }
}

enum RelayHost {
    Connect(SocketAddr),
    Accepted(TcpStream),
}

/// Start the relay threads of one guest connection.
#[allow(
    clippy::needless_pass_by_value,
    reason = "the relay thread owns the live counter; the caller clones the arc at the call"
)]
fn spawn_relay(
    stream: OverlayStream,
    host: RelayHost,
    config: &GuestNetworkConfig,
    stop: Arc<AtomicBool>,
    live: Arc<AtomicUsize>,
) {
    let config = config.clone();
    live.fetch_add(1, Ordering::SeqCst);
    let guard = LiveGuard {
        live: Arc::clone(&live),
    };
    let _ = std::thread::Builder::new()
        .name("ewe-fc-relay".to_string())
        .spawn(move || {
            let _guard = guard;
            let tcp = match host {
                RelayHost::Accepted(socket) => socket,
                RelayHost::Connect(address) => {
                    match TcpStream::connect_timeout(&address, config.connect_timeout) {
                        Ok(socket) => socket,
                        Err(error) => {
                            tracing::debug!(%error, %address, "the host TCP connect failed");
                            return;
                        }
                    }
                }
            };
            let _ = tcp.set_nodelay(true);
            let Ok(peer) = tcp.try_clone() else {
                return;
            };
            let upload = std::thread::Builder::new()
                .name("ewe-fc-relay-up".to_string())
                .spawn({
                    let stream = stream.clone();
                    let config = config.clone();
                    let stop = Arc::clone(&stop);
                    move || relay_guest_to_host(stream, tcp, &config, &stop)
                });
            relay_host_to_guest(peer, stream, &config, &stop);
            if let Ok(upload) = upload {
                let _ = upload.join();
            }
        });
}

/// Count one relay and release its slot when the relay ends.
struct LiveGuard {
    live: Arc<AtomicUsize>,
}

impl Drop for LiveGuard {
    fn drop(&mut self) {
        self.live.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Copy the guest bytes to the host service.
#[allow(
    clippy::needless_pass_by_value,
    reason = "the relay thread owns the stream handle; the caller moves it into the new thread"
)]
fn relay_guest_to_host(
    stream: OverlayStream,
    mut host: TcpStream,
    config: &GuestNetworkConfig,
    stop: &AtomicBool,
) {
    if let Err(error) = host.set_write_timeout(Some(config.poll_interval)) {
        tracing::debug!(%error, "the host relay write timeout failed");
        return;
    }
    let mut buffer = vec![0u8; config.relay_buffer_bytes];
    'copy: while !stop.load(Ordering::SeqCst) {
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(len) => {
                let mut offset = 0;
                while offset < len && !stop.load(Ordering::SeqCst) {
                    match host.write(&buffer[offset..len]) {
                        Ok(0) => break 'copy,
                        Ok(written) => offset += written,
                        Err(error)
                            if matches!(
                                error.kind(),
                                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                            ) => {}
                        Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                        Err(_) => break 'copy,
                    }
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                let flag = Arc::new(Flag::default());
                stream.set_read_waker(flag.waker());
                let _ = flag.wait(config.poll_interval);
            }
            Err(_) => break,
        }
    }
    let _ = host.shutdown(std::net::Shutdown::Write);
}

/// Copy the host bytes to the guest.
#[allow(
    clippy::needless_pass_by_value,
    reason = "the relay thread owns the stream handle; the caller moves it into the new thread"
)]
fn relay_host_to_guest(
    mut host: TcpStream,
    stream: OverlayStream,
    config: &GuestNetworkConfig,
    stop: &AtomicBool,
) {
    let _ = host.set_read_timeout(Some(config.poll_interval));
    let mut buffer = vec![0u8; config.relay_buffer_bytes];
    while !stop.load(Ordering::SeqCst) {
        match host.read(&mut buffer) {
            Ok(0) => {
                stream.close();
                break;
            }
            Ok(len) => {
                let mut offset = 0;
                while offset < len && !stop.load(Ordering::SeqCst) {
                    match stream.write(&buffer[offset..len]) {
                        Ok(0) => return,
                        Ok(written) => offset += written,
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            let flag = Arc::new(Flag::default());
                            stream.set_write_waker(flag.waker());
                            let _ = flag.wait(config.poll_interval);
                        }
                        Err(_) => return,
                    }
                }
            }
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock
                    || error.kind() == std::io::ErrorKind::TimedOut => {}
            Err(_) => break,
        }
    }
}

/// A one-shot wake flag for a relay thread.
#[derive(Default)]
struct Flag {
    value: Mutex<bool>,
    waiter: Condvar,
}

impl Flag {
    /// A wake callback that sets the flag.
    fn waker(self: &Arc<Self>) -> WakeFn {
        let flag = Arc::clone(self);
        Arc::new(move || {
            *flag.value.lock().unwrap_or_else(PoisonError::into_inner) = true;
            flag.waiter.notify_all();
        })
    }

    /// Wait until the flag is set or `timeout` passes; true when the flag was set.
    fn wait(&self, timeout: Duration) -> bool {
        let value = self.value.lock().unwrap_or_else(PoisonError::into_inner);
        if *value {
            return true;
        }
        let (value, _) = self
            .waiter
            .wait_timeout(value, timeout)
            .unwrap_or_else(PoisonError::into_inner);
        *value
    }
}

// ---------------------------------------------------------------------------
// The helper program
// ---------------------------------------------------------------------------

#[cfg(feature = "cli")]
fn helper_result(result: std::io::Result<i32>) -> i32 {
    match result {
        Ok(code) => code,
        Err(error) => {
            eprintln!("agent_sandbox fc_net: {error}");
            70
        }
    }
}

/// Arguments for the Firecracker network role.
#[cfg(feature = "cli")]
#[derive(clap::Args, Debug)]
pub struct HelperCli {
    /// Check that this process can create a namespace, device and packet socket.
    #[arg(long)]
    probe: bool,
    /// The interface name in the guest network namespace.
    #[arg(long, required_unless_present = "probe", conflicts_with = "probe")]
    tap: Option<String>,
    /// The maximum transmission unit of the network interface.
    #[arg(long, required_unless_present = "probe", conflicts_with = "probe")]
    mtu: Option<u32>,
    /// The maximum wait between frame checks in milliseconds.
    #[arg(long, required_unless_present = "probe", conflicts_with = "probe", value_parser = clap::value_parser!(i32).range(0..))]
    poll: Option<i32>,
    /// The process identifier of the control plane.
    #[arg(long, required_unless_present = "probe", conflicts_with = "probe")]
    parent: Option<libc::pid_t>,
    /// The Firecracker program and its arguments.
    #[arg(
        last = true,
        required_unless_present = "probe",
        conflicts_with = "probe"
    )]
    command: Vec<String>,
}

/// Run a network probe or start Firecracker with its network.
#[cfg(feature = "cli")]
#[must_use]
pub fn run_cli(cli: HelperCli) -> i32 {
    if cli.probe {
        let config = GuestNetworkConfig::default();
        return helper_result(probe_network(&config, |step| println!("{step}")).map(|()| {
            println!("Firecracker network namespace, device and packet socket are available");
            0
        }));
    }
    let (Some(tap), Some(mtu), Some(poll_ms), Some(parent), Some((program, args))) = (
        cli.tap,
        cli.mtu,
        cli.poll,
        cli.parent,
        cli.command.split_first(),
    ) else {
        return helper_result(Err(invalid(
            "the helper needs network settings and a program",
        )));
    };
    let launch = HelperLaunch {
        tap,
        mtu,
        poll_ms,
        parent,
        program: program.clone(),
        program_args: args.to_vec(),
    };
    helper_result(inherited_frames().and_then(|frames| run_helper(&launch, frames)))
}

/// Check that the helper can create the configured guest network.
/// Call this from a dedicated process because it changes that process's namespaces.
/// # Errors
/// Returns the operating system error and the network step that failed.
#[cfg(feature = "cli")]
pub fn probe_helper(config: &GuestNetworkConfig) -> std::io::Result<()> {
    probe_network(config, |_| {})
}

#[cfg(feature = "cli")]
fn probe_network(config: &GuestNetworkConfig, report: impl FnMut(&str)) -> std::io::Result<()> {
    let mtu = u32::try_from(config.mtu).map_err(std::io::Error::other)?;
    let (_packet, _interface) = open_network(&config.tap, mtu, report)?;
    Ok(())
}

#[cfg(any(feature = "cli", feature = "control"))]
pub(crate) const PROBE_NAMESPACE_OK: &str = "private namespaces verified";
#[cfg(any(feature = "cli", feature = "control"))]
pub(crate) const PROBE_TAP_OK: &str = "TAP device verified";

#[cfg(feature = "cli")]
fn open_network(
    tap: &str,
    mtu: u32,
    mut report: impl FnMut(&str),
) -> std::io::Result<(std::os::fd::OwnedFd, i32)> {
    make_namespace().map_err(|error| step_context("make the private namespaces", &error))?;
    report(PROBE_NAMESPACE_OK);
    create_tap(tap, mtu).map_err(|error| step_context("make the TAP device", &error))?;
    report(PROBE_TAP_OK);
    let (packet, interface) =
        open_packet_socket(tap).map_err(|error| step_context("open the packet socket", &error))?;
    // SAFETY: the successful open gives this process the descriptor.
    Ok((
        unsafe { std::os::fd::OwnedFd::from_raw_fd(packet) },
        interface,
    ))
}

/// The network and process settings for one Firecracker helper.
#[cfg(feature = "cli")]
pub struct HelperLaunch {
    /// The interface name in the guest network namespace.
    pub tap: String,
    /// The maximum transmission unit of the guest interface.
    pub mtu: u32,
    /// The longest wait between two frame checks, in milliseconds.
    pub poll_ms: i32,
    /// The process that started the helper, for the parent-death signal.
    pub parent: libc::pid_t,
    /// The Firecracker executable.
    pub program: String,
    /// The arguments passed to Firecracker.
    pub program_args: Vec<String>,
}

/// Adds the name of the failed step to an operating system error.
///
/// The helper reports one line on standard error. The name of the step says
/// which call the runner refused; the number alone is ambiguous.
#[cfg(feature = "cli")]
fn step_context(step: &str, error: &std::io::Error) -> std::io::Error {
    std::io::Error::new(error.kind(), format!("{step}: {error}"))
}

#[cfg(feature = "cli")]
fn inherited_frames() -> std::io::Result<UnixDatagram> {
    // SAFETY: fcntl checks whether descriptor 3 is open.
    if unsafe { libc::fcntl(FRAME_DESCRIPTOR, libc::F_GETFD) } < 0 {
        return Err(step_context(
            "open the inherited frame channel",
            &std::io::Error::last_os_error(),
        ));
    }
    // SAFETY: this dedicated process owns the open descriptor passed by its parent.
    let frames = unsafe { UnixDatagram::from_raw_fd(FRAME_DESCRIPTOR) };
    frames
        .peer_addr()
        .map_err(|error| step_context("inspect the inherited frame channel", &error))?;
    Ok(frames)
}

/// Start Firecracker and relay frames until it exits.
/// Call this in the dedicated helper process before starting any other threads.
/// The helper configures its namespaces and owns the frame channel during the run.
/// # Errors
/// Returns the operating system error and the launch or relay step that failed.
#[cfg(feature = "cli")]
#[expect(
    clippy::needless_pass_by_value,
    reason = "the helper owns the frame socket until it exits"
)]
pub fn run_helper(parsed: &HelperLaunch, frames: UnixDatagram) -> std::io::Result<i32> {
    if parsed.poll_ms < 0 {
        return Err(invalid("the frame check interval must be non-negative"));
    }
    // Set the parent-death signal for this process, so a control plane that
    // dies ends the VM. An exec of a binary without file capabilities keeps
    // the signal that the spawner set; this call also keeps the guarantee if a
    // caller grants the helper a capability (the CI grants none: a process
    // that holds one may not create a user namespace). The parent check names
    // the process that started the helper: a parent that died before the call
    // leaves no one to send the signal.
    // SAFETY: `prctl` takes scalar arguments only.
    if unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0) } != 0 {
        return Err(step_context(
            "set the parent-death signal",
            &std::io::Error::last_os_error(),
        ));
    }
    // SAFETY: `getppid` reads the process identifier only.
    if unsafe { libc::getppid() } != parsed.parent {
        return Err(std::io::Error::other(
            "the control plane died before the helper started",
        ));
    }
    let (packet, interface) = open_network(&parsed.tap, parsed.mtu, |_| {})?;
    frames
        .set_nonblocking(true)
        .map_err(|error| step_context("make the frame channel non-blocking", &error))?;
    // The program after `--` must not inherit the channel.
    // SAFETY: the descriptor is open and owned by this process.
    if unsafe { libc::fcntl(frames.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) } < 0 {
        return Err(step_context(
            "close the frame channel on exec",
            &std::io::Error::last_os_error(),
        ));
    }
    let mut child = spawn_program(&parsed.program, &parsed.program_args)
        .map_err(|error| step_context("start Firecracker", &error))?;
    pump_frames(
        packet.as_raw_fd(),
        interface,
        &frames,
        &mut child,
        parsed.poll_ms,
        parsed.program_args == [crate::native::firecracker::jailer::SUPERVISOR_ROLE],
    )
    .map_err(|error| step_context("copy the frames", &error))
}

/// A host user and group identifier, read before the user namespace exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NamespaceIdentity {
    /// The effective user identifier of the host process.
    pub uid: libc::uid_t,
    /// The effective group identifier of the host process.
    pub gid: libc::gid_t,
}

/// Make a private user and network namespace, and map `identity` into it.
///
/// `capture` reads the host identity. It must run before `unshare`: a new user
/// namespace has no identifier map yet, so `geteuid` then reports the unmapped
/// value 65534, and the kernel refuses the map (issue #1433). `write` writes
/// one control file of the new namespace.
///
/// # Errors
/// The operating system error of `unshare` or of the first control-file write.
pub fn make_namespace_with(
    capture: impl FnOnce() -> NamespaceIdentity,
    unshare: impl FnOnce() -> std::io::Result<()>,
    mut write: impl FnMut(&std::ffi::CStr, &[u8]) -> std::io::Result<()>,
) -> std::io::Result<()> {
    // Read the host identity first. After `unshare`, `geteuid` reports 65534
    // because the new user namespace has no map yet, and the kernel refuses a
    // map of that value (issue #1433).
    let identity = capture();
    unshare()?;
    write(c"/proc/self/setgroups", b"deny")?;
    write(
        c"/proc/self/uid_map",
        format!("0 {} 1\n", identity.uid).as_bytes(),
    )?;
    write(
        c"/proc/self/gid_map",
        format!("0 {} 1\n", identity.gid).as_bytes(),
    )
}

/// Make a private network namespace for the TAP device and Firecracker.
///
/// The normal path runs as the plain runner user, with no file capability. The
/// helper makes a user namespace and a network namespace together. Inside them
/// it is root, so it holds `CAP_NET_ADMIN` and `CAP_NET_RAW`: the TAP creation
/// and the packet socket pass, and Firecracker, which inherits the same
/// namespaces, attaches the TAP as root too. No exec in this path carries a
/// file capability, so the parent-death signal survives.
///
/// A root helper makes the network namespace alone and needs no user
/// namespace. A container may deny `CLONE_NEWNET` to its root; the user
/// namespace below is then the fallback.
///
/// Do not grant a file capability to this program: a process that holds one
/// may not create a user namespace, and `unshare(CLONE_NEWUSER)` answers
/// `EPERM`.
#[cfg(feature = "cli")]
fn make_namespace() -> std::io::Result<()> {
    // SAFETY: `geteuid` reads the process credential only.
    if unsafe { libc::geteuid() } == 0 {
        // A root helper needs no user namespace: it already holds
        // `CAP_NET_ADMIN` in the user namespace that owns the new network
        // namespace.
        // SAFETY: the flag is valid for `unshare`.
        if unsafe { libc::unshare(libc::CLONE_NEWNET) } == 0 {
            return Ok(());
        }
        // A container may deny the network namespace to its root (no
        // `CAP_SYS_ADMIN`). The user namespace below is still available.
    }
    // A user namespace gives this process `CAP_NET_ADMIN` over its new network
    // namespace, so no host privilege is needed. The helper has one thread here.
    make_namespace_with(
        || NamespaceIdentity {
            // SAFETY: `geteuid` reads the process credential only.
            uid: unsafe { libc::geteuid() },
            // SAFETY: `getegid` reads the process credential only.
            gid: unsafe { libc::getegid() },
        },
        || {
            // SAFETY: both flags are valid for `unshare`.
            if unsafe { libc::unshare(libc::CLONE_NEWUSER | libc::CLONE_NEWNET) } != 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        },
        write_control,
    )
}

/// Attach a descriptor to a TAP device in this process's network namespace.
#[cfg(feature = "cli")]
fn attach_tap(name: [libc::c_char; libc::IFNAMSIZ]) -> std::io::Result<std::os::fd::OwnedFd> {
    const IFF_TAP: libc::c_short = 0x0002;
    const IFF_NO_PI: libc::c_short = 0x1000;
    const TUNSETIFF: IoctlRequest = 0x4004_54ca;
    // SAFETY: The path and flags are valid for open.
    let fd = unsafe {
        libc::open(
            c"/dev/net/tun".as_ptr(),
            libc::O_RDWR | libc::O_CLOEXEC | libc::O_NONBLOCK,
        )
    };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: This call takes ownership of the newly opened descriptor.
    let fd = unsafe { std::os::fd::OwnedFd::from_raw_fd(fd) };
    // SAFETY: Zero initializes the kernel interface request before we set the fields.
    let mut ifr: libc::ifreq = unsafe { std::mem::zeroed() };
    ifr.ifr_name = name;
    ifr.ifr_ifru.ifru_flags = IFF_TAP | IFF_NO_PI;
    // SAFETY: ifr has the kernel's interface request layout.
    if unsafe { libc::ioctl(fd.as_raw_fd(), TUNSETIFF, std::ptr::addr_of_mut!(ifr)) } < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(fd)
}

/// Create a persistent TAP device and set its link properties.
#[cfg(feature = "cli")]
fn create_tap(name: &str, mtu: u32) -> std::io::Result<()> {
    const TUNSETPERSIST: IoctlRequest = 0x4004_54cb;
    let name = kernel_name(name)?;
    let fd = attach_tap(name)?;
    set_interface_up_and_mtu(name, mtu)?;
    // SAFETY: fd is a TAP descriptor. The kernel reads the scalar flag.
    if unsafe { libc::ioctl(fd.as_raw_fd(), TUNSETPERSIST, 1 as libc::c_ulong) } < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// Give a jail identity access to its existing private TAP device.
#[cfg(feature = "cli")]
pub(crate) fn jail_tap_owner(name: &str, identity: u32) -> std::io::Result<()> {
    const TUNSETOWNER: IoctlRequest = 0x4004_54cc;
    const TUNSETGROUP: IoctlRequest = 0x4004_54ce;
    let fd = attach_tap(kernel_name(name)?)?;
    for request in [TUNSETOWNER, TUNSETGROUP] {
        // SAFETY: fd is a TAP descriptor. The kernel reads the scalar identifier.
        if unsafe { libc::ioctl(fd.as_raw_fd(), request, libc::c_ulong::from(identity)) } < 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}

/// Set `IFF_UP` and the MTU of `name` through a control socket.
///
/// A TAP descriptor handles only the TUN-specific requests, so the three `ifreq`
/// requests go to an `AF_INET` socket.
#[cfg(feature = "cli")]
fn set_interface_up_and_mtu(name: [libc::c_char; libc::IFNAMSIZ], mtu: u32) -> std::io::Result<()> {
    /// The `ioctl` that reads the interface flags.
    const SIOCGIFFLAGS: IoctlRequest = 0x8913;
    /// The `ioctl` that sets the interface flags.
    const SIOCSIFFLAGS: IoctlRequest = 0x8914;
    /// The `ioctl` that sets the interface MTU.
    const SIOCSIFMTU: IoctlRequest = 0x8922;
    /// The flag that makes an interface active.
    const IFF_UP: libc::c_short = 0x1;

    let mtu =
        libc::c_int::try_from(mtu).map_err(|_| invalid("the MTU does not fit in a C integer"))?;
    // SAFETY: the arguments make a datagram socket.
    let control = unsafe { libc::socket(libc::AF_INET, libc::SOCK_DGRAM | libc::SOCK_CLOEXEC, 0) };
    if control < 0 {
        return Err(std::io::Error::last_os_error());
    }
    let result = (|| {
        let mut ifr: libc::ifreq = unsafe { std::mem::zeroed() };
        ifr.ifr_name = name;
        ifr.ifr_ifru.ifru_mtu = mtu;
        // SAFETY: `ifr` has the kernel layout of `struct ifreq`.
        if unsafe { libc::ioctl(control, SIOCSIFMTU, std::ptr::addr_of_mut!(ifr)) } < 0 {
            return Err(std::io::Error::last_os_error());
        }
        let mut ifr: libc::ifreq = unsafe { std::mem::zeroed() };
        ifr.ifr_name = name;
        // SAFETY: the same valid buffer.
        if unsafe { libc::ioctl(control, SIOCGIFFLAGS, std::ptr::addr_of_mut!(ifr)) } < 0 {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: `SIOCGIFFLAGS` filled the flags member of the union.
        unsafe { ifr.ifr_ifru.ifru_flags |= IFF_UP };
        // SAFETY: the same valid buffer.
        if unsafe { libc::ioctl(control, SIOCSIFFLAGS, std::ptr::addr_of_mut!(ifr)) } < 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    })();
    // SAFETY: the descriptor is open and owned by this process.
    unsafe { libc::close(control) };
    result
}

/// Open an `AF_PACKET` socket bound to the TAP interface `name`.
///
/// This socket sees every frame that the kernel receives on the TAP device, which is
/// every frame the guest sends. A frame written to it reaches the TAP holder, which is
/// Firecracker. It does not hold the TAP device, so Firecracker can open the device.
#[cfg(feature = "cli")]
fn open_packet_socket(name: &str) -> std::io::Result<(libc::c_int, i32)> {
    /// The Ethernet protocol number that matches every frame.
    const ETH_P_ALL: u16 = 0x0003;
    /// Suppress the loopback copy of the frames this socket sends.
    const PACKET_IGNORE_OUTGOING: libc::c_int = 23;

    let interface =
        std::ffi::CString::new(name).map_err(|_| invalid("the TAP name holds a zero byte"))?;
    // SAFETY: the path is a valid C string; the buffer is large enough.
    let index = unsafe { libc::if_nametoindex(interface.as_ptr()) };
    if index == 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: the arguments make a packet socket.
    let fd = unsafe {
        libc::socket(
            libc::AF_PACKET,
            libc::SOCK_RAW | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC,
            i32::from(ETH_P_ALL.to_be()),
        )
    };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    let one: libc::c_int = 1;
    let option_len = libc::socklen_t::try_from(std::mem::size_of::<libc::c_int>())
        .map_err(|_| invalid("a socket option length does not fit"))?;
    // SAFETY: the option takes one integer of four bytes.
    let ignored = unsafe {
        libc::setsockopt(
            fd,
            libc::SOL_PACKET,
            PACKET_IGNORE_OUTGOING,
            std::ptr::addr_of!(one).cast(),
            option_len,
        )
    };
    if ignored < 0 {
        let error = std::io::Error::last_os_error();
        // A kernel older than 4.20 has no such option. The packet-type check in
        // `pump_frames` skips the same frames.
        if error.raw_os_error() != Some(libc::ENOPROTOOPT) {
            // SAFETY: the descriptor is open and owned by this process.
            unsafe { libc::close(fd) };
            return Err(error);
        }
    }
    let mut address: libc::sockaddr_ll = unsafe { std::mem::zeroed() };
    address.sll_family = libc::c_ushort::try_from(libc::AF_PACKET)
        .map_err(|_| invalid("the packet family does not fit"))?;
    address.sll_protocol = ETH_P_ALL.to_be();
    address.sll_ifindex =
        i32::try_from(index).map_err(|_| invalid("the interface index does not fit"))?;
    let address_len = libc::socklen_t::try_from(std::mem::size_of::<libc::sockaddr_ll>())
        .map_err(|_| invalid("the address length does not fit"))?;
    // SAFETY: `address` has the kernel layout of `sockaddr_ll`.
    let bound = unsafe {
        libc::bind(
            fd,
            std::ptr::addr_of!(address).cast::<libc::sockaddr>(),
            address_len,
        )
    };
    if bound < 0 {
        let error = std::io::Error::last_os_error();
        // SAFETY: the descriptor is open and owned by this process.
        unsafe { libc::close(fd) };
        return Err(error);
    }
    Ok((fd, address.sll_ifindex))
}

/// Start the program after `--`, with a parent-death signal.
#[cfg(feature = "cli")]
fn spawn_program(program: &str, arguments: &[String]) -> std::io::Result<std::process::Child> {
    use crate::native::firecracker::jailer::{CONTROL_DESCRIPTOR, SUPERVISOR_ROLE};
    use crate::native::firecracker::linked::{self, MONITOR_CHANNEL, MONITOR_ROLE};
    let mut command = std::process::Command::new(program);
    let linked = arguments.first().is_some_and(|role| role == MONITOR_ROLE);
    let jailed = arguments == [SUPERVISOR_ROLE];
    let channel = if jailed {
        if program != "/proc/self/exe" {
            return Err(invalid(
                "linked jail supervisor must use the same executable",
            ));
        }
        command.arg(SUPERVISOR_ROLE);
        // SAFETY: The network role inherits this dedicated, open descriptor.
        unsafe {
            if libc::fcntl(CONTROL_DESCRIPTOR, libc::F_GETFD) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Some((
                CONTROL_DESCRIPTOR,
                std::os::fd::OwnedFd::from_raw_fd(CONTROL_DESCRIPTOR),
            ))
        }
    } else if linked {
        // The network helper launches the same product executable inside its namespace.
        if std::env::current_exe()? != std::path::Path::new(program) {
            return Err(invalid("linked Firecracker must use the same executable"));
        }
        command.arg(MONITOR_ROLE);
        Some((MONITOR_CHANNEL, linked::channel(&arguments[1..])?))
    } else {
        command.args(arguments);
        None
    };
    command.env_clear();
    // A child that has a different parent when `pre_exec` runs lost its parent
    // before the parent-death signal was set. A parent at process identifier 1
    // is normal in a micro virtual machine (VM) or a container, so the child
    // compares with this identifier, not with 1.
    let parent = libc::pid_t::try_from(std::process::id()).unwrap_or(-1);
    // SAFETY: `pre_exec` runs in the forked child before `exec`. The child
    // duplicates its descriptor and sets the parent signal with async-safe calls.
    unsafe {
        command.pre_exec(move || {
            if let Some((target, channel)) = &channel {
                let source = channel.as_raw_fd();
                let result = if source == *target {
                    libc::fcntl(source, libc::F_SETFD, 0)
                } else {
                    libc::dup2(source, *target)
                };
                if result < 0 {
                    return Err(std::io::Error::last_os_error());
                }
            }
            if jailed {
                return Ok(());
            }
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            if crate::native::host::parent_is_gone(parent, libc::getppid()) {
                libc::_exit(1);
            }
            Ok(())
        });
    }
    command.spawn()
}

/// Copy frames between the packet socket and the control plane until the program ends.
#[cfg(feature = "cli")]
fn pump_frames(
    packet: libc::c_int,
    interface: i32,
    frames: &UnixDatagram,
    child: &mut std::process::Child,
    poll_ms: i32,
    jailed: bool,
) -> std::io::Result<i32> {
    let mut buffer = vec![0u8; MAX_FRAME_BYTES];
    // One line per direction names how far the first frame of each way went.
    let mut logged_guest = false;
    let mut logged_host = false;
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(exit_code(status));
        }
        let mut descriptors = [
            libc::pollfd {
                fd: packet,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: frames.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            },
        ];
        // SAFETY: two valid descriptors and a bounded timeout.
        let ready = unsafe {
            libc::poll(
                descriptors.as_mut_ptr(),
                libc::nfds_t::try_from(descriptors.len())
                    .map_err(|_| invalid("the descriptor count does not fit"))?,
                poll_ms,
            )
        };
        if ready < 0 {
            let error = std::io::Error::last_os_error();
            if error.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            return Err(error);
        }
        if descriptors[0].revents & libc::POLLIN != 0 {
            let mut source: libc::sockaddr_ll = unsafe { std::mem::zeroed() };
            let mut length = libc::socklen_t::try_from(std::mem::size_of::<libc::sockaddr_ll>())
                .map_err(|_| invalid("the address length does not fit"))?;
            // SAFETY: the buffer and the address are valid.
            let len = unsafe {
                libc::recvfrom(
                    packet,
                    buffer.as_mut_ptr().cast(),
                    buffer.len(),
                    0,
                    std::ptr::addr_of_mut!(source).cast::<libc::sockaddr>(),
                    std::ptr::addr_of_mut!(length),
                )
            };
            if len > 0 {
                // The loopback copy of a frame this socket sent is not guest traffic.
                let outgoing = libc::PACKET_OUTGOING;
                if source.sll_pkttype != outgoing {
                    let len = usize::try_from(len)
                        .map_err(|_| invalid("a frame has a negative length"))?;
                    if !logged_guest {
                        logged_guest = true;
                        eprintln!(
                            "agent_sandbox fc_net: first guest frame {}",
                            describe_ethernet_frame(&buffer[..len])
                        );
                    }
                    match frames.send(&buffer[..len]) {
                        Ok(_) => {}
                        // A full channel drops the frame; Ethernet is lossy and the
                        // protocol above it retransmits.
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
                        Err(_) => {
                            // The control plane is gone: end the VM.
                            if !jailed {
                                let _ = child.kill();
                                let _ = child.wait();
                            }
                            return Ok(0);
                        }
                    }
                }
            }
        }
        if descriptors[1].revents & libc::POLLIN != 0 {
            match frames.recv(&mut buffer) {
                Ok(0) => {
                    // The control plane dropped the channel: end the VM.
                    if !jailed {
                        let _ = child.kill();
                        let _ = child.wait();
                    }
                    return Ok(0);
                }
                Ok(len) => {
                    if !logged_host {
                        logged_host = true;
                        eprintln!(
                            "agent_sandbox fc_net: first host frame {}",
                            describe_ethernet_frame(&buffer[..len])
                        );
                    }
                    send_frame(packet, &buffer[..len], interface)?;
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(error) => return Err(error),
            }
        }
    }
}

/// Send one frame to the TAP holder through the packet socket.
///
/// The frame carries its own Ethernet header. The address names the frame's
/// protocol and destination, so the kernel needs no guess: an `ETH_P_ALL`
/// protocol or an empty destination is not a valid transmit request.
#[cfg(feature = "cli")]
fn send_frame(fd: libc::c_int, frame: &[u8], interface: i32) -> std::io::Result<()> {
    if frame.len() < 14 {
        return Err(invalid("a frame is shorter than an Ethernet header"));
    }
    let mut address: libc::sockaddr_ll = unsafe { std::mem::zeroed() };
    address.sll_family = libc::c_ushort::try_from(libc::AF_PACKET)
        .map_err(|_| invalid("the packet family does not fit"))?;
    // The protocol field is in network byte order, like the frame's type.
    address.sll_protocol = u16::from_be_bytes([frame[12], frame[13]]).to_be();
    address.sll_ifindex = interface;
    address.sll_halen = 6;
    address.sll_addr[..6].copy_from_slice(&frame[..6]);
    let address_len = libc::socklen_t::try_from(std::mem::size_of::<libc::sockaddr_ll>())
        .map_err(|_| invalid("the address length does not fit"))?;
    // SAFETY: the frame and the address are valid for the call.
    let sent = unsafe {
        libc::sendto(
            fd,
            frame.as_ptr().cast(),
            frame.len(),
            0,
            std::ptr::addr_of!(address).cast::<libc::sockaddr>(),
            address_len,
        )
    };
    if sent < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// The exit code of a finished child, with `128 + signal` for a signal.
#[cfg(feature = "cli")]
fn exit_code(status: std::process::ExitStatus) -> i32 {
    use std::os::unix::process::ExitStatusExt as _;
    status
        .code()
        .or_else(|| status.signal().map(|signal| 128 + signal))
        .unwrap_or(1)
}

/// Copy `name` into the kernel field of `ifreq`, rejecting an over-long name.
#[cfg(feature = "cli")]
fn kernel_name(name: &str) -> std::io::Result<[libc::c_char; libc::IFNAMSIZ]> {
    let bytes = name.as_bytes();
    if bytes.len() >= libc::IFNAMSIZ {
        return Err(invalid("the TAP interface name is too long"));
    }
    let mut out = [0; libc::IFNAMSIZ];
    for (dst, &byte) in out.iter_mut().zip(bytes) {
        *dst = libc::c_char::from_ne_bytes([byte]);
    }
    Ok(out)
}

/// Write `data` to a `/proc/self` control file.
#[cfg(feature = "cli")]
fn write_control(path: &std::ffi::CStr, data: &[u8]) -> std::io::Result<()> {
    // SAFETY: the path is a valid C string and the flags are valid for `open`.
    let fd = unsafe { libc::open(path.as_ptr(), libc::O_WRONLY | libc::O_CLOEXEC) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    let mut written = 0;
    let result = loop {
        if written >= data.len() {
            break Ok(());
        }
        // SAFETY: the slice and the descriptor are valid.
        let count =
            unsafe { libc::write(fd, data[written..].as_ptr().cast(), data.len() - written) };
        if count < 0 {
            break Err(std::io::Error::last_os_error());
        }
        match usize::try_from(count) {
            Ok(0) => break Err(invalid("a control file accepted no bytes")),
            Ok(count) => written += count,
            Err(_) => break Err(invalid("a control write has a negative length")),
        }
    };
    // SAFETY: the descriptor is open and owned by this process.
    unsafe { libc::close(fd) };
    result
}

/// An invalid-argument error.
#[cfg(feature = "cli")]
fn invalid(message: &'static str) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidInput, message)
}
