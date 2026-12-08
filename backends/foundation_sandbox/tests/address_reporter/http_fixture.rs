use std::sync::Mutex;

use async_trait::async_trait;
use foundation_netio::shared::client::http_client::{BoxedSseFutureStream, BoxedSseIterator};
use foundation_netio::shared::client::request_task::HttpExchangeClientTask;
use foundation_netio::shared::client::{HttpClient, PreparedRequest};
use foundation_netio::shared::http::{HttpClientError, SendSafeBody, SimpleResponse};

pub(super) struct FixtureHttpClient<F>(Mutex<F>);

impl<F> FixtureHttpClient<F> {
    pub(super) fn new(handler: F) -> Self {
        Self(Mutex::new(handler))
    }
}

#[async_trait]
impl<F> HttpClient for FixtureHttpClient<F>
where
    F: FnMut(PreparedRequest) -> SimpleResponse<SendSafeBody> + Send,
{
    async fn send_async(
        &self,
        request: PreparedRequest,
    ) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        Ok((self.0.lock().unwrap())(request))
    }

    async fn send_sse_async(
        &self,
        _request: PreparedRequest,
    ) -> Result<BoxedSseFutureStream, HttpClientError> {
        Err(HttpClientError::Unsupported)
    }

    fn send(
        &self,
        _request: PreparedRequest,
    ) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        Err(HttpClientError::Unsupported)
    }

    fn send_sse(&self, _request: PreparedRequest) -> Result<BoxedSseIterator, HttpClientError> {
        Err(HttpClientError::Unsupported)
    }

    fn open_exchange(&self, _request: PreparedRequest) -> HttpExchangeClientTask {
        panic!("the test received a different exchange method")
    }
}

#[cfg(feature = "address-reporter-cloudflare")]
impl<F> foundation_netio::websocket::shared::connector::WebSocketConnector for FixtureHttpClient<F>
where
    F: Send,
{
    fn open_websocket(
        &self,
        _url: &str,
        _config: foundation_netio::websocket::shared::client::WebSocketConnectConfig,
    ) -> Result<
        foundation_netio::websocket::shared::client::WebSocketClient,
        foundation_netio::websocket::shared::error::WebSocketError,
    > {
        Err(foundation_netio::websocket::shared::error::WebSocketError::ConnectionClosed)
    }

    fn open_websocket_task(
        &self,
        _url: &str,
        _config: foundation_netio::websocket::shared::client::WebSocketConnectConfig,
    ) -> Result<
        (
            foundation_netio::websocket::shared::connector::WsExchangeTask,
            foundation_netio::websocket::shared::client::MessageDelivery,
        ),
        foundation_netio::websocket::shared::error::WebSocketError,
    > {
        Err(foundation_netio::websocket::shared::error::WebSocketError::ConnectionClosed)
    }
}
