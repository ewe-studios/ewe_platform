//! Verify AWS and Google Cloud credential selection with a scripted client.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use foundation_auth::keystore::kms::{AwsKmsBackend, GcpKmsBackend};
use foundation_auth::keystore::{KeyStoreError, KmsBackend, SecretRef};
use foundation_compact::crypto::SecureBytes;
use foundation_core::valtron::valtron_test;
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

const AWS_TOKEN: &str = "http://169.254.169.254/latest/api/token";
const AWS_ROLE: &str = "http://169.254.169.254/latest/meta-data/iam/security-credentials/";
const AWS_ROLE_CREDENTIALS: &str =
    "http://169.254.169.254/latest/meta-data/iam/security-credentials/test-role";
const AWS_KMS: &str = "https://kms.us-east-1.amazonaws.com/";
const GOOGLE_TOKEN: &str =
    "http://metadata.google.internal/computeMetadata/v1/instance/service-accounts/default/token";
const GOOGLE_KMS: &str = "https://cloudkms.googleapis.com/v1/projects/mock/locations/global/keyRings/mock/cryptoKeys/mock:encrypt";
const GOOGLE_KEY: &str = "projects/mock/locations/global/keyRings/mock/cryptoKeys/mock";

struct Exchange {
    method: SimpleMethod,
    url: &'static str,
    authorization: Authorization,
    reply: &'static str,
}

enum Authorization {
    None,
    Aws,
    Bearer,
}

struct ScriptedKms(Mutex<VecDeque<Exchange>>);

impl ScriptedKms {
    fn new(exchanges: impl IntoIterator<Item = Exchange>) -> Arc<Self> {
        Arc::new(Self(Mutex::new(exchanges.into_iter().collect())))
    }

    fn finished(&self) {
        assert!(self.0.lock().expect("scripted exchanges").is_empty());
    }
}

#[async_trait::async_trait]
impl HttpClient for ScriptedKms {
    async fn send_async(
        &self,
        request: PreparedRequest,
    ) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        let response = self
            .0
            .lock()
            .expect("scripted exchanges")
            .pop_front()
            .expect("an unexpected request reached the credential transport");
        assert_eq!(request.method, response.method);
        assert_eq!(request.url.to_string(), response.url);
        let authorization = request.headers.get(&SimpleHeader::AUTHORIZATION);
        match response.authorization {
            Authorization::None => assert!(authorization.is_none()),
            Authorization::Aws => {
                assert!(
                    authorization.expect("AWS signature")[0].contains("Credential=fixture-aws/")
                );
                assert_eq!(
                    request.headers[&SimpleHeader::custom("X-Amz-Security-Token")],
                    ["fixture-session"]
                );
            }
            Authorization::Bearer => {
                assert_eq!(
                    authorization.expect("Google Cloud bearer token"),
                    &["Bearer fixture-gcp"]
                );
            }
        }
        Ok(SimpleResponse::new(
            Status::OK,
            SimpleHeaders::new(),
            SendSafeBody::Text(response.reply.into()),
        ))
    }

    fn send(&self, _: PreparedRequest) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        panic!("the key service uses asynchronous requests")
    }

    async fn send_sse_async(
        &self,
        _: PreparedRequest,
    ) -> Result<BoxedSseFutureStream, HttpClientError> {
        panic!("the key service has no event stream")
    }

    fn send_sse(&self, _: PreparedRequest) -> Result<BoxedSseIterator, HttpClientError> {
        panic!("the key service has no event stream")
    }

    fn open_exchange(&self, _: PreparedRequest) -> HttpExchangeClientTask {
        panic!("the key service uses send_async")
    }
}

impl WebSocketConnector for ScriptedKms {
    fn open_websocket(
        &self,
        _: &str,
        _: WebSocketConnectConfig,
    ) -> Result<WebSocketClient, WebSocketError> {
        panic!("the key service has no WebSocket requests")
    }

    fn open_websocket_task(
        &self,
        _: &str,
        _: WebSocketConnectConfig,
    ) -> Result<(WsExchangeTask, MessageDelivery), WebSocketError> {
        panic!("the key service has no WebSocket requests")
    }
}

fn aws_exchange(url: &'static str) -> Exchange {
    Exchange {
        method: SimpleMethod::POST,
        url,
        authorization: Authorization::Aws,
        reply: r#"{"CiphertextBlob":"YQ=="}"#,
    }
}

fn google_exchange() -> Exchange {
    Exchange {
        method: SimpleMethod::POST,
        url: GOOGLE_KMS,
        authorization: Authorization::Bearer,
        reply: r#"{"ciphertext":"YQ=="}"#,
    }
}

#[valtron_test]
async fn missing_or_invalid_credentials_send_no_requests() {
    let transport = ScriptedKms::new([]);
    let (ctx, _) = crate::common::test_ctx();
    let aws = || {
        AwsKmsBackend::new(
            "us-east-1".into(),
            "key".into(),
            transport.clone(),
            ctx.clock(),
        )
    };
    let google = || GcpKmsBackend::new(GOOGLE_KEY.into(), transport.clone());

    let error = aws()
        .encrypt(b"dek", b"record")
        .await
        .expect_err("missing AWS source");
    assert!(matches!(error, KeyStoreError::KekUnavailable(_)));
    let error = aws()
        .with_credentials("key", " ", None)
        .encrypt(b"dek", b"record")
        .await
        .expect_err("empty AWS secret");
    assert!(matches!(error, KeyStoreError::KekUnavailable(_)));
    let error = google()
        .encrypt(b"dek", b"record")
        .await
        .expect_err("missing Google Cloud source");
    assert!(matches!(error, KeyStoreError::KekUnavailable(_)));
    let error = google()
        .with_token(SecretRef::Inline(SecureBytes::new(vec![0xff])))
        .encrypt(b"dek", b"record")
        .await
        .expect_err("invalid Google Cloud access token");
    assert!(matches!(error, KeyStoreError::Config(_)));
    let error = google()
        .with_token(SecretRef::Environment("FIXTURE_GCP_VARIABLE".into()))
        .encrypt(b"dek", b"record")
        .await
        .expect_err("unresolved Google Cloud token");
    assert!(matches!(error, KeyStoreError::KekUnavailable(_)));
    transport.finished();
}

