//! Enroll a client with a signed invitation, then connect with its certificate.

use std::sync::Arc;

use foundation_auth::{
    fingerprint::public_fingerprint,
    mtls::{client_config_mutual, client_config_pinned},
    pki::{CaKey, KeyAlgorithm},
};
use foundation_connectrpc::{ClientOptions, H1Transport, Request, RpcCtx};
use foundation_context::{env::EntropySourceExt as _, Ctx};
use foundation_nativeapis::shared::vfs::AsyncVfsFileSystem;
use foundation_netio::netcap::ssl::SSLConnector;

use super::{
    https::{
        certificate_blocks_only, connect_https, native_http, require_new_host, save_host,
        verify_https_endpoint,
    },
    FileHostCredentials, FileHostRegistry, HostCredentialStore, HostEndpoint, HostName,
    HostRegistry, HostSession, NamedHostError, RegisteredHost,
};
use crate::native::enrollment::{EnrollRequest, EnrollmentInvite, SandboxEnrollmentClient};
use crate::project_deploy::DeploymentFileLocks;
use crate::shared::{limits::SandboxLimits, Secret};

/// Enroll a client and save a named host for later mutual TLS connections.
///
/// The invitation supplies the endpoint, server certificate pin, and expected host identity.
/// The client's private key stays on this device.
///
/// # Errors
/// Returns an error when invitation verification, enrollment, or local storage fails.
pub async fn enroll_native_https_host<F>(
    ctx: Ctx,
    files: F,
    name: HostName,
    invitation: &str,
    limits: SandboxLimits,
) -> Result<RegisteredHost, NamedHostError>
where
    F: AsyncVfsFileSystem + DeploymentFileLocks + Clone,
{
    enroll_with_files(ctx, std::future::ready(Ok(files)), name, invitation, limits).await
}

pub(crate) async fn enroll_with_files<F>(
    ctx: Ctx,
    files: impl std::future::Future<Output = Result<F, NamedHostError>>,
    name: HostName,
    invitation: &str,
    limits: SandboxLimits,
) -> Result<RegisteredHost, NamedHostError>
where
    F: AsyncVfsFileSystem + DeploymentFileLocks + Clone,
{
    // WHY: Invalid input must not create the host registry directory.
    // WHAT: verify the invitation before the files future opens that directory.
    let invite = verify_invitation(&ctx, invitation, &limits)?;
    let files = files.await?;
    let registry = FileHostRegistry::new(&ctx, files.clone());
    let credentials = FileHostCredentials::new(files, &limits);
    enroll_verified(
        ctx,
        &registry,
        &credentials,
        name,
        invitation,
        limits,
        invite,
    )
    .await
}

/// Verify the invitation length, signature, trust and endpoint.
fn verify_invitation(
    ctx: &Ctx,
    invitation: &str,
    limits: &SandboxLimits,
) -> Result<EnrollmentInvite, NamedHostError> {
    if invitation.len() > limits.max_error_message {
        return Err(NamedHostError::InvalidEnrollmentInvitation);
    }
    let invite = EnrollmentInvite::verify(invitation, ctx)
        .map_err(|_| NamedHostError::InvalidEnrollmentInvitation)?;
    verify_https_endpoint(&invite.endpoint)?;
    Ok(invite)
}

/// Enroll a client with a signed invitation through the supplied stores.
///
/// The invitation supplies the endpoint, server certificate pin, and expected host identity.
/// The client's private key stays on this device.
///
/// # Errors
/// Returns an error when invitation verification, enrollment, or local storage fails.
pub async fn enroll_with_stores(
    ctx: Ctx,
    registry: &dyn HostRegistry,
    credentials: &dyn HostCredentialStore,
    name: HostName,
    invitation: &str,
    limits: SandboxLimits,
) -> Result<RegisteredHost, NamedHostError> {
    let invite = verify_invitation(&ctx, invitation, &limits)?;
    enroll_verified(ctx, registry, credentials, name, invitation, limits, invite).await
}

