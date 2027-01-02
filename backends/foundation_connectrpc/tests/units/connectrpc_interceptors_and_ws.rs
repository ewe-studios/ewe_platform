//! Unit tests for Story 02: `HooksInterceptor`, `FrameMiddleware`/`TypedMiddleware`
//! header propagation, `0x04` WebSocket metadata framing + `ConnectRpcServeWs::handle_frame`,
//! typed `ErrorDetail`, and `PoolConfig` / `H2Pool` clock-driven idle eviction.

#[path = "../infra/mod.rs"]
mod infra;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use buffa::encoding::{decode_varint, encode_varint, skip_field, Tag, WireType};
use buffa::{DecodeContext, DecodeError, DefaultInstance, EncodeSink, Message, SizeCache};
use bytes::{Buf, Bytes};
use foundation_connectrpc::shared::context::{CancelSignal, Peer, RpcCtx, Spec, StreamType};
use foundation_connectrpc::shared::interceptor::{
    CallLifecycleHooks, HooksInterceptor, Interceptor, StreamCall, StreamingHandlerFunc, UnaryCall,
    UnaryFunc, UnaryReply,
};
use foundation_connectrpc::shared::router::ws::{
    decode_ws_metadata, encode_ws_metadata, headers_to_pairs, is_ws_metadata_frame,
    pairs_to_headers, ConnectWsAttachment, WsMetadataFrame, WS_METADATA_FLAG,
};
use foundation_connectrpc::shared::transport::{
    Frame, HandlerConn, MessageSink, MessageSource, PipeHandlerConn, ProtocolKind, Transport,
    TypedMiddleware,
};
use foundation_connectrpc::{
    Client, ClientOptions, Code, ConnectError, ConnectResult, ConnectRpcServeWs,
    ConnectRpcWsConfig, ErrorDetail, H2Pool, HandlerOptions, JsonCodec, PoolConfig, Request,
    Response, Router,
};
use foundation_context::Ctx;
use foundation_core::valtron::{valtron_test, SimulatedClock};
use foundation_netio::shared::http::{SimpleHeader, SimpleHeaders};

use infra::fixtures::H2ServerFixture;
use infra::helpers::{echo_codecs, EchoMsg, RecordingFrameMiddleware, RecordingTypedMiddleware};
use infra::utils::{header_value, test_ctx};

// ── Minimal buffa::Message for ErrorDetail::from_message / decode tests ───────

#[derive(Clone, Default, PartialEq, Debug)]
struct RetryInfoMsg {
    seconds: i32,
    reason: String,
}

impl DefaultInstance for RetryInfoMsg {
    fn default_instance() -> &'static Self {
        static INST: std::sync::OnceLock<RetryInfoMsg> = std::sync::OnceLock::new();
        INST.get_or_init(RetryInfoMsg::default)
    }
}

impl Message for RetryInfoMsg {
    fn compute_size(&self, _c: &mut SizeCache) -> u32 {
        let mut size = 0usize;
        size += 1 + buffa::types::int32_encoded_len(self.seconds);
        size += 1 + buffa::types::string_encoded_len(&self.reason);
        size as u32
    }

    fn write_to(&self, _c: &mut SizeCache, buf: &mut impl EncodeSink) {
        Tag::new(1, WireType::Varint).encode(buf);
        encode_varint(self.seconds as u64, buf);
        Tag::new(2, WireType::LengthDelimited).encode(buf);
        encode_varint(self.reason.len() as u64, buf);
        buf.put_slice(self.reason.as_bytes());
    }

    fn merge_field(
        &mut self,
        tag: Tag,
        buf: &mut impl Buf,
        _c: DecodeContext<'_>,
    ) -> Result<(), DecodeError> {
        match tag.field_number() {
            1 => {
                self.seconds = decode_varint(buf)? as i32;
                Ok(())
            }
            2 => {
                let len = decode_varint(buf)? as usize;
                let mut bytes = vec![0u8; len];
                buf.copy_to_slice(&mut bytes);
                self.reason = String::from_utf8(bytes).map_err(|_| DecodeError::InvalidUtf8)?;
                Ok(())
            }
            _ => skip_field(tag, buf),
        }
    }

