//! Live deployment checks with scripted replies from the Cloud KMS boundary.

use std::collections::VecDeque;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use foundation_context::env::{CounterSource, IdSource};
use foundation_core::valtron::valtron_test;
use foundation_db::state::StateStore as _;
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
    status: Option<Status>,
    body: &'static str,
}

struct CloudKms {
    replies: Mutex<VecDeque<Exchange>>,
    fail_write_after_create: Option<(String, PathBuf)>,
}

impl CloudKms {
    fn new(replies: Vec<Exchange>) -> Arc<Self> {
        Arc::new(Self {
            replies: Mutex::new(replies.into()),
            fail_write_after_create: None,
        })
    }

    fn fail_write_after_create(replies: Vec<Exchange>, key: &str, marker: PathBuf) -> Arc<Self> {
        Arc::new(Self {
            replies: Mutex::new(replies.into()),
            fail_write_after_create: Some((format!("{RING}/cryptoKeys?cryptoKeyId={key}"), marker)),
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
        if let Some((target, marker)) = &self.fail_write_after_create {
            if &reply.target == target {
                std::fs::write(marker, []).expect("mark the next ownership state write to fail");
            }
        }
        let status = reply.status.ok_or(HttpClientError::ConnectionError)?;
        Ok(SimpleResponse::new(
            status,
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
        status: Some(Status::Conflict),
        body: EXISTS,
    }
}

fn create(key_id: &str, status: Status, body: &'static str) -> Exchange {
    Exchange {
        method: SimpleMethod::POST,
        target: format!("{RING}/cryptoKeys?cryptoKeyId={key_id}"),
        status: Some(status),
        body,
    }
}

fn version(key_id: &str, state: &'static str) -> Exchange {
    Exchange {
        method: SimpleMethod::GET,
        target: format!("{RING}/cryptoKeys/{key_id}/cryptoKeyVersions/1"),
        status: Some(Status::OK),
        body: state,
    }
}

fn destroy(key_id: &str, status: Status, body: &'static str) -> Exchange {
    Exchange {
        method: SimpleMethod::POST,
        target: format!("{RING}/cryptoKeys/{key_id}/cryptoKeyVersions/1:destroy"),
        status: Some(status),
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

fn fail_marked_state_write(path: &Path) -> io::Result<std::fs::File> {
    match std::fs::remove_file(path.with_file_name("fail-next-state-write")) {
        Ok(()) => Err(io::Error::other("injected ownership checkpoint failure")),
        Err(error) if error.kind() == io::ErrorKind::NotFound => std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path),
        Err(error) => Err(error),
    }
}

#[valtron_test(threads = 2, timeout = 10_000)]
async fn failed_reservation_sends_no_provider_requests() {
    let server = CloudKms::new(vec![]);
    let directory = tempfile::tempdir().expect("temporary deployment state");
    let mut client = test_client(directory.path());
    client.http_client = server.clone();
    Arc::get_mut(&mut client.state_store)
        .expect("fresh test state store")
        .set_state_file_creator(|_| {
            Err(io::Error::other("injected ownership reservation failure"))
        });
    let effects = foundation_core::env::simulated(&client.ctx, 1).expect("simulated effects");
    client.ctx.store(effects);

    let error = deployment()
        .deploy(0, client)
        .await
        .expect_err("the provider must stop before provisioning");
    assert!(error
        .to_string()
        .contains("injected ownership reservation failure"));
    server.finished();
}

#[valtron_test(threads = 2, timeout = 10_000)]
async fn failed_first_checkpoint_and_rollback_keeps_the_confirmed_version_for_recovery() {
    let (right, _) = test_ids();
    let directory = tempfile::tempdir().expect("temporary deployment state");
    let resources = directory.path().join("kms-state/resources-v1");
    std::fs::create_dir_all(&resources).expect("create the test state directory");
    let initial = CloudKms::fail_write_after_create(
        vec![
            ring(),
            create(&right, Status::OK, "{}"),
            version(&right, ENABLED),
            destroy(&right, Status::Forbidden, "{}"),
        ],
        &right,
        resources.join("fail-next-state-write"),
    );
    let mut client = test_client(directory.path());
    client.http_client = initial.clone();
    Arc::get_mut(&mut client.state_store)
        .expect("fresh test state store")
        .set_state_file_creator(fail_marked_state_write);
    let effects = foundation_core::env::simulated(&client.ctx, 1)
        .expect("simulated effects")
        .with_ids(Arc::new(CounterSource::new(1)));
    client.ctx.store(effects);

    let error = deployment()
        .deploy(0, client)
        .await
        .expect_err("checkpoint and direct cleanup fail")
        .to_string();
    assert!(
        error.contains("injected ownership checkpoint failure"),
        "{error}"
    );
    assert!(error.contains("DestroyCryptoKeyVersion"), "{error}");
    initial.finished();

    let recovery = CloudKms::new(vec![
        version(&right, ENABLED),
        destroy(&right, Status::OK, SCHEDULED),
    ]);
    let mut reopened = test_client(directory.path());
    reopened.http_client = recovery.clone();
    let provider = deployment();
    let store = provider.store(&reopened);
    let saved: serde_json::Value = store
        .get_typed("0")
        .await
        .expect("read ownership after restart")
        .expect("failed cleanup retains the original record");
    assert!(saved.get("pending_create").is_none());
    assert_eq!(
        saved["live_key_versions"],
        serde_json::json!([format!("{RING}/cryptoKeys/{right}/cryptoKeyVersions/1")])
    );
    provider
        .destroy(0, reopened)
        .await
        .expect("retry only the confirmed version");
    assert!(store
        .get("0")
        .await
        .expect("read ownership after cleanup")
        .is_none());
    recovery.finished();
}

#[valtron_test(threads = 2, timeout = 10_000)]
async fn lost_second_create_reply_keeps_pending_state_and_never_retries_creation() {
    let (right, wrong) = test_ids();
    let mut lost = create(&wrong, Status::OK, "{}");
    lost.status = None;
    let initial = CloudKms::new(vec![
        ring(),
        create(&right, Status::OK, "{}"),
        lost,
        version(&right, ENABLED),
        destroy(&right, Status::OK, SCHEDULED),
    ]);
    let directory = tempfile::tempdir().expect("temporary deployment state");
    let mut client = test_client(directory.path());
    client.http_client = initial.clone();
    let effects = foundation_core::env::simulated(&client.ctx, 1)
        .expect("simulated effects")
        .with_ids(Arc::new(CounterSource::new(1)));
    client.ctx.store(effects);

    let error = deployment()
        .deploy(0, client)
        .await
        .expect_err("the second create response is uncertain")
        .to_string();
    assert!(error.contains("the Cloud KMS request"), "{error}");
    assert!(
        error.contains("creation of the second Google Cloud key is unconfirmed"),
        "{error}"
    );
    initial.finished();

    let recovery = CloudKms::new(vec![version(&right, SCHEDULED)]);
    let mut reopened = test_client(directory.path());
    reopened.http_client = recovery.clone();
    let effects = foundation_core::env::simulated(&reopened.ctx, 1).expect("simulated effects");
    reopened.ctx.store(effects);
    let provider = deployment();
    let store = provider.store(&reopened);
    let saved: serde_json::Value = store.get_typed("0").await.unwrap().unwrap();
    assert_eq!(saved["pending_create"], "second");
    assert_eq!(
        saved["live_key_versions"],
        serde_json::json!([format!("{RING}/cryptoKeys/{right}/cryptoKeyVersions/1")])
    );

    let duplicate = provider.deploy(0, reopened.clone()).await.unwrap_err();
    assert!(duplicate.to_string().contains("existing record"));
    let failed = provider.destroy(0, reopened).await.unwrap_err();
    assert!(failed
        .to_string()
        .contains("creation of the second Google Cloud key is unconfirmed"));
    let retained: serde_json::Value = store.get_typed("0").await.unwrap().unwrap();
    assert_eq!(retained, saved);
    recovery.finished();
}

#[valtron_test(threads = 2, timeout = 10_000)]
async fn legacy_partial_ownership_replays_without_a_pending_create() {
    let (right, wrong) = test_ids();
    let server = CloudKms::new(vec![
        version(&right, ENABLED),
        destroy(&right, Status::OK, SCHEDULED),
    ]);
    let directory = tempfile::tempdir().expect("temporary deployment state");
    let mut client = test_client(directory.path());
    client.http_client = server.clone();
    let provider = deployment();
    let store = provider.store(&client);
    let right_name = format!("{RING}/cryptoKeys/{right}");
    let version = format!("{right_name}/cryptoKeyVersions/1");
    store
        .store_typed(
            "0",
            &serde_json::json!({
                "layer": "live",
                "endpoint": "https://cloudkms.googleapis.com",
                "project": "test-project",
                "location": "global",
                "key_ring": "ewe-live-test",
                "key_name": right_name,
                "wrong_key_name": format!("{RING}/cryptoKeys/{wrong}"),
                "live_key_versions": [version],
                "service": null,
            }),
            &client.ctx,
        )
        .await
        .expect("save the legacy record");

    provider
        .destroy(0, client)
        .await
        .expect("replay only the known legacy version");
    assert!(store.get("0").await.unwrap().is_none());
    server.finished();
}
