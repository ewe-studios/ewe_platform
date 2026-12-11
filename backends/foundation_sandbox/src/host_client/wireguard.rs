//! Open a saved native host connection through its authorized tunnel peer.

use std::net::{IpAddr, Ipv4Addr, SocketAddr, ToSocketAddrs as _};
use std::sync::Arc;
use std::time::Duration;

use foundation_auth::mtls::client_config_mutual;
use foundation_connectrpc::{ClientOptions, H1Transport, Request, RpcCtx};
use foundation_context::{env::EntropySourceExt as _, Ctx};
use foundation_core::url::Uri;
use foundation_core::valtron::run_background_job;
use foundation_nativeapis::shared::vfs::AsyncVfsFileSystem;
use foundation_netio::native::connection::{Connection, Connector};
use foundation_netio::netcap::ssl::SSLConnector;
use foundation_wireguard::native::{
    node::derive_tunnel_ip, overlay_connector::OverlayConnector, WgConfig, WgNode,
};
use foundation_wireguard::{Capabilities, IdentityKeypair, PeerId, PeerRecord, WgSeed};
use futures::channel::oneshot;
use serde::{Deserialize, Serialize};
use zeroize::ZeroizeOnDrop;

use super::enrollment::request_certificate;
use super::https::{native_http, require_new_host, save_host};
use super::{
    https::{certificate_blocks_only, connect_https, native_http_on_route, verify_https_endpoint},
    FileHostCredentials, FileHostRegistry, HostCredentialStore, HostEndpoint, HostName,
    HostRegistry, HostSession, NamedHostError, NativeTlsTrust, RegisteredHost, WireGuardRoute,
};
use crate::native::enrollment::EnrollmentInvite;
use crate::native::wireguard::{BindPeerRequest, SandboxWireGuardClient};
use crate::project_deploy::DeploymentFileLocks;
use crate::shared::{limits::SandboxLimits, Secret};

#[derive(Deserialize, Serialize, ZeroizeOnDrop)]
pub(crate) struct WireGuardCredential {
    pub(crate) device_key: [u8; 32],
    pub(crate) mesh_seed: [u8; 32],
    pub(crate) control_key: String,
}

/// Enroll a named host and save its peer, certificate, and private device key.
///
/// # Errors
/// Returns an error for invalid enrollment, failed overlay authentication, or failed storage.
pub async fn enroll_native_wireguard_host<F>(
    ctx: Ctx,
    files: F,
    name: HostName,
    address: String,
    port: u16,
    invitation: &str,
    limits: SandboxLimits,
) -> Result<RegisteredHost, NamedHostError>
where
    F: AsyncVfsFileSystem + DeploymentFileLocks + Clone,
{
    enroll_native_wireguard_device(ctx, files, name, address, port, invitation, limits)
        .await
        .map(|(host, _)| host)
}

pub(crate) async fn enroll_native_wireguard_device<F>(
    ctx: Ctx,
    files: F,
    name: HostName,
    address: String,
    port: u16,
    invitation: &str,
    limits: SandboxLimits,
) -> Result<(RegisteredHost, PeerId), NamedHostError>
where
    F: AsyncVfsFileSystem + DeploymentFileLocks + Clone,
{
    let registry = FileHostRegistry::new(&ctx, files.clone());
    let credentials = FileHostCredentials::new(files, &limits);
    enroll_native_wireguard_device_with_stores(
        ctx,
        &registry,
        &credentials,
        NativeWireGuardEnrollment {
            name,
            address,
            port,
            invitation,
            limits,
        },
    )
    .await
}

/// The target values of one native `WireGuard` enrollment.
pub struct NativeWireGuardEnrollment<'a> {
    /// The host name to enroll.
    pub name: HostName,
    /// The overlay address to bind.
    pub address: String,
    /// The overlay port to bind.
    pub port: u16,
    /// The signed enrollment invitation.
    pub invitation: &'a str,
    /// The limits for the error text and each wait.
    pub limits: SandboxLimits,
}

