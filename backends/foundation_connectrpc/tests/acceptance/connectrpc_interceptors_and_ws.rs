//! Executable specification for Story 02: ConnectRPC interceptors, facade middleware,
//! ConnectRPC over WebSocket (`0x04` metadata + `ConnectWsAttachment`), typed `ErrorDetail`,
//! `H2Pool` / `H3Pool`, `generate!` filter strictness, and `ConnectRpcServeH3` re-export.

#[path = "../infra/mod.rs"]
mod infra;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use foundation_connectrpc::shared::router::ws::decode_ws_metadata;
use foundation_connectrpc::shared::transport::Transport;
use foundation_connectrpc::{
    Client, ClientOptions, Code, ConnectRpcServeWs, ConnectWsAttachment, ErrorDetail, H1Transport,
    H2Pool, H2Transport, HandlerOptions, HooksInterceptor, IdempotencyLevel, PoolConfig,
    ProtocolKind, Request, RequestStream, Response, Router, RpcCtx, WsTransport,
};
use foundation_context::Ctx;
use foundation_core::valtron::valtron_test;
use foundation_netio::shared::http::SimpleHeader;
use foundation_netio::HttpClientBuilder;
use futures::StreamExt;

use infra::fixtures::{H1ServerFixture, H2ServerFixture, WsServerFixture};
use infra::helpers::{
    echo_codecs, EchoMsg, HeaderInjectingInterceptor, RecordingFrameMiddleware, RecordingHooks,
    RecordingTypedMiddleware,
};
use infra::utils::{header_value, test_ctx};

const ECHO_PROC: &str = "/story02.EchoService/Echo";
const BIDI_PROC: &str = "/story02.EchoService/Bidi";

mod h1 {
    use super::*;

    /// Idempotent GET unary call invokes client interceptors before transport open.
    #[valtron_test]
    async fn get_unary_runs_interceptors() {
        let seen_header = Arc::new(Mutex::new(None::<String>));
        let seen_clone = Arc::clone(&seen_header);

        let mut router = Router::new();
        router.unary(
            ECHO_PROC,
            echo_codecs(),
            move |_ctx: RpcCtx, req: Request<EchoMsg>| {
                let seen = Arc::clone(&seen_clone);
                async move {
                    *seen.lock().expect("lock") = header_value(req.headers(), "x-get-interceptor");
                    Ok(Response::new(EchoMsg::new(format!("get:{}", req.msg.text))))
                }
            },
            HandlerOptions::new().with_idempotency(IdempotencyLevel::NoSideEffects),
        );

        let server = H1ServerFixture::start(router.into_handler(), &[ECHO_PROC]);
        let interceptor = Arc::new(HeaderInjectingInterceptor::new(
            "x-get-interceptor",
            "applied",
        ));

        let transport: Arc<dyn Transport> =
            Arc::new(H1Transport::new(HttpClientBuilder::new().build()));
        let client = Client::new(
            transport,
            &format!("http://{}{}", server.addr, ECHO_PROC),
            echo_codecs(),
            ClientOptions::new()
                .with_codec("json")
                .with_idempotency(IdempotencyLevel::NoSideEffects)
                .with_http_get()
                .with_interceptor(interceptor.clone()),
        )
        .expect("build client");

        let resp = client
            .unary(test_ctx(), Request::new(EchoMsg::new("hello")))
            .await
            .expect("GET unary call succeeds");

        assert_eq!(resp.msg.text, "get:hello");
        assert_eq!(
            interceptor.unary_calls.lock().expect("lock").len(),
            1,
            "client unary interceptor must execute on GET"
        );
        assert_eq!(
            seen_header.lock().expect("lock").as_deref(),
            Some("applied"),
            "header injected by interceptor must reach the server on GET"
        );
    }
}

mod h2 {
    use super::*;

