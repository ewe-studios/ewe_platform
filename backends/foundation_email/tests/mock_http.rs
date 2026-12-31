//! Shared mock HTTP client for email provider tests.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use foundation_netio::shared::client::{
    BoxedSseFutureStream, BoxedSseIterator, HttpClient, HttpExchangeClientTask,
};
use foundation_netio::shared::http::{
    HttpClientError, SendSafeBody, SimpleHeaders, SimpleResponse, Status,
};
use foundation_netio::websocket::shared::client::{
    MessageDelivery, WebSocketClient, WebSocketConnectConfig,
};
use foundation_netio::websocket::shared::connector::{WebSocketConnector, WsExchangeTask};
use foundation_netio::websocket::shared::error::WebSocketError;
use foundation_netio::PreparedRequest;

/// One scripted HTTP response.
pub struct MockResponse {
    pub status: Status,
    pub body: String,
}

impl MockResponse {
    pub fn ok(body: impl Into<String>) -> Self {
        Self {
            status: Status::OK,
            body: body.into(),
        }
    }

    pub fn with_status(status: Status, body: impl Into<String>) -> Self {
        Self {
            status,
            body: body.into(),
        }
    }
}

/// Captures outbound HTTP requests and replays scripted responses.
pub struct MockHttpClient {
    responses: Mutex<VecDeque<MockResponse>>,
    requests: Mutex<Vec<PreparedRequest>>,
}

impl MockHttpClient {
    pub fn new(responses: impl IntoIterator<Item = MockResponse>) -> Arc<Self> {
        Arc::new(Self {
            responses: Mutex::new(responses.into_iter().collect()),
            requests: Mutex::new(Vec::new()),
        })
    }

    pub fn take_requests(&self) -> Vec<PreparedRequest> {
        std::mem::take(&mut *self.requests.lock().expect("mock requests"))
    }

    pub fn assert_drained(&self) {
        assert!(self.responses.lock().expect("mock responses").is_empty());
    }
}

/// Extracts UTF-8 text from a buffered `SendSafeBody`.
pub fn body_text(body: &SendSafeBody) -> &str {
    match body {
        SendSafeBody::Text(text) => text.as_str(),
        SendSafeBody::Bytes(bytes) => std::str::from_utf8(bytes).expect("utf-8 body bytes"),
        other => panic!("unexpected mock request body variant: {other:?}"),
    }
}

#[async_trait::async_trait]
impl HttpClient for MockHttpClient {
    async fn send_async(
        &self,
        request: PreparedRequest,
    ) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        self.requests.lock().expect("mock requests").push(request);
        let reply = self
            .responses
            .lock()
            .expect("mock responses")
            .pop_front()
            .expect("unexpected outbound HTTP request");
        Ok(SimpleResponse::new(
            reply.status,
            SimpleHeaders::new(),
            SendSafeBody::Text(reply.body),
        ))
    }

    fn send(&self, _: PreparedRequest) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        panic!("email providers use send_async")
    }

    async fn send_sse_async(
        &self,
        _: PreparedRequest,
    ) -> Result<BoxedSseFutureStream, HttpClientError> {
        panic!("email providers do not use SSE")
    }

    fn send_sse(&self, _: PreparedRequest) -> Result<BoxedSseIterator, HttpClientError> {
        panic!("email providers do not use SSE")
    }

    fn open_exchange(&self, _: PreparedRequest) -> HttpExchangeClientTask {
        panic!("email providers use send_async")
    }
}

impl WebSocketConnector for MockHttpClient {
    fn open_websocket(
        &self,
        _: &str,
        _: WebSocketConnectConfig,
    ) -> Result<WebSocketClient, WebSocketError> {
        panic!("email providers do not use WebSocket")
    }

    fn open_websocket_task(
        &self,
        _: &str,
        _: WebSocketConnectConfig,
    ) -> Result<(WsExchangeTask, MessageDelivery), WebSocketError> {
        panic!("email providers do not use WebSocket")
    }
}