/// Enroll a named host and save its tunnel data through the supplied stores.
///
/// # Errors
/// Returns an error for invalid enrollment, failed overlay authentication, or failed storage.
// The caller passes each enrollment field. A request struct would change the
// host-client interface for one argument (issue #1971).
#[allow(clippy::too_many_arguments)]
pub async fn enroll_native_wireguard_device_with_stores(
    ctx: Ctx,
    registry: &dyn HostRegistry,
    credentials: &dyn HostCredentialStore,
    enrollment: NativeWireGuardEnrollment<'_>,
) -> Result<(RegisteredHost, PeerId), NamedHostError> {
    let NativeWireGuardEnrollment {
        name,
        address,
        port,
        invitation,
        limits,
    } = enrollment;
    if invitation.len() > limits.max_error_message || address.is_empty() || port == 0 {
        return Err(NamedHostError::InvalidEnrollmentInvitation);
    }
    let invite = EnrollmentInvite::verify(invitation, &ctx)
        .map_err(|_| NamedHostError::InvalidEnrollmentInvitation)?;
    verify_https_endpoint(&invite.endpoint)?;
    require_new_host(registry, &name).await?;
    let (key, certificate) = request_certificate(&ctx, &invite, &name, invitation, &limits).await?;
    let raw_key = ctx
        .require_env()
        .map_err(|_| NamedHostError::ServicesMissing)?
        .entropy()
        .fill_new()
        .map_err(|_| NamedHostError::CredentialFailure)?;
    let device = IdentityKeypair::from_secret_bytes(raw_key);
    let key_pem = key.to_pem();
    let trust = NativeTlsTrust {
        url: invite.endpoint.clone(),
        ca_pem: certificate.ca_cert_pem,
        client_cert_pem: Some(certificate.client_cert_pem),
    };
    let (route, saved) = bind_peer(&ctx, &trust, &device, &key_pem, address, port, &limits).await?;
    let session = connect(
        ctx.clone(),
        route.clone(),
        &trust,
        saved.clone(),
        limits.clone(),
    )
    .await?;
    if session.identity != invite.identity {
        return Err(NamedHostError::HostIdentityChanged { name });
    }
    let host = save_host(
        &ctx,
        registry,
        credentials,
        name,
        HostEndpoint::WireGuardTls { route, trust },
        session,
        &saved,
    )
    .await?;
    Ok((host, PeerId(*device.public().as_bytes())))
}

async fn bind_peer(
    ctx: &Ctx,
    trust: &NativeTlsTrust,
    device: &IdentityKeypair,
    key_pem: &str,
    address: String,
    port: u16,
    limits: &SandboxLimits,
) -> Result<(WireGuardRoute, Secret), NamedHostError> {
    let cert = trust
        .client_cert_pem
        .as_deref()
        .ok_or(NamedHostError::CredentialFailure)?;
    let config = client_config_mutual(&trust.ca_pem, cert, key_pem, ctx)
        .map_err(|_| NamedHostError::CredentialFailure)?;
    let http = native_http(SSLConnector::with_config(config), limits);
    let client = SandboxWireGuardClient::new(
        Arc::new(H1Transport::new(http)),
        &trust.url,
        ClientOptions::new()
            .with_codec("json")
            .with_read_max_bytes(limits.max_message_bytes)
            .with_send_max_bytes(limits.max_message_bytes)
            .with_error_body_max_bytes(limits.max_error_message),
    )
    .map_err(|_| NamedHostError::EnrollmentRejected)?;
    let response = client
        .bind_peer(
            RpcCtx::background().with_deadline(limits.rpc_timeout),
            Request::new(BindPeerRequest {
                public_key: *device.public().as_bytes(),
            }),
        )
        .await
        .map_err(|_| NamedHostError::EnrollmentRejected)?
        .msg;
    if response.control_origin != trust.url {
        return Err(NamedHostError::EnrollmentRejected);
    }
    let route = WireGuardRoute {
        address,
        port,
        peer: response.host_key,
    };
    let credential = WireGuardCredential {
        device_key: device.to_secret_bytes(),
        mesh_seed: response.mesh_seed,
        control_key: key_pem.to_owned(),
    };
    let secret = zeroize::Zeroizing::new(
        serde_json::to_string(&credential).map_err(|_| NamedHostError::CredentialFailure)?,
    );
    Ok((route, Secret::new(secret.as_str())))
}