    /// Async `bidi_stream` invokes streaming client interceptors.
    #[valtron_test]
    async fn async_bidi_stream_runs_interceptors() {
        let seen_header = Arc::new(Mutex::new(None::<String>));
        let seen_clone = Arc::clone(&seen_header);

        let mut router = Router::new();
        router.bidi_stream(
            BIDI_PROC,
            echo_codecs(),
            move |ctx: RpcCtx, reqs: RequestStream<EchoMsg>| {
                let seen = Arc::clone(&seen_clone);
                async move {
                    *seen.lock().expect("lock") =
                        header_value(&ctx.request.headers, "x-bidi-interceptor");
                    let out = reqs.map(|item| {
                        let msg = item?;
                        Ok(EchoMsg::new(format!("bidi:{}", msg.text)))
                    });
                    Ok(out)
                }
            },
            HandlerOptions::new(),
        );

        let server = H2ServerFixture::start(router.into_handler(), &[BIDI_PROC]);
        let interceptor = Arc::new(HeaderInjectingInterceptor::new(
            "x-bidi-interceptor",
            "bidi-ok",
        ));

        let transport: Arc<dyn Transport> = Arc::new(H2Transport::new());
        let client = Client::new(
            transport,
            &format!("http://{}{}", server.addr, BIDI_PROC),
            echo_codecs(),
            ClientOptions::new()
                .with_grpc()
                .with_codec("json")
                .with_interceptor(interceptor.clone()),
        )
        .expect("build bidi client");

        let mut stream = client.bidi_stream(test_ctx()).await.expect("open bidi");
        stream.send(&EchoMsg::new("one")).await.expect("send");
        stream.close_request().await.expect("close request");
        let reply = stream.receive().await.expect("receive").expect("item");
        assert_eq!(reply.text, "bidi:one");
        assert_eq!(
            interceptor
                .streaming_client_calls
                .lock()
                .expect("lock")
                .len(),
            1,
            "streaming client interceptor must run on bidi_stream"
        );
        assert_eq!(
            seen_header.lock().expect("lock").as_deref(),
            Some("bidi-ok"),
            "header injected by streaming client interceptor must reach the server"
        );
    }

    /// `HooksInterceptor` triggers start and completion hooks across unary and streaming calls.
    #[valtron_test]
    async fn hooks_interceptor_tracks_lifecycle() {
        let mut router = Router::new();
        router.unary(
            ECHO_PROC,
            echo_codecs(),
            |_ctx: RpcCtx, req: Request<EchoMsg>| async move { Ok(Response::new(req.msg)) },
            HandlerOptions::new(),
        );
        router.bidi_stream(
            BIDI_PROC,
            echo_codecs(),
            |_ctx: RpcCtx, reqs: RequestStream<EchoMsg>| async move {
                Ok(reqs.map(|item| item.map(|m| EchoMsg::new(m.text))))
            },
            HandlerOptions::new(),
        );

        let server = H2ServerFixture::start(router.into_handler(), &[ECHO_PROC, BIDI_PROC]);
        let hooks = Arc::new(RecordingHooks::new());
        let interceptor = Arc::new(HooksInterceptor::new(hooks.clone()));

        let transport: Arc<dyn Transport> = Arc::new(H2Transport::new());
        let unary_client = Client::new(
            Arc::clone(&transport),
            &format!("http://{}{}", server.addr, ECHO_PROC),
            echo_codecs(),
            ClientOptions::new()
                .with_codec("json")
                .with_interceptor(interceptor.clone()),
        )
        .expect("unary client");
        let resp = unary_client
            .unary(test_ctx(), Request::new(EchoMsg::new("ping")))
            .await
            .expect("unary ok");
        assert_eq!(resp.msg.text, "ping");

        let bidi_client = Client::new(
            transport,
            &format!("http://{}{}", server.addr, BIDI_PROC),
            echo_codecs(),
            ClientOptions::new()
                .with_grpc()
                .with_codec("json")
                .with_interceptor(interceptor),
        )
        .expect("bidi client");
        let mut stream = bidi_client.bidi_stream(test_ctx()).await.expect("bidi ok");
        stream.send(&EchoMsg::new("s")).await.expect("send");
        stream.close_request().await.expect("close");
        let _ = stream.receive().await.expect("recv");

        let events = hooks.snapshot();
        assert!(
            events.iter().any(|e| e == "start:Unary"),
            "missing unary start: {events:?}"
        );
        assert!(
            events.iter().any(|e| e == "success:Unary"),
            "missing unary success: {events:?}"
        );
        assert!(
            events.iter().any(|e| e == "finish:Unary"),
            "missing unary finish: {events:?}"
        );
        assert!(
            events.iter().any(|e| e == "start:BidiStream"),
            "missing bidi start: {events:?}"
        );
        assert!(
            events.iter().any(|e| e == "finish:BidiStream"),
            "missing bidi finish: {events:?}"
        );
    }

