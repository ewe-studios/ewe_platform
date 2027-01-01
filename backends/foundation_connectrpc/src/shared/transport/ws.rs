//! WebSocket Transport — Connect envelopes + `0x04` metadata over WS messages (F39).
//!
//! `WsTransport::open()` connects over WebSocket, sends an initial `0x04` JSON
//! metadata frame carrying the RPC method, path, and headers, and translates
//! outbound request body chunks into binary WebSocket frames. Closing `send_body`
//! emits a `0x04` `{"end_stream": true}` half-close frame instead of tearing down
//! the WebSocket so the response direction stays open.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use foundation_core::url::Uri;
use foundation_core::valtron::{self, Pipe, PipeSender, TaskIteratorExt};
use foundation_netio::network_client::DynNetClient;
use foundation_netio::shared::http::{Proto, RequestDescriptor, SimpleHeaders, Status};
use foundation_netio::websocket::shared::client::WebSocketConnectConfig;
use foundation_netio::websocket::shared::error::WebSocketError;
use foundation_netio::websocket::shared::message::WebSocketMessage;
#[cfg(all(feature = "rpc_multi", not(target_family = "wasm")))]
use foundation_netio::HttpClientBuilder;

use crate::shared::router::ws::{
    decode_ws_metadata, encode_ws_metadata, headers_to_pairs, is_ws_metadata_frame,
    pairs_to_headers, WsMetadataFrame,
};

use super::{
    SendBody, SendBodyFuture, Transport, TransportCapabilities, TransportError, TransportStream,
};

const WS_CAPS: TransportCapabilities = TransportCapabilities {
    request_streaming: true,
    full_duplex: true,
    h2_trailers: false,
    http_versions: &[Proto::HTTP11],
    multiplexed: false,
};

const READ_TIMEOUT: Duration = Duration::from_secs(30);
const SLEEP_TIMEOUT: Duration = Duration::from_millis(20);

/// Outbound body handle for [`WsTransport`].
///
/// Half-closing via [`SendBody::close`] emits a `0x04` `end_stream` metadata
/// frame so the server sees request EOF while keeping the WebSocket open for
/// response frames.
struct WsSendBody {
    pipe: PipeSender<WebSocketMessage>,
    closed: AtomicBool,
}

impl WsSendBody {
    fn new(pipe: PipeSender<WebSocketMessage>) -> Self {
        Self {
            pipe,
            closed: AtomicBool::new(false),
        }
    }
}

impl SendBody for WsSendBody {
    fn try_send(&self, item: Bytes) -> Result<(), ()> {
        if self.closed.load(Ordering::Acquire) {
            return Err(());
        }
        if item.is_empty() {
            return Ok(());
        }
        self.pipe
            .try_send(WebSocketMessage::Binary(item.to_vec()))
            .map_err(|_| ())
    }

    fn send_async(&self, item: Bytes) -> SendBodyFuture<'_> {
        Box::pin(async move {
            if self.closed.load(Ordering::Acquire) {
                return Err(());
            }
            if item.is_empty() {
                return Ok(());
            }
            self.pipe
                .send(WebSocketMessage::Binary(item.to_vec()))
                .await
                .map_err(|_| ())
        })
    }

    fn close(&self) {
        if !self.closed.swap(true, Ordering::AcqRel) {
            let end_meta = WsMetadataFrame {
                end_stream: true,
                ..WsMetadataFrame::default()
            };
            if let Ok(encoded) = encode_ws_metadata(&end_meta) {
                let msg = WebSocketMessage::Binary(encoded.to_vec());
                if self.pipe.try_send(msg.clone()).is_err() {
                    let pipe = self.pipe.clone();
                    let _ = valtron::send(valtron::from_future(async move {
                        let _ = pipe.send(msg).await;
                    }));
                }
            }
        }
    }

    fn is_closed(&self) -> bool {
        self.closed.load(Ordering::Acquire) || self.pipe.is_closed()
    }
}

#[derive(Clone)]
pub struct WsTransport {
    connector: DynNetClient,
}

impl WsTransport {
    /// Create a `WsTransport` backed by any `WebSocketConnector`.
    #[must_use]
    pub fn new(connector: DynNetClient) -> Self {
        Self { connector }
    }

    /// Build the platform's default client and wrap it in a `WsTransport`.
    #[must_use]
    #[cfg(all(feature = "rpc_multi", not(target_family = "wasm")))]
    pub fn from_default_client() -> Self {
        Self::new(HttpClientBuilder::new().build())
    }

    fn to_ws_url(http_url: &str) -> Result<String, TransportError> {
        let uri = Uri::parse(http_url)
            .map_err(|e| TransportError::Protocol(format!("invalid URL: {e}")))?;
        let ws_scheme = if uri.scheme().is_https() || uri.scheme().is_wss() {
            "wss"
        } else {
            "ws"
        };
        let host = uri.host_str().unwrap_or_else(|| "localhost".to_string());
        let port = uri.port().map_or_default(|p| format!(":{p}"));
        let path = uri.path_and_query().to_string();
        Ok(format!("{ws_scheme}://{host}{port}{path}"))
    }

    fn handshake_headers(headers: &SimpleHeaders) -> SimpleHeaders {
        let mut filtered = SimpleHeaders::new();
        for (key, values) in headers {
            let lower = format!("{key}").to_ascii_lowercase();
            if matches!(
                lower.as_str(),
                "host"
                    | "connection"
                    | "upgrade"
                    | "content-length"
                    | "transfer-encoding"
                    | "sec-websocket-key"
                    | "sec-websocket-version"
                    | "sec-websocket-accept"
                    | "sec-websocket-extensions"
            ) {
                continue;
            }
            filtered.insert(key.clone(), values.clone());
        }
        filtered
    }
}

