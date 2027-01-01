//! Acceptance scenarios for Story 04: Cloudflare Extensions, Hibernation, and D1 Sessions.

use std::sync::Arc;

use foundation_cloudflare_ext::d1_sessions::{
    ActiveD1Session, D1Binding, D1SessionConfig, D1SessionMiddleware,
};
use foundation_cloudflare_ext::hibernation::{ConnectWsAttachment, ProtocolKind};
use foundation_cloudflare_ext::signalr::SignalrAttachment;
use foundation_context::Ctx;
use foundation_http::shared::app::HttpApp;
use foundation_http::shared::serve::{respond_to_buffer, ConnectionResult, ServeWriter, ServeWriterFactory};
use foundation_http::wasm::serve_writer::handle_request;
use foundation_netio::shared::http::{
    Proto, SimpleHeader, SimpleHeaders, SimpleIncomingRequest, SimpleMethod,
};

use crate::infra::drivers::NativeCloudflareExtDriver;
use crate::infra::dsl::CloudflareExtDsl;
use crate::infra::stubs::D1BindingStub;

/// Scenario: Hub serializes and restores typed socket attachment on wake.
pub fn scenario_hub_serializes_and_restores_typed_socket_attachment_on_wake() {
    let mut dsl = CloudflareExtDsl::new(NativeCloudflareExtDriver::new());
    let expected = ConnectWsAttachment {
        procedure: "/demo.v1.EchoService/BidiStream".to_string(),
        protocol: ProtocolKind::Connect,
        codec_name: "proto".to_string(),
        compression: None,
        headers: vec![("x-tenant".to_string(), "acme".to_string())],
    };

    dsl.when_accepting_connect_socket(&["connect", "tenant:acme"], &expected);
    dsl.when_waking_and_reading_attachment();

    dsl.then_connect_attachment_equals(&expected);
}

/// Scenario: Hub rejects an attachment that exceeds the configured byte limit.
pub fn scenario_hub_rejects_oversized_attachment_and_keeps_previous() {
    let mut dsl = CloudflareExtDsl::new(NativeCloudflareExtDriver::new());
    dsl.given_max_attachment_bytes(160);

    let valid = ConnectWsAttachment {
        procedure: "/demo.v1.Echo/Ping".to_string(),
        protocol: ProtocolKind::Connect,
        codec_name: "json".to_string(),
        compression: None,
        headers: vec![],
    };
    dsl.given_accepted_connect_socket(&["connect"], &valid);

    let oversized = ConnectWsAttachment {
        procedure: "/demo.v1.Echo/Ping".to_string(),
        protocol: ProtocolKind::Connect,
        codec_name: "json".to_string(),
        compression: None,
        headers: vec![("x-large".to_string(), "a".repeat(512))],
    };
    dsl.when_saving_connect_attachment(&oversized);
    dsl.then_attachment_rejected_as_too_large(160);

    // Previous valid attachment remains intact.
    dsl.when_waking_and_reading_attachment();
    dsl.then_connect_attachment_equals(&valid);
}

/// Scenario: Hub reports a typed error on corrupt attachment bytes.
pub fn scenario_hub_reports_typed_error_on_corrupt_attachment_bytes() {
    let mut dsl = CloudflareExtDsl::new(NativeCloudflareExtDriver::new());
    dsl.given_corrupt_socket_attachment(b"{not-valid-json");

    dsl.when_waking_and_reading_attachment();

    dsl.then_attachment_decode_failed();
}

/// Scenario: Hub configures auto-response request and response pair.
pub fn scenario_hub_configures_auto_response_pair() {
    let mut dsl = CloudflareExtDsl::new(NativeCloudflareExtDriver::new());

    dsl.when_configuring_auto_response("ping", "pong");
    dsl.then_auto_response_recorded("ping", "pong");

    dsl.when_receiving_edge_frame("ping");
    dsl.then_edge_reply_is(Some("pong"));

    dsl.when_receiving_edge_frame("hello");
    dsl.then_edge_reply_is(None);
}

