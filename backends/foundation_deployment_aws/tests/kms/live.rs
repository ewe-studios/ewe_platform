//! Verify live key cleanup with an in-memory HTTP client.

use std::collections::VecDeque;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use foundation_core::valtron::valtron_test;
use foundation_db::core::state::FileStateStore;
use foundation_deployment::provider_client::ProviderClient;
use foundation_deployment_aws::{kms::AwsKmsDeployment, test_client, Deployable as _};
use foundation_netio::shared::client::{
    BoxedSseFutureStream, BoxedSseIterator, HttpClient, HttpExchangeClientTask,
};
use foundation_netio::shared::http::{
    HttpClientError, SendSafeBody, SimpleHeader, SimpleHeaders, SimpleMethod, SimpleResponse,
    Status,
};
use foundation_netio::websocket::shared::client::{
    MessageDelivery, WebSocketClient, WebSocketConnectConfig,
};
use foundation_netio::websocket::shared::connector::{WebSocketConnector, WsExchangeTask};
use foundation_netio::websocket::shared::error::WebSocketError;
use foundation_netio::PreparedRequest;
use serde_json::Value;
use zeroize::Zeroizing;

const FIRST_KEY: &str = "11111111-1111-4111-8111-111111111111";
const SECOND_KEY: &str = "22222222-2222-4222-8222-222222222222";

struct Reply {
    target: &'static str,
    key: Option<&'static str>,
    status: Status,
    body: String,
}

struct FakeKms {
    replies: Mutex<VecDeque<Reply>>,
    fail_write_after_second_key: Option<PathBuf>,
}

impl FakeKms {
    fn new(replies: impl IntoIterator<Item = Reply>) -> Arc<Self> {
        Arc::new(Self {
            replies: Mutex::new(replies.into_iter().collect()),
            fail_write_after_second_key: None,
        })
    }

    fn fail_write_after_second_key(
        replies: impl IntoIterator<Item = Reply>,
        marker: PathBuf,
    ) -> Arc<Self> {
        Arc::new(Self {
            replies: Mutex::new(replies.into_iter().collect()),
            fail_write_after_second_key: Some(marker),
        })
    }

    fn finished(&self) {
        assert!(self.replies.lock().expect("AWS reply queue").is_empty());
    }
}

#[async_trait::async_trait]
impl HttpClient for FakeKms {
    async fn send_async(
        &self,
        request: PreparedRequest,
    ) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        let reply = self
            .replies
            .lock()
            .expect("AWS reply queue")
            .pop_front()
            .expect("only listed AWS requests are permitted");
        assert_eq!(request.method, SimpleMethod::POST);
        assert_eq!(
            request.url.to_string(),
            "https://kms.us-east-1.amazonaws.com/"
        );
        assert_eq!(
            request.headers[&SimpleHeader::custom("X-Amz-Target")],
            [reply.target]
        );
        let SendSafeBody::Text(body) = request.body else {
            panic!("the AWS request needs a JSON body");
        };
        let request: Value = serde_json::from_str(&body).expect("the AWS request JSON");
        assert_eq!(request.get("KeyId").and_then(Value::as_str), reply.key);
        if let Some(marker) = self
            .fail_write_after_second_key
            .as_ref()
            .filter(|_| reply.target == "TrentService.CreateKey" && reply.body.contains(SECOND_KEY))
        {
            std::fs::write(marker, []).expect("fail the next state write");
        }
        Ok(SimpleResponse::new(
            reply.status,
            SimpleHeaders::new(),
            SendSafeBody::Text(reply.body),
        ))
    }

    fn send(&self, _: PreparedRequest) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        panic!("the provider uses asynchronous requests")
    }

    async fn send_sse_async(
        &self,
        _: PreparedRequest,
    ) -> Result<BoxedSseFutureStream, HttpClientError> {
        panic!("AWS key cleanup has no server-sent events")
    }

    fn send_sse(&self, _: PreparedRequest) -> Result<BoxedSseIterator, HttpClientError> {
        panic!("AWS key cleanup has no server-sent events")
    }

    fn open_exchange(&self, _: PreparedRequest) -> HttpExchangeClientTask {
        panic!("the provider uses send_async")
    }
}

impl WebSocketConnector for FakeKms {
    fn open_websocket(
        &self,
        _: &str,
        _: WebSocketConnectConfig,
    ) -> Result<WebSocketClient, WebSocketError> {
        panic!("AWS key cleanup has no WebSocket requests")
    }

    fn open_websocket_task(
        &self,
        _: &str,
        _: WebSocketConnectConfig,
    ) -> Result<(WsExchangeTask, MessageDelivery), WebSocketError> {
        panic!("AWS key cleanup has no WebSocket requests")
    }
}

