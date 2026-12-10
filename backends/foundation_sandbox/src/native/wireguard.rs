//! Manage the permanent peer keys for a native control plane.

#![allow(
    unused_variables,
    reason = "generated default RPC handlers ignore arguments"
)]

use std::net::SocketAddr;
use std::sync::Arc;

use foundation_auth::client_auth::MtlsAuth;
use foundation_auth::server_credential::{
    AuthError, AuthFuture, AuthInfo, AuthMethod, CallCredentials, ClientAuth, Principal,
};
use foundation_connectrpc::{
    service, Code, ConnectError, ConnectResult, Request, Response, RpcCtx,
};
use foundation_context::{env::EntropySourceExt as _, Ctx};
use foundation_core::valtron::run_background_job;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_wireguard::native::{node::derive_tunnel_ip, WgConfig, WgHandle, WgNode};
use foundation_wireguard::{Capabilities, IdentityKeypair, PeerId, PeerRecord, WgSeed};
use futures::channel::oneshot;
use serde::{Deserialize, Serialize};
use zeroize::ZeroizeOnDrop;

use crate::project_deploy::RegistryFiles;

const DIRECTORY: &str = "wireguard";
const RECORD: &str = "host.toml";

#[derive(Deserialize, Serialize, ZeroizeOnDrop)]
struct HostKeys {
    identity: [u8; 32],
    mesh_seed: [u8; 32],
}

#[derive(Deserialize, Serialize)]
struct Binding {
    fingerprint: String,
    client_name: String,
    revoked: bool,
    peer: PeerRecord,
}

#[derive(Deserialize, Serialize)]
struct HostRecord {
    keys: HostKeys,
    bindings: Vec<Binding>,
    endpoint: String,
}

/// The peer key and UDP port of a device requesting enrollment.
#[derive(Deserialize, Serialize)]
pub struct BindPeerRequest {
    /// A public key owned by the device.
    pub public_key: [u8; 32],
}

/// The retained host key and the origin of its private control listener.
#[derive(Deserialize, Serialize, ZeroizeOnDrop)]
pub struct BindPeerResponse {
    /// The public key of the host peer.
    pub host_key: [u8; 32],
    /// The secret that derives the permanent tunnel key.
    pub mesh_seed: [u8; 32],
    /// The HTTPS origin that is only served through the overlay.
    pub control_origin: String,
}

/// The device binding operation on the enrollment-only service.
#[service(package = "ewe.sandbox.wireguard.v1", codecs(json))]
pub trait SandboxWireGuard {
    /// Bind one peer to the authenticated device certificate.
    async fn bind_peer(
        &self,
        ctx: RpcCtx,
        req: Request<BindPeerRequest>,
    ) -> ConnectResult<Response<BindPeerResponse>>;
}

/// The active authorized peer set and its private persistent storage.
pub struct WireGuardHost {
    files: RegistryFiles<NativeFs>,
    peer: Arc<WgHandle>,
    control_origin: String,
}

impl WireGuardHost {
    /// Load saved peers and start the private overlay host.
    ///
    /// # Errors
    /// Returns an error when private storage, identity generation or the transport fails.
    pub async fn open(
        ctx: Ctx,
        files: NativeFs,
        listen: SocketAddr,
        control_origin: String,
    ) -> ConnectResult<Self> {
        let files = RegistryFiles::new(&ctx, files);
        let guard = files.lock(DIRECTORY, "host.lock").await.map_err(internal)?;
        let record = open_record(&ctx, &files, &control_origin).await?;
        if record.endpoint != control_origin {
            return Err(ConnectError::new(
                Code::FailedPrecondition,
                "the saved WireGuard origin differs",
            )
            .into());
        }
        drop(guard);
        let (reply, ready) = oneshot::channel();
        run_background_job(move || {
            let _ = reply.send(start_peer(ctx, listen, &record));
        })
        .map_err(internal)?;
        let peer = Arc::new(ready.await.map_err(internal)??);
        Ok(Self {
            files,
            peer,
            control_origin,
        })
    }

    /// Read the saved scheme and authority for a signed invitation.
    ///
    /// # Errors
    /// Returns a storage error when the `WireGuard` listener is not configured.
    pub async fn invitation_endpoint(ctx: &Ctx, files: NativeFs) -> ConnectResult<String> {
        let record: HostRecord = RegistryFiles::new(ctx, files)
            .read_private_file(record_path())
            .await
            .map_err(internal)?
            .ok_or_else(|| internal("missing WireGuard host record"))?;
        Ok(record.endpoint)
    }

