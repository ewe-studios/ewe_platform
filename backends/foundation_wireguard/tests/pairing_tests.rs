//! Device invitation checks for the native pairing handshake.

#![cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]

use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;
use std::time::Duration;

use foundation_context::{Ctx, MonotonicClock};
use foundation_wireguard::native::pairing::{PairingInvitation, PairingRequest};
use foundation_wireguard::{IdentityKeypair, PeerPublicKey, WgError, WgSeed};

#[test]
fn verified_device_consumes_its_invitation() {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    let seed = WgSeed::from_bytes(&[9; 32]).expect("the invitation seed");
    let host = IdentityKeypair::from_secret_bytes([17; 32]);
    let device = IdentityKeypair::from_secret_bytes([39; 32]);
    let host_key = PeerPublicKey::from_bytes(*host.public().as_bytes());
    let device_key = PeerPublicKey::from_bytes(*device.public().as_bytes());
    let source = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let expires = ctx.clock().wall_now() + Duration::from_secs(60);
    let mut invitation = PairingInvitation::new(seed.clone(), expires)
        .with_source(source)
        .with_peer(device_key);

    let (request, initiation) = PairingRequest::start(&device, &host_key, &seed).expect("start");
    let (pending, response) = invitation
        .respond(&ctx, &host, device_key, source, &initiation)
        .expect("respond");
    let proof = request.confirm(&response).expect("verify the host");

    let mut recorded = None;
    pending
        .admit(&ctx, &proof, |key| {
            recorded = Some(key);
            Ok(())
        })
        .expect("admit the proven device");
    assert_eq!(recorded.as_ref(), Some(&device_key));
    assert!(invitation
        .respond(&ctx, &host, device_key, source, &initiation)
        .is_err());
}

#[test]
fn expired_and_mismatched_invitations_record_no_identity() {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    let seed = WgSeed::from_bytes(&[9; 32]).expect("the invitation seed");
    let host = IdentityKeypair::from_secret_bytes([17; 32]);
    let device = IdentityKeypair::from_secret_bytes([39; 32]);
    let other = IdentityKeypair::from_secret_bytes([40; 32]);
    let host_key = PeerPublicKey::from_bytes(*host.public().as_bytes());
    let device_key = PeerPublicKey::from_bytes(*device.public().as_bytes());
    let other_key = PeerPublicKey::from_bytes(*other.public().as_bytes());
    let source = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let now = ctx.clock().wall_now();
    let (_, initiation) = PairingRequest::start(&device, &host_key, &seed).expect("start");

    let mut expired = PairingInvitation::new(seed.clone(), now);
    assert!(expired
        .respond(&ctx, &host, device_key, source, &initiation)
        .is_err());

    let mut invitation = PairingInvitation::new(seed, now + Duration::from_secs(60))
        .with_source(source)
        .with_peer(device_key);
    assert!(invitation
        .respond(&ctx, &host, other_key, source, &initiation)
        .is_err());
    let (_, other_initiation) = PairingRequest::start(
        &other,
        &host_key,
        &WgSeed::from_bytes(&[9; 32]).expect("the invitation seed"),
    )
    .expect("start as the other device");
    assert!(invitation
        .respond(&ctx, &host, device_key, source, &other_initiation)
        .is_err());
    assert!(invitation
        .respond(
            &ctx,
            &host,
            device_key,
            IpAddr::V4(Ipv4Addr::new(127, 0, 0, 2)),
            &initiation,
        )
        .is_err());
}

#[test]
fn invalid_proof_and_failed_registration_leave_invitation_available() {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    let seed = WgSeed::from_bytes(&[9; 32]).expect("the invitation seed");
    let host = IdentityKeypair::from_secret_bytes([17; 32]);
    let device = IdentityKeypair::from_secret_bytes([39; 32]);
    let host_key = PeerPublicKey::from_bytes(*host.public().as_bytes());
    let device_key = PeerPublicKey::from_bytes(*device.public().as_bytes());
    let source = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let expires = ctx.clock().wall_now() + Duration::from_secs(60);
    let mut invitation = PairingInvitation::new(seed.clone(), expires);

    let (request, initiation) = PairingRequest::start(&device, &host_key, &seed).expect("start");
    let (pending, response) = invitation
        .respond(&ctx, &host, device_key, source, &initiation)
        .expect("respond");
    let mut proof = request.confirm(&response).expect("verify the host");
    *proof.last_mut().expect("the proof tag") ^= 1;
    assert!(pending
        .admit(&ctx, &proof, |_| panic!(
            "an invalid proof cannot record a key"
        ))
        .is_err());

    let (request, initiation) = PairingRequest::start(&device, &host_key, &seed).expect("retry");
    let (pending, response) = invitation
        .respond(&ctx, &host, device_key, source, &initiation)
        .expect("respond to retry");
    let proof = request.confirm(&response).expect("verify the host");
    assert!(pending
        .admit(&ctx, &proof, |_| {
            Err(WgError::Config("registration failed".to_string()).into())
        })
        .is_err());

    let (request, initiation) = PairingRequest::start(&device, &host_key, &seed).expect("retry");
    let (pending, response) = invitation
        .respond(&ctx, &host, device_key, source, &initiation)
        .expect("respond to retry");
    let proof = request.confirm(&response).expect("verify the host");
    assert!(pending.admit(&ctx, &proof, |_| Ok(())).is_ok());
}