/// Scenario: `ConnectWsAttachment` survives hibernation round-trip.
pub fn scenario_connect_ws_attachment_survives_hibernation_round_trip() {
    let mut dsl = CloudflareExtDsl::new(NativeCloudflareExtDriver::new());
    let attachment = ConnectWsAttachment {
        procedure: "/chat.v1.RoomService/Subscribe".to_string(),
        protocol: ProtocolKind::Connect,
        codec_name: "json".to_string(),
        compression: Some("gzip".to_string()),
        headers: vec![
            ("authorization".to_string(), "Bearer tok".to_string()),
            ("x-room".to_string(), "general".to_string()),
        ],
    };

    dsl.when_accepting_connect_socket(&["room:general"], &attachment);
    dsl.when_waking_and_reading_attachment();

    dsl.then_connect_attachment_equals(&attachment);
}

/// Scenario: `SignalR` handshake state survives hibernation eviction.
pub fn scenario_signalr_attachment_survives_hibernation() {
    let mut dsl = CloudflareExtDsl::new(NativeCloudflareExtDriver::new());
    let attachment = SignalrAttachment {
        connection_id: "conn-42".to_string(),
        protocol: "json".to_string(),
        protocol_version: 1,
        handshake_complete: true,
        groups: vec!["lobby".to_string(), "alerts".to_string()],
        user_id: Some("user-7".to_string()),
    };

    dsl.when_roundtripping_signalr_attachment(&attachment);
    dsl.then_signalr_attachment_equals(&attachment);
}

/// Scenario: First write without a bookmark returns a new session bookmark header.
pub fn scenario_first_write_without_bookmark_returns_new_session_bookmark() {
    let mut dsl = CloudflareExtDsl::new(NativeCloudflareExtDriver::new());

    dsl.when_sending_d1_request(None, &["INSERT INTO items VALUES (1)"]);

    dsl.then_d1_session_active();
    dsl.then_d1_opened_with("first-unconstrained");
    let bookmark = dsl.then_response_bookmark_present();
    assert!(bookmark.starts_with("bm-"));
}

/// Scenario: Follow-up request resumes the D1 session from the supplied bookmark.
pub fn scenario_follow_up_request_resumes_d1_session_from_bookmark() {
    let mut dsl = CloudflareExtDsl::new(NativeCloudflareExtDriver::new());

    dsl.when_sending_d1_request(None, &["INSERT INTO items VALUES (1)"]);
    let bookmark = dsl.then_response_bookmark_present();

    dsl.when_sending_d1_request(Some(&bookmark), &[]);
    dsl.then_d1_session_active();
    dsl.then_d1_opened_with(&bookmark);
    let returned = dsl.then_response_bookmark_present();
    assert_eq!(returned, bookmark);
}

/// Scenario: D1 session middleware passes through when no D1 binding exists.
pub fn scenario_d1_middleware_passes_through_without_binding() {
    let mut dsl = CloudflareExtDsl::new(NativeCloudflareExtDriver::new());
    dsl.given_d1_binding_absent();

    dsl.when_sending_d1_request(None, &[]);

    dsl.then_d1_session_absent();
    dsl.then_response_bookmark_absent();
}

/// Scenario: Session batch executes all statements and advances the bookmark.
pub fn scenario_session_batch_executes_statements_and_advances_bookmark() {
    let mut dsl = CloudflareExtDsl::new(NativeCloudflareExtDriver::new());

    dsl.when_sending_d1_request(
        None,
        &[
            "INSERT INTO items VALUES (10)",
            "INSERT INTO items VALUES (20)",
        ],
    );

    dsl.then_batch_committed(2);
    let bookmark = dsl.then_response_bookmark_present();
    assert!(bookmark.starts_with("bm-"));
}

