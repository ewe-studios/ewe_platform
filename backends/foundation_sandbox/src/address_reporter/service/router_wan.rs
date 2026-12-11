//! Native Linux gateway and datagram effects.

use std::future::poll_fn;
use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddr};
use std::os::fd::AsRawFd as _;
use std::sync::Arc;
use std::task::Poll;
use std::time::Duration;

use async_trait::async_trait;
use foundation_context::{env::Timer, Ctx};
use foundation_nativeapis::native::{net::udp::UdpSocket, vfs::NativeFs};
use foundation_reactor::fd_readiness::FdReadiness;

use super::super::{EffectError, RouterDatagram, RouterWanDiscovery, RouterWanNetwork};

/// Build the read-only NAT-PMP source for the Linux default gateway.
///
/// The route byte limit bounds the kernel route table read.
#[must_use]
pub fn linux_router_wan_discovery(
    ctx: &Ctx,
    files: NativeFs,
    timer: Arc<dyn Timer>,
    timeout: Duration,
    route_limit: u64,
) -> RouterWanDiscovery {
    RouterWanDiscovery::new(
        ctx,
        Arc::new(LinuxRouterNetwork { files, route_limit }),
        timer,
        timeout,
    )
}

struct LinuxRouterNetwork {
    files: NativeFs,
    route_limit: u64,
}

#[async_trait]
impl RouterWanNetwork for LinuxRouterNetwork {
    async fn gateway_ipv4(&self) -> Result<Ipv4Addr, EffectError> {
        let bytes = self
            .files
            .read_file_prefix_async("/proc/net/route".into(), self.route_limit)
            .await
            .map_err(|_| EffectError::RouterUnavailable)?;
        if bytes.len() as u64 == self.route_limit {
            return Err(EffectError::Invalid);
        }
        let routes = std::str::from_utf8(&bytes).map_err(|_| EffectError::Invalid)?;
        default_gateway(routes).ok_or(EffectError::RouterUnavailable)
    }

    async fn exchange(
        &self,
        gateway: SocketAddr,
        request: [u8; 2],
    ) -> Result<RouterDatagram, EffectError> {
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
            .map_err(|_| EffectError::RouterUnavailable)?;
        socket
            .connect(gateway)
            .map_err(|_| EffectError::RouterUnavailable)?;
        let readiness =
            FdReadiness::register(socket.as_raw_fd()).map_err(|_| EffectError::Unavailable)?;
        let sent = socket
            .send(&request)
            .map_err(|_| EffectError::RouterUnavailable)?;
        if sent != request.len() {
            return Err(EffectError::Unavailable);
        }

        // The protocol's address reply is 12 bytes. A thirteenth detects truncation.
        let mut bytes = [0; 13];
        poll_fn(|cx| {
            readiness.clear();
            if !readiness.register_waker(cx.waker()) {
                return Poll::Ready(Err(EffectError::Unavailable));
            }
            match socket.recv_from(&mut bytes) {
                Ok((size, sender)) => Poll::Ready(Ok(RouterDatagram {
                    sender,
                    bytes: bytes[..size].to_vec(),
                })),
                Err(error) if error.kind() == ErrorKind::WouldBlock => Poll::Pending,
                Err(_) => Poll::Ready(Err(EffectError::RouterUnavailable)),
            }
        })
        .await
    }
}

fn default_gateway(routes: &str) -> Option<Ipv4Addr> {
    routes
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_ascii_whitespace();
            let _interface = fields.next()?;
            let destination = fields.next()?;
            let gateway = u32::from_str_radix(fields.next()?, 16).ok()?;
            let flags = u32::from_str_radix(fields.next()?, 16).ok()?;
            let metric = fields.nth(2)?.parse::<u32>().ok()?;
            let mask = fields.next()?;
            if destination != "00000000" || mask != "00000000" || gateway == 0 || flags & 0x3 != 0x3
            {
                return None;
            }
            Some((metric, Ipv4Addr::from(gateway.to_ne_bytes())))
        })
        .min_by_key(|(metric, _)| *metric)
        .map(|(_, gateway)| gateway)
}
