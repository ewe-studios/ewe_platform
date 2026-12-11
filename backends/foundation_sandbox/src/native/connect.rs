//! The client of a remote control plane (feature 06).
//!
//! [`SandboxRpcClient::connect`] builds the transport that an address names and
//! returns the same client that a test builds over an in-memory transport. A
//! Unix domain socket and a resolved TCP address ignore the authority; a base
//! `http://` or `https://` address uses it, and an `https://` address needs a
//! build with a TLS provider.

use std::net::ToSocketAddrs as _;
use std::path::PathBuf;

use foundation_connectrpc::H1Transport;
use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_netio::HttpClientBuilder;

use crate::shared::control::SandboxRpcClient;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::ids::check_socket_path;
use crate::shared::limits::SandboxLimits;

/// Where a remote control plane is (the `--connect` argument).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnectAddr {
    /// A Unix domain socket path.
    Unix(PathBuf),
    /// An account-scoped Windows local pipe.
    #[cfg(windows)]
    NamedPipe(super::windows_pipe::WindowsPipeName),
    /// A Transmission Control Protocol (TCP) host and port.
    Tcp {
        /// The host name or address.
        host: String,
        /// The port.
        port: u16,
    },
    /// A base `http://` or `https://` address (the Cloudflare Worker of
    /// feature 08).
    Url(String),
}

impl SandboxRpcClient {
    /// Builds the transport for an address. Native only.
    ///
    /// # Errors
    /// [`SandboxError::SocketPathTooLong`] for a long Unix path,
    /// [`SandboxError::Io`] when the host does not resolve, and
    /// [`SandboxError::InvalidSpec`] for an address with no scheme.
    pub fn connect(ctx: Ctx, addr: ConnectAddr, limits: SandboxLimits) -> SandboxResult<Self> {
        let timeout = limits.rpc_timeout;
        let read_timeout = timeout
            .max(limits.create_silence_timeout)
            .max(limits.create_idle_timeout);
        // Upload sends its receipt after verification and activation. Unary
        // calls retain their shorter ConnectRPC operation deadline.
        let reply_timeout = read_timeout.max(limits.upload_idle_timeout);
        let (client, authority): (foundation_netio::DynNetClient, String) = match addr {
            ConnectAddr::Unix(path) => {
                check_socket_path(&path)?;
                #[cfg(unix)]
                {
                    let client = HttpClientBuilder::new()
                        .unix_socket(path)
                        .unix_read_timeout(timeout)
                        .read_timeout(read_timeout)
                        .ttfb_timeout(reply_timeout)
                        .expect_continue(false)
                        .build();
                    (client, "http://localhost".to_string())
                }
                #[cfg(not(unix))]
                {
                    let _ = path;
                    return Err(SandboxError::InvalidSpec {
                        field: "connect".to_string(),
                        reason: "a Unix domain socket needs a Unix host".to_string(),
                    }
                    .into());
                }
            }
            #[cfg(windows)]
            ConnectAddr::NamedPipe(name) => {
                let connector = super::windows_pipe::PipeConnector {
                    name,
                    chunk_bytes: limits.chunk_bytes,
                    timeout,
                };
                let client = HttpClientBuilder::new()
                    .read_timeout(read_timeout)
                    .ttfb_timeout(reply_timeout)
                    .expect_continue(false)
                    .with_connector(std::sync::Arc::new(connector))
                    .build();
                (client, "http://localhost".to_string())
            }
            ConnectAddr::Tcp { host, port } => {
                let address = resolve(&host, port)?;
                let client = HttpClientBuilder::new()
                    .resolve_to(address)
                    .read_timeout(read_timeout)
                    .ttfb_timeout(reply_timeout)
                    .expect_continue(false)
                    .build();
                (client, format!("http://{host}:{port}"))
            }
            ConnectAddr::Url(url) => {
                let client = HttpClientBuilder::new()
                    .read_timeout(read_timeout)
                    .ttfb_timeout(reply_timeout)
                    .expect_continue(false)
                    .build();
                (client, url)
            }
        };
        let transport = std::sync::Arc::new(H1Transport::new(client));
        Ok(Self::with_authority(ctx, transport, limits, &authority))
    }
}

/// Resolves `host:port` to one socket address.
fn resolve(host: &str, port: u16) -> SandboxResult<std::net::SocketAddr> {
    let mut addresses = (host, port)
        .to_socket_addrs()
        .map_err(|error| SandboxError::Io {
            op: "resolve control-plane address".to_string(),
            message: error.to_string(),
        })?;
    addresses.next().ok_or_else(|| {
        SandboxError::Io {
            op: "resolve control-plane address".to_string(),
            message: format!("{host}:{port} resolved to no address"),
        }
        .into()
    })
}

/// A reachable named slave endpoint with a credential stored in a local file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlaveRegistration {
    /// A Unix socket or an HTTPS service address.
    pub address: ConnectAddr,
    /// The private credential file to read on this control plane.
    pub token_file: PathBuf,
}

impl SlaveRegistration {
    /// Discover and register a named slave without starting or taking ownership of it.
    ///
    /// # Errors
    /// Rejects unsafe transports, failed authentication, and duplicate names.
    pub async fn register(
        &self,
        ctx: Ctx,
        manager: &crate::shared::control::SandboxManager,
        limits: SandboxLimits,
    ) -> SandboxResult<crate::shared::control::SandboxHandle> {
        use crate::shared::control::SlaveClient;
        let builder = HttpClientBuilder::new()
            .read_timeout(limits.rpc_timeout)
            .expect_continue(false)
            .max_redirects(0);
        let (http, authority) = match &self.address {
            #[cfg(unix)]
            ConnectAddr::Unix(path) => {
                check_socket_path(path)?;
                (
                    builder
                        .unix_socket(path)
                        .unix_read_timeout(limits.rpc_timeout)
                        .build(),
                    "http://localhost",
                )
            }
            ConnectAddr::Url(url) if url.starts_with("https://") => (builder.build(), url.as_str()),
            _ => {
                return Err(SandboxError::InvalidSpec {
                    field: "slave address".to_string(),
                    reason: "registration requires a private Unix socket or HTTPS".to_string(),
                }
                .into())
            }
        };
        let files = ctx
            .get::<NativeFs>()
            .ok_or(SandboxError::HostNotConfigured)?;
        let token =
            super::rpc_auth::read_slave_token(&files, &self.token_file, limits.max_message_bytes)
                .await?;
        let transport: std::sync::Arc<dyn foundation_connectrpc::shared::transport::Transport> =
            std::sync::Arc::new(H1Transport::new(http));
        let discovery = SlaveClient::authenticated(
            ctx.clone(),
            transport.clone(),
            authority,
            limits.clone(),
            &token,
            None,
        )?;
        let info = discovery.info(limits.rpc_timeout).await?;
        let name = info.name.ok_or_else(|| SandboxError::InvalidSpec {
            field: "slave address".to_string(),
            reason: "the slave did not report an authenticated name".to_string(),
        })?;
        let client =
            SlaveClient::authenticated(ctx, transport, authority, limits, &token, Some(&name))?;
        manager
            .register_host_slave(name, std::sync::Arc::new(client))
            .await
    }
}
