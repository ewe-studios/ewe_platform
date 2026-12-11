//! Open a saved native host connection through its authorized tunnel peer.

use std::net::{IpAddr, Ipv4Addr, SocketAddr, ToSocketAddrs as _};
use std::sync::Arc;
use std::time::Duration;

use foundation_auth::mtls::client_config_mutual;
use foundation_context::Ctx;
use foundation_core::url::Uri;
use foundation_core::valtron::run_background_job;
use foundation_netio::native::connection::{Connection, Connector};
use foundation_netio::netcap::ssl::SSLConnector;
use foundation_wireguard::native::{
    node::derive_tunnel_ip, overlay_connector::OverlayConnector, WgConfig, WgNode,
};
use foundation_wireguard::{Capabilities, IdentityKeypair, PeerId, PeerRecord, WgSeed};
use futures::channel::oneshot;
use serde::{Deserialize, Serialize};
use zeroize::ZeroizeOnDrop;

use super::{
    https::{certificate_blocks_only, connect_https, native_http_on_route, verify_https_endpoint},
    HostSession, NamedHostError, NativeTlsTrust, WireGuardRoute,
};
use crate::shared::{limits::SandboxLimits, Secret};

#[derive(Deserialize, Serialize, ZeroizeOnDrop)]
pub(crate) struct WireGuardCredential {
    pub(crate) device_key: [u8; 32],
    pub(crate) mesh_seed: [u8; 32],
    pub(crate) control_key: String,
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
        let _ = reply.send(open_route(ctx, route, &credential, authority_host));
    })
    .map_err(|_| route_error())?;
    ready.await.map_err(|_| route_error())?
}

fn open_route(
    ctx: Ctx,
    route: WireGuardRoute,
    credential: &WireGuardCredential,
    authority_host: String,
) -> Result<Arc<dyn Connector>, NamedHostError> {
    let addresses = (route.address.as_str(), route.port)
        .to_socket_addrs()
        .map_err(|_| route_error())?;
    let endpoints: Vec<_> = addresses.filter(|address| address.is_ipv4()).collect();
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
