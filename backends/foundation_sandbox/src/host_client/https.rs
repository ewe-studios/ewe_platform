//! Authenticate an HTTPS control plane and store its verified identity.

use std::sync::Arc;

use foundation_connectrpc::H1Transport;
use foundation_context::Ctx;
use foundation_core::url::Uri;
use foundation_netio::DynNetClient;

use super::{HostSession, NamedHostError};
use crate::shared::{control::SandboxRpcClient, limits::SandboxLimits, Secret};

#[cfg(feature = "native-lan")]
use foundation_nativeapis::shared::vfs::AsyncVfsFileSystem;
#[cfg(feature = "native-lan")]
use foundation_netio::{netcap::ssl::SSLConnector, HttpClientBuilder};

#[cfg(feature = "native-lan")]
use super::{
    FileHostCredentials, FileHostRegistry, HostEndpoint, HostName, HostRegistration, HostRegistry,
    RegisteredHost,
};
#[cfg(feature = "native-lan")]
use crate::project_deploy::DeploymentFileLocks;

pub(crate) async fn connect_https_host(
    ctx: Ctx,
    http: DynNetClient,
    endpoint: &str,
    token: Secret,
    limits: SandboxLimits,
) -> Result<HostSession, NamedHostError> {
    let invalid_endpoint = || NamedHostError::TransportFailure {
        reason: "the control plane needs an HTTPS address without embedded credentials".to_string(),
    };
    let uri = Uri::parse(endpoint).map_err(|_| invalid_endpoint())?;
    if uri.scheme().as_str() != "https"
        || uri
            .authority
            .as_ref()
            .is_none_or(|authority| authority.userinfo().is_some())
        || uri.query().is_some()
        || uri.fragment.is_some()
    {
        return Err(invalid_endpoint());
    }
    let value = token.expose();
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_graphic()) {
        return Err(NamedHostError::CredentialFailure);
    }
    let client =
        SandboxRpcClient::with_authority(ctx, Arc::new(H1Transport::new(http)), limits, endpoint)
            .with_token(token);
    let probe = client.probe_info().await?;
    let identity = probe
        .host_identity
        .clone()
        .ok_or(NamedHostError::HostIdentityMissing)?;
    Ok(HostSession {
        identity,
        probe,
        provider: Arc::new(client),
    })
}

/// Input for a native control-plane registration.
#[cfg(feature = "native-lan")]
pub struct NativeHttpsRegistration {
    /// The local name for the verified host.
    pub name: HostName,
    /// The HTTPS address of the host.
    pub endpoint: String,
    /// The trusted certificate authority in PEM format.
    pub ca_pem: String,
    /// The control plane credential.
    pub token: Secret,
}

/// Connect with the stored authority and check the control plane identity.
///
/// # Errors
/// Returns an error for invalid trust, authentication failure, or a missing identity.
#[cfg(feature = "native-lan")]
pub async fn connect_native_https_host(
    ctx: Ctx,
    endpoint: &str,
    ca_pem: &str,
    token: Secret,
    limits: SandboxLimits,
) -> Result<HostSession, NamedHostError> {
    let invalid_ca = || NamedHostError::TransportFailure {
        reason: "the host certificate authority is invalid".to_string(),
    };
    if ca_pem.len() > limits.max_error_message || !certificate_blocks_only(ca_pem) {
        return Err(invalid_ca());
    }
    let connector = SSLConnector::from_ca_pem(ca_pem.as_bytes()).map_err(|_| invalid_ca())?;
    let http = HttpClientBuilder::new()
        .with_tls_connector(connector)
        .expect_continue(false)
        .max_redirects(0)
        .read_timeout(limits.rpc_timeout)
        .build();
    connect_https_host(ctx, http, endpoint, token, limits).await
}

#[cfg(feature = "native-lan")]
fn certificate_blocks_only(pem: &str) -> bool {
    const BEGIN: &str = "-----BEGIN CERTIFICATE-----";
    const END: &str = "-----END CERTIFICATE-----";
    let pem = pem.trim();
    !pem.is_empty()
        && pem.split_inclusive(END).all(|block| {
            block
                .trim_start()
                .strip_prefix(BEGIN)
                .and_then(|block| block.strip_suffix(END))
                .is_some_and(|data| {
                    !data.trim().is_empty()
                        && data.bytes().all(|byte| {
                            byte.is_ascii_alphanumeric()
                                || byte.is_ascii_whitespace()
                                || matches!(byte, b'+' | b'/' | b'=')
                        })
                })
        })
}

/// Authenticate a native host before committing its settings to the local registry.
///
/// # Errors
/// Returns an error for invalid trust, authentication failure, or a storage conflict.
#[cfg(feature = "native-lan")]
pub async fn register_native_https_host<F>(
    ctx: Ctx,
    files: F,
    request: NativeHttpsRegistration,
    limits: SandboxLimits,
) -> Result<RegisteredHost, NamedHostError>
where
    F: AsyncVfsFileSystem + DeploymentFileLocks + Clone,
{
    let NativeHttpsRegistration {
        name,
        endpoint,
        ca_pem,
        token,
    } = request;
    if name.is_local() {
        return Err(NamedHostError::ReservedName);
    }
    let registry = FileHostRegistry::new(&ctx, files.clone());
    match registry.host(&name).await {
        Ok(_) => return Err(NamedHostError::HostConflict { name }),
        Err(NamedHostError::UnknownHost { .. }) => {}
        Err(error) => return Err(error),
    }
    let session = connect_native_https_host(
        ctx.clone(),
        &endpoint,
        &ca_pem,
        token.clone(),
        limits.clone(),
    )
    .await?;
    let credentials = FileHostCredentials::new(files, &limits);
    let credential = credentials.store(&ctx, &token).await?;
    let record = RegisteredHost {
        registration: HostRegistration {
            name,
            endpoint: HostEndpoint::Https {
                url: endpoint,
                ca_pem,
            },
            credential,
        },
        identity: session.identity,
    };
    if let Err(error) = registry.insert_host(record.clone()).await {
        credentials.remove(&record.registration.credential).await?;
        return Err(error);
    }
    Ok(record)
}