fn client(directory: &tempfile::TempDir, server: Arc<FakeKms>) -> ProviderClient<FileStateStore> {
    let mut client = test_client(directory.path());
    client.http_client = server;
    let effects = foundation_core::env::simulated(&client.ctx, 1).expect("simulated effects");
    client.ctx.store(effects);
    client
}

fn deployment() -> AwsKmsDeployment {
    AwsKmsDeployment::live("us-east-1").with_live_credentials(
        Zeroizing::new("test-id".to_string()),
        Zeroizing::new("test-secret".to_string()),
        None,
    )
}

fn schedule(key: &'static str, status: Status, body: impl Into<String>) -> Reply {
    Reply {
        target: "TrentService.ScheduleKeyDeletion",
        key: Some(key),
        status,
        body: body.into(),
    }
}

fn scheduled(key: &'static str) -> Reply {
    schedule(
        key,
        Status::OK,
        serde_json::json!({"KeyId": key, "KeyState": "PendingDeletion"}).to_string(),
    )
}

async fn store_record(
    deployment: &AwsKmsDeployment,
    client: &ProviderClient<FileStateStore>,
    endpoint: &str,
) {
    let state = serde_json::json!({
        "layer": "live",
        "region": "us-east-1",
        "endpoint": endpoint,
        "key_id": FIRST_KEY,
        "wrong_key_id": SECOND_KEY,
        "service": null
    });
    deployment
        .store(client)
        .store_typed("0", &state, &client.ctx)
        .await
        .expect("write old-format owned key record");
}

#[valtron_test]
async fn cleanup_keeps_only_the_failed_key_and_replays_it() {
    let server = FakeKms::new([
        schedule(
            FIRST_KEY,
            Status::Forbidden,
            r#"{"__type":"AccessDeniedException"}"#,
        ),
        scheduled(SECOND_KEY),
        scheduled(FIRST_KEY),
    ]);
    let directory = tempfile::tempdir().expect("private test state");
    let client = client(&directory, server.clone());
    let provider = deployment();
    store_record(&provider, &client, "https://kms.us-east-1.amazonaws.com").await;

    let failure = provider
        .destroy(0, client.clone())
        .await
        .expect_err("first key failed");
    assert!(failure.to_string().contains(FIRST_KEY));
    let saved: Value = provider
        .store(&client)
        .get_typed("0")
        .await
        .expect("read recovery state")
        .expect("failed cleanup retains its record");
    assert_eq!(saved["key_id"], FIRST_KEY);
    assert_eq!(saved["wrong_key_id"], SECOND_KEY);
    assert_eq!(saved["key_deletion_scheduled"], false);
    assert_eq!(saved["wrong_key_deletion_scheduled"], true);

    provider
        .destroy(0, client.clone())
        .await
        .expect("replay the failed key");
    provider
        .destroy(0, client)
        .await
        .expect("successful cleanup removes its record");
    server.finished();
}

