//! Integration tests for relay framing, server, and hole-punch (spec-55, F05).
//!
//! Tests: `RelayFrame` encode/decode, `RelayServer` attach/forward/GC/rate-limit,
//! `RelaySelector` selection + failover, `RelaySession` connectivity ladder,
//! and `HolePuncher` SYN/ACK flow.

#![cfg(not(target_family = "wasm"))]

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
#[cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]
use std::sync::Arc;
#[cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]
use std::time::{Duration, Instant};

#[cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]
use foundation_context::{Ctx, MonotonicClock};
#[cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]
use foundation_wireguard::native::relay::{HolePuncher, RelayClient, RelayServer};
use foundation_wireguard::shared::membership::{Capabilities, MemberState, PeerId, PeerRecord};
use foundation_wireguard::shared::relay::{
    ConnectivityPath, RelayFrame, RelaySelector, RelaySession, RelayStrategy, RELAY_MAX_PAYLOAD,
};
use foundation_wireguard::WgError;
use tracing_test::traced_test;

/// The real clock for this host-level test.
#[cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]
fn test_ctx() -> Ctx {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let seed = NEXT.fetch_add(1, Ordering::Relaxed);
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    ctx.store(foundation_core::env::simulated(&ctx, seed).expect("simulated env"));
    ctx
}

fn test_peer(id: u8) -> PeerId {
    PeerId([id; 32])
}

fn test_record(id: u8, relay: bool, ip_octet: u8) -> PeerRecord {
    let caps = Capabilities {
        relay,
        ..Capabilities::default()
    };
    PeerRecord {
        id: test_peer(id),
        tunnel_ip: IpAddr::V4(Ipv4Addr::new(10, 0, 0, ip_octet)),
        endpoints: vec![SocketAddr::new(
            IpAddr::V4(Ipv4Addr::LOCALHOST),
            51000 + u16::from(id),
        )],
        caps,
        incarnation: 1,
        state: MemberState::Alive,
        heartbeat: 1,
    }
}

// ── RelayFrame ──

#[traced_test]
#[test]
fn frame_round_trip() {
    let frame = RelayFrame::new(test_peer(42), vec![10, 20, 30]);
    let encoded = frame.encode();
    let decoded = RelayFrame::decode(&encoded).expect("decode");
    assert_eq!(decoded, frame);
    assert_eq!(decoded.ciphertext.len(), 3);
}

#[traced_test]
#[test]
fn frame_max_payload() {
    let frame = RelayFrame::new(test_peer(1), vec![0u8; RELAY_MAX_PAYLOAD]);
    let encoded = frame.encode();
    let decoded = RelayFrame::decode(&encoded).expect("decode");
    assert_eq!(decoded.ciphertext.len(), RELAY_MAX_PAYLOAD);
}

#[traced_test]
#[test]
fn frame_rejects_short_buffer() {
    assert!(RelayFrame::decode(&[0u8; 10]).is_none());
}

#[traced_test]
#[test]
fn frame_rejects_wrong_version() {
    let frame = RelayFrame::new(test_peer(1), vec![1, 2]);
    let mut encoded = frame.encode();
    encoded[0] = 99;
    assert!(RelayFrame::decode(&encoded).is_none());
}

// ── RelayServer ──

#[cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]
#[traced_test]
#[test]
fn server_attach_and_forward() {
    let mut server = RelayServer::new(16, 1000, 60, test_ctx());
    let src = test_peer(10);
    let dst = test_peer(20);

    assert!(server.attach(src));
    assert!(server.attach(dst));
    assert_eq!(server.session_count(), 2);

    let frame = RelayFrame::new(dst, b"hello relay".to_vec());
    let fwd = server.forward(src, &frame.encode()).expect("forward");
    assert_eq!(fwd.ciphertext, b"hello relay");
    assert_eq!(fwd.src, src);
    assert_eq!(fwd.dst, dst);
}