    /// `TypedMiddleware` and `FrameMiddleware` execute with real headers on server and client.
    #[valtron_test]
    async fn typed_and_frame_middleware_receive_real_headers() {
        let server_frame_mw = Arc::new(RecordingFrameMiddleware::new());
        let server_req_typed = Arc::new(RecordingTypedMiddleware::new("srv"));
        let client_frame_mw = Arc::new(RecordingFrameMiddleware::new());
        let client_res_typed = Arc::new(RecordingTypedMiddleware::new("cli"));

        let mut router = Router::new().with_frame_middleware(server_frame_mw.clone());
        router
            .procedure_unary(
                ECHO_PROC,
                echo_codecs(),
                |_ctx: RpcCtx, req: Request<EchoMsg>| async move {
                    let mut resp = Response::new(req.msg);
                    resp.headers_mut()
                        .entry(SimpleHeader::custom("x-server-mw"))
                        .or_default()
                        .push("srv-hdr".to_string());
                    Ok(resp)
                },
                HandlerOptions::new(),
            )
            .with_typed_middleware(server_req_typed.clone())
            .register();

        let server = H2ServerFixture::start(router.into_handler(), &[ECHO_PROC]);
        let transport: Arc<dyn Transport> = Arc::new(H2Transport::new());
        let client = Client::new(
            transport,
            &format!("http://{}{}", server.addr, ECHO_PROC),
            echo_codecs(),
            ClientOptions::new()
                .with_codec("json")
                .with_frame_middleware(client_frame_mw.clone()),
        )
        .expect("client")
        .with_typed_response_middleware(client_res_typed.clone());

        let mut req = Request::new(EchoMsg::new("payload"));
        req.headers_mut()
            .entry(SimpleHeader::custom("x-client-mw"))
            .or_default()
            .push("cli-hdr".to_string());

        let resp = client.unary(test_ctx(), req).await.expect("unary ok");
        assert_eq!(resp.msg.text, "cli:srv:payload");

        let srv_recv = server_frame_mw.receive_headers.lock().expect("lock");
        assert!(
            srv_recv
                .iter()
                .any(|h| header_value(h, "x-client-mw").as_deref() == Some("cli-hdr")),
            "server FrameMiddleware::on_receive must observe real request headers"
        );

        let srv_send = server_frame_mw.send_headers.lock().expect("lock");
        assert!(
            srv_send
                .iter()
                .any(|h| header_value(h, "x-server-mw").as_deref() == Some("srv-hdr")),
            "server FrameMiddleware::on_send must observe real response headers"
        );

        let cli_send = client_frame_mw.send_headers.lock().expect("lock");
        assert!(
            cli_send
                .iter()
                .any(|h| header_value(h, "x-client-mw").as_deref() == Some("cli-hdr")),
            "client FrameMiddleware::on_send must observe real request headers"
        );

        let cli_recv = client_frame_mw.receive_headers.lock().expect("lock");
        assert!(
            cli_recv
                .iter()
                .any(|h| header_value(h, "x-server-mw").as_deref() == Some("srv-hdr")),
            "client FrameMiddleware::on_receive must observe real response headers"
        );
    }

    /// Structured `ErrorDetail` encodes and decodes with type URL preservation.
    #[test]
    fn typed_error_detail_round_trip() {
        let payload = EchoMsg::new("retry-after-5s");
        let detail = ErrorDetail::from_json("type.googleapis.com/demo.RetryInfo", &payload)
            .expect("encode json detail");
        assert_eq!(detail.type_url(), "type.googleapis.com/demo.RetryInfo");
        let decoded: EchoMsg = detail.decode_json().expect("decode json detail");
        assert_eq!(decoded, payload);
    }

    /// `H2Pool` reuses one H2 connection for concurrent streams up to the configured limit.
    #[valtron_test]
    async fn h2_pool_multiplexes_streams() {
        let mut router = Router::new();
        router.unary(
            ECHO_PROC,
            echo_codecs(),
            |_ctx: RpcCtx, req: Request<EchoMsg>| async move {
                Ok(Response::new(EchoMsg::new(format!("pool:{}", req.msg.text))))
            },
            HandlerOptions::new(),
        );

        let server = H2ServerFixture::start(router.into_handler(), &[ECHO_PROC]);
        let pool = Arc::new(H2Pool::new(
            PoolConfig::default()
                .with_max_connections_per_host(2)
                .with_max_concurrent_streams(16)
                .with_idle_timeout(Duration::from_secs(30)),
            Ctx::host(),
        ));

        let client = Client::new(
            pool.clone() as Arc<dyn Transport>,
            &format!("http://{}{}", server.addr, ECHO_PROC),
            echo_codecs(),
            ClientOptions::new().with_codec("json"),
        )
        .expect("build pooled client");

        let (r1, r2) = futures::future::join(
            client.unary(test_ctx(), Request::new(EchoMsg::new("a"))),
            client.unary(test_ctx(), Request::new(EchoMsg::new("b"))),
        )
        .await;

        assert_eq!(r1.expect("r1").msg.text, "pool:a");
        assert_eq!(r2.expect("r2").msg.text, "pool:b");
        assert_eq!(
            pool.active_connections(),
            1,
            "H2Pool must multiplex concurrent streams over one H2 connection"
        );
    }