    /// Revoke one active peer registered under a device name.
    ///
    /// # Errors
    /// Returns an error for an unknown or ambiguous name, or a storage failure.
    pub async fn revoke_device(ctx: &Ctx, fs: NativeFs, name: &str) -> ConnectResult<()> {
        Self::revoke_matching(ctx, fs, |binding| binding.client_name == name).await
    }

    /// Revoke one active device identified by its base64 public key.
    ///
    /// # Errors
    /// Returns an error when no active device has this key or private storage fails.
    pub async fn revoke_peer(ctx: &Ctx, fs: NativeFs, public_key: &str) -> ConnectResult<()> {
        Self::revoke_matching(ctx, fs, |binding| binding.peer.id.to_base64() == public_key).await
    }

    async fn revoke_matching(
        ctx: &Ctx,
        fs: NativeFs,
        matches: impl Fn(&Binding) -> bool + Send,
    ) -> ConnectResult<()> {
        let files = RegistryFiles::new(ctx, fs);
        let _guard = files.lock(DIRECTORY, "host.lock").await.map_err(internal)?;
        let mut record = load_record(&files).await?;
        let mut matching = record
            .bindings
            .iter_mut()
            .filter(|binding| !binding.revoked && matches(binding));
        let Some(binding) = matching.next() else {
            return Err(
                ConnectError::new(Code::NotFound, "no active enrolled device matches").into(),
            );
        };
        let mut choices = matching.map(|entry| entry.peer.id).collect::<Vec<_>>();
        if !choices.is_empty() {
            choices.push(binding.peer.id);
            choices.sort();
            let choices = choices.iter().map(PeerId::to_base64).collect::<Vec<_>>();
            return Err(ConnectError::new(
                Code::FailedPrecondition,
                format!(
                    "more than one active device has this name. Use --peer-key with one of: {}",
                    choices.join(", ")
                ),
            )
            .into());
        }
        binding.revoked = true;
        files
            .write_private_file(DIRECTORY, RECORD, &record)
            .await
            .map_err(internal)?;
        Ok(())
    }

    /// Get the running overlay peer.
    #[must_use]
    pub fn peer(&self) -> &Arc<WgHandle> {
        &self.peer
    }

    async fn bind(
        &self,
        principal: &Principal,
        address: SocketAddr,
        request: &BindPeerRequest,
    ) -> ConnectResult<BindPeerResponse> {
        if request.public_key.iter().all(|byte| *byte == 0) {
            return Err(ConnectError::new(Code::InvalidArgument, "invalid peer locator").into());
        }
        let _guard = self
            .files
            .lock(DIRECTORY, "host.lock")
            .await
            .map_err(internal)?;
        let mut record = load_record(&self.files).await?;
        let fingerprint = certificate(principal).ok_or_else(|| {
            ConnectError::new(Code::Unauthenticated, "client certificate required")
        })?;
        if record
            .bindings
            .iter()
            .any(|binding| binding.fingerprint == fingerprint && binding.revoked)
        {
            return Err(ConnectError::new(Code::PermissionDenied, "device revoked").into());
        }
        let id = PeerId(request.public_key);
        let overlay = derive_tunnel_ip(&id);
        if record.bindings.iter().any(|binding| {
            binding.fingerprint != fingerprint && binding.peer.tunnel_ip == overlay
                || binding.fingerprint == fingerprint && binding.peer.id != id
        }) || self.peer.overlay_ip() == overlay
        {
            return Err(
                ConnectError::new(Code::AlreadyExists, "the peer key is already bound").into(),
            );
        }
        let peer = PeerRecord::new(id, overlay, vec![address], Capabilities::default());
        record
            .bindings
            .retain(|binding| binding.fingerprint != fingerprint);
        record.bindings.push(Binding {
            fingerprint: fingerprint.to_owned(),
            client_name: principal.subject.clone(),
            revoked: false,
            peer,
        });
        self.files
            .write_private_file(DIRECTORY, RECORD, &record)
            .await
            .map_err(internal)?;
        self.peer
            .replace_authorized_peers(active_peers(&record))
            .map_err(internal)?;
        Ok(BindPeerResponse {
            host_key: self.peer.identity().0,
            mesh_seed: record.keys.mesh_seed,
            control_origin: self.control_origin.clone(),
        })
    }
}

