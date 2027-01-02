//! Unit and property-based tests for `foundation_cloudflare_ext`.

use std::collections::BTreeMap;

use foundation_cloudflare_ext::ai::{ai_hub, AiSessionAttachment};
use foundation_cloudflare_ext::d1_sessions::{
    D1BookmarkState, D1Constraint, D1SessionConfig, D1SessionMiddleware,
};
use foundation_cloudflare_ext::durables::{durable_d1_config, DurableStreamCheckpoint};
use foundation_cloudflare_ext::hibernation::{
    ConnectWsAttachment, HibernatingWsHub, HibernationConfig, HibernationError,
    MockHibernatingSocket, MockHibernatingState, ProtocolKind,
};
use foundation_cloudflare_ext::sandbox::{SandboxDoConfig, SandboxSessionRef};
use foundation_cloudflare_ext::secrets::SecretsScope;
use foundation_cloudflare_ext::signalr::{broadcast_signalr_group, SignalrAttachment, SignalrWsHub};
use foundation_context::Ctx;
use foundation_http::shared::middleware::{HttpMiddleware, RequestMeta, ResponseHead};
use foundation_netio::shared::http::{
    Proto, SimpleHeader, SimpleHeaders, SimpleIncomingRequest, SimpleMethod, Status,
};
use proptest::prelude::*;

#[test]
fn hub_broadcast_and_connected_count_filter_by_tag() {
    let state = MockHibernatingState::new();
    let hub = HibernatingWsHub::<_, ConnectWsAttachment>::new(&state);
    assert_eq!(hub.config().max_attachment_bytes, 2048);

    let s1 = MockHibernatingSocket::new("s1");
    let s2 = MockHibernatingSocket::new("s2");
    let s3 = MockHibernatingSocket::new("s3");

    let att = ConnectWsAttachment {
        procedure: "/demo.v1.Chat/Stream".to_string(),
        protocol: ProtocolKind::Connect,
        codec_name: "json".to_string(),
        compression: None,
        headers: vec![],
    };

    hub.accept_with_attachment(&s1, &["room:a", "all"], &att)
        .expect("accept s1");
    hub.accept_with_attachment(&s2, &["room:a", "all"], &att)
        .expect("accept s2");
    hub.accept_with_attachment(&s3, &["room:b", "all"], &att)
        .expect("accept s3");

    assert_eq!(hub.connected_count(None), 3);
    assert_eq!(hub.connected_count(Some("room:a")), 2);
    assert_eq!(hub.connected_count(Some("room:b")), 1);
    assert_eq!(hub.connected_count(Some("room:missing")), 0);
    assert_eq!(hub.sockets(Some("room:a")).len(), 2);
    assert_eq!(hub.sockets(None).len(), 3);

    let sent_bin = hub
        .broadcast_tagged("room:a", b"\x01\x02")
        .expect("broadcast bytes");
    assert_eq!(sent_bin, 2);
    assert_eq!(s1.sent_bytes(), vec![vec![1, 2]]);
    assert_eq!(s2.sent_bytes(), vec![vec![1, 2]]);
    assert_eq!(s3.sent_bytes(), Vec::<Vec<u8>>::new());

    let sent_txt = hub
        .broadcast_text_tagged("room:b", "hello-b")
        .expect("broadcast text");
    assert_eq!(sent_txt, 1);
    assert_eq!(s1.sent_texts(), Vec::<String>::new());
    assert_eq!(s3.sent_texts(), vec!["hello-b".to_string()]);
    assert_eq!(s1.id(), "s1");
}

#[test]
fn hub_returns_none_when_socket_has_no_attachment() {
    let state = MockHibernatingState::new();
    let hub = HibernatingWsHub::<_, ConnectWsAttachment>::new(&state);
    let socket = MockHibernatingSocket::new("empty");
    assert_eq!(hub.attachment(&socket).expect("read empty"), None);
}

#[test]
fn hub_accept_rejects_oversized_before_adding_socket() {
    let state = MockHibernatingState::new();
    let hub = HibernatingWsHub::<_, ConnectWsAttachment>::with_config(
        &state,
        HibernationConfig::new().with_max_attachment_bytes(32),
    );
    let socket = MockHibernatingSocket::new("too-big");
    let att = ConnectWsAttachment {
        procedure: "/demo.v1.Echo/Large".to_string(),
        protocol: ProtocolKind::Connect,
        codec_name: "proto".to_string(),
        compression: Some("gzip".to_string()),
        headers: vec![],
    };

    let err = hub
        .accept_with_attachment(&socket, &["tag"], &att)
        .expect_err("must reject oversized attachment");
    assert!(matches!(err, HibernationError::AttachmentTooLarge { .. }));
    assert_eq!(hub.connected_count(None), 0);
}