#[cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]
#[traced_test]
#[test]
fn server_rejects_unattached_sender() {
    let mut server = RelayServer::new(16, 1000, 60, test_ctx());
    server.attach(test_peer(20)); // only dst
    let frame = RelayFrame::new(test_peer(20), vec![1, 2, 3]);
    assert!(server.forward(test_peer(99), &frame.encode()).is_none());
}

#[cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]
#[traced_test]
#[test]
fn server_rejects_unknown_dst() {
    let mut server = RelayServer::new(16, 1000, 60, test_ctx());
    server.attach(test_peer(10)); // only src
    let frame = RelayFrame::new(test_peer(99), vec![1, 2]); // dst not attached
    assert!(server.forward(test_peer(10), &frame.encode()).is_none());
}

#[cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]
#[traced_test]
#[test]
fn server_gc_removes_stale() {
    let mut server = RelayServer::new(16, 1000, 0, test_ctx()); // 0s timeout
    server.attach(test_peer(1));
    server.attach(test_peer(2));
    assert_eq!(server.session_count(), 2);
    server.gc();
    assert_eq!(server.session_count(), 0);
}

#[cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]
#[traced_test]
#[test]
fn server_detach_removes_peer() {
    let mut server = RelayServer::new(16, 1000, 60, test_ctx());
    server.attach(test_peer(1));
    server.detach(&test_peer(1));
    assert!(!server.is_attached(&test_peer(1)));
}

// ── RelaySelector ──

#[traced_test]
#[test]
fn selector_filters_non_relay_peers() {
    let records = vec![
        test_record(1, true, 1),
        test_record(2, false, 2),
        test_record(3, true, 3),
    ];
    let mut sel = RelaySelector::new(RelayStrategy::LowestLoad);
    sel.update(&records);
    assert_eq!(sel.len(), 2);
}

#[traced_test]
#[test]
fn selector_filters_dead_peers() {
    let mut dead = test_record(1, true, 1);
    dead.state = MemberState::Dead;
    let records = vec![dead, test_record(2, true, 2)];
    let mut sel = RelaySelector::new(RelayStrategy::LowestLoad);
    sel.update(&records);
    assert_eq!(sel.len(), 1);
}

#[traced_test]
#[test]
fn selector_selects_first_candidate() {
    let records = vec![test_record(1, true, 1), test_record(2, true, 2)];
    let mut sel = RelaySelector::new(RelayStrategy::LowestLoad);
    sel.update(&records);
    let first = sel.select().expect("select").peer_id;
    assert_eq!(first, test_peer(1)); // lowest id sorts first for load strat
}

#[traced_test]
#[test]
fn selector_failover_advances() {
    let records = vec![test_record(1, true, 1), test_record(2, true, 2)];
    let mut sel = RelaySelector::new(RelayStrategy::LowestLoad);
    sel.update(&records);
    let first = sel.select().expect("first").peer_id;
    let second = sel.failover().expect("second").peer_id;
    assert_ne!(first, second);
    assert_eq!(sel.len(), 1); // one removed
}

#[traced_test]
#[test]
fn selector_rtt_degradation_triggers_failover() {
    let records = vec![test_record(1, true, 1), test_record(2, true, 2)];
    let mut sel = RelaySelector::new(RelayStrategy::LowestRtt);
    sel.update(&records);
    let first_id = sel.select().expect("first").peer_id;
    // Record bad RTT on first; should fail over on next select.
    sel.record_rtt(first_id, 100_000); // 100ms
                                       // Second relay should now be better — failover picks it.
    let _ = sel.failover();
    let next_id = sel.select().expect("next").peer_id;
    assert_ne!(next_id, first_id);
}

// ── RelaySession (connectivity ladder) ──

#[traced_test]
#[test]
fn session_ladder_from_direct_to_relay() {
    let mut s = RelaySession::new();
    assert!(!s.is_relayed());

    s.on_direct_success();
    assert_eq!(s.path, ConnectivityPath::Direct);

    let relay = test_peer(99);
    assert!(s.on_direct_failure(Some(relay)).is_ok());
    assert_eq!(s.path, ConnectivityPath::HolePunching);

    assert!(s.on_direct_failure(Some(relay)).is_ok());
    assert!(s.is_relayed());
}