pub(crate) async fn connect(
    ctx: Ctx,
    route: WireGuardRoute,
    trust: &NativeTlsTrust,
    secret: Secret,
    limits: SandboxLimits,
) -> Result<HostSession, NamedHostError> {
    verify_https_endpoint(&trust.url)?;
    let credential: WireGuardCredential =
        serde_json::from_str(secret.expose()).map_err(|_| NamedHostError::CredentialFailure)?;
    let (tls, token) = control_credential(&ctx, trust, &credential, &limits)?;
    let authority_host = Uri::parse(&trust.url)
        .ok()
        .and_then(|uri| uri.authority)
        .map(|authority| authority.host().to_string())
        .ok_or_else(route_error)?;
    let connector = route_connector(ctx.clone(), route, credential, authority_host).await?;
    let http = native_http_on_route(tls, &limits, Some(connector));
    connect_https(ctx, http, &trust.url, token, limits).await
}

fn control_credential(
    ctx: &Ctx,
    trust: &NativeTlsTrust,
    credential: &WireGuardCredential,
    limits: &SandboxLimits,
) -> Result<(SSLConnector, Option<Secret>), NamedHostError> {
    let valid_pem =
        |pem: &str| pem.len() <= limits.max_error_message && certificate_blocks_only(pem);
    if !valid_pem(&trust.ca_pem) {
        return Err(NamedHostError::CredentialFailure);
    }
    if let Some(certificate) = &trust.client_cert_pem {
        if !valid_pem(certificate) {
            return Err(NamedHostError::CredentialFailure);
        }
        let config = client_config_mutual(&trust.ca_pem, certificate, &credential.control_key, ctx)
            .map_err(|_| NamedHostError::CredentialFailure)?;
        return Ok((SSLConnector::with_config(config), None));
    }
    let token = &credential.control_key;
    if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_graphic()) {
        return Err(NamedHostError::CredentialFailure);
    }
    let tls = SSLConnector::from_ca_pem(trust.ca_pem.as_bytes())
        .map_err(|_| NamedHostError::CredentialFailure)?;
    Ok((tls, Some(Secret::new(token))))
}

async fn route_connector(
    ctx: Ctx,
    route: WireGuardRoute,
    credential: WireGuardCredential,
    authority_host: String,
) -> Result<Arc<dyn Connector>, NamedHostError> {
    let (reply, ready) = oneshot::channel();
    run_background_job(move || {
        let _ = reply.send(open_route(ctx, &route, &credential, authority_host));
    })
    .map_err(|_| route_error())?;
    ready.await.map_err(|_| route_error())?
}

fn open_route(
    ctx: Ctx,
    route: &WireGuardRoute,
    credential: &WireGuardCredential,
    authority_host: String,
) -> Result<Arc<dyn Connector>, NamedHostError> {
    let addresses = (route.address.as_str(), route.port)
        .to_socket_addrs()
        .map_err(|_| route_error())?;
    let endpoints: Vec<_> = addresses.filter(SocketAddr::is_ipv4).collect();
    if endpoints.is_empty() {
        return Err(route_error());
    }
    let seed =
        WgSeed::from_bytes(&credential.mesh_seed).map_err(|_| NamedHostError::CredentialFailure)?;
    let network = seed.derive_network_id();
    let mut config = WgConfig::seed(seed, network);
    config.node.udp_listen = SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0));
    let id = PeerId(route.peer);
    let peer = derive_tunnel_ip(&id);
    let identity = IdentityKeypair::from_secret_bytes(credential.device_key);
    let record = PeerRecord::new(id, peer, endpoints, Capabilities::default());
    let handle = WgNode::from_config(config, ctx)
        .resume(&identity, vec![record])
        .map_err(|_| route_error())?;
    Ok(Arc::new(RoutedConnector {
        connector: OverlayConnector::new(Arc::new(handle)),
        peer,
        authority_host,
    }))
}

fn route_error() -> NamedHostError {
    NamedHostError::TransportFailure {
        reason: "the enrolled WireGuard route is unavailable".to_string(),
    }
}

struct RoutedConnector {
    connector: OverlayConnector,
    peer: IpAddr,
    authority_host: String,
}

impl Connector for RoutedConnector {
    fn connect(
        &self,
        host: &str,
        port: u16,
        timeout: Option<Duration>,
    ) -> std::io::Result<Connection> {
        if !host.eq_ignore_ascii_case(&self.authority_host) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "the WireGuard route is restricted to the enrolled HTTPS authority",
            ));
        }
        self.connector
            .connect(&self.peer.to_string(), port, timeout)
    }
}
