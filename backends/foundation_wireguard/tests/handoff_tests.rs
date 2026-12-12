//! Identity handoff and seed revocation tests (spec-55, feature 08).
//!
//! WHY: Proves success criterion 4 — post-handoff peers use per-peer identity keys (not the
//! shared bootstrap key), and a revoked seed blocks a fresh join.
#![cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use foundation_context::{Ctx, MonotonicClock};
use foundation_wireguard::native::{WgConfig, WgNode};
use foundation_wireguard::{IdentityKeypair, WgSeed};
use tracing_test::traced_test;

/// The real clock for this host-level test.
fn test_ctx() -> Ctx {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let seed = NEXT.fetch_add(1, Ordering::Relaxed);
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    ctx.store(foundation_core::env::simulated(&ctx, seed).expect("simulated env"));
    ctx
}

#[test]
#[traced_test]
fn identity_persists_across_restart() {
    let identity = IdentityKeypair::generate(&test_entropy()).expect("gen");
    let secret_bytes = identity.to_secret_bytes();

    // Simulate a restart: reconstruct from the persisted secret.
    let restored = IdentityKeypair::from_secret_bytes(secret_bytes);
    assert_eq!(
        restored.public().as_bytes(),
        identity.public().as_bytes(),
        "restored identity has the same public key"
    );
}

#[test]
#[traced_test]
fn mesh_uses_identity_keys_and_revoked_seed_blocks_new_join() {
    let seed = WgSeed::from_bytes(&[0x2Bu8; 32]).unwrap();
    let network_id = seed.derive_network_id();
    let bootstrap = seed.derive_bootstrap(&network_id);

    let node_a = WgNode::from_config(WgConfig::seed(seed.clone(), network_id), test_ctx())
        .join()
        .expect("A joins");
    let a_boot = node_a.bootstrap_addr();

    // B joins while the seed is valid.
    let node_b = WgNode::from_config(
        WgConfig::joiner(seed.clone(), network_id, vec![a_boot]),
        test_ctx(),
    )
    .join()
    .expect("B joins");

    // Success criterion 4: peers use their own random identity keys, NOT the shared
    // bootstrap key.
    assert_ne!(
        node_b.identity().as_bytes(),
        bootstrap.public.as_bytes(),
        "B's mesh identity is a per-peer key, not the shared bootstrap key"
    );
    assert_ne!(node_a.identity().as_bytes(), node_b.identity().as_bytes());

    // Revoke the seed on A; a later joiner presenting the same seed is refused.
    node_a.revoke_seed();
    // Give the revocation a moment (atomic store is immediate, but be tolerant).
    thread::sleep(Duration::from_millis(50));

    let node_c = WgNode::from_config(
        WgConfig::joiner(seed.clone(), network_id, vec![a_boot]),
        test_ctx(),
    )
    .join();
    assert!(
        node_c.is_err(),
        "a fresh join with the revoked seed must be refused"
    );

    node_a.shutdown();
    node_b.shutdown();
}

#[test]
#[traced_test]
fn saved_identity_resumes_after_seed_revocation() {
    use foundation_wireguard::shared::membership::{Capabilities, PeerRecord};

    let seed = WgSeed::from_bytes(&[0x79; 32]).expect("mesh credential");
    let network = seed.derive_network_id();
    let host_key = IdentityKeypair::generate(&test_entropy()).expect("host identity");
    let saved_host_key = host_key.to_secret_bytes();
    let mut server_config = WgConfig::seed(seed.clone(), network);
    let server = WgNode::from_config(server_config.clone(), test_ctx())
        .join_with_identity(&host_key)
        .expect("start the server");
    let config = WgConfig::joiner(seed, network, vec![server.bootstrap_addr()]);
    let identity = IdentityKeypair::generate(&test_entropy()).expect("device identity");
    let saved_key = identity.to_secret_bytes();
    let original = WgNode::from_config(config.clone(), test_ctx())
        .join_with_identity(&identity)
        .expect("bootstrap the original client");
    let expected = original.identity();
    let saved_peer = PeerRecord::new(
        server.identity(),
        server.overlay_ip(),
        vec![server.udp_addr()],
        Capabilities::default(),
    );
    let saved_device = PeerRecord::new(
        original.identity(),
        original.overlay_ip(),
        vec![original.udp_addr()],
        Capabilities::default(),
    );
    server_config.node.udp_listen = server.udp_addr();
    server.revoke_seed();
    original.shutdown();
    server.shutdown();

    let server = WgNode::from_config(server_config, test_ctx())
        .resume(
            &IdentityKeypair::from_secret_bytes(saved_host_key),
            vec![saved_device],
        )
        .expect("restart the host with enrolled devices only");
    let port = 8819;
    let _listener = server.tcp_listen(port).expect("start the overlay listener");
    let client = WgNode::from_config(config, test_ctx())
        .resume(
            &IdentityKeypair::from_secret_bytes(saved_key),
            vec![saved_peer],
        )
        .expect("resume without bootstrap");
    assert_eq!(client.identity(), expected);
    let stream = client
        .overlay_connect_timeout(server.overlay_ip(), port, Duration::from_secs(8))
        .expect("establish TCP through the retained WireGuard peer");
    drop(stream);
    client.shutdown();
    server.shutdown();
}

