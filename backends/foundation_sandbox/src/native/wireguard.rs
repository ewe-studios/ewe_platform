//! Manage the permanent peer keys for a native control plane.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use foundation_auth::server_credential::{AuthInfo, AuthMethod, Principal};
use foundation_connectrpc::{service, Code, ConnectError, ConnectResult, Request, Response, RpcCtx};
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
    peer: PeerRecord,
}

#[derive(Deserialize, Serialize)]
struct HostRecord {
    keys: HostKeys,
    bindings: Vec<Binding>,
}

/// The peer key and UDP port of a device requesting enrollment.
#[derive(Deserialize, Serialize)]
pub struct BindPeerRequest {
    /// A public key owned by the device.
    pub public_key: [u8; 32],
    /// A device port used before the peer sends its first authenticated packet.
    pub port: u16,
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
        let record: HostRecord = match files.read_private_file(record_path()).await.map_err(internal)? {
            Some(record) => record,
            None => {
                let env = ctx.require_env().map_err(internal)?;
                let record = HostRecord {
                    keys: HostKeys {
                        identity: env.entropy().fill_new().map_err(internal)?,
                        mesh_seed: env.entropy().fill_new().map_err(internal)?,
                    },
                    bindings: Vec::new(),
                };
                files.write_private_file(DIRECTORY, RECORD, &record).await.map_err(internal)?;
                record
            }
        };
        drop(guard);
        let (reply, ready) = oneshot::channel();
        run_background_job(move || {
            let _ = reply.send(start_peer(ctx, listen, record));
        })
        .map_err(internal)?;
        let peer = Arc::new(ready.await.map_err(internal)??);
        Ok(Self {
            files,
            peer,
            control_origin,
        })
    }

    /// Get the running overlay peer.
    #[must_use]
    pub fn peer(&self) -> &Arc<WgHandle> {
        &self.peer
    }

    async fn bind(
        &self,
        fingerprint: String,
        address: IpAddr,
        request: BindPeerRequest,
    ) -> ConnectResult<BindPeerResponse> {
        if request.port == 0 || request.public_key.iter().all(|byte| *byte == 0) {
            return Err(ConnectError::new(Code::InvalidArgument, "invalid peer locator").into());
        }
        let _guard = self.files.lock(DIRECTORY, "host.lock").await.map_err(internal)?;
        let mut record: HostRecord = self
            .files
            .read_private_file(record_path())
            .await
            .map_err(internal)?
            .ok_or_else(|| internal("missing WireGuard host record"))?;
        let id = PeerId(request.public_key);
        let overlay = derive_tunnel_ip(&id);
        if record.bindings.iter().any(|binding| {
            binding.fingerprint != fingerprint && binding.peer.tunnel_ip == overlay
                || binding.fingerprint == fingerprint && binding.peer.id != id
        }) || self.peer.overlay_ip() == overlay {
            return Err(ConnectError::new(Code::AlreadyExists, "the peer key is already bound").into());
        }
        let peer = PeerRecord::new(
            id,
            overlay,
            vec![SocketAddr::new(address, request.port)],
            Capabilities::default(),
        );
        record.bindings.retain(|binding| binding.fingerprint != fingerprint);
        record.bindings.push(Binding { fingerprint, peer });
        self.files.write_private_file(DIRECTORY, RECORD, &record).await.map_err(internal)?;
        self.peer
            .replace_authorized_peers(record.bindings.into_iter().map(|entry| entry.peer).collect())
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
        let fingerprint = ctx
            .request
            .extensions
            .get::<AuthInfo>()
            .and_then(|auth| auth.artifacts.get::<Principal>())
            .and_then(|principal| match &principal.method {
                AuthMethod::ClientCertificate { fingerprint_sha256 } => Some(fingerprint_sha256.clone()),
                _ => None,
            })
            .ok_or_else(|| ConnectError::new(Code::Unauthenticated, "client certificate required"))?;
        let address = ctx.request.connection.peer_addr
            .map(|address| address.ip())
            .ok_or_else(|| ConnectError::new(Code::InvalidArgument, "missing peer address"))?;
        let result = self.bind(fingerprint, address, req.msg).await?;
        Ok(Response::new(result))
    }
}

fn record_path() -> String {
    format!("{DIRECTORY}/{RECORD}")
}

fn internal(_error: impl std::fmt::Display) -> foundation_connectrpc::ConnectError {
    ConnectError::new(Code::Internal, "WireGuard host state unavailable")
}

fn start_peer(ctx: Ctx, listen: SocketAddr, record: HostRecord) -> ConnectResult<WgHandle> {
    let seed = WgSeed::from_bytes(&record.keys.mesh_seed).map_err(internal)?;
    let network = seed.derive_network_id();
    let mut config = WgConfig::seed(seed, network);
    config.node.udp_listen = listen;
    let identity = IdentityKeypair::from_secret_bytes(record.keys.identity);
    let peers = record.bindings.into_iter().map(|entry| entry.peer).collect();
    WgNode::from_config(config, ctx)
        .resume(&identity, peers)
        .map_err(|error| internal(error).into())
}
