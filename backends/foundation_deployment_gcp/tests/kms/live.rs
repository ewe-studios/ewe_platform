//! Live deployment checks with scripted replies from the Cloud KMS boundary.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use foundation_context::env::{CounterSource, IdSource};
use foundation_core::valtron::valtron_test;
use foundation_deployment_gcp::kms::GcpKmsDeployment;
use foundation_deployment_gcp::{test_client, Deployable as _};
use foundation_netio::shared::client::{
    BoxedSseFutureStream, BoxedSseIterator, HttpClient, HttpExchangeClientTask,
};
use foundation_netio::shared::http::{
    HttpClientError, SendSafeBody, SimpleHeaders, SimpleMethod, SimpleResponse, Status,
};
use foundation_netio::websocket::shared::client::{
    MessageDelivery, WebSocketClient, WebSocketConnectConfig,
};
use foundation_netio::websocket::shared::connector::{WebSocketConnector, WsExchangeTask};
use foundation_netio::websocket::shared::error::WebSocketError;
use foundation_netio::PreparedRequest;
use zeroize::Zeroizing;

const RING: &str = "projects/test-project/locations/global/keyRings/ewe-live-test";
const EXISTS: &str = r#"{"error":{"status":"ALREADY_EXISTS"}}"#;
const ENABLED: &str = r#"{"state":"ENABLED"}"#;
const SCHEDULED: &str = r#"{"state":"DESTROY_SCHEDULED"}"#;

struct Exchange {
    method: SimpleMethod,
    target: String,
    status: Status,
    body: &'static str,
}

struct CloudKms {
    replies: Mutex<VecDeque<Exchange>>,
}

impl CloudKms {
    fn new(replies: Vec<Exchange>) -> Arc<Self> {
        Arc::new(Self {
            replies: Mutex::new(replies.into()),
        })
    }

    fn finished(&self) {
        assert!(self
            .replies
            .lock()
            .expect("the reply queue lock")
            .is_empty());
    }
}