#[test]
fn authorized_peer_removal_denies_a_new_connection() {
    use foundation_wireguard::native::node::derive_tunnel_ip;
    use foundation_wireguard::{Capabilities, PeerId, PeerRecord};

    let seed = WgSeed::from_bytes(&[0x58; 32]).expect("mesh credential");
    let config = WgConfig::seed(seed.clone(), seed.derive_network_id());
    let host_key = IdentityKeypair::generate(&test_entropy()).expect("host identity");
    let device_key = IdentityKeypair::generate(&test_entropy()).expect("device identity");
    let saved_device = device_key.to_secret_bytes();
    let device_id = PeerId(*device_key.public().as_bytes());
    let overlay_address = derive_tunnel_ip(&device_id);

    let host = WgNode::from_config(config.clone(), test_ctx())
        .resume(&host_key, Vec::new())
        .expect("start the host without a bootstrap listener");
    let host_peer = PeerRecord::new(
        host.identity(),
        host.overlay_ip(),
        vec![host.udp_addr()],
        Capabilities::default(),
    );
    let client = WgNode::from_config(config.clone(), test_ctx())
        .resume(&device_key, vec![host_peer.clone()])
        .expect("start an authorized client");
    let port = 8820;
    let _listener = host.tcp_listen(port).expect("listen on the overlay");
    host.replace_authorized_peers(vec![PeerRecord::new(
        device_id,
        overlay_address,
        vec![client.udp_addr()],
        Capabilities::default(),
    )])
    .expect("authorize the device");
    client
        .overlay_connect_timeout(host.overlay_ip(), port, Duration::from_secs(8))
        .expect("an authorized device connects");
    client.shutdown();

    host.replace_authorized_peers(Vec::new())
        .expect("revoke the device");
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while host.members().iter().any(|peer| peer.identity == device_id) {
        assert!(std::time::Instant::now() < deadline, "apply the revocation");
        thread::sleep(Duration::from_millis(10));
    }
    let restarted = WgNode::from_config(config, test_ctx())
        .resume(
            &IdentityKeypair::from_secret_bytes(saved_device),
            vec![host_peer],
        )
        .expect("restart with the same private key");
    assert!(restarted
        .overlay_connect_timeout(host.overlay_ip(), port, Duration::from_secs(2))
        .is_err());
}

#[test]
fn fresh_devices_use_distinct_connections_to_one_running_host() {
    use foundation_wireguard::native::node::derive_tunnel_ip;
    use foundation_wireguard::{Capabilities, PeerId, PeerRecord};

    let seed = WgSeed::from_bytes(&[0x43; 32]).expect("mesh credential");
    let config = WgConfig::seed(seed.clone(), seed.derive_network_id());
    let host_key = IdentityKeypair::from_secret_bytes([0x19; 32]);
    let device_key = IdentityKeypair::from_secret_bytes([0x57; 32]);
    let device = PeerId(*device_key.public().as_bytes());
    let host = WgNode::from_config(config.clone(), test_ctx())
        .resume(
            &host_key,
            vec![PeerRecord::new(
                device,
                derive_tunnel_ip(&device),
                vec![([127, 0, 0, 1], 40211).into()],
                Capabilities::default(),
            )],
        )
        .expect("start the host once");
    let remote = PeerRecord::new(
        host.identity(),
        host.overlay_ip(),
        vec![host.udp_addr()],
        Capabilities::default(),
    );
    let port = 8822;
    let mut listener = host.tcp_listen(port).expect("listen on the overlay");
    let mut previous = None;
    for seed in [1, 2, 3] {
        let ctx = Ctx::with_seed(Arc::new(MonotonicClock::new()), seed);
        let restarted = WgNode::from_config(config.clone(), ctx)
            .resume(&device_key, vec![remote.clone()])
            .expect("reopen the saved client identity");
        let connection = restarted
            .overlay_connect_timeout(host.overlay_ip(), port, Duration::from_secs(4))
            .unwrap_or_else(|error| {
                panic!("client {seed} cannot connect to the same host: {error}")
            });
        let accepted = listener.accept().expect("accept the new connection");
        if let Some((old_connection, old_peer)) = previous.take() {
            assert_ne!(
                old_peer,
                accepted.peer_addr(),
                "the new process needs a fresh TCP source port"
            );
            drop(old_connection);
        }
        previous = Some((accepted.clone(), accepted.peer_addr()));
        restarted.shutdown();
        drop(connection);
    }
}

/// A deterministic entropy source with a new seed for each call.
fn test_entropy() -> foundation_context::env::SeededEntropy {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    foundation_context::env::SeededEntropy::new(NEXT.fetch_add(1, Ordering::Relaxed))
}