#[valtron_test]
async fn cleanup_confirms_an_already_scheduled_owned_key() {
    for (status, reason) in [
        (
            Status::BadRequest,
            r#"{"__type":"com.amazonaws.kms#KMSInvalidStateException"}"#,
        ),
        (Status::Conflict, r#"{"code":"KMSInvalidStateException"}"#),
    ] {
        let server = FakeKms::new([
            schedule(FIRST_KEY, status, reason),
            Reply {
                target: "TrentService.DescribeKey",
                key: Some(FIRST_KEY),
                status: Status::OK,
                body: serde_json::json!({
                    "KeyMetadata": {
                        "KeyId": FIRST_KEY,
                        "Arn": format!("arn:aws:kms:us-east-1:000000000000:key/{FIRST_KEY}"),
                        "KeyState": "PendingDeletion"
                    }
                })
                .to_string(),
            },
            scheduled(SECOND_KEY),
        ]);
        let directory = tempfile::tempdir().expect("private test state");
        let client = client(&directory, server.clone());
        let provider = deployment();
        store_record(&provider, &client, "https://kms.us-east-1.amazonaws.com").await;

        provider
            .destroy(0, client)
            .await
            .expect("both owned keys are scheduled");
        server.finished();
    }
}

#[valtron_test]
async fn cleanup_keeps_state_when_an_error_discriminator_is_malformed() {
    let server = FakeKms::new([
        schedule(FIRST_KEY, Status::BadRequest, r#"{"__type":false}"#),
        scheduled(SECOND_KEY),
    ]);
    let directory = tempfile::tempdir().expect("private test state");
    let client = client(&directory, server.clone());
    let provider = deployment();
    store_record(&provider, &client, "https://kms.us-east-1.amazonaws.com").await;

    provider
        .destroy(0, client.clone())
        .await
        .expect_err("the malformed error is not a confirmed deletion");
    let saved: Value = provider
        .store(&client)
        .get_typed("0")
        .await
        .expect("read state")
        .expect("retain failed cleanup");
    assert_eq!(saved["key_deletion_scheduled"], false);
    assert_eq!(saved["wrong_key_deletion_scheduled"], true);
    server.finished();
}

#[valtron_test]
async fn cleanup_rejects_missing_or_invalid_owned_keys_before_contacting_aws() {
    let server = FakeKms::new([]);
    let directory = tempfile::tempdir().expect("private test state");
    let client = client(&directory, server.clone());
    let provider = deployment();
    for invalid in [None, Some(""), Some(SECOND_KEY), Some("alias/aws/kms")] {
        store_record(&provider, &client, "https://kms.us-east-1.amazonaws.com").await;
        let store = provider.store(&client);
        let mut saved: Value = store
            .get_typed("0")
            .await
            .expect("read state")
            .expect("owned record");
        if let Some(key_id) = invalid {
            saved["key_id"] = Value::String(key_id.into());
        } else {
            saved
                .as_object_mut()
                .expect("owned state object")
                .remove("key_id");
        }
        store
            .store_typed("0", &saved, &client.ctx)
            .await
            .expect("write invalid record");

        provider
            .destroy(0, client.clone())
            .await
            .expect_err("reject the invalid key record");
        let retained: Option<Value> = store.get_typed("0").await.expect("read retained record");
        assert_eq!(retained, Some(saved));
    }
    server.finished();
}

#[valtron_test]
async fn cleanup_rejects_a_mismatched_endpoint_before_contacting_aws() {
    let server = FakeKms::new([]);
    let directory = tempfile::tempdir().expect("private test state");
    let client = client(&directory, server.clone());
    let provider = deployment();
    store_record(&provider, &client, "https://wrong.example").await;

    let failure = provider
        .destroy(0, client)
        .await
        .expect_err("reject the mismatched endpoint");
    assert!(failure.to_string().contains("saved service or endpoint"));
    server.finished();
}

fn created(key: &'static str) -> Reply {
    Reply {
        target: "TrentService.CreateKey",
        key: None,
        status: Status::OK,
        body: serde_json::json!({"KeyMetadata": {"KeyId": key}}).to_string(),
    }
}

fn create_failure(status: Status) -> Reply {
    Reply {
        target: "TrentService.CreateKey",
        key: None,
        status,
        body: r#"{"message":"the fixture refuses creation"}"#.into(),
    }
}

fn fail_marked_write(path: &Path) -> io::Result<std::fs::File> {
    match std::fs::remove_file(path.with_file_name("fail-next-state-write")) {
        Ok(()) => Err(io::Error::other("injected state write failure")),
        Err(error) if error.kind() == io::ErrorKind::NotFound => std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path),
        Err(error) => Err(error),
    }
}

#[valtron_test]
async fn failed_second_create_keeps_the_first_key_when_rollback_fails() {
    let server = FakeKms::new([
        created(FIRST_KEY),
        create_failure(Status::Forbidden),
        schedule(
            FIRST_KEY,
            Status::Forbidden,
            r#"{"message":"the fixture refuses cleanup"}"#,
        ),
        scheduled(FIRST_KEY),
    ]);
    let directory = tempfile::tempdir().expect("private test state");
    let client = client(&directory, server.clone());
    let provider = deployment();

    let error = provider
        .deploy(0, client.clone())
        .await
        .expect_err("the second creation fails")
        .to_string();
    assert!(error.contains("refuses creation"));
    assert!(error.contains("refuses cleanup"));
    assert!(error.contains(FIRST_KEY));
    let state: Value = provider
        .store(&client)
        .get_typed("0")
        .await
        .expect("read retained state")
        .expect("known key is retained");
    assert_eq!(state["key_id"], FIRST_KEY);
    assert!(state["wrong_key_id"].is_null());
    assert_eq!(state["provisioning"], "known_resources");
    assert!(!state.to_string().contains("test-secret"));
    let existing = provider
        .deploy(0, client.clone())
        .await
        .expect_err("retain the existing record");
    assert!(existing
        .to_string()
        .contains("already has an ownership record"));
    provider
        .destroy(0, client)
        .await
        .expect("replay only the known key");
    server.finished();
}

#[valtron_test]
async fn an_unconfirmed_second_create_is_recorded_without_repeating_it() {
    let server = FakeKms::new([
        created(FIRST_KEY),
        create_failure(Status::ServiceUnavailable),
        scheduled(FIRST_KEY),
    ]);
    let directory = tempfile::tempdir().expect("private test state");
    let client = client(&directory, server.clone());
    let provider = deployment();

    let error = provider
        .deploy(0, client.clone())
        .await
        .expect_err("creation outcome is unknown");
    assert!(error
        .to_string()
        .contains("creation of the second AWS key is unconfirmed"));
    let state: Value = provider
        .store(&client)
        .get_typed("0")
        .await
        .expect("read retained state")
        .expect("uncertain create is retained");
    assert_eq!(state["key_id"], FIRST_KEY);
    assert!(state["wrong_key_id"].is_null());
    assert_eq!(state["provisioning"], "second_unconfirmed");
    assert_eq!(state["key_deletion_scheduled"], true);

    let replay = provider
        .destroy(0, client)
        .await
        .expect_err("unknown resource cannot be resolved locally");
    assert!(replay
        .to_string()
        .contains("creation of the second AWS key is unconfirmed"));
    server.finished();
}

#[valtron_test]
async fn failed_state_write_after_creation_rolls_back_both_known_keys() {
    let directory = tempfile::tempdir().expect("private test state");
    let marker = directory
        .path()
        .join("kms-state/resources-v1/fail-next-state-write");
    let server = FakeKms::fail_write_after_second_key(
        [
            created(FIRST_KEY),
            created(SECOND_KEY),
            scheduled(FIRST_KEY),
            schedule(
                SECOND_KEY,
                Status::Forbidden,
                r#"{"message":"the fixture refuses cleanup"}"#,
            ),
            scheduled(SECOND_KEY),
        ],
        marker,
    );
    let mut client = client(&directory, server.clone());
    Arc::get_mut(&mut client.state_store)
        .expect("fresh test store")
        .set_state_file_creator(fail_marked_write);
    let provider = deployment();

    let error = provider
        .deploy(0, client.clone())
        .await
        .expect_err("saving the completed state fails")
        .to_string();
    assert!(error.contains("injected state write failure"));
    assert!(error.contains("refuses cleanup"));
    let state: Value = provider
        .store(&client)
        .get_typed("0")
        .await
        .expect("read recovery state")
        .expect("unfinished rollback retains ownership");
    assert_eq!(state["key_id"], FIRST_KEY);
    assert_eq!(state["wrong_key_id"], SECOND_KEY);
    assert_eq!(state["key_deletion_scheduled"], true);
    assert_eq!(state["wrong_key_deletion_scheduled"], false);

    provider
        .destroy(0, client)
        .await
        .expect("replay only the remaining key");
    server.finished();
}

#[valtron_test]
async fn a_ready_legacy_record_blocks_a_second_deployment() {
    let server = FakeKms::new([]);
    let directory = tempfile::tempdir().expect("private test state");
    let client = client(&directory, server.clone());
    let provider = deployment();
    store_record(&provider, &client, "https://kms.us-east-1.amazonaws.com").await;
    let store = provider.store(&client);
    let original: Option<Value> = store.get_typed("0").await.expect("read original record");

    let error = provider
        .deploy(0, client)
        .await
        .expect_err("the existing deployment keeps its ownership");
    assert!(error
        .to_string()
        .contains("already has an ownership record"));
    let saved: Option<Value> = store.get_typed("0").await.expect("read retained record");
    assert_eq!(saved, original);
    server.finished();
}

#[valtron_test]
async fn inconsistent_partial_state_is_rejected_before_cleanup() {
    let server = FakeKms::new([]);
    let directory = tempfile::tempdir().expect("private test state");
    let client = client(&directory, server.clone());
    let provider = deployment();
    let store = provider.store(&client);

    for phase in ["first_unconfirmed", "second_unconfirmed"] {
        store_record(&provider, &client, "https://kms.us-east-1.amazonaws.com").await;
        let mut state: Value = store
            .get_typed("0")
            .await
            .expect("read state")
            .expect("existing record");
        state["provisioning"] = Value::String(phase.into());
        store
            .store_typed("0", &state, &client.ctx)
            .await
            .expect("write inconsistent record");
        let error = provider
            .destroy(0, client.clone())
            .await
            .expect_err("the phase contradicts the recorded keys");
        assert!(error.to_string().contains("invalid AWS key ownership"));
        let saved: Option<Value> = store.get_typed("0").await.expect("read retained state");
        assert_eq!(saved, Some(state));
    }
    server.finished();
}

#[valtron_test]
async fn a_failed_reservation_stops_before_provisioning() {
    let server = FakeKms::new([]);
    let directory = tempfile::tempdir().expect("private test state");
    let mut client = client(&directory, server.clone());
    Arc::get_mut(&mut client.state_store)
        .expect("fresh test store")
        .set_state_file_creator(|_| Err(io::Error::other("the fixture cannot reserve ownership")));

    let error = deployment()
        .deploy(0, client)
        .await
        .expect_err("provisioning requires a recorded reservation");
    assert!(error.to_string().contains("cannot reserve ownership"));
    server.finished();
}