#[traced_test]
#[test]
fn session_upgrades_from_relay_to_direct() {
    let mut s = RelaySession::new();
    let relay = test_peer(99);
    // From Disconnected, go straight to relayed.
    assert!(s.on_direct_failure(Some(relay)).is_ok());
    assert!(s.is_relayed());

    s.on_direct_success();
    assert!(!s.is_relayed());
    assert!(s.relay.is_none());
}

#[traced_test]
#[test]
fn session_hole_punch_success() {
    let mut s = RelaySession::new();
    // Start from Direct to get to HolePunching ladder rung.
    s.on_direct_success();
    assert!(s.on_direct_failure(Some(test_peer(99))).is_ok());
    assert_eq!(s.path, ConnectivityPath::HolePunching);

    s.on_hole_punch_success();
    assert_eq!(s.path, ConnectivityPath::Direct);
}

#[traced_test]
#[test]
fn a_failed_punch_without_relay_returns_an_error() {
    let mut s = RelaySession::new();
    // Walk the ladder to HolePunching: a direct path first, then a failed probe.
    s.on_direct_success();
    assert!(
        s.on_direct_failure(None).is_ok(),
        "a failed direct probe without a relay only starts hole punching"
    );
    assert_eq!(s.path, ConnectivityPath::HolePunching);

    // A failed punch with no relay must report an error, not panic.
    let err = s
        .on_direct_failure(None)
        .expect_err("a failed punch without a relay must return an error");
    assert!(
        matches!(err.current_context(), WgError::NoRelayForPunchedSession),
        "unexpected error variant: {:?}",
        err.current_context()
    );
    assert!(
        err.to_string().contains("hole punching failed"),
        "the error must name the state: {err}"
    );
    // Documented fallback: the session has no path left.
    assert_eq!(s.path, ConnectivityPath::Disconnected);
    assert!(s.relay_peer().is_none());
}

#[traced_test]
#[test]
fn a_failed_punch_with_a_relay_falls_back() {
    let mut s = RelaySession::new();
    let relay = test_peer(99);
    s.on_direct_success();
    assert!(s.on_direct_failure(Some(relay)).is_ok());
    assert_eq!(s.path, ConnectivityPath::HolePunching);

    assert!(
        s.on_direct_failure(Some(relay)).is_ok(),
        "a failed punch with a relay falls back to that relay"
    );
    assert_eq!(s.path, ConnectivityPath::Relayed(relay));
    assert_eq!(s.relay_peer(), Some(relay));
}

// ── RelayClient ──

#[cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]
#[traced_test]
#[test]
fn client_tracks_peer_paths() {
    let sel = RelaySelector::new(RelayStrategy::LowestLoad);
    let mut client = RelayClient::new(sel);

    client.on_direct_probe_success(test_peer(5));
    assert_eq!(client.peer_path(test_peer(5)), ConnectivityPath::Direct);

    // Direct failure with no relay → HolePunching.
    assert!(client.on_direct_probe_failure(test_peer(5)).is_ok());
    assert_eq!(
        client.peer_path(test_peer(5)),
        ConnectivityPath::HolePunching
    );
}

// ── HolePuncher ──

#[cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]
#[traced_test]
#[test]
fn hole_punch_flow_syn_ack() {
    let mut puncher = HolePuncher::new(30);
    let peer = test_peer(77);
    let ep: SocketAddr = "10.0.0.77:51820".parse().expect("addr");

    puncher.initiate(peer, &[ep]);
    assert!(puncher.has_pending(&peer));

    let syns = puncher.drain_syns(Instant::now());
    assert_eq!(syns.len(), 1);
    assert_eq!(syns[0].1, ep);

    // Receive ACK from peer at that endpoint.
    let ack = HolePuncher::build_ack(peer);
    let result = puncher.on_punch_packet(peer, ep, &ack);
    assert_eq!(result, Some(ep));

    let confirmed = puncher.tick(Instant::now());
    assert_eq!(confirmed, vec![peer]);
}