    /// `H2Pool` enforces `max_concurrent_streams` strictly and times out after `acquire_timeout`.
    #[valtron_test]
    async fn h2_pool_enforces_max_concurrent_streams_and_times_out() {
        let mut router = Router::new();
        router.unary(
            ECHO_PROC,
            echo_codecs(),
            |_ctx: RpcCtx, req: Request<EchoMsg>| async move {
                Ok(Response::new(EchoMsg::new(format!("ok:{}", req.msg.text))))
            },
            HandlerOptions::new(),
        );
        router.bidi_stream(
            BIDI_PROC,
            echo_codecs(),
            |_ctx: RpcCtx, reqs: RequestStream<EchoMsg>| async move {
                Ok(reqs.map(|item| {
                    let msg = item?;
                    Ok(EchoMsg::new(format!("held:{}", msg.text)))
                }))
            },
            HandlerOptions::new(),
        );

        let server = H2ServerFixture::start(router.into_handler(), &[ECHO_PROC, BIDI_PROC]);
        let pool = Arc::new(H2Pool::new(
            PoolConfig::default()
                .with_max_connections_per_host(1)
                .with_max_concurrent_streams(1)
                .with_poll_delay(Duration::from_millis(2))
                .with_acquire_timeout(Duration::from_millis(60)),
            Ctx::host(),
        ));

        let bidi_client = Client::new(
            pool.clone() as Arc<dyn Transport>,
            &format!("http://{}{}", server.addr, BIDI_PROC),
            echo_codecs(),
            ClientOptions::new().with_grpc().with_codec("json"),
        )
        .expect("build pooled bidi client");

        let unary_client = Client::new(
            pool.clone() as Arc<dyn Transport>,
            &format!("http://{}{}", server.addr, ECHO_PROC),
            echo_codecs(),
            ClientOptions::new().with_codec("json"),
        )
        .expect("build pooled unary client");

        // Occupy the single stream slot on the single pooled connection.
        let mut held = bidi_client
            .bidi_stream(test_ctx())
            .await
            .expect("open held bidi stream");
        held.send(&EchoMsg::new("first")).await.expect("send first");
        let first_reply = held
            .receive()
            .await
            .expect("receive first")
            .expect("first item");
        assert_eq!(first_reply.text, "held:first");
        assert_eq!(pool.active_connections(), 1);

        // Second concurrent call must wait and fail with DeadlineExceeded after acquire_timeout.
        let err = unary_client
            .unary(test_ctx(), Request::new(EchoMsg::new("blocked")))
            .await
            .expect_err("second stream must time out when pool is at max_concurrent_streams");
        assert_eq!(err.current_context().code(), Code::DeadlineExceeded);
        assert_eq!(
            pool.active_connections(),
            1,
            "H2Pool must not exceed max_connections_per_host"
        );

        // Closing the held stream releases the slot for the next call.
        held.close_request().await.expect("close held stream");
        while held.receive().await.expect("drain held").is_some() {}

        let resp = unary_client
            .unary(test_ctx(), Request::new(EchoMsg::new("after-release")))
            .await
            .expect("call succeeds after slot release");
        assert_eq!(resp.msg.text, "ok:after-release");
        assert_eq!(pool.active_connections(), 1);
    }
}

mod ws {
    use super::*;

