//! A verified endpoint for the native HTTP/2 TLS transport.

use std::{io, net::SocketAddr, sync::Arc};

use foundation_core::url::Uri;
use foundation_netio::native::{
    connection::Connection,
    ssl::rustls::{RustTlsClientStream, RustlsConnector},
};

use crate::shared::transport::TransportError;

pub(super) const ALPN_H2: &[u8] = b"h2";

/// One verified HTTPS authority for the native HTTP/2 transport.
///
/// Insert this value into the context before building a TLS transport. The
/// resolved address selects the socket. The authority name selects the identity
/// that the server certificate must verify.
pub struct H2TlsEndpoint {
    origin: String,
    host: String,
    address: SocketAddr,
    connector: RustlsConnector,
}

impl H2TlsEndpoint {
    /// Binds an HTTPS authority to an already-resolved address and PEM trust roots.
    ///
    /// # Errors
    /// Returns an error for an invalid HTTPS authority or unusable certificates.
    pub fn from_ca_pem(
        authority: &str,
        address: SocketAddr,
        ca_pem: &[u8],
    ) -> Result<Self, TransportError> {
        let uri = Uri::parse(authority)
            .map_err(|_| protocol_error("invalid HTTP/2 TLS endpoint origin"))?;
        let authority = uri
            .authority()
            .filter(|authority| authority.userinfo().is_none())
            .ok_or_else(|| protocol_error("the HTTP/2 TLS endpoint requires a plain authority"))?;
        let host = uri
            .host_str()
            .ok_or_else(|| protocol_error("the HTTP/2 TLS endpoint requires an authority name"))?;
        if !uri.scheme().is_https()
            || !matches!(uri.path(), "" | "/")
            || uri.query().is_some()
            || uri.fragment().is_some()
            || uri.port_or_default() != address.port()
        {
            return Err(protocol_error(
                "the HTTP/2 TLS endpoint requires an HTTPS origin with the resolved port",
            ));
        }
        let connector = RustlsConnector::from_ca_pem(ca_pem)
            .map_err(|error| TransportError::Connect(Arc::from(error)))?
            .with_alpn_protocols(vec![ALPN_H2.to_vec()]);
        Ok(Self {
            origin: format!("https://{authority}"),
            host,
            address,
            connector,
        })
    }

    pub(super) fn origin(&self) -> &str {
        &self.origin
    }

    pub(super) fn address_for(&self, uri: &Uri) -> Result<SocketAddr, TransportError> {
        if !uri.scheme().is_https()
            || uri
                .authority()
                .and_then(|authority| authority.userinfo())
                .is_some()
            || !uri
                .host_str()
                .is_some_and(|host| host.eq_ignore_ascii_case(&self.host))
            || uri.port_or_default() != self.address.port()
        {
            return Err(protocol_error(
                "the request URI does not match the configured HTTP/2 TLS authority",
            ));
        }
        Ok(self.address)
    }

    pub(super) fn wrap(
        &self,
        socket: std::net::TcpStream,
    ) -> Result<RustTlsClientStream, TransportError> {
        self.connector
            .from_tcp_stream(self.host.clone(), Connection::Tcp(socket))
            .map(|(stream, _)| stream)
            .map_err(|error| TransportError::Connect(Arc::from(error)))
    }
}

fn protocol_error(message: impl std::fmt::Display) -> TransportError {
    TransportError::Protocol(message.to_string())
}

pub(super) fn tls_connection_error(error: io::Error) -> TransportError {
    TransportError::Connect(Arc::new(error))
}