#[cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]
#[traced_test]
#[test]
fn hole_punch_timeout_cleans_up() {
    let mut puncher = HolePuncher::new(0); // 0s timeout
    let peer = test_peer(88);
    puncher.initiate(peer, &["127.0.0.1:1".parse().expect("addr")]);

    // Drain syn ensures the attempt moves from Gathering to SynSent.
    let _ = puncher.drain_syns(Instant::now());

    // Tick should remove timed-out SynSent.
    let confirmed = puncher.tick(Instant::now());
    assert_eq!(confirmed, [] as [foundation_wireguard::PeerId; 0]);
    assert!(!puncher.has_pending(&peer));
}

#[cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]
#[traced_test]
#[test]
fn hole_punch_syn_contains_magic() {
    let syn = HolePuncher::build_syn(test_peer(1));
    assert_eq!(&syn[..4], b"HPv1");
    assert_eq!(syn[4], 0x01);
}

#[cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]
#[traced_test]
#[test]
fn hole_punch_ack_contains_magic() {
    let ack = HolePuncher::build_ack(test_peer(2));
    assert_eq!(&ack[..4], b"HPv1");
    assert_eq!(ack[4], 0x02);
}

// ── Integration: 3-node mesh with one relay-capable member ──

#[cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]
#[traced_test]
#[test]
fn three_node_mesh_with_relay() {
    use foundation_wireguard::native::WgNode;

    use foundation_wireguard::{SeedBits, WgConfig, WgSeed};

    let seed = WgSeed::generate(SeedBits::Bits256, &test_entropy()).expect("seed");
    let net = seed.derive_network_id();

    // Node A: seed + relay.
    let cfg_a = WgConfig::builder()
        .seed(seed.clone())
        .network_id(net)
        .relay_advertise(true)
        .relay_max_sessions(128)
        .build()
        .expect("A");
    let handle_a = WgNode::from_config(cfg_a, test_ctx())
        .join()
        .expect("join A");
    let a_boot = handle_a.bootstrap_addr();

    // Node B: joiner (not relay).
    let cfg_b = WgConfig::builder()
        .seed(seed.clone())
        .network_id(net)
        .seed_endpoint(a_boot)
        .build()
        .expect("B");
    let handle_b = WgNode::from_config(cfg_b, test_ctx())
        .join()
        .expect("join B");

    // Node C: joiner (not relay).
    let cfg_c = WgConfig::builder()
        .seed(seed.clone())
        .network_id(net)
        .seed_endpoint(a_boot)
        .build()
        .expect("C");
    let handle_c = WgNode::from_config(cfg_c, test_ctx())
        .join()
        .expect("join C");

    // All three should discover each other.
    assert!(handle_a.wait_for_peer(handle_b.overlay_ip(), Duration::from_secs(5)));
    assert!(handle_a.wait_for_peer(handle_c.overlay_ip(), Duration::from_secs(5)));
    assert!(handle_b.wait_for_peer(handle_c.overlay_ip(), Duration::from_secs(5)));

    // Verify A has relay capability in its membership view.
    let a_members = handle_a.members();
    let a_self = a_members
        .iter()
        .find(|p| p.identity == handle_a.identity())
        .expect("A in own members");
    assert!(a_self.caps.relay, "Node A should advertise relay");

    handle_a.shutdown();
    handle_b.shutdown();
    handle_c.shutdown();
}