impl SandboxWireGuard for WireGuardHost {
    async fn bind_peer(
        &self,
        ctx: RpcCtx,
        req: Request<BindPeerRequest>,
    ) -> ConnectResult<Response<BindPeerResponse>> {
        let principal = ctx
            .request
            .extensions
            .get::<AuthInfo>()
            .and_then(|auth| auth.artifacts.get::<Principal>())
            .ok_or_else(|| {
                ConnectError::new(Code::Unauthenticated, "client certificate required")
            })?;
        let address = ctx
            .request
            .connection
            .peer_addr
            .ok_or_else(|| ConnectError::new(Code::InvalidArgument, "missing peer address"))?;
        let result = self.bind(principal, address, &req.msg).await?;
        Ok(Response::new(result))
    }
}

pub(crate) struct RoutedClientAuth {
    pub(crate) control: Arc<MtlsAuth>,
    pub(crate) host: Arc<WireGuardHost>,
}

impl ClientAuth for RoutedClientAuth {
    fn mode(&self) -> &'static str {
        "wireguard-mtls"
    }

    fn authenticate<'a>(&'a self, call: CallCredentials<'a>) -> AuthFuture<'a> {
        Box::pin(async move {
            let auth = self.control.authenticate(call).await?;
            let principal = auth
                .as_ref()
                .and_then(|info| info.artifacts.get::<Principal>());
            let Some(fingerprint) = principal.and_then(certificate) else {
                return Ok(None);
            };
            let record = load_record(&self.host.files)
                .await
                .map_err(|_| AuthError::Unavailable("cannot read WireGuard peer state".into()))?;
            let overlay = call.connection.peer_addr.map(|address| address.ip());
            let binding = record
                .bindings
                .iter()
                .find(|entry| entry.fingerprint == fingerprint);
            match binding {
                Some(entry) if entry.revoked => {
                    self.host
                        .peer
                        .replace_authorized_peers(active_peers(&record))
                        .map_err(|_| {
                            AuthError::Unavailable("cannot refresh WireGuard peers".into())
                        })?;
                    Err(AuthError::Revoked)
                }
                Some(entry) if overlay == Some(entry.peer.tunnel_ip) => Ok(auth),
                _ => Err(AuthError::Forbidden(
                    "certificate is not bound to this device".into(),
                )),
            }
        })
    }
}

fn certificate(principal: &Principal) -> Option<&str> {
    match &principal.method {
        AuthMethod::ClientCertificate { fingerprint_sha256 } => Some(fingerprint_sha256),
        _ => None,
    }
}

fn active_peers(record: &HostRecord) -> Vec<PeerRecord> {
    record
        .bindings
        .iter()
        .filter(|entry| !entry.revoked)
        .map(|entry| entry.peer.clone())
        .collect()
}

async fn open_record(
    ctx: &Ctx,
    files: &RegistryFiles<NativeFs>,
    endpoint: &str,
) -> ConnectResult<HostRecord> {
    if let Some(record) = files
        .read_private_file(record_path())
        .await
        .map_err(internal)?
    {
        return Ok(record);
    }
    let env = ctx.require_env().map_err(internal)?;
    let record = HostRecord {
        keys: HostKeys {
            identity: env.entropy().fill_new().map_err(internal)?,
            mesh_seed: env.entropy().fill_new().map_err(internal)?,
        },
        bindings: Vec::new(),
        endpoint: endpoint.to_owned(),
    };
    files
        .write_private_file(DIRECTORY, RECORD, &record)
        .await
        .map_err(internal)?;
    Ok(record)
}

async fn load_record(files: &RegistryFiles<NativeFs>) -> ConnectResult<HostRecord> {
    let record = files
        .read_private_file(record_path())
        .await
        .map_err(internal)?;
    record.ok_or_else(|| internal("missing WireGuard host record").into())
}

fn record_path() -> String {
    format!("{DIRECTORY}/{RECORD}")
}

fn internal(_error: impl std::fmt::Display) -> foundation_connectrpc::ConnectError {
    ConnectError::new(Code::Internal, "WireGuard host state unavailable")
}

fn start_peer(ctx: Ctx, listen: SocketAddr, record: &HostRecord) -> ConnectResult<WgHandle> {
    let seed = WgSeed::from_bytes(&record.keys.mesh_seed).map_err(internal)?;
    let network = seed.derive_network_id();
    let mut config = WgConfig::seed(seed, network);
    config.node.udp_listen = listen;
    let identity = IdentityKeypair::from_secret_bytes(record.keys.identity);
    let peers = active_peers(record);
    WgNode::from_config(config, ctx)
        .resume(&identity, peers)
        .map_err(|error| internal(error).into())
}