/// Enroll with an invitation that the caller already verified.
async fn enroll_verified(
    ctx: Ctx,
    registry: &dyn HostRegistry,
    credentials: &dyn HostCredentialStore,
    name: HostName,
    invitation: &str,
    limits: SandboxLimits,
    invite: EnrollmentInvite,
) -> Result<RegisteredHost, NamedHostError> {
    require_new_host(registry, &name).await?;

    let (key, response) = request_certificate(&ctx, &invite, &name, invitation, &limits).await?;
    let key_pem = key.to_pem();
    let session = connect_native_mtls_host(
        ctx.clone(),
        &invite.endpoint,
        &response.ca_cert_pem,
        &response.client_cert_pem,
        &key_pem,
        limits.clone(),
    )
    .await?;
    if session.identity != invite.identity {
        return Err(NamedHostError::HostIdentityChanged { name });
    }
    save_host(
        &ctx,
        registry,
        credentials,
        name,
        HostEndpoint::HttpsMtls {
            url: invite.endpoint,
            ca_pem: response.ca_cert_pem,
            client_cert_pem: response.client_cert_pem,
        },
        session,
        &Secret::new(key_pem.as_str()),
    )
    .await
}

pub(super) async fn request_certificate(
    ctx: &Ctx,
    invite: &EnrollmentInvite,
    name: &HostName,
    invitation: &str,
    limits: &SandboxLimits,
) -> Result<(CaKey, crate::native::enrollment::EnrollResponse), NamedHostError> {
    let client_name = name.to_string();
    let key = CaKey::generate(KeyAlgorithm::Ed25519, ctx)
        .map_err(|_| NamedHostError::CredentialFailure)?;
    let csr_pem = key
        .csr_pem(&client_name)
        .map_err(|_| NamedHostError::CredentialFailure)?;
    let nonce: [u8; 32] = ctx
        .env()
        .ok_or(NamedHostError::ServicesMissing)?
        .entropy()
        .fill_new()
        .map_err(|_| NamedHostError::CredentialFailure)?;
    let fingerprint = public_fingerprint(csr_pem.as_bytes());
    let pinned = client_config_pinned(&invite.tls_fingerprint_sha256, ctx)
        .map_err(|_| NamedHostError::CredentialFailure)?;
    let http = native_http(SSLConnector::with_config(pinned), limits);
    let client = SandboxEnrollmentClient::new(
        Arc::new(H1Transport::new(http)),
        &invite.endpoint,
        ClientOptions::new()
            .with_codec("json")
            .with_read_max_bytes(limits.max_message_bytes)
            .with_send_max_bytes(limits.max_message_bytes)
            .with_error_body_max_bytes(limits.max_error_message),
    )
    .map_err(|_| NamedHostError::EnrollmentRejected)?;
    let response = client
        .enroll(
            RpcCtx::background().with_deadline(limits.rpc_timeout),
            Request::new(EnrollRequest {
                token: invitation.to_string(),
                client_name,
                csr_pem,
                nonce: nonce.to_vec(),
            }),
        )
        .await
        .map_err(|_| NamedHostError::EnrollmentRejected)?
        .msg;
    let verified = invite
        .secret
        .verifying_key()
        .verify_enroll_proof(
            &invite.secret.id(),
            &nonce,
            &fingerprint,
            &response.client_id,
            &response.server_proof,
        )
        .map_err(|_| NamedHostError::EnrollmentRejected)?;
    if !verified {
        return Err(NamedHostError::EnrollmentRejected);
    }

    Ok((key, response))
}

/// Open an authenticated session with enrolled certificate material.
///
/// # Errors
/// Returns an error when certificate validation or the host probe fails.
pub async fn connect_native_mtls_host(
    ctx: Ctx,
    endpoint: &str,
    ca_pem: &str,
    client_cert_pem: &str,
    private_key_pem: &str,
    limits: SandboxLimits,
) -> Result<HostSession, NamedHostError> {
    if [ca_pem, client_cert_pem]
        .iter()
        .any(|pem| pem.len() > limits.max_error_message || !certificate_blocks_only(pem))
    {
        return Err(NamedHostError::CredentialFailure);
    }
    let config = client_config_mutual(ca_pem, client_cert_pem, private_key_pem, &ctx)
        .map_err(|_| NamedHostError::CredentialFailure)?;
    let connector = SSLConnector::with_config(config);
    connect_https(ctx, native_http(connector, &limits), endpoint, None, limits).await
}
