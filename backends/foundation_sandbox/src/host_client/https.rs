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
use foundation_netio::{
    native::connection::Connector, netcap::ssl::SSLConnector, HttpClientBuilder,
};

#[cfg(feature = "native-lan")]
use super::{
    FileHostCredentials, FileHostRegistry, HostCredentialStore, HostEndpoint, HostName,
    HostRegistration, HostRegistry, RegisteredHost,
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
    let value = token.expose();
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_graphic()) {
        return Err(NamedHostError::CredentialFailure);
    }
    connect_https(ctx, http, endpoint, Some(token), limits).await
}

pub(super) async fn connect_https(
    ctx: Ctx,
    http: DynNetClient,
    endpoint: &str,
    token: Option<Secret>,
    limits: SandboxLimits,
) -> Result<HostSession, NamedHostError> {
    verify_https_endpoint(endpoint)?;
    let client =
        SandboxRpcClient::with_authority(ctx, Arc::new(H1Transport::new(http)), limits, endpoint);
    let client = match token {
        Some(token) => client.with_token(token),
        None => client,
    };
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

pub(crate) fn verify_https_endpoint(endpoint: &str) -> Result<(), NamedHostError> {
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
    Ok(())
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
    connect_https_host(
        ctx,
        native_http(connector, &limits),
        endpoint,
        token,
        limits,
    )
    .await
}

#[cfg(feature = "native-lan")]
pub(super) fn native_http(connector: SSLConnector, limits: &SandboxLimits) -> DynNetClient {
    native_http_on_route(connector, limits, None)
}

#[cfg(feature = "native-lan")]
pub(super) fn native_http_on_route(
    tls: SSLConnector,
    limits: &SandboxLimits,
    route: Option<Arc<dyn Connector>>,
) -> DynNetClient {
    let reply_timeout = limits
        .rpc_timeout
        .max(limits.create_idle_timeout)
        .max(limits.upload_idle_timeout);
    let builder = HttpClientBuilder::new()
        .with_tls_connector(tls)
        .expect_continue(false)
        .max_redirects(0)
        .read_timeout(
            limits
                .rpc_timeout
                .max(limits.create_silence_timeout)
                .max(limits.create_idle_timeout),
        )
        .ttfb_timeout(reply_timeout);
    match route {
        Some(route) => builder.with_connector(route).build(),
        None => builder.build(),
    }
}

#[cfg(feature = "native-lan")]
pub(super) fn certificate_blocks_only(pem: &str) -> bool {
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
    let registry = FileHostRegistry::new(&ctx, files.clone());
    let credentials = FileHostCredentials::new(files, &limits);
    register_native_https_host_with_stores(&ctx, &registry, &credentials, request, limits).await
}

/// Authenticate a native host and save it through the supplied stores.
///
/// # Errors
/// Returns an error for invalid trust, authentication failure, or a storage conflict.
#[cfg(feature = "native-lan")]
pub async fn register_native_https_host_with_stores(
    ctx: &Ctx,
    registry: &dyn HostRegistry,
    credentials: &dyn HostCredentialStore,
    request: NativeHttpsRegistration,
    limits: SandboxLimits,
) -> Result<RegisteredHost, NamedHostError> {
    let NativeHttpsRegistration {
        name,
        endpoint,
        ca_pem,
        token,
    } = request;
    require_new_host(registry, &name).await?;
    let session = connect_native_https_host(
        ctx.clone(),
        &endpoint,
        &ca_pem,
        token.clone(),
        limits.clone(),
    )
    .await?;
    save_host(
        ctx,
        registry,
        credentials,
        name,
        HostEndpoint::Https {
            url: endpoint,
            ca_pem,
        },
        session,
        &token,
    )
    .await
}

/// Authenticate a Cloudflare control plane with its bearer token and save it.
///
/// This is the default registration path. It makes no Cloudflare Access
/// request. The `--with-cf-access` path uses the managed Access sign-in.
///
/// # Errors
/// Returns an error for an invalid endpoint, authentication failure, or a storage conflict.
///
/// The operator CLI role reads this function. A standalone `native-lan`
/// library build compiles no role, so it does not compile the function.
#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
pub async fn register_cloudflare_token_host<F>(
    ctx: Ctx,
    files: F,
    name: HostName,
    endpoint: String,
    token: Secret,
    expected_host: Option<&crate::shared::personal_host::PersonalHostKey>,
    limits: SandboxLimits,
) -> Result<RegisteredHost, NamedHostError>
where
    F: AsyncVfsFileSystem + DeploymentFileLocks + Clone,
{
    let registry = FileHostRegistry::new(&ctx, files.clone());
    let credentials = FileHostCredentials::new(files, &limits);
    let http = HttpClientBuilder::new()
        .expect_continue(false)
        .default_header("User-Agent", super::CLOUDFLARE_USER_AGENT)
        .max_redirects(0)
        .read_timeout(limits.rpc_timeout)
        .build();
    let session = connect_https_host(ctx.clone(), http, &endpoint, token.clone(), limits.clone())
        .await
        .map_err(|error| cloudflare_registration_error(&name, expected_host, error))?;
    let host = session
        .probe
        .personal_host
        .clone()
        .ok_or(NamedHostError::HostIdentityMissing)?;
    if name.is_local() || expected_host.is_some_and(|expected| expected != &host) {
        return Err(NamedHostError::HostIdentityChanged { name });
    }
    let scoped = serde_json::to_string(&super::operations::BoundPersonalToken {
        host: host.clone(),
        url: endpoint.clone(),
        token,
    })
    .map(Secret::new)
    .map_err(|_| NamedHostError::CredentialFailure)?;
    save_host(
        &ctx,
        &registry,
        &credentials,
        name,
        HostEndpoint::CloudflareToken {
            url: endpoint,
            host,
        },
        session,
        &scoped,
    )
    .await
}

#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
pub(crate) fn cloudflare_registration_error(
    name: &HostName,
    expected_host: Option<&crate::shared::personal_host::PersonalHostKey>,
    error: NamedHostError,
) -> NamedHostError {
    use crate::shared::error::SandboxError;

    let reason = match &error {
        NamedHostError::Sandbox(SandboxError::Unauthorized) => {
            "the credential was rejected; supply the current credential for this control plane"
        }
        NamedHostError::Sandbox(SandboxError::Rpc { code, .. }) if code == "unauthenticated" => {
            "the credential was rejected; supply the current credential for this control plane"
        }
        NamedHostError::Sandbox(SandboxError::Rpc { code, .. }) if code == "permission_denied" => {
            "the probe was denied; verify this credential has access to the control plane and retry"
        }
        NamedHostError::Sandbox(_) => {
            "the control-plane probe failed; verify the endpoint and retry"
        }
        _ => return error,
    };
    NamedHostError::CloudflareRegistrationRejected {
        name: name.clone(),
        scope: expected_host
            .map(|host| format!(" in account {}, plane {}", host.account(), host.name())),
        reason,
    }
}

#[cfg(feature = "native-lan")]
pub(super) async fn require_new_host(
    registry: &dyn HostRegistry,
    name: &HostName,
) -> Result<(), NamedHostError> {
    if name.is_local() {
        return Err(NamedHostError::ReservedName);
    }
    match registry.host(name).await {
        Ok(_) => Err(NamedHostError::HostConflict { name: name.clone() }),
        Err(NamedHostError::UnknownHost { .. }) => Ok(()),
        Err(error) => Err(error),
    }
}

#[cfg(feature = "native-lan")]
pub(super) async fn save_host(
    ctx: &Ctx,
    registry: &dyn HostRegistry,
    credentials: &dyn HostCredentialStore,
    name: HostName,
    endpoint: HostEndpoint,
    session: HostSession,
    secret: &Secret,
) -> Result<RegisteredHost, NamedHostError> {
    let credential = credentials.insert(ctx, secret).await?;
    let record = RegisteredHost {
        registration: HostRegistration {
            name,
            endpoint,
            credential,
        },
        identity: session.identity,
    };
    if let Err(error) = registry.insert_host(record.clone()).await {
        credentials
            .remove_if_current(ctx, &record.registration.credential, secret)
            .await?;
        return Err(error);
    }
    Ok(record)
}