#[test]
fn d1_middleware_supports_custom_header_and_primary_constraint() {
    let config = D1SessionConfig::new()
        .with_header_name("X-Custom-Bookmark")
        .with_default_constraint(D1Constraint::FirstPrimary);
    assert_eq!(D1Constraint::FirstPrimary.as_str(), "first-primary");
    assert_eq!(
        D1Constraint::FirstUnconstrained.as_str(),
        "first-unconstrained"
    );

    let mw = D1SessionMiddleware::new(config);
    assert_eq!(mw.config().header_name, "X-Custom-Bookmark");

    let ctx = Ctx::host();
    let mut headers = SimpleHeaders::new();
    headers.insert(
        SimpleHeader::custom("x-custom-bookmark"),
        vec!["   ".to_string()],
    );
    let mut req = SimpleIncomingRequest::builder()
        .with_proto(Proto::HTTP11)
        .with_method(SimpleMethod::GET)
        .with_parsed_url("/items")
        .with_headers(headers)
        .build()
        .expect("valid request");

    let _action = futures_lite::future::block_on(mw.on_request(&ctx, &mut req));
    let state = ctx
        .get::<D1BookmarkState>()
        .expect("bookmark state inserted");
    assert_eq!(state.incoming_bookmark(), None);
    assert_eq!(state.session_constraint(), "first-primary");

    // Manual bookmark update propagates on response head even without ActiveD1Session.
    state.set_bookmark("bm-manual-9");
    let meta = RequestMeta::from_request(&req);
    let mut head = ResponseHead {
        status: Status::OK,
        headers: SimpleHeaders::new(),
    };
    let _transform = mw.on_response_head(&ctx, &meta, &mut head);

    let header_val = head
        .headers
        .iter()
        .find(|(k, _)| format!("{k}").eq_ignore_ascii_case("X-Custom-Bookmark"))
        .and_then(|(_, vals)| vals.first().cloned());
    assert_eq!(header_val.as_deref(), Some("bm-manual-9"));
}

#[test]
fn feature_packs_expose_expected_types_and_helpers() {
    // AI pack
    let state = MockHibernatingState::new();
    let ai = ai_hub(&state);
    let sock = MockHibernatingSocket::new("ai-1");
    let mut meta = BTreeMap::new();
    meta.insert("agent".to_string(), "planner".to_string());
    let ai_att = AiSessionAttachment {
        session_id: "sess-1".to_string(),
        model: "gemini-2.5".to_string(),
        turn_count: 3,
        metadata: meta,
    };
    ai.accept_with_attachment(&sock, &["ai"], &ai_att)
        .expect("accept ai socket");
    assert_eq!(ai.attachment(&sock).expect("read ai"), Some(ai_att));

    // Sandbox pack
    let sb_cfg = SandboxDoConfig::default();
    assert_eq!(sb_cfg.namespace, "sandbox");
    assert_eq!(sb_cfg.d1_session.default_constraint, D1Constraint::FirstPrimary);
    let sb_ref = SandboxSessionRef {
        sandbox_id: "sb-42".to_string(),
        bookmark: Some("bm-2".to_string()),
    };
    assert_eq!(sb_ref.sandbox_id, "sb-42");

    // Secrets pack
    let scope = SecretsScope::new("acct-1", "prod");
    assert_eq!(scope.object_name(), "secrets:acct-1:prod");

    // Durables pack
    let dur_cfg = durable_d1_config();
    assert_eq!(dur_cfg.default_constraint, D1Constraint::FirstPrimary);
    let cp = DurableStreamCheckpoint {
        stream_id: "orders".to_string(),
        offset: 128,
        bookmark: Some("bm-10".to_string()),
    };
    assert_eq!(cp.offset, 128);

    // SignalR pack
    let mut sig = SignalrAttachment::pending("conn-9");
    assert!(!sig.handshake_complete);
    sig.complete_handshake("json", 1);
    sig.join_group("news");
    sig.join_group("news");
    sig.join_group("alerts");
    sig.leave_group("news");
    assert!(sig.handshake_complete);
    assert_eq!(sig.groups, vec!["alerts".to_string()]);

    let sig_state = MockHibernatingState::new();
    let sig_hub = SignalrWsHub::new(&sig_state);
    let sig_sock = MockHibernatingSocket::new("sig-1");
    sig_hub
        .accept_with_attachment(&sig_sock, &["alerts"], &sig)
        .expect("accept signalr socket");
    let sent = broadcast_signalr_group(&sig_hub, "alerts", "{\"type\":1}\x1e")
        .expect("broadcast signalr");
    assert_eq!(sent, 1);
    assert_eq!(sig_sock.sent_texts(), vec!["{\"type\":1}\x1e".to_string()]);
}