/// Scenario: Failed statement in a batch rolls back the entire batch.
pub fn scenario_failed_statement_in_batch_rolls_back_entire_batch() {
    let mut dsl = CloudflareExtDsl::new(NativeCloudflareExtDriver::new());

    dsl.when_sending_d1_request(
        None,
        &[
            "INSERT INTO items VALUES (10)",
            "FAIL invalid sql statement",
        ],
    );

    dsl.then_batch_failed_and_rolled_back();
    dsl.then_response_bookmark_absent();
}

struct D1ItemsWriter;

impl ServeWriterFactory for D1ItemsWriter {
    fn create(_ctx: &Ctx) -> Self {
        Self
    }
}

impl ServeWriter for D1ItemsWriter {
    fn serve_writer(
        &self,
        ctx: &Ctx,
        _req: SimpleIncomingRequest,
        mut writer: &mut dyn std::io::Write,
    ) -> ConnectionResult {
        let session = ctx
            .get::<ActiveD1Session>()
            .expect("D1SessionMiddleware must inject ActiveD1Session into Ctx");
        let opened_with = session.opened_with().to_string();
        let batch_res = futures_lite::future::block_on(
            session.batch(&["INSERT INTO items VALUES (42)".to_string()]),
        )
        .expect("D1 batch succeeds");
        let body = format!(
            "opened={opened_with};statements={}",
            batch_res.statements_run
        );
        respond_to_buffer::text(&mut writer, 200, &body).expect("write response");
        ConnectionResult::Keep
    }
}

/// Scenario: `D1SessionMiddleware` mounted on a real `HttpApp` propagates `x-d1-bookmark` end-to-end.
pub fn scenario_d1_session_middleware_end_to_end_on_http_app() {
    let stub = D1BindingStub::new();
    let mut app = HttpApp::new_writer();
    app.context()
        .insert(Arc::new(D1Binding::new(Arc::new(stub.clone()))));
    app.middleware(D1SessionMiddleware::new(D1SessionConfig::default()));
    app.route_writer::<D1ItemsWriter>(SimpleMethod::POST, "/api/items");

    // First request without a bookmark opens with default constraint and emits a bookmark header.
    let first_req = SimpleIncomingRequest::builder()
        .with_proto(Proto::HTTP11)
        .with_method(SimpleMethod::POST)
        .with_parsed_url("/api/items")
        .build()
        .expect("valid first request");
    let first_resp = handle_request(&app, first_req).expect("first HttpApp dispatch succeeds");
    assert_eq!(first_resp.status, 200);
    let first_body = String::from_utf8(first_resp.body.clone().unwrap_or_default())
        .expect("utf8 body");
    assert_eq!(first_body, "opened=first-unconstrained;statements=1");
    let first_bookmark = first_resp
        .headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("x-d1-bookmark"))
        .map(|(_, v)| v.clone())
        .expect("first response must carry x-d1-bookmark header");
    assert_eq!(first_bookmark, "bm-1");

    // Follow-up request carries the bookmark header; HttpApp resumes the session and returns the new bookmark.
    let mut second_headers = SimpleHeaders::new();
    second_headers.insert(
        SimpleHeader::custom("x-d1-bookmark"),
        vec![first_bookmark.clone()],
    );
    let second_req = SimpleIncomingRequest::builder()
        .with_proto(Proto::HTTP11)
        .with_method(SimpleMethod::POST)
        .with_parsed_url("/api/items")
        .with_headers(second_headers)
        .build()
        .expect("valid second request");
    let second_resp = handle_request(&app, second_req).expect("second HttpApp dispatch succeeds");
    assert_eq!(second_resp.status, 200);
    let second_body = String::from_utf8(second_resp.body.clone().unwrap_or_default())
        .expect("utf8 body");
    assert_eq!(second_body, "opened=bm-1;statements=1");
    let second_bookmark = second_resp
        .headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("x-d1-bookmark"))
        .map(|(_, v)| v.clone())
        .expect("second response must carry updated x-d1-bookmark header");
    assert_eq!(second_bookmark, "bm-2");
    assert_eq!(
        stub.opened_constraints(),
        vec!["first-unconstrained".to_string(), "bm-1".to_string()]
    );
}