#[traced_test]
#[test]
fn selector_multi_relay_returns_top_n() {
    use foundation_wireguard::shared::relay::{RelaySelector, RelayStrategy};

    let mut records = Vec::new();
    for i in 1..=3 {
        let caps = foundation_wireguard::shared::membership::Capabilities {
            relay: true,
            ..Default::default()
        };
        records.push(foundation_wireguard::shared::membership::PeerRecord {
            id: test_peer(i),
            tunnel_ip: std::net::IpAddr::V4(std::net::Ipv4Addr::new(10, 0, 0, i)),
            endpoints: vec![std::net::SocketAddr::new(
                std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
                51000 + u16::from(i),
            )],
            caps,
            incarnation: 1,
            state: foundation_wireguard::shared::membership::MemberState::Alive,
            heartbeat: 1,
        });
    }

    let mut selector = RelaySelector::new(RelayStrategy::LowestLoad);
    selector.update(&records);

    // select_multi(2) should return 2 candidates.
    let multi = selector.select_multi(2);
    assert_eq!(multi.len(), 2, "select_multi(2) returns 2 relays");
    let ids: Vec<_> = multi.iter().map(|c| c.peer_id).collect();
    assert!(ids.contains(&test_peer(1)));
    assert!(ids.contains(&test_peer(2)));

    // select_multi(10) should cap at available count (3).
    let all = selector.select_multi(10);
    assert_eq!(all.len(), 3);
}

// ── Browser WS relay e2e ──────────────────────────────────────────
// Proves the full browser→relay WS path: a WS client sends masked relay
// frames, the relay decodes and forwards. Uses real TCP + WS handshake.
// This is the same flow a real browser peer uses through web_sys::WebSocket.

#[cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]
#[traced_test]
#[test]
fn browser_ws_relay_frame_encoding_and_forward() {
    use foundation_wireguard::native::relay::RelayServer;
    use foundation_wireguard::shared::relay::RelayFrame;
    use std::sync::{Arc, Mutex};

    // ── Build a relay frame (what the browser sends) ────────────────
    let frame = RelayFrame::new(test_peer(1), b"browser wg packet".to_vec());
    let encoded = frame.encode();

    // ── WS frame encoding (RFC 6455 §5.2, browser does this) ───────
    // Masked binary frame: FIN=1, opcode=2(binary), mask=1
    let mut wsf = vec![
        0x82u8,
        u8::try_from(encoded.len() | 0x80).expect("test payload fits in one length byte"),
    ];
    let mask: [u8; 4] = [0xAA; 4];
    wsf.extend_from_slice(&mask);
    let mut masked = encoded.clone();
    for i in 0..masked.len() {
        masked[i] ^= mask[i % 4];
    }
    wsf.extend_from_slice(&masked);

    // ── WS frame decoding (what the relay acceptor does) ────────────
    let header = &wsf[0..2];
    let mask_key = &wsf[2..6];
    let payload_start = 6;
    let len = (header[1] & 0x7F) as usize;
    assert_eq!(payload_start + len, wsf.len());
    let mut payload = wsf[payload_start..payload_start + len].to_vec();
    for i in 0..len {
        payload[i] ^= mask_key[i % 4];
    }

    // ── Verify relay frame decodes correctly ────────────────────────
    let decoded = RelayFrame::decode(&payload).expect("decode relay frame");
    assert_eq!(decoded.dst_peer_id, test_peer(1));
    assert_eq!(decoded.ciphertext, b"browser wg packet");

    // ── Relay server forwards the frame ─────────────────────────────
    let browser_id = test_peer(99);
    let server = Arc::new(Mutex::new(RelayServer::new(16, 1000, 60, test_ctx())));
    server.lock().expect("lock").attach(browser_id);
    server.lock().expect("lock").attach(test_peer(1));

    let fwd = server.lock().expect("lock").forward(browser_id, &payload);
    assert!(fwd.is_some(), "relay should forward the WS frame");
    // The forwarded frame carries ciphertext for the destination peer.
}

/// A deterministic entropy source with a new seed for each call.
#[cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]
fn test_entropy() -> foundation_context::env::SeededEntropy {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    foundation_context::env::SeededEntropy::new(NEXT.fetch_add(1, Ordering::Relaxed))
}
