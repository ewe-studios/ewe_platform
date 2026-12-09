//! Verify one device invitation with a WireGuard handshake.

use std::net::IpAddr;
use std::time::SystemTime;

use foundation_boringtun::noise::{Packet, Tunn};
use foundation_context::Ctx;
use zeroize::Zeroize;

use crate::{IdentityKeypair, PeerPublicKey, WgError, WgOutcome, WgResult, WgSeed, WgTunnel};

// A WireGuard keepalive is an empty encrypted data packet with a 32-byte header and tag.
const KEEPALIVE_BYTES: usize = 32;

/// Permission to register one device before a deadline.
#[derive(Debug)]
pub struct PairingInvitation {
    seed: WgSeed,
    expires_at: SystemTime,
    peer: Option<PeerPublicKey>,
    source: Option<IpAddr>,
    used: bool,
}

impl PairingInvitation {
    /// Create an invitation from a fresh seed and an absolute expiry.
    #[must_use]
    pub fn new(seed: WgSeed, expires_at: SystemTime) -> Self {
        Self {
            seed,
            expires_at,
            peer: None,
            source: None,
            used: false,
        }
    }

    /// Require the joining device to prove possession of this key.
    #[must_use]
    pub fn with_peer(mut self, peer: PeerPublicKey) -> Self {
        self.peer = Some(peer);
        self
    }

    /// Require the enrollment connection to use this source address.
    #[must_use]
    pub fn with_source(mut self, source: IpAddr) -> Self {
        self.source = Some(source);
        self
    }

    /// Start verification for the key and address presented by an enrollment connection.
    ///
    /// # Errors
    /// Returns an error if the invitation, source, device key, or first packet is invalid.
    pub fn respond(
        &mut self,
        ctx: &Ctx,
        identity: &IdentityKeypair,
        peer: PeerPublicKey,
        source: IpAddr,
        initiation: &[u8],
    ) -> WgResult<(PairingResponse<'_>, Vec<u8>)> {
        self.check(ctx)?;
        if self.peer.as_ref().is_some_and(|key| key != &peer)
            || self.source.is_some_and(|address| address != source)
            || peer.as_bytes() == *identity.public().as_bytes()
        {
            return Err(refused());
        }
        if !matches!(
            Tunn::parse_incoming_packet(initiation),
            Ok(Packet::HandshakeInit(_))
        ) {
            return Err(refused());
        }
        let mut tunnel = pairing_tunnel(identity, &peer, &self.seed)?;
        let WgOutcome::WriteToNetwork(response) = tunnel.decapsulate(Some(source), initiation)
        else {
            return Err(refused());
        };
        if !matches!(
            Tunn::parse_incoming_packet(&response),
            Ok(Packet::HandshakeResponse(_))
        ) {
            return Err(refused());
        }
        Ok((
            PairingResponse {
                invitation: self,
                tunnel,
                peer,
                source,
            },
            response,
        ))
    }

    fn check(&self, ctx: &Ctx) -> WgResult<()> {
        if self.used || ctx.clock().wall_now() >= self.expires_at {
            return Err(refused());
        }
        Ok(())
    }
}

/// The client end of the invitation handshake.
#[derive(Debug)]
pub struct PairingRequest(WgTunnel);

impl PairingRequest {
    /// Start a handshake with the host public key carried by the invitation.
    ///
    /// # Errors
    /// Returns an error if the device cannot create a handshake.
    pub fn start(
        identity: &IdentityKeypair,
        host_key: &PeerPublicKey,
        seed: &WgSeed,
    ) -> WgResult<(Self, Vec<u8>)> {
        let mut tunnel = pairing_tunnel(identity, host_key, seed)?;
        let WgOutcome::WriteToNetwork(initiation) = tunnel.encapsulate(&[]) else {
            return Err(refused());
        };
        Ok((Self(tunnel), initiation))
    }

    /// Verify the host and make the encrypted proof that completes the invitation.
    ///
    /// # Errors
    /// Returns an error for a response from the wrong host or an invalid handshake.
    pub fn confirm(mut self, response: &[u8]) -> WgResult<Vec<u8>> {
        if !matches!(
            Tunn::parse_incoming_packet(response),
            Ok(Packet::HandshakeResponse(_))
        ) {
            return Err(refused());
        }
        match self.0.decapsulate(None, response) {
            WgOutcome::WriteToNetwork(proof) => Ok(proof),
            _ => Err(refused()),
        }
    }
}

/// A host response that still needs the client's encrypted proof.
#[derive(Debug)]
pub struct PairingResponse<'a> {
    invitation: &'a mut PairingInvitation,
    tunnel: WgTunnel,
    peer: PeerPublicKey,
    source: IpAddr,
}

impl PairingResponse<'_> {
    /// Verify the device and consume the invitation after the host persists the registration.
    ///
    /// # Errors
    /// Returns an error for invalid proof, expired permission, or an unsuccessful registration.
    pub fn admit(
        mut self,
        ctx: &Ctx,
        proof: &[u8],
        register: impl FnOnce(PeerPublicKey) -> WgResult<()>,
    ) -> WgResult<()> {
        self.invitation.check(ctx)?;
        if proof.len() != KEEPALIVE_BYTES
            || !matches!(
                Tunn::parse_incoming_packet(proof),
                Ok(Packet::PacketData(_))
            )
            || !matches!(
                self.tunnel.decapsulate(Some(self.source), proof),
                WgOutcome::Done
            )
        {
            return Err(refused());
        }
        register(self.peer)?;
        self.invitation.used = true;
        Ok(())
    }
}

fn pairing_tunnel(
    identity: &IdentityKeypair,
    peer: &PeerPublicKey,
    seed: &WgSeed,
) -> WgResult<WgTunnel> {
    let peer = peer.public_key();
    if !identity.secret().diffie_hellman(&peer).was_contributory() {
        return Err(refused());
    }
    let mut secret = seed.derive_bootstrap(&seed.derive_network_id());
    // The enrollment connection carries one temporary tunnel only.
    let tunnel = WgTunnel::new(identity.secret().clone(), peer, Some(secret.psk), None, 1);
    secret.psk.zeroize();
    secret.channel_psk.zeroize();
    Ok(tunnel)
}

fn refused() -> foundation_errstacks::ErrorTrace<WgError> {
    WgError::Protocol("device enrollment refused".to_string()).into()
}