    fn clear(&mut self) {
        *self = Self::default();
    }
}

// ── HooksInterceptor unit tests ───────────────────────────────────────────────

struct ClockRecordingHooks {
    events: Arc<Mutex<Vec<(String, Duration)>>>,
}

impl CallLifecycleHooks for ClockRecordingHooks {
    fn on_start(&self, _ctx: &RpcCtx, spec: &Spec) {
        self.events
            .lock()
            .expect("lock")
            .push((format!("start:{:?}", spec.stream_type), Duration::ZERO));
    }

    fn on_success(&self, _ctx: &RpcCtx, spec: &Spec, duration: Duration) {
        self.events
            .lock()
            .expect("lock")
            .push((format!("success:{:?}", spec.stream_type), duration));
    }

    fn on_error(&self, _ctx: &RpcCtx, spec: &Spec, err: &ConnectError, duration: Duration) {
        self.events.lock().expect("lock").push((
            format!("error:{:?}:{}", spec.stream_type, err.code()),
            duration,
        ));
    }

    fn on_finish(&self, _ctx: &RpcCtx, spec: &Spec, duration: Duration) {
        self.events
            .lock()
            .expect("lock")
            .push((format!("finish:{:?}", spec.stream_type), duration));
    }
}

#[valtron_test]
async fn hooks_interceptor_measures_duration_and_reports_errors() {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let ctx = RpcCtx::client(Ctx::fixed(clock.clone()));
    let events = Arc::new(Mutex::new(Vec::new()));
    let interceptor = HooksInterceptor::new(Arc::new(ClockRecordingHooks {
        events: Arc::clone(&events),
    }));

    // Success path
    let clock_ok = Arc::clone(&clock);
    let ok_next: UnaryFunc = Arc::new(move |_ctx, call| {
        let clock = Arc::clone(&clock_ok);
        Box::pin(async move {
            clock.advance(Duration::from_millis(42));
            Ok(UnaryReply {
                headers: SimpleHeaders::new(),
                trailers: SimpleHeaders::new(),
                frame: call.frame,
            })
        })
    });
    let wrapped_ok = interceptor.wrap_unary(ok_next);
    wrapped_ok(
        ctx.clone(),
        UnaryCall {
            headers: SimpleHeaders::new(),
            codec_name: "json".to_string(),
            frame: Bytes::from_static(b"{}"),
        },
    )
    .await
    .expect("ok call");

    // Error path
    let clock_err = Arc::clone(&clock);
    let err_next: UnaryFunc = Arc::new(move |_ctx, _call| {
        let clock = Arc::clone(&clock_err);
        Box::pin(async move {
            clock.advance(Duration::from_millis(7));
            Err(ConnectError::permission_denied("denied").into())
        })
    });
    let wrapped_err = interceptor.wrap_unary(err_next);
    let err = match wrapped_err(
        ctx.clone(),
        UnaryCall {
            headers: SimpleHeaders::new(),
            codec_name: "json".to_string(),
            frame: Bytes::new(),
        },
    )
    .await
    {
        Ok(_) => panic!("expected error"),
        Err(e) => e,
    };
    assert_eq!(err.current_context().code(), Code::PermissionDenied);

    let recorded = events.lock().expect("lock").clone();
    assert_eq!(
        recorded,
        vec![
            ("start:Unary".to_string(), Duration::ZERO),
            ("success:Unary".to_string(), Duration::from_millis(42)),
            ("finish:Unary".to_string(), Duration::from_millis(42)),
            ("start:Unary".to_string(), Duration::ZERO),
            (
                "error:Unary:permission_denied".to_string(),
                Duration::from_millis(7)
            ),
            ("finish:Unary".to_string(), Duration::from_millis(7)),
        ]
    );
}