proptest! {
    #[test]
    fn prop_connect_ws_attachment_roundtrips_within_limit(
        procedure in "[a-zA-Z0-9./_-]{1,64}",
        codec_name in "[a-zA-Z0-9/+.-]{1,32}",
        header_key in "[a-z0-9-]{1,16}",
        header_val in "[a-zA-Z0-9_ -]{0,32}",
    ) {
        let state = MockHibernatingState::new();
        let hub = HibernatingWsHub::<_, ConnectWsAttachment>::new(&state);
        let socket = MockHibernatingSocket::new("prop-sock");
        let attachment = ConnectWsAttachment {
            procedure,
            protocol: ProtocolKind::Connect,
            codec_name,
            compression: None,
            headers: vec![(header_key, header_val)],
        };

        hub.accept_with_attachment(&socket, &["prop"], &attachment)
            .expect("fits within default 2048 byte limit");
        let restored = hub.attachment(&socket).expect("decode succeeds");
        prop_assert_eq!(restored, Some(attachment));
    }

    #[test]
    fn prop_oversized_save_preserves_previous_attachment(
        initial_id in "[a-z0-9]{1,16}",
        oversized_len in 256usize..512usize,
    ) {
        let state = MockHibernatingState::new();
        let hub = HibernatingWsHub::<_, ConnectWsAttachment>::with_config(
            &state,
            HibernationConfig::new().with_max_attachment_bytes(160),
        );
        let socket = MockHibernatingSocket::new("prop-bound");

        let initial = ConnectWsAttachment {
            procedure: "/p".to_string(),
            protocol: ProtocolKind::Connect,
            codec_name: "json".to_string(),
            compression: None,
            headers: vec![("x-id".to_string(), initial_id)],
        };
        hub.accept_with_attachment(&socket, &["prop"], &initial)
            .expect("initial fits");

        let oversized = ConnectWsAttachment {
            procedure: "/p".to_string(),
            protocol: ProtocolKind::Connect,
            codec_name: "json".to_string(),
            compression: None,
            headers: vec![("x-big".to_string(), "x".repeat(oversized_len))],
        };
        let err = hub.save_attachment(&socket, &oversized);
        let is_too_large = matches!(err, Err(HibernationError::AttachmentTooLarge { .. }));
        prop_assert!(is_too_large);

        // Law L2: previous valid attachment remains unchanged.
        let restored = hub.attachment(&socket).expect("decode succeeds");
        prop_assert_eq!(restored, Some(initial));
    }

    #[test]
    fn prop_bookmark_header_propagates_exact_token(
        token in "[a-zA-Z0-9_-]{4,48}",
    ) {
        let mw = D1SessionMiddleware::new(D1SessionConfig::default());
        let ctx = Ctx::host();
        let mut headers = SimpleHeaders::new();
        headers.insert(SimpleHeader::custom("x-d1-bookmark"), vec![token.clone()]);
        let mut req = SimpleIncomingRequest::builder()
            .with_proto(Proto::HTTP11)
            .with_method(SimpleMethod::GET)
            .with_parsed_url("/check")
            .with_headers(headers)
            .build()
            .expect("valid request");

        let _action = futures_lite::future::block_on(mw.on_request(&ctx, &mut req));
        let state = ctx
            .get::<D1BookmarkState>()
            .expect("bookmark state present");
        prop_assert_eq!(state.incoming_bookmark(), Some(token.as_str()));
        prop_assert_eq!(state.session_constraint(), token.as_str());
    }
}