impl Transport for WsTransport {
    fn capabilities(&self) -> TransportCapabilities {
        WS_CAPS
    }

    fn open(&self, request: RequestDescriptor) -> Result<TransportStream, TransportError> {
        let ws_url = Self::to_ws_url(&request.request_url.url)?;

        let config = WebSocketConnectConfig {
            extra_headers: Self::handshake_headers(&request.headers),
            read_timeout: READ_TIMEOUT,
            sleep_timeout: SLEEP_TIMEOUT,
            ..WebSocketConnectConfig::new()
        };
        let (task, delivery) = self
            .connector
            .open_websocket_task(&ws_url, config)
            .map_err(|e| TransportError::Protocol(format!("ws connect: {e}")))?;

        // Send initial `0x04` metadata frame carrying method, path, and RPC headers.
        let outbound_pipe = delivery.pipe().clone();
        let initial_meta = WsMetadataFrame {
            method: Some(request.method.to_string()),
            path: Some(request.request_uri.path_and_query().to_string()),
            status: None,
            headers: headers_to_pairs(&request.headers),
            trailers: Vec::new(),
            end_stream: false,
        };
        let meta_bytes = encode_ws_metadata(&initial_meta)
            .map_err(|e| TransportError::Protocol(format!("ws metadata encode: {e}")))?;
        outbound_pipe
            .try_send(WebSocketMessage::Binary(meta_bytes.to_vec()))
            .map_err(|e| TransportError::Protocol(format!("ws send metadata: {e:?}")))?;

        let send_body: Arc<dyn SendBody> = Arc::new(WsSendBody::new(outbound_pipe));

        let (head_tx, head_rx) =
            Pipe::<Result<(Status, SimpleHeaders), TransportError>>::with_depth(2);
        let (body_tx, body_rx) = Pipe::<Result<Bytes, TransportError>>::with_depth(64);
        let (trailer_tx, trailer_rx) = Pipe::<SimpleHeaders>::with_depth(1);

        let head_sent = Arc::new(AtomicBool::new(false));
        let drive = task.map_ready(move |item: Result<WebSocketMessage, WebSocketError>| {
            match item {
                Ok(WebSocketMessage::ConnectionEstablished) => {
                    // Handshake `101 Switching Protocols` succeeded; wait for the
                    // server's `0x04` response head metadata frame.
                }
                Ok(WebSocketMessage::Binary(data)) => {
                    if is_ws_metadata_frame(&data) {
                        match decode_ws_metadata(&data) {
                            Ok(meta) => {
                                if let Some(code) = meta.status {
                                    if !head_sent.swap(true, Ordering::AcqRel) {
                                        let status = Status::from(code.to_string());
                                        let headers = pairs_to_headers(&meta.headers);
                                        let _ = head_tx.try_send(Ok((status, headers)));
                                        let _ = head_tx.close();
                                    }
                                }
                                if !meta.trailers.is_empty() {
                                    let _ = trailer_tx.try_send(pairs_to_headers(&meta.trailers));
                                }
                                if meta.end_stream {
                                    if !head_sent.swap(true, Ordering::AcqRel) {
                                        let _ = head_tx.try_send(Ok((
                                            Status::OK,
                                            pairs_to_headers(&meta.headers),
                                        )));
                                        let _ = head_tx.close();
                                    }
                                    let _ = trailer_tx.close();
                                    let _ = body_tx.close();
                                }
                            }
                            Err(e) => {
                                let err = TransportError::Protocol(format!(
                                    "invalid ws metadata frame: {e}"
                                ));
                                if !head_sent.swap(true, Ordering::AcqRel) {
                                    let _ = head_tx.try_send(Err(err));
                                    let _ = head_tx.close();
                                } else {
                                    let _ = body_tx.try_send(Err(err));
                                }
                                let _ = trailer_tx.close();
                                let _ = body_tx.close();
                            }
                        }
                    } else {
                        if !head_sent.swap(true, Ordering::AcqRel) {
                            let _ = head_tx.try_send(Ok((Status::OK, SimpleHeaders::new())));
                            let _ = head_tx.close();
                        }
                        let _ = body_tx.try_send(Ok(Bytes::from(data)));
                    }
                }
                Ok(WebSocketMessage::Close(..)) => {
                    if !head_sent.swap(true, Ordering::AcqRel) {
                        let _ = head_tx.try_send(Err(TransportError::Protocol(
                            "ws closed before response head".to_string(),
                        )));
                        let _ = head_tx.close();
                    }
                    let _ = trailer_tx.close();
                    let _ = body_tx.close();
                }
                Err(e) => {
                    let err = TransportError::Connect(Arc::new(std::io::Error::other(format!(
                        "ws stream error: {e}"
                    ))));
                    if !head_sent.swap(true, Ordering::AcqRel) {
                        let _ = head_tx.try_send(Err(err));
                        let _ = head_tx.close();
                    } else {
                        let _ = body_tx.try_send(Err(err));
                    }
                    let _ = trailer_tx.close();
                    let _ = body_tx.close();
                }
                _ => {}
            }
        });

        valtron::send(drive)
            .map_err(|e| TransportError::Connect(Arc::new(std::io::Error::other(e.to_string()))))?;

        let head = Box::pin(futures::stream::unfold(head_rx, |rx| async move {
            rx.receive().await.map(|item| (item, rx))
        }));
        let recv_body = Box::pin(futures::stream::unfold(body_rx, |rx| async move {
            rx.receive().await.map(|item| (item, rx))
        }));

        Ok(TransportStream {
            send_body,
            head,
            recv_body,
            trailers: trailer_rx,
        })
    }
}