#[valtron_test]
async fn hooks_interceptor_wraps_streaming_handler() {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let ctx = RpcCtx::client(Ctx::fixed(clock.clone()));
    let events = Arc::new(Mutex::new(Vec::new()));
    let interceptor = HooksInterceptor::new(Arc::new(ClockRecordingHooks {
        events: Arc::clone(&events),
    }));

    let (conn, _ends) = PipeHandlerConn::with_defaults(
        Spec {
            stream_type: StreamType::BidiStream,
            procedure: "/demo.Svc/Bidi".to_string(),
            is_client: false,
            idempotency: foundation_connectrpc::IdempotencyLevel::Unknown,
        },
        Peer::empty(),
        SimpleHeaders::new(),
        CancelSignal::new(),
    );

    let next: StreamingHandlerFunc = Arc::new(move |_ctx: RpcCtx, _call: StreamCall| {
        let clock = Arc::clone(&clock);
        Box::pin(async move {
            clock.advance(Duration::from_millis(15));
            Ok(())
        })
    });
    let wrapped = interceptor.wrap_streaming_handler(next);
    wrapped(
        ctx,
        StreamCall {
            codec_name: "json".to_string(),
            conn: Box::new(conn),
        },
    )
    .await
    .expect("streaming handler ok");

    let recorded = events.lock().expect("lock").clone();
    assert_eq!(recorded.len(), 3);
    assert_eq!(recorded[1].1, Duration::from_millis(15));
}

// ── MessageSink / MessageSource FrameMiddleware & TypedMiddleware unit tests ─

struct RejectingTypedMiddleware;

impl TypedMiddleware<EchoMsg> for RejectingTypedMiddleware {
    fn on_send(&self, msg: &EchoMsg) -> ConnectResult<()> {
        if msg.text == "forbidden" {
            return Err(ConnectError::invalid_argument("forbidden message").into());
        }
        Ok(())
    }
}

