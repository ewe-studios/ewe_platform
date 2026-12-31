//! Taken from the tiny-http project <https://github.com/tiny-http/tiny-http>/

#[cfg(not(any(
    feature = "ssl-rustls",
    feature = "ssl-openssl",
    feature = "ssl-native-tls"
)))]
mod nossl;

#[cfg(not(any(
    feature = "ssl-rustls",
    feature = "ssl-openssl",
    feature = "ssl-native-tls"
)))]
#[allow(unused_imports)]
pub use nossl::*;

mod config;
pub use config::*;

// TLS backend priority: ssl-rustls > ssl-openssl > ssl-native-tls.
// When --all-features enables multiple backends, the primary (rustls) wins.
// This avoids compile_error! conflicts while still allowing explicit single-backend selection.

// Rustls wins when both backends are on, so the `openssl` module is not compiled and
// cargo reports the `openssl` dependency as unused. Naming the crate in that build only
// keeps the manifest clean; each backend alone stays clean.
#[cfg(all(feature = "ssl-openssl", feature = "ssl-rustls"))]
use openssl as _;

/// Facts a server-side TLS stream reports after its handshake.
///
/// A host handler reads the peer (client) certificate chain through this trait
/// after the handshake completes. The chain is empty before the handshake, and
/// when the peer presents no certificate.
pub trait TlsPeerFacts {
    /// The peer certificate chain in DER, leaf first.
    fn peer_certificates(&self) -> Vec<Vec<u8>>;
}

#[cfg(all(feature = "ssl-openssl", not(feature = "ssl-rustls")))]
pub mod openssl;

#[cfg(all(
    feature = "ssl-openssl",
    not(feature = "ssl-rustls"),
    not(feature = "ssl-native-tls")
))]
pub use self::openssl::OpenSslAcceptor as SSLAcceptor;

#[cfg(all(
    feature = "ssl-openssl",
    not(feature = "ssl-rustls"),
    not(feature = "ssl-native-tls")
))]
pub use self::openssl::OpenSslConnector as SSLConnector;

#[cfg(all(
    feature = "ssl-openssl",
    not(feature = "ssl-rustls"),
    not(feature = "ssl-native-tls")
))]
pub use self::openssl::SplitOpenSslStream as ServerSSLStream;

#[cfg(all(
    feature = "ssl-openssl",
    not(feature = "ssl-rustls"),
    not(feature = "ssl-native-tls")
))]
pub use self::openssl::SplitOpenSslStream as ClientSSLStream;

/// Select the Rustls provider for a native profile without installing it.
#[cfg(any(feature = "ssl-rustls", feature = "quic"))]
pub(crate) fn configured_rustls_provider() -> ::rustls::crypto::CryptoProvider {
    #[cfg(feature = "ssl-provider-awsrc")]
    {
        ::rustls::crypto::aws_lc_rs::default_provider()
    }

    #[cfg(not(feature = "ssl-provider-awsrc"))]
    {
        // Keep the supported ring-only profile until its provider changes.
        #[allow(
            deprecated,
            reason = "the ring backend remains selectable across supported Rustls versions"
        )]
        let provider = ::rustls::crypto::ring::default_provider();
        provider
    }
}

/// Use a provider installed by the caller or select one for this connection.
#[cfg(any(feature = "ssl-rustls", feature = "quic"))]
pub(crate) fn rustls_connection_provider() -> std::sync::Arc<::rustls::crypto::CryptoProvider> {
    ::rustls::crypto::CryptoProvider::get_default()
        .cloned()
        .unwrap_or_else(|| std::sync::Arc::new(configured_rustls_provider()))
}

#[cfg(feature = "ssl-rustls")]
pub mod rustls;

#[cfg(feature = "ssl-rustls")]
pub use self::rustls::RustTlsClientStream as ClientSSLStream;

#[cfg(feature = "ssl-rustls")]
pub use self::rustls::RustTlsServerStream as ServerSSLStream;

#[cfg(feature = "ssl-rustls")]
pub use self::rustls::RustlsAcceptor as SSLAcceptor;

#[cfg(feature = "ssl-rustls")]
pub use self::rustls::RustlsConnector as SSLConnector;

#[cfg(all(
    not(feature = "ssl-rustls"),
    not(feature = "ssl-openssl"),
    feature = "ssl-native-tls"
))]
pub mod native_ttls;

#[cfg(all(
    not(feature = "ssl-rustls"),
    not(feature = "ssl-openssl"),
    feature = "ssl-native-tls"
))]
pub use self::native_ttls::NativeTlsAcceptor as SSLAcceptor;

#[cfg(all(
    not(feature = "ssl-rustls"),
    not(feature = "ssl-openssl"),
    feature = "ssl-native-tls"
))]
pub use self::native_ttls::NativeTlsConnector as SSLConnector;

#[cfg(all(
    not(feature = "ssl-rustls"),
    not(feature = "ssl-openssl"),
    feature = "ssl-native-tls"
))]
pub use self::native_ttls::NativeTlsStream as ClientSSLStream;

#[cfg(all(
    not(feature = "ssl-rustls"),
    not(feature = "ssl-openssl"),
    feature = "ssl-native-tls"
))]
pub use self::native_ttls::NativeTlsStream as ServerSSLStream;

// ── Shared helpers for the TLS connect paths ────────────────────────────────

/// Connect a plain TCP stream on a non-blocking socket and leave it
/// non-blocking, so the TLS handshake can be driven by readiness.
///
/// The synchronous constructors then wait on the same readiness a valtron task
/// parks on, instead of handing a worker to a blocking `connect(2)` (issue
/// #277).
///
/// # Errors
/// The connect failed or the timeout expired.
#[cfg(any(
    feature = "ssl-rustls",
    feature = "ssl-openssl",
    feature = "ssl-native-tls"
))]
pub(crate) fn connect_plain(
    addr: core::net::SocketAddr,
    timeout: Option<std::time::Duration>,
    ctx: &foundation_context::Ctx,
) -> std::io::Result<std::net::TcpStream> {
    #[cfg(unix)]
    {
        crate::native::connection::connect_tcp_nonblocking(addr, timeout, ctx)
    }
    #[cfg(not(unix))]
    {
        let _ = ctx;
        let stream = match timeout {
            Some(timeout) => std::net::TcpStream::connect_timeout(&addr, timeout)?,
            None => std::net::TcpStream::connect(addr)?,
        };
        stream.set_nonblocking(true)?;
        Ok(stream)
    }
}

/// The connect timeout an endpoint carries, if any.
#[cfg(any(
    feature = "ssl-rustls",
    feature = "ssl-openssl",
    feature = "ssl-native-tls"
))]
pub(crate) fn endpoint_timeout<I: Clone>(
    endpoint: &crate::native::connection::Endpoint<I>,
) -> Option<std::time::Duration> {
    use crate::native::connection::{Endpoint, EndpointConfig};
    match endpoint {
        Endpoint::WithDefault(config) | Endpoint::WithIdentity(config, _) => match config {
            EndpointConfig::WithTimeout(_, timeout) => Some(*timeout),
            EndpointConfig::NoTimeout(_) => None,
        },
    }
}