#[async_trait::async_trait]
impl HttpClient for CloudKms {
    async fn send_async(
        &self,
        request: PreparedRequest,
    ) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        let reply = self
            .replies
            .lock()
            .expect("the reply queue lock")
            .pop_front()
            .expect("only listed Cloud KMS requests are allowed");
        assert_eq!(request.method, reply.method);
        assert_eq!(
            request.url.to_string(),
            format!("https://cloudkms.googleapis.com/v1/{}", reply.target)
        );
        if reply.target.contains("?cryptoKeyId=") {
            let SendSafeBody::Text(body) = &request.body else {
                panic!("key creation requires a JSON body");
            };
            assert!(body.contains(r#""purpose":"ENCRYPT_DECRYPT""#));
            assert!(
                body.contains(r#""versionTemplate":{"algorithm":"GOOGLE_SYMMETRIC_ENCRYPTION"}"#)
            );
            assert!(body.contains(r#""labels":{"purpose":"ewe-live-test"}"#));
        } else if reply.target.ends_with(":destroy") {
            assert!(matches!(&request.body, SendSafeBody::None));
        }
        Ok(SimpleResponse::new(
            reply.status,
            SimpleHeaders::new(),
            SendSafeBody::Text(reply.body.to_string()),
        ))
    }

    fn send(&self, _: PreparedRequest) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        panic!("the deployment uses the asynchronous client");
    }

    async fn send_sse_async(
        &self,
        _: PreparedRequest,
    ) -> Result<BoxedSseFutureStream, HttpClientError> {
        panic!("Cloud KMS sends unary responses");
    }

    fn send_sse(&self, _: PreparedRequest) -> Result<BoxedSseIterator, HttpClientError> {
        panic!("Cloud KMS sends unary responses");
    }

    fn open_exchange(&self, _: PreparedRequest) -> HttpExchangeClientTask {
        panic!("the deployment uses send_async");
    }
}

impl WebSocketConnector for CloudKms {
    fn open_websocket(
        &self,
        _: &str,
        _: WebSocketConnectConfig,
    ) -> Result<WebSocketClient, WebSocketError> {
        panic!("Cloud KMS uses HTTP requests");
    }

    fn open_websocket_task(
        &self,
        _: &str,
        _: WebSocketConnectConfig,
    ) -> Result<(WsExchangeTask, MessageDelivery), WebSocketError> {
        panic!("Cloud KMS uses HTTP requests");
    }
}

fn ring() -> Exchange {
    Exchange {
        method: SimpleMethod::POST,
        target: "projects/test-project/locations/global/keyRings?keyRingId=ewe-live-test".into(),
        status: Status::Conflict,
        body: EXISTS,
    }
}

fn create(key_id: &str, status: Status, body: &'static str) -> Exchange {
    Exchange {
        method: SimpleMethod::POST,
        target: format!("{RING}/cryptoKeys?cryptoKeyId={key_id}"),
        status,
        body,
    }
}

fn version(key_id: &str, state: &'static str) -> Exchange {
    Exchange {
        method: SimpleMethod::GET,
        target: format!("{RING}/cryptoKeys/{key_id}/cryptoKeyVersions/1"),
        status: Status::OK,
        body: state,
    }
}

fn destroy(key_id: &str, status: Status, body: &'static str) -> Exchange {
    Exchange {
        method: SimpleMethod::POST,
        target: format!("{RING}/cryptoKeys/{key_id}/cryptoKeyVersions/1:destroy"),
        status,
        body,
    }
}

fn test_ids() -> (String, String) {
    let id = CounterSource::new(1).next_id();
    (
        format!("ewe-live-test-{id}"),
        format!("ewe-live-test-wrong-{id}"),
    )
}

fn deployment() -> GcpKmsDeployment {
    GcpKmsDeployment::live("test-project", "global")
        .with_access_token(Zeroizing::new("test-only".to_string()))
}

#[valtron_test(threads = 2, timeout = 10_000)]
async fn live_name_collision_does_not_claim_the_existing_key() {
    let (right, _) = test_ids();
    let server = CloudKms::new(vec![ring(), create(&right, Status::Conflict, EXISTS)]);
    let directory = tempfile::tempdir().expect("temporary deployment state");
    let mut client = test_client(directory.path());
    client.http_client = server.clone();
    let effects = foundation_core::env::simulated(&client.ctx, 1)
        .expect("simulated effects")
        .with_ids(Arc::new(CounterSource::new(1)));
    client.ctx.store(effects);

    let provider = deployment();
    let error = provider
        .deploy(0, client.clone())
        .await
        .expect_err("the existing key must refuse deployment");
    assert!(error.to_string().contains("CreateCryptoKey"));
    provider
        .destroy(0, client)
        .await
        .expect("there is no owned version to destroy");
    server.finished();
}

#[valtron_test(threads = 2, timeout = 10_000)]
async fn live_partial_create_cleans_only_the_version_it_created() {
    let (right, wrong) = test_ids();
    let server = CloudKms::new(vec![
        ring(),
        create(&right, Status::OK, "{}"),
        create(&wrong, Status::Conflict, EXISTS),
        version(&right, ENABLED),
        destroy(&right, Status::OK, SCHEDULED),
    ]);
    let directory = tempfile::tempdir().expect("temporary deployment state");
    let mut client = test_client(directory.path());
    client.http_client = server.clone();
    let effects = foundation_core::env::simulated(&client.ctx, 1)
        .expect("simulated effects")
        .with_ids(Arc::new(CounterSource::new(1)));
    client.ctx.store(effects);

    let provider = deployment();
    let error = provider
        .deploy(0, client.clone())
        .await
        .expect_err("the second key already exists");
    assert!(error.to_string().contains("CreateCryptoKey"));
    provider
        .destroy(0, client)
        .await
        .expect("the owned version is already scheduled");
    server.finished();
}

#[valtron_test(threads = 2, timeout = 10_000)]
async fn live_cleanup_attempts_both_versions_and_can_retry() {
    let (right, wrong) = test_ids();
    let server = CloudKms::new(vec![
        ring(),
        create(&right, Status::OK, "{}"),
        create(&wrong, Status::OK, "{}"),
        version(&right, ENABLED),
        destroy(&right, Status::Forbidden, "{}"),
        version(&wrong, ENABLED),
        destroy(&wrong, Status::OK, SCHEDULED),
        version(&right, ENABLED),
        destroy(&right, Status::OK, SCHEDULED),
        version(&wrong, SCHEDULED),
    ]);
    let directory = tempfile::tempdir().expect("temporary deployment state");
    let mut client = test_client(directory.path());
    client.http_client = server.clone();
    let effects = foundation_core::env::simulated(&client.ctx, 1)
        .expect("simulated effects")
        .with_ids(Arc::new(CounterSource::new(1)));
    client.ctx.store(effects);

    let provider = deployment();
    provider
        .deploy(0, client.clone())
        .await
        .expect("both test keys are new");
    let existing = provider
        .deploy(0, client.clone())
        .await
        .expect_err("a live deployment must keep its existing ownership record");
    assert!(existing.to_string().contains("existing record"));
    let error = provider
        .destroy(0, client.clone())
        .await
        .expect_err("the first destruction request failed");
    assert!(error.to_string().contains("DestroyCryptoKeyVersion"));
    provider
        .destroy(0, client.clone())
        .await
        .expect("the cleanup can retry the recorded versions");
    provider
        .destroy(0, client)
        .await
        .expect("the successful cleanup removes the local record");
    server.finished();
}