#[valtron_test]
async fn message_sink_and_source_pass_real_headers_to_frame_middleware() {
    let mut req_headers = SimpleHeaders::new();
    req_headers.insert(SimpleHeader::custom("x-req-id"), vec!["req-42".to_string()]);

    let (conn, ends) = PipeHandlerConn::with_defaults(
        Spec::empty(false),
        Peer::empty(),
        req_headers.clone(),
        CancelSignal::new(),
    );
    let (rx, tx) = Box::new(conn).split();

    let frame_mw = Arc::new(RecordingFrameMiddleware::new());
    let typed_mw = Arc::new(RecordingTypedMiddleware::new("mut"));

    let mut source = MessageSource::new(rx, Arc::new(JsonCodec), req_headers)
        .with_frame_middleware(frame_mw.clone())
        .with_typed_middleware(typed_mw.clone());

    let mut sink = MessageSink::new(tx, Arc::new(JsonCodec))
        .with_frame_middleware(frame_mw.clone())
        .with_typed_middleware(Arc::new(RejectingTypedMiddleware));

    let mut resp_headers = SimpleHeaders::new();
    resp_headers.insert(
        SimpleHeader::custom("x-resp-id"),
        vec!["resp-99".to_string()],
    );
    sink.set_headers(resp_headers).await.expect("set headers");

    // Validation failure in TypedMiddleware::on_send aborts before send.
    let err = sink
        .send(EchoMsg::new("forbidden"))
        .await
        .expect_err("reject forbidden");
    assert_eq!(err.current_context().code(), Code::InvalidArgument);

    // Valid send passes real response headers to FrameMiddleware::on_send.
    sink.send(EchoMsg::new("ok")).await.expect("send ok");
    let out_frame = ends.response_rx.receive().await.expect("response frame");
    assert!(matches!(out_frame, Frame::Message(_)));

    // Inbound message passes real request headers to FrameMiddleware::on_receive.
    ends.request_tx
        .send(Frame::Message(Bytes::from_static(br#"{"text":"hi"}"#)))
        .await
        .expect("feed request");
    let msg = source.receive().await.expect("receive").expect("some");
    assert_eq!(msg.text, "mut:hi");

    assert_eq!(
        header_value(&frame_mw.send_headers.lock().expect("lock")[0], "x-resp-id").as_deref(),
        Some("resp-99")
    );
    assert_eq!(
        header_value(
            &frame_mw.receive_headers.lock().expect("lock")[0],
            "x-req-id"
        )
        .as_deref(),
        Some("req-42")
    );
}

// ── 0x04 WebSocket metadata framing & ConnectRpcServeWs::handle_frame ─────────

#[test]
fn ws_metadata_frame_round_trip_and_error_cases() {
    let mut headers = SimpleHeaders::new();
    headers.insert(SimpleHeader::CONTENT_TYPE, vec!["application/json".to_string()]);
    headers.insert(SimpleHeader::custom("x-trace"), vec!["abc".to_string()]);

    let meta = WsMetadataFrame {
        method: Some("POST".to_string()),
        path: Some("/demo.Svc/Echo".to_string()),
        status: Some(200),
        headers: headers_to_pairs(&headers),
        trailers: vec![("grpc-status".to_string(), "0".to_string())],
        end_stream: true,
    };

    let encoded = encode_ws_metadata(&meta).expect("encode");
    assert_eq!(encoded[0], WS_METADATA_FLAG);
    assert!(is_ws_metadata_frame(&encoded));

    let decoded = decode_ws_metadata(&encoded).expect("decode");
    assert_eq!(decoded, meta);

    let restored_headers = pairs_to_headers(&decoded.headers);
    assert_eq!(
        restored_headers
            .get(&SimpleHeader::CONTENT_TYPE)
            .and_then(|v| v.first())
            .map(String::as_str),
        Some("application/json")
    );

    // Negative cases: truncated, wrong flag, malformed JSON.
    assert!(decode_ws_metadata(&[0x04, 0, 0]).is_err());
    assert!(decode_ws_metadata(&[0x00, 0, 0, 0, 2, b'{', b'}']).is_err());
    assert!(decode_ws_metadata(&[0x04, 0, 0, 0, 10, b'{', b'}']).is_err());
    assert!(decode_ws_metadata(&[0x04, 0, 0, 0, 3, b'n', b'o', b'!']).is_err());
}

#[valtron_test]
async fn connect_rpc_serve_ws_handle_frame_dispatches_hibernated_session() {
    let mut router = Router::new();
    router.unary(
        "/demo.Svc/Echo",
        echo_codecs(),
        |_ctx: RpcCtx, req: Request<EchoMsg>| async move {
            Ok(Response::new(EchoMsg::new(format!("do:{}", req.msg.text))))
        },
        HandlerOptions::new(),
    );
    let serve_ws = ConnectRpcServeWs::new(router.into_handler());

    let mut attachment = ConnectWsAttachment {
        procedure: "/demo.Svc/Echo".to_string(),
        protocol: ProtocolKind::Connect,
        codec_name: "json".to_string(),
        compression: None,
        headers: Vec::new(),
    };

    // Update attachment via 0x04 metadata frame.
    let meta = encode_ws_metadata(&WsMetadataFrame {
        path: Some("/demo.Svc/Echo".to_string()),
        headers: vec![("content-type".to_string(), "application/json".to_string())],
        ..WsMetadataFrame::default()
    })
    .expect("encode meta");
    let meta_reply = serve_ws
        .handle_frame(Ctx::host(), &mut attachment, &meta)
        .await
        .expect("meta handled");
    assert!(meta_reply.is_empty());
    assert_eq!(attachment.headers.len(), 1);

    // Dispatch data frame using the restored attachment.
    let frames = serve_ws
        .handle_frame(Ctx::host(), &mut attachment, br#"{"text":"wake"}"#)
        .await
        .expect("data handled");
    assert_eq!(frames.len(), 3, "expected head 0x04, body, end 0x04");
    let head = decode_ws_metadata(&frames[0]).expect("head meta");
    assert_eq!(head.status, Some(200));
    let body: EchoMsg = serde_json::from_slice(&frames[1]).expect("body json");
    assert_eq!(body.text, "do:wake");
    let end = decode_ws_metadata(&frames[2]).expect("end meta");
    assert!(end.end_stream);
}

// ── Typed ErrorDetail unit tests (proto + JSON) ───────────────────────────────

#[test]
fn error_detail_proto_and_json_round_trip() {
    let proto_msg = RetryInfoMsg {
        seconds: 12,
        reason: "rate_limited".to_string(),
        ..RetryInfoMsg::default()
    };

    let detail = ErrorDetail::from_message("type.googleapis.com/demo.RetryInfo", &proto_msg)
        .expect("from_message");
    assert_eq!(detail.type_url(), "type.googleapis.com/demo.RetryInfo");
    assert_eq!(detail.type_name(), "demo.RetryInfo");
    let decoded: RetryInfoMsg = detail.decode().expect("decode");
    assert_eq!(decoded, proto_msg);

    let proto_alias = ErrorDetail::from_proto("type.googleapis.com/demo.RetryInfo", &proto_msg)
        .expect("from_proto");
    let decoded_alias: RetryInfoMsg = proto_alias.decode_proto().expect("decode_proto");
    assert_eq!(decoded_alias, proto_msg);

    let bad_json = ErrorDetail::from_raw("type.googleapis.com/demo.Bad", b"not-json".to_vec());
    let err = bad_json
        .decode_json::<EchoMsg>()
        .expect_err("invalid json must fail");
    assert_eq!(err.current_context().code(), Code::InvalidArgument);
}

// ── PoolConfig & H2Pool clock-driven idle eviction unit tests ─────────────────

#[test]
fn pool_config_builders_enforce_minimums() {
    let cfg = PoolConfig::new()
        .with_max_connections_per_host(0)
        .with_max_concurrent_streams(0)
        .with_idle_timeout(Duration::from_secs(5))
        .with_acquire_timeout(Duration::from_secs(2))
        .with_poll_delay(Duration::from_millis(5));
    assert_eq!(cfg.max_connections_per_host, 1);
    assert_eq!(cfg.max_concurrent_streams, 1);
    assert_eq!(cfg.idle_timeout, Duration::from_secs(5));
    assert_eq!(cfg.acquire_timeout, Duration::from_secs(2));
    assert_eq!(cfg.poll_delay, Duration::from_millis(5));
}

#[test]
fn connect_rpc_ws_config_defaults_and_builders() {
    let default_cfg = ConnectRpcWsConfig::default();
    assert_eq!(default_cfg.max_frame_bytes, 16 * 1024 * 1024);
    assert_eq!(default_cfg.read_fallback_interval, Duration::from_millis(10));

    let custom = ConnectRpcWsConfig::new()
        .with_max_frame_bytes(4096)
        .with_read_fallback_interval(Duration::from_millis(25));
    let serve_ws = ConnectRpcServeWs::new(Router::new().into_handler()).with_config(custom.clone());
    assert_eq!(serve_ws.config(), &custom);
}

#[valtron_test]
async fn h2_pool_evicts_idle_connections_on_simulated_clock() {
    let mut router = Router::new();
    router.unary(
        "/demo.Pool/Echo",
        echo_codecs(),
        |_ctx: RpcCtx, req: Request<EchoMsg>| async move { Ok(Response::new(req.msg)) },
        HandlerOptions::new(),
    );
    let server = H2ServerFixture::start(router.into_handler(), &["/demo.Pool/Echo"]);

    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let pool = Arc::new(H2Pool::new(
        PoolConfig::new().with_idle_timeout(Duration::from_secs(10)),
        Ctx::fixed(clock.clone()),
    ));

    let client = Client::new(
        pool.clone() as Arc<dyn Transport>,
        &format!("http://{}/demo.Pool/Echo", server.addr),
        echo_codecs(),
        ClientOptions::new().with_codec("json"),
    )
    .expect("client");

    let resp = client
        .unary(test_ctx(), Request::new(EchoMsg::new("keepalive")))
        .await
        .expect("unary ok");
    assert_eq!(resp.msg.text, "keepalive");
    assert_eq!(pool.active_connections(), 1);

    // Before idle_timeout: connection stays pooled.
    clock.advance(Duration::from_secs(5));
    assert_eq!(pool.evict_idle(), 0);
    assert_eq!(pool.active_connections(), 1);

    // Past idle_timeout: connection is evicted.
    clock.advance(Duration::from_secs(6));
    assert_eq!(pool.evict_idle(), 1);
    assert_eq!(pool.active_connections(), 0);
}
