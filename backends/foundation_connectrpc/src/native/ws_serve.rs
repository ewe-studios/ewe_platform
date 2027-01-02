//! Native WebSocket ConnectRPC server adapter (`ConnectRpcServeWs`).
//!
//! Upgrades incoming HTTP/1.1 WebSocket requests via
//! [`foundation_http::native::upgrade::accept_websocket`], exchanges Connect
//! binary frames and `0x04` metadata envelopes with the peer, and dispatches
//! unary and streaming RPCs through [`ConnectRpcHandler`] with full-duplex
//! capabilities.

use std::io;
use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use foundation_context::Ctx;
use foundation_core::io::ioutils::SharedByteBufferStream;
use foundation_core::io::{DecodeStep, IncrementalDecoder};
use foundation_core::url::Uri;
use foundation_core::valtron::Pipe;
use foundation_http::native::serve::Serve;
use foundation_http::native::upgrade::accept_websocket;
use foundation_http::native::writer::{
    render_head, write_response, ReadWait, ResponseWriter, WriterConfig,
};
use foundation_http::shared::serve::{ConnectionResult, ServeOutcome};
use foundation_netio::netcap::RawStream;
use foundation_netio::shared::http::{
    Proto, SendSafeBody, SimpleHeader, SimpleIncomingRequest, SimpleMethod, SimpleOutgoingResponse,
    SimpleUrl,
};
use foundation_netio::websocket::{Opcode, WebSocketFrame, WebSocketFrameDecoder};
use futures::future::{select, Either};

use crate::shared::context::CancelSignal;
use crate::shared::error::{ConnectError, ConnectResult};
use crate::shared::router::ws::{
    decode_ws_metadata, encode_ws_metadata, headers_to_pairs, is_ws_metadata_frame,
    pairs_to_headers, ConnectWsAttachment, WsMetadataFrame,
};
use crate::shared::router::{CallHooks, ConnectRpcHandler, RequestBody, ResponseSink};
use crate::shared::transport::{BoxFuture, TransportCapabilities};

const WS_SERVER_CAPS: TransportCapabilities = TransportCapabilities {
    request_streaming: true,
    full_duplex: true,
    h2_trailers: false,
    http_versions: &[Proto::HTTP11],
    multiplexed: false,
};

/// Configuration limits for [`ConnectRpcServeWs`].
///
/// Defaults follow established WebSocket server limits:
/// - `max_frame_bytes`: 16 MiB (`16 * 1024 * 1024`)
/// - `read_fallback_interval`: 10 milliseconds
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectRpcWsConfig {
    /// Maximum size in bytes of a single inbound WebSocket frame.
    pub max_frame_bytes: usize,
    /// Fallback poll interval when waiting for socket readability.
    pub read_fallback_interval: Duration,
}

impl Default for ConnectRpcWsConfig {
    fn default() -> Self {
        Self {
            max_frame_bytes: 16 * 1024 * 1024,
            read_fallback_interval: Duration::from_millis(10),
        }
    }
}

impl ConnectRpcWsConfig {
    /// Create a WebSocket server configuration with default limits.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set [`Self::max_frame_bytes`].
    #[must_use]
    pub fn with_max_frame_bytes(mut self, max_bytes: usize) -> Self {
        self.max_frame_bytes = max_bytes;
        self
    }

    /// Set [`Self::read_fallback_interval`].
    #[must_use]
    pub fn with_read_fallback_interval(mut self, interval: Duration) -> Self {
        self.read_fallback_interval = interval;
        self
    }
}

/// `Serve` adapter that accepts WebSocket upgrades and dispatches ConnectRPC
/// unary and streaming calls over `0x04` metadata + Connect binary frames.
#[derive(Clone)]
pub struct ConnectRpcServeWs {
    handler: Arc<ConnectRpcHandler>,
    config: ConnectRpcWsConfig,
}

impl ConnectRpcServeWs {
    /// Wrap a frozen [`ConnectRpcHandler`].
    #[must_use]
    pub fn new(handler: ConnectRpcHandler) -> Self {
        Self::from_arc(Arc::new(handler))
    }

