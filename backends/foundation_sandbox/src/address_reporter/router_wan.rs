//! Query a router's public IPv4 address using RFC 6886.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use foundation_context::env::Timer;
use foundation_context::Ctx;
use futures::FutureExt as _;

use super::{AddressDiscovery, AddressFamily, Discovery, EffectError};

/// A reply to one router address query.
pub struct RouterDatagram {
    /// The sender that the network adapter observed.
    pub sender: SocketAddr,
    /// The reply bytes. A native adapter reads at most one oversized byte.
    pub bytes: Vec<u8>,
}

/// The gateway lookup and datagram exchange for the router address source.
#[async_trait]
pub trait RouterWanNetwork: Send + Sync {
    /// Find the current default IPv4 gateway.
    ///
    /// # Errors
    /// Return an error if the gateway is unavailable.
    async fn gateway_ipv4(&self) -> Result<Ipv4Addr, EffectError>;

    /// Send the address-only request and read one reply.
    ///
    /// # Errors
    /// Return an error if the gateway cannot be contacted.
    async fn exchange(
        &self,
        gateway: SocketAddr,
        request: [u8; 2],
    ) -> Result<RouterDatagram, EffectError>;
}

/// The read-only IPv4 source for `router-wan`.
pub struct RouterWanDiscovery {
    context: Ctx,
    network: Arc<dyn RouterWanNetwork>,
    timer: Arc<dyn Timer>,
    timeout: Duration,
}

impl RouterWanDiscovery {
    /// Build the adapter with the injected clock, timer, and network.
    #[must_use]
    pub fn new(
        context: &Ctx,
        network: Arc<dyn RouterWanNetwork>,
        timer: Arc<dyn Timer>,
        timeout: Duration,
    ) -> Self {
        Self {
            context: context.with_empty_map(),
            network,
            timer,
            timeout,
        }
    }

    async fn query(&self) -> Result<IpAddr, EffectError> {
        // RFC 6886 assigns UDP port 5351 and the request bytes [0, 0].
        let gateway = SocketAddr::from((self.network.gateway_ipv4().await?, 5351));
        let reply = self.network.exchange(gateway, [0, 0]).await?;
        if reply.sender != gateway || reply.bytes.len() != 12 || reply.bytes[..2] != [0, 128] {
            return Err(EffectError::Invalid);
        }
        match u16::from_be_bytes([reply.bytes[2], reply.bytes[3]]) {
            0 => {}
            1 | 5 => return Err(EffectError::RouterUnavailable),
            _ => return Err(EffectError::Refused),
        }
        Ok(Ipv4Addr::new(
            reply.bytes[8],
            reply.bytes[9],
            reply.bytes[10],
            reply.bytes[11],
        )
        .into())
    }
}

#[async_trait]
impl AddressDiscovery for RouterWanDiscovery {
    async fn discover(&self, source: &Discovery) -> Result<IpAddr, EffectError> {
        match source {
            Discovery::RouterWan {
                family: AddressFamily::Ipv4,
            } => {}
            Discovery::RouterWan {
                family: AddressFamily::Ipv6,
            } => {
                return Err(EffectError::RouterIpv4Only);
            }
            _ => return Err(EffectError::Invalid),
        }
        let deadline = self
            .context
            .clock()
            .now()
            .checked_add(self.timeout)
            .ok_or(EffectError::Invalid)?;
        let query = self.query().fuse();
        let timeout = self
            .timer
            .sleep_until(self.context.clone(), deadline)
            .fuse();
        futures::pin_mut!(query, timeout);
        futures::select_biased! {
            () = timeout => Err(EffectError::RouterUnavailable),
            address = query => address,
        }
    }
}