    /// `WsTransport` and `ConnectRpcServeWs` complete unary and bidirectional streaming with `0x04` metadata frames.
    #[valtron_test]
    async fn ws_transport_and_serve_0x04_metadata() {
        let mut router = Router::new();
        router.unary(
            ECHO_PROC,
            echo_codecs(),
            |_ctx: RpcCtx, req: Request<EchoMsg>| async move {
                let hdr = header_value(req.headers(), "x-ws-meta").unwrap_or_default();
                let mut resp = Response::new(EchoMsg::new(format!("{}:{}", hdr, req.msg.text)));
                resp.headers_mut()
                    .entry(SimpleHeader::custom("x-ws-resp"))
                    .or_default()
                    .push("pong".to_string());
                Ok(resp)
            },
            HandlerOptions::new(),
        );
        router.bidi_stream(
            BIDI_PROC,
            echo_codecs(),
            |_ctx: RpcCtx, reqs: RequestStream<EchoMsg>| async move {
                Ok(reqs.map(|item| {
                    let msg = item?;
                    Ok(EchoMsg::new(format!("ws:{}", msg.text)))
                }))
            },
            HandlerOptions::new(),
        );

        let server = WsServerFixture::start(router.into_handler(), &[ECHO_PROC, BIDI_PROC]);
        let transport: Arc<dyn Transport> =
            Arc::new(WsTransport::new(HttpClientBuilder::new().build()));

        // Unary over WS
        let unary_client = Client::new(
            Arc::clone(&transport),
            &format!("http://{}{}", server.addr, ECHO_PROC),
            echo_codecs(),
            ClientOptions::new().with_codec("json"),
        )
        .expect("ws unary client");

        let mut req = Request::new(EchoMsg::new("hello"));
        req.headers_mut()
            .entry(SimpleHeader::custom("x-ws-meta"))
            .or_default()
            .push("meta".to_string());

        let resp = unary_client
            .unary(test_ctx(), req)
            .await
            .expect("ws unary ok");
        assert_eq!(resp.msg.text, "meta:hello");
        assert_eq!(
            header_value(resp.headers(), "x-ws-resp").as_deref(),
            Some("pong")
        );

        // Bidi over WS
        let bidi_client = Client::new(
            transport,
            &format!("http://{}{}", server.addr, BIDI_PROC),
            echo_codecs(),
            ClientOptions::new().with_codec("json"),
        )
        .expect("ws bidi client");

        let mut stream = bidi_client.bidi_stream(test_ctx()).await.expect("ws bidi");
        stream.send(&EchoMsg::new("first")).await.expect("send 1");
        stream.send(&EchoMsg::new("second")).await.expect("send 2");
        stream.close_request().await.expect("close request");

        let mut out = Vec::new();
        while let Some(msg) = stream.receive().await.expect("recv") {
            out.push(msg.text);
        }
        assert_eq!(out, vec!["ws:first", "ws:second"]);
    }

    /// `ConnectWsAttachment` survives Durable Object hibernation round-trip and dispatches via `ConnectRpcServeWs::handle_frame`.
    #[valtron_test]
    async fn connect_ws_attachment_hibernation_round_trip() {
        let mut router = Router::new();
        router.unary(
            ECHO_PROC,
            echo_codecs(),
            |_ctx: RpcCtx, req: Request<EchoMsg>| async move {
                let tenant = header_value(req.headers(), "x-tenant").unwrap_or_default();
                Ok(Response::new(EchoMsg::new(format!(
                    "{}:{}",
                    tenant, req.msg.text
                ))))
            },
            HandlerOptions::new(),
        );
        let serve_ws = ConnectRpcServeWs::new(router.into_handler());

        let attachment = ConnectWsAttachment {
            procedure: ECHO_PROC.to_string(),
            protocol: ProtocolKind::Connect,
            codec_name: "json".to_string(),
            compression: Some("gzip".to_string()),
            headers: vec![("x-tenant".to_string(), "alpha".to_string())],
        };

        let json = serde_json::to_string(&attachment).expect("serialize attachment");
        let mut restored: ConnectWsAttachment =
            serde_json::from_str(&json).expect("deserialize attachment");
        assert_eq!(restored, attachment);

        let frames = serve_ws
            .handle_frame(Ctx::host(), &mut restored, br#"{"text":"woke"}"#)
            .await
            .expect("handle_frame succeeds with restored attachment");
        assert_eq!(frames.len(), 3, "expected head 0x04, body, and end 0x04");
        let head = decode_ws_metadata(&frames[0]).expect("decode head metadata");
        assert_eq!(head.status, Some(200));
        let body: EchoMsg = serde_json::from_slice(&frames[1]).expect("decode echo body");
        assert_eq!(body.text, "alpha:woke");
        let end = decode_ws_metadata(&frames[2]).expect("decode end metadata");
        assert!(end.end_stream);
    }
}

#[cfg(feature = "h3")]
mod h3 {
    use super::*;
    use foundation_connectrpc::{ConnectRpcServeH3, H3Pool};

    /// `ConnectRpcServeH3` and new public types import directly from `foundation_connectrpc` root.
    #[test]
    fn crate_root_reexports_compile() {
        let router = Router::new();
        let _serve_h3 = ConnectRpcServeH3::new(router.into_handler());
        let _cfg = PoolConfig::default();
        let _ = std::any::type_name::<H3Pool>();
    }
}