    /// Share an `Arc<ConnectRpcHandler>` across server mounts.
    #[must_use]
    pub fn from_arc(handler: Arc<ConnectRpcHandler>) -> Self {
        Self {
            handler,
            config: ConnectRpcWsConfig::default(),
        }
    }

    /// Override the WebSocket server limits.
    #[must_use]
    pub fn with_config(mut self, config: ConnectRpcWsConfig) -> Self {
        self.config = config;
        self
    }

    /// Return the active [`ConnectRpcWsConfig`].
    #[must_use]
    pub fn config(&self) -> &ConnectRpcWsConfig {
        &self.config
    }

    /// Process a single inbound WebSocket binary frame using a serializable
    /// [`ConnectWsAttachment`] (for stateless/hibernatable hosts such as
    /// Cloudflare Durable Objects).
    ///
    /// # Errors
    /// Returns a [`ConnectError`] if a `0x04` metadata frame is malformed or
    /// response metadata encoding fails.
    pub async fn handle_frame(
        &self,
        ctx: Ctx,
        attachment: &mut ConnectWsAttachment,
        frame: &[u8],
    ) -> ConnectResult<Vec<Vec<u8>>> {
        if is_ws_metadata_frame(frame) {
            let meta = decode_ws_metadata(frame)?;
            if let Some(path) = meta.path {
                attachment.procedure = path;
            }
            if !meta.headers.is_empty() {
                attachment.headers = meta.headers;
            }
            return Ok(Vec::new());
        }

        let uri = Uri::parse(&attachment.procedure).map_err(|e| {
            ConnectError::invalid_argument(format!("invalid procedure path: {e}"))
        })?;
        let mut headers = pairs_to_headers(&attachment.headers);
        if !headers.contains_key(&SimpleHeader::CONTENT_TYPE) {
            headers.insert(
                SimpleHeader::CONTENT_TYPE,
                vec![format!("application/{}", attachment.codec_name)],
            );
        }
        let req = SimpleIncomingRequest {
            proto: Proto::HTTP11,
            request_url: SimpleUrl::url_only(&attachment.procedure),
            request_uri: uri,
            headers,
            method: SimpleMethod::POST,
            body: Some(SendSafeBody::Bytes(frame.to_vec())),
            body_readiness: None,
            extensions: Some(foundation_netio::shared::http::Extensions::new()),
            connection: Arc::new(foundation_netio::netcap::context::ConnectionContext::default()),
        };

        let resp = self.handler.dispatch(ctx, req).await;
        let head_meta = WsMetadataFrame {
            status: Some(u16::try_from(resp.status.into_usize()).unwrap_or(200)),
            headers: headers_to_pairs(&resp.headers),
            ..WsMetadataFrame::default()
        };
        let mut out = vec![encode_ws_metadata(&head_meta)?.to_vec()];
        let body = extract_response_bytes(resp.body);
        if !body.is_empty() {
            out.push(body);
        }
        let end_meta = WsMetadataFrame {
            end_stream: true,
            ..WsMetadataFrame::default()
        };
        out.push(encode_ws_metadata(&end_meta)?.to_vec());
        Ok(out)
    }
}

impl Serve for ConnectRpcServeWs {
    fn serve(
        &self,
        ctx: Ctx,
        req: SimpleIncomingRequest,
        conn: SharedByteBufferStream<RawStream>,
    ) -> ConnectionResult {
        let handler = Arc::clone(&self.handler);
        let config = self.config.clone();
        ConnectionResult::Async(Box::pin(async move {
            if !accept_websocket(&conn, &req, &ctx).await {
                return reject_upgrade(conn, &ctx, 400, "expected a WebSocket upgrade request")
                    .await;
            }
            serve_ws_connection(handler, config, ctx, req, conn).await
        }))
    }
}

async fn reject_upgrade(
    conn: SharedByteBufferStream<RawStream>,
    ctx: &Ctx,
    status: u16,
    body: &str,
) -> ServeOutcome {
    let headers = [(
        SimpleHeader::CONTENT_TYPE,
        "text/plain; charset=utf-8".to_string(),
    )];
    let head = match render_head(status, &headers, body.len()) {
        Ok(head) => head,
        Err(_) => return ServeOutcome::Close(None),
    };
    write_response(
        ResponseWriter::new(conn, WriterConfig::default(), ctx.clone()),
        head,
        body.as_bytes(),
    )
    .await
}

