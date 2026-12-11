use std::collections::HashSet;
use std::sync::Arc;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use foundation_auth::{AccessAssertionConfig, AccessAssertionVerifier};
use foundation_context::Ctx;
use foundation_core::valtron::valtron_test;
use foundation_netio::shared::client::http_client::{
    BoxedSseFutureStream, BoxedSseIterator, HttpClient,
};
use foundation_netio::shared::client::request_task::HttpExchangeClientTask;
use foundation_netio::shared::http::{
    HttpClientError, SendSafeBody, SimpleHeaders, SimpleResponse, Status,
};
use foundation_netio::websocket::shared::client::{
    MessageDelivery, WebSocketClient, WebSocketConnectConfig,
};
use foundation_netio::websocket::shared::connector::{WebSocketConnector, WsExchangeTask};
use foundation_netio::websocket::shared::error::WebSocketError;
use foundation_netio::PreparedRequest;
use jwt_simple::prelude::{Claims, Duration, RS256KeyPair, RSAKeyPairLike};
use serde_json::json;

struct Keys(Vec<u8>);

#[async_trait::async_trait]
impl HttpClient for Keys {
    async fn send_async(
        &self,
        request: PreparedRequest,
    ) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        assert_eq!(
            request.url.to_string(),
            "https://fixture.cloudflareaccess.com/cdn-cgi/access/certs"
        );
        Ok(SimpleResponse::new(
            Status::OK,
            SimpleHeaders::new(),
            SendSafeBody::Bytes(self.0.clone()),
        ))
    }

    async fn send_sse_async(
        &self,
        _: PreparedRequest,
    ) -> Result<BoxedSseFutureStream, HttpClientError> {
        Err(HttpClientError::Unsupported)
    }

    fn send(&self, _: PreparedRequest) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        Err(HttpClientError::Unsupported)
    }

    fn send_sse(&self, _: PreparedRequest) -> Result<BoxedSseIterator, HttpClientError> {
        Err(HttpClientError::Unsupported)
    }

    fn open_exchange(&self, _: PreparedRequest) -> HttpExchangeClientTask {
        unreachable!("Access key requests use the asynchronous HTTP client")
    }
}

impl WebSocketConnector for Keys {
    fn open_websocket(
        &self,
        _: &str,
        _: WebSocketConnectConfig,
    ) -> Result<WebSocketClient, WebSocketError> {
        unreachable!("Access key requests do not use WebSockets")
    }

    fn open_websocket_task(
        &self,
        _: &str,
        _: WebSocketConnectConfig,
    ) -> Result<(WsExchangeTask, MessageDelivery), WebSocketError> {
        unreachable!("Access key requests do not use WebSockets")
    }
}

#[valtron_test]
async fn an_access_identity_can_operate_only_its_application() {
    let key = RS256KeyPair::generate(2048)
        .expect("fixture key")
        .with_key_id("fixture-key");
    let public = key.public_key().to_components();
    let keys = Arc::new(Keys(
        json!({
            "keys": [{
                "kty": "RSA",
                "kid": "fixture-key",
                "use": "sig",
                "alg": "RS256",
                "n": URL_SAFE_NO_PAD.encode(public.n),
                "e": URL_SAFE_NO_PAD.encode(public.e),
            }]
        })
        .to_string()
        .into_bytes(),
    ));
    let ctx = Ctx::host();
    let mut first = AccessAssertionVerifier::new(
        AccessAssertionConfig::new("fixture".into(), "first".into()),
        keys.clone(),
        ctx.clone(),
    )
    .expect("first Access app");
    let mut second = AccessAssertionVerifier::new(
        AccessAssertionConfig::new("fixture".into(), "second".into()),
        keys,
        ctx,
    )
    .expect("second Access app");
    let issue = |app, email| {
        let claims = Claims::with_custom_claims(
            json!({"type": "app", "email": email}),
            Duration::from_mins(5),
        )
        .with_subject("verified-user")
        .with_issuer("https://fixture.cloudflareaccess.com")
        .with_audiences(HashSet::from([app]));
        key.sign(claims).expect("sign fixture assertion")
    };
    let assertion = issue("first", "dashboard-user@example.test");
    assert_eq!(
        first
            .verify_user(&assertion)
            .await
            .expect("verified email")
            .email,
        "dashboard-user@example.test"
    );
    assert_eq!(
        first
            .verify(&assertion)
            .await
            .expect("admitted identity")
            .subject,
        "verified-user"
    );
    assert!(second.verify(&assertion).await.is_err());
    assert!(first.verify(&issue("first", "")).await.is_err());
    assert_eq!(
        second
            .verify(&issue("second", "other-user@example.test"))
            .await
            .expect("other app identity")
            .subject,
        "verified-user"
    );
}