#[valtron_test]
async fn supplied_credentials_go_directly_to_the_selected_key_service() {
    let transport = ScriptedKms::new([aws_exchange("https://fixture.example/"), google_exchange()]);
    let (ctx, _) = crate::common::test_ctx();
    let aws = AwsKmsBackend::new(
        "us-east-1".into(),
        "key".into(),
        transport.clone(),
        ctx.clock(),
    )
    .with_credentials(
        "fixture-aws",
        "fixture-secret",
        Some("fixture-session".into()),
    )
    .with_endpoint("https://fixture.example");
    let gcp = GcpKmsBackend::new(GOOGLE_KEY.into(), transport.clone())
        .with_token(SecretRef::Inline(SecureBytes::new(b"fixture-gcp".to_vec())));

    assert!(!format!("{aws:?}").contains("fixture-secret"));
    assert!(!format!("{gcp:?}").contains("fixture-gcp"));
    assert_eq!(
        aws.encrypt(b"dek", b"record").await.expect("AWS encrypt"),
        b"a"
    );
    assert_eq!(
        gcp.encrypt(b"dek", b"record")
            .await
            .expect("Google Cloud encrypt"),
        b"a"
    );
    transport.finished();
}

#[valtron_test]
async fn metadata_is_used_only_when_explicitly_selected() {
    let transport = ScriptedKms::new([
        Exchange {
            method: SimpleMethod::PUT,
            url: AWS_TOKEN,
            authorization: Authorization::None,
            reply: "fixture-metadata-token",
        },
        Exchange {
            method: SimpleMethod::GET,
            url: AWS_ROLE,
            authorization: Authorization::None,
            reply: "test-role",
        },
        Exchange {
            method: SimpleMethod::GET,
            url: AWS_ROLE_CREDENTIALS,
            authorization: Authorization::None,
            reply: r#"{"AccessKeyId":"fixture-aws","SecretAccessKey":"fixture-secret","Token":"fixture-session"}"#,
        },
        aws_exchange(AWS_KMS),
        Exchange {
            method: SimpleMethod::GET,
            url: GOOGLE_TOKEN,
            authorization: Authorization::None,
            reply: r#"{"access_token":"fixture-gcp"}"#,
        },
        google_exchange(),
    ]);
    let (ctx, _) = crate::common::test_ctx();
    let aws = AwsKmsBackend::new(
        "us-east-1".into(),
        "key".into(),
        transport.clone(),
        ctx.clock(),
    )
    .with_instance_metadata();
    let google = GcpKmsBackend::new(GOOGLE_KEY.into(), transport.clone()).with_workload_identity();

    assert_eq!(
        aws.encrypt(b"dek", b"record").await.expect("AWS encrypt"),
        b"a"
    );
    assert_eq!(
        google
            .encrypt(b"dek", b"record")
            .await
            .expect("Google Cloud encrypt"),
        b"a"
    );
    transport.finished();
}

#[valtron_test]
async fn invalid_metadata_credentials_do_not_reach_a_key_service() {
    let transport = ScriptedKms::new([
        Exchange {
            method: SimpleMethod::PUT,
            url: AWS_TOKEN,
            authorization: Authorization::None,
            reply: "fixture-metadata-token",
        },
        Exchange {
            method: SimpleMethod::GET,
            url: AWS_ROLE,
            authorization: Authorization::None,
            reply: "test-role",
        },
        Exchange {
            method: SimpleMethod::GET,
            url: AWS_ROLE_CREDENTIALS,
            authorization: Authorization::None,
            reply: r#"{"AccessKeyId":"fixture-aws","SecretAccessKey":"fixture-secret"}"#,
        },
        Exchange {
            method: SimpleMethod::GET,
            url: GOOGLE_TOKEN,
            authorization: Authorization::None,
            reply: r#"{"access_token":" "}"#,
        },
    ]);
    let (ctx, _) = crate::common::test_ctx();
    let aws = AwsKmsBackend::new(
        "us-east-1".into(),
        "key".into(),
        transport.clone(),
        ctx.clock(),
    )
    .with_instance_metadata();
    let google = GcpKmsBackend::new(GOOGLE_KEY.into(), transport.clone()).with_workload_identity();

    let aws_error = aws
        .encrypt(b"dek", b"record")
        .await
        .expect_err("missing session token");
    assert!(matches!(aws_error, KeyStoreError::KekUnavailable(_)));
    assert!(!aws_error.to_string().contains("fixture-secret"));
    let google_error = google
        .encrypt(b"dek", b"record")
        .await
        .expect_err("empty access token");
    assert!(matches!(google_error, KeyStoreError::KekUnavailable(_)));
    transport.finished();
}