struct WsResponseSink {
    conn: SharedByteBufferStream<RawStream>,
    ctx: Ctx,
}

impl WsResponseSink {
    async fn send_ws_frame(&self, frame: &WebSocketFrame) -> io::Result<()> {
        let mut writer = ResponseWriter::new(self.conn.clone(), WriterConfig::default(), self.ctx.clone());
        writer.write_all(&frame.encode()).await?;
        writer.flush().await
    }

    async fn send_binary(&self, data: Vec<u8>) -> io::Result<()> {
        let frame = ws_binary_frame(data);
        self.send_ws_frame(&frame).await
    }

    async fn send_metadata(&self, meta: &WsMetadataFrame) -> io::Result<()> {
        let encoded = encode_ws_metadata(meta).map_err(|e| io::Error::other(e.to_string()))?;
        self.send_binary(encoded.to_vec()).await
    }
}

impl ResponseSink for WsResponseSink {
    fn whole(&mut self, response: SimpleOutgoingResponse) -> BoxFuture<'_, io::Result<()>> {
        Box::pin(async move {
            let status = u16::try_from(response.status.into_usize()).unwrap_or(200);
            let head_meta = WsMetadataFrame {
                status: Some(status),
                headers: headers_to_pairs(&response.headers),
                ..WsMetadataFrame::default()
            };
            self.send_metadata(&head_meta).await?;
            let body = extract_response_bytes(response.body);
            if !body.is_empty() {
                self.send_binary(body).await?;
            }
            let end_meta = WsMetadataFrame {
                end_stream: true,
                ..WsMetadataFrame::default()
            };
            self.send_metadata(&end_meta).await
        })
    }

    fn open(&mut self, response: SimpleOutgoingResponse) -> BoxFuture<'_, io::Result<()>> {
        Box::pin(async move {
            let status = u16::try_from(response.status.into_usize()).unwrap_or(200);
            let head_meta = WsMetadataFrame {
                status: Some(status),
                headers: headers_to_pairs(&response.headers),
                ..WsMetadataFrame::default()
            };
            self.send_metadata(&head_meta).await
        })
    }

    fn chunk(&mut self, bytes: Bytes) -> BoxFuture<'_, io::Result<()>> {
        Box::pin(async move {
            if !bytes.is_empty() {
                self.send_binary(bytes.to_vec()).await?;
            }
            Ok(())
        })
    }

    fn finish(&mut self) -> BoxFuture<'_, io::Result<()>> {
        Box::pin(async move {
            let end_meta = WsMetadataFrame {
                end_stream: true,
                ..WsMetadataFrame::default()
            };
            self.send_metadata(&end_meta).await
        })
    }
}

enum NextWsFrame {
    Frame(WebSocketFrame),
    Eof,
}

