//! Native server host mounting `ConnectRPC` and plain HTTP/JSON on `foundation_http`.

use crate::core::config::PromiseServerError;
use crate::core::server::PromiseServer;
use foundation_core::durable::promises::shared::PromiseStore;
use std::net::SocketAddr;
use std::sync::Arc;

/// Protocol listener selection for [`PromiseNativeServer`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeProtocolMode {
    /// HTTP/1.1 listener only.
    Http1,
    /// HTTP/2 listener only.
    Http2,
    /// HTTP/3 listener over User Datagram Protocol (UDP) only.
    #[cfg(feature = "h3")]
    Http3,
    /// HTTP/1.1 and HTTP/2 listeners.
    Both,
    /// HTTP/1.1, HTTP/2, and HTTP/3 listeners.
    #[cfg(feature = "h3")]
    Any,
}

/// Listener configuration for [`PromiseNativeServer`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromiseNativeServerConfig {
    /// Bind address for Transmission Control Protocol (TCP) listeners.
    pub bind_addr: SocketAddr,
    /// Optional bind address for the User Datagram Protocol (UDP) HTTP/3 listener.
    #[cfg(feature = "h3")]
    pub udp_bind_addr: Option<SocketAddr>,
    /// Protocol mode to serve.
    pub protocol: NativeProtocolMode,
}

impl PromiseNativeServerConfig {
    /// Builds a configuration bound to `bind_addr` with `protocol`.
    #[must_use]
    pub const fn new(bind_addr: SocketAddr, protocol: NativeProtocolMode) -> Self {
        Self {
            bind_addr,
            #[cfg(feature = "h3")]
            udp_bind_addr: None,
            protocol,
        }
    }
}

/// Running handle returned by [`PromiseNativeServer::start`].
pub struct PromiseNativeServerHandle {
    tcp_addr: SocketAddr,
    #[cfg(feature = "h3")]
    udp_addr: Option<SocketAddr>,
}

impl PromiseNativeServerHandle {
    /// Returns the bound Transmission Control Protocol (TCP) socket address.
    #[must_use]
    pub const fn tcp_addr(&self) -> SocketAddr {
        self.tcp_addr
    }

    /// Returns the bound User Datagram Protocol (UDP) socket address when HTTP/3 is active.
    #[cfg(feature = "h3")]
    #[must_use]
    pub const fn udp_addr(&self) -> Option<SocketAddr> {
        self.udp_addr
    }

    /// Stops all listeners cleanly.
    pub fn shutdown(self) {
        todo!("Story 7 Step 2")
    }
}

/// Native multi-protocol server host for [`PromiseServer`].
pub struct PromiseNativeServer;

impl PromiseNativeServer {
    /// Starts the configured native listeners backed by `server`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when socket binding or server initialization fails.
    pub fn start<S: PromiseStore + 'static>(
        _server: Arc<PromiseServer<S>>,
        _config: PromiseNativeServerConfig,
    ) -> Result<PromiseNativeServerHandle, PromiseServerError> {
        todo!("Story 7 Step 2")
    }
}