async fn read_next_ws_frame(
    reader: &mut SharedByteBufferStream<RawStream>,
    decoder: &mut WebSocketFrameDecoder,
    read_fallback_interval: Duration,
    ctx: &Ctx,
) -> io::Result<NextWsFrame> {
    loop {
        match decoder.step(reader) {
            Ok(DecodeStep::Frame(frame)) => return Ok(NextWsFrame::Frame(frame)),
            Ok(DecodeStep::Pending) => {}
            Err(e) => return Err(io::Error::new(io::ErrorKind::InvalidData, e.to_string())),
        }
        match reader.probe() {
            Ok(0) => return Ok(NextWsFrame::Eof),
            Ok(_) => continue,
            Err(e)
                if e.kind() == io::ErrorKind::WouldBlock
                    || e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
        let mut wait = ReadWait::new(reader);
        wait.readable(read_fallback_interval, ctx).await?;
    }
}

async fn send_control_frame(
    conn: &SharedByteBufferStream<RawStream>,
    ctx: &Ctx,
    frame: WebSocketFrame,
) -> io::Result<()> {
    let mut writer = ResponseWriter::new(conn.clone(), WriterConfig::default(), ctx.clone());
    writer.write_all(&frame.encode()).await?;
    writer.flush().await
}

async fn serve_ws_connection(
    handler: Arc<ConnectRpcHandler>,
    config: ConnectRpcWsConfig,
    ctx: Ctx,
    upgrade_req: SimpleIncomingRequest,
    conn: SharedByteBufferStream<RawStream>,
) -> ServeOutcome {
    let mut reader = conn.clone();
    let mut decoder = WebSocketFrameDecoder::with_limit(config.max_frame_bytes);
    let read_fallback_interval = config.read_fallback_interval;

    // Wait for the initial `0x04` metadata frame (or first binary payload).
    let mut initial_meta: Option<WsMetadataFrame> = None;
    let mut first_body_chunk: Option<Bytes> = None;
    loop {
        match read_next_ws_frame(&mut reader, &mut decoder, read_fallback_interval, &ctx).await {
            Ok(NextWsFrame::Eof) => return ServeOutcome::Close(None),
            Ok(NextWsFrame::Frame(frame)) => match frame.opcode {
                Opcode::Ping => {
                    let _ = send_control_frame(&conn, &ctx, ws_pong_frame(frame.payload)).await;
                }
                Opcode::Pong => {}
                Opcode::Close => {
                    let _ = send_control_frame(&conn, &ctx, ws_close_frame(1000)).await;
                    return ServeOutcome::Close(None);
                }
                Opcode::Binary => {
                    if is_ws_metadata_frame(&frame.payload) {
                        match decode_ws_metadata(&frame.payload) {
                            Ok(meta) => {
                                initial_meta = Some(meta);
                                break;
                            }
                            Err(_) => return ServeOutcome::Close(None),
                        }
                    } else {
                        first_body_chunk = Some(Bytes::from(frame.payload));
                        break;
                    }
                }
                _ => {}
            },
            Err(_) => return ServeOutcome::Close(None),
        }
    }

    let rpc_req = build_rpc_request(&upgrade_req, initial_meta.as_ref());
    let (body_tx, body_rx) = Pipe::<io::Result<Bytes>>::with_depth(64);
    if let Some(chunk) = first_body_chunk {
        let _ = body_tx.try_send(Ok(chunk));
    }
    if initial_meta.as_ref().is_some_and(|m| m.end_stream) {
        let _ = body_tx.close();
    }

    let cancel = CancelSignal::new();
    let reader_cancel = cancel.clone();
    let reader_conn = conn.clone();
    let reader_ctx = ctx.clone();

    let reader_fut = async move {
        loop {
            match read_next_ws_frame(&mut reader, &mut decoder, read_fallback_interval, &reader_ctx).await {
                Ok(NextWsFrame::Eof) => {
                    let _ = body_tx.close();
                    break;
                }
                Ok(NextWsFrame::Frame(frame)) => match frame.opcode {
                    Opcode::Ping => {
                        let _ = send_control_frame(
                            &reader_conn,
                            &reader_ctx,
                            ws_pong_frame(frame.payload),
                        )
                        .await;
                    }
                    Opcode::Pong => {}
                    Opcode::Close => {
                        let _ = send_control_frame(
                            &reader_conn,
                            &reader_ctx,
                            ws_close_frame(1000),
                        )
                        .await;
                        let _ = body_tx.close();
                        reader_cancel.cancel();
                        break;
                    }
                    Opcode::Binary => {
                        if is_ws_metadata_frame(&frame.payload) {
                            if let Ok(meta) = decode_ws_metadata(&frame.payload) {
                                if meta.end_stream {
                                    let _ = body_tx.close();
                                }
                            }
                        } else if body_tx.send(Ok(Bytes::from(frame.payload))).await.is_err() {
                            break;
                        }
                    }
                    _ => {}
                },
                Err(e) => {
                    let _ = body_tx.try_send(Err(e));
                    let _ = body_tx.close();
                    reader_cancel.cancel();
                    break;
                }
            }
        }
    };

    let body_stream: RequestBody<'static> =
        Box::pin(futures::stream::unfold(body_rx, |rx| async move {
            rx.receive().await.map(|item| (item, rx))
        }));
    let sink = Box::new(WsResponseSink {
        conn: conn.clone(),
        ctx: ctx.clone(),
    });
    let hooks = CallHooks::new(cancel).with_capabilities(WS_SERVER_CAPS);
    let dispatch_fut = handler.dispatch_to(ctx.clone(), rpc_req, body_stream, sink, hooks);

    let reader_pin = std::pin::pin!(reader_fut);
    let dispatch_pin = std::pin::pin!(dispatch_fut);
    match select(dispatch_pin, reader_pin).await {
        Either::Left((_dispatch_res, _reader)) => {
            let _ = send_control_frame(&conn, &ctx, ws_close_frame(1000)).await;
        }
        Either::Right(((), dispatch)) => {
            let _ = dispatch.await;
            let _ = send_control_frame(&conn, &ctx, ws_close_frame(1000)).await;
        }
    }

    ServeOutcome::Close(None)
}

fn build_rpc_request(
    upgrade_req: &SimpleIncomingRequest,
    meta: Option<&WsMetadataFrame>,
) -> SimpleIncomingRequest {
    let method = meta
        .and_then(|m| m.method.as_deref())
        .map_or(SimpleMethod::POST, |m| match m {
            "GET" => SimpleMethod::GET,
            "PUT" => SimpleMethod::PUT,
            "DELETE" => SimpleMethod::DELETE,
            "HEAD" => SimpleMethod::HEAD,
            "OPTIONS" => SimpleMethod::OPTIONS,
            "PATCH" => SimpleMethod::PATCH,
            _ => SimpleMethod::POST,
        });
    let path = meta
        .and_then(|m| m.path.as_deref())
        .unwrap_or_else(|| upgrade_req.request_uri.path());
    let request_uri = Uri::parse(path).unwrap_or_else(|_| upgrade_req.request_uri.clone());
    let mut headers = meta
        .map(|m| pairs_to_headers(&m.headers))
        .unwrap_or_default();
    for (k, v) in &upgrade_req.headers {
        let lower = format!("{k}").to_ascii_lowercase();
        if matches!(
            lower.as_str(),
            "connection"
                | "upgrade"
                | "sec-websocket-key"
                | "sec-websocket-version"
                | "sec-websocket-accept"
                | "sec-websocket-extensions"
        ) {
            continue;
        }
        headers.entry(k.clone()).or_insert_with(|| v.clone());
    }
    SimpleIncomingRequest {
        proto: Proto::HTTP11,
        request_url: SimpleUrl::url_only(path),
        request_uri,
        headers,
        method,
        body: None,
        body_readiness: None,
        extensions: Some(foundation_netio::shared::http::Extensions::new()),
        connection: Arc::clone(&upgrade_req.connection),
    }
}

fn ws_binary_frame(payload: Vec<u8>) -> WebSocketFrame {
    WebSocketFrame {
        fin: true,
        opcode: Opcode::Binary,
        mask: None,
        payload,
    }
}

fn ws_pong_frame(payload: Vec<u8>) -> WebSocketFrame {
    WebSocketFrame {
        fin: true,
        opcode: Opcode::Pong,
        mask: None,
        payload,
    }
}

fn ws_close_frame(code: u16) -> WebSocketFrame {
    WebSocketFrame {
        fin: true,
        opcode: Opcode::Close,
        mask: None,
        payload: code.to_be_bytes().to_vec(),
    }
}

fn extract_response_bytes(body: Option<SendSafeBody>) -> Vec<u8> {
    let Some(body) = body else {
        return Vec::new();
    };
    match body {
        SendSafeBody::None => Vec::new(),
        SendSafeBody::Bytes(b) => b,
        SendSafeBody::Text(t) => t.into_bytes(),
        SendSafeBody::Stream(Some(iter)) => {
            let mut out = Vec::new();
            for item in iter {
                if let Ok(foundation_core::io::readers::Data::Bytes(d)) = item {
                    out.extend_from_slice(&d);
                }
            }
            out
        }
        SendSafeBody::ChunkedStream(Some(iter)) => {
            let mut out = Vec::new();
            for item in iter {
                if let Ok(foundation_netio::shared::http::ChunkedData::Data(d, _)) = item {
                    out.extend_from_slice(&d);
                }
            }
            out
        }
        _ => Vec::new(),
    }
}
