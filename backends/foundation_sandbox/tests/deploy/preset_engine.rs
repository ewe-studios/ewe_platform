//! Check when a project deployment opens a Docker Engine client.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use foundation_context::Ctx;
use foundation_core::valtron::{TaskIterator, TaskStatus};
use foundation_deployment_cloudflare::deploy::ContainerImage;
use foundation_netio::shared::client::http_client::{
    BoxedSseFutureStream, BoxedSseIterator, HttpClient,
};
use foundation_netio::shared::client::request::PreparedRequest;
use foundation_netio::shared::client::request_task::{
    HttpExchange, HttpExchangeClientTask, HttpExchangePending,
};
use foundation_netio::shared::http::{
    HttpClientError, SendSafeBody, SimpleHeader, SimpleHeaders, SimpleResponse, Status,
};
use foundation_netio::websocket::shared::client::{
    MessageDelivery, WebSocketClient, WebSocketConnectConfig,
};
use foundation_netio::websocket::shared::connector::{WebSocketConnector, WsExchangeTask};
use foundation_netio::websocket::shared::error::WebSocketError;
use foundation_netio::DynNetClient;
use foundation_sandbox::native::deploy::{
    cloudflare_project_host_for_image, verify_personal_control_plane, CloudflareAccount,
    CloudflareDeploymentError,
};
use foundation_sandbox::project_deploy::tasks::PresetForm;
use foundation_sandbox::project_deploy::{verify_deployment_address, DeploymentVerification};
#[cfg(unix)]
use foundation_sandbox::shared::ids::SandboxId;
use foundation_sandbox::shared::{
    limits::SandboxLimits,
    personal_host::PersonalHostKey,
    rpc::messages::{ListResponse, ProbeResponse},
    Secret,
};
use sha2::{Digest, Sha256};

const ACCOUNT: &str = "a0123456789abcdef0123456789abcde";
const WORKER: &str = "project-preview";

/// A Cloudflare API that answers only the Worker subdomain lookup.
#[derive(Default)]
struct Api {
    requests: AtomicUsize,
    lists: AtomicUsize,
    probe: Option<ProbeResponse>,
    request_bodies: Mutex<Vec<SendSafeBody>>,
}

impl Api {
    fn client(self: &Arc<Self>) -> DynNetClient {
        Arc::<Self>::clone(self)
    }
}

#[async_trait::async_trait]
impl HttpClient for Api {
    async fn send_async(
        &self,
        request: PreparedRequest,
    ) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        self.requests.fetch_add(1, Ordering::SeqCst);
        let method = request.method.to_string();
        let path = request.url.path();
        let result = if method == "POST"
            && path.ends_with(&format!(
                "/accounts/{ACCOUNT}/containers/registries/registry.cloudflare.com/credentials"
            )) {
            serde_json::json!({
                "account_id": ACCOUNT,
                "registry_host": "registry.cloudflare.com",
                "username": "fixture-user",
                "password": "fixture-registry-secret"
            })
        } else {
            assert!(
                method == "GET"
                    && path.ends_with(&format!("/accounts/{ACCOUNT}/workers/subdomain")),
                "{method} {path}"
            );
            serde_json::json!({"subdomain":"test"})
        };
        let body = serde_json::to_vec(&serde_json::json!({
            "success": true,
            "errors": [],
            "messages": [],
            "result": result,
        }))
        .unwrap();
        Ok(SimpleResponse::new(
            Status::OK,
            SimpleHeaders::new(),
            SendSafeBody::Bytes(body),
        ))
    }

    async fn send_sse_async(
        &self,
        _request: PreparedRequest,
    ) -> Result<BoxedSseFutureStream, HttpClientError> {
        Err(HttpClientError::NotSupported)
    }

    fn send(
        &self,
        _request: PreparedRequest,
    ) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        Err(HttpClientError::NotSupported)
    }

    fn send_sse(&self, _request: PreparedRequest) -> Result<BoxedSseIterator, HttpClientError> {
        Err(HttpClientError::NotSupported)
    }

    fn open_exchange(&self, request: PreparedRequest) -> HttpExchangeClientTask {
        let body = match request.url.path().rsplit('/').next() {
            Some("Probe") => serde_json::to_vec(self.probe.as_ref().expect("fixture probe")),
            Some("List") => {
                self.lists.fetch_add(1, Ordering::SeqCst);
                serde_json::to_vec(&ListResponse { sandboxes: vec![] })
            }
            _ => panic!("unexpected control-plane request"),
        }
        .unwrap();
        // Keep the request reader alive while Connect sends the unary body.
        self.request_bodies.lock().unwrap().push(request.body);
        let mut headers = SimpleHeaders::new();
        headers.insert(SimpleHeader::CONTENT_TYPE, vec!["application/json".into()]);
        Box::new(Exchange(
            [
                HttpExchange::Head {
                    status: Status::OK,
                    headers,
                },
                HttpExchange::BodyChunk(body.into()),
            ]
            .into_iter(),
        ))
    }
}

struct Exchange(std::array::IntoIter<HttpExchange, 2>);

impl TaskIterator for Exchange {
    type Ready = HttpExchange;
    type Pending = HttpExchangePending;

    fn next_status(&mut self, _: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
        self.0.next().map(TaskStatus::Ready)
    }
}

impl WebSocketConnector for Api {
    fn open_websocket(
        &self,
        _url: &str,
        _config: WebSocketConnectConfig,
    ) -> Result<WebSocketClient, WebSocketError> {
        Err(WebSocketError::ProtocolError(
            "the test API has no WebSocket".into(),
        ))
    }

    fn open_websocket_task(
        &self,
        _url: &str,
        _config: WebSocketConnectConfig,
    ) -> Result<(WsExchangeTask, MessageDelivery), WebSocketError> {
        Err(WebSocketError::ProtocolError(
            "the test API has no WebSocket".into(),
        ))
    }
}

fn account() -> CloudflareAccount {
    CloudflareAccount {
        id: ACCOUNT.to_owned(),
        token: Secret::new("test-deployment-token"),
    }
}

fn registry_image() -> ContainerImage {
    ContainerImage::Registry {
        tag: "docker.io/ewe/agent-rpc-worker".to_owned(),
        digest: Some(format!("sha256:{}", "a".repeat(64))),
    }
}

#[test]
fn personal_readiness_lists_only_after_the_complete_identity_matches() {
    crate::pool::block_on(async {
        let key = PersonalHostKey::new(ACCOUNT, "owner@example.test", "dev").unwrap();
        let worker = format!("ewe-ph-{}", &key.digest()[..56]);
        let address = format!("https://{worker}.test.workers.dev");
        let identity: foundation_sandbox::host_client::HostIdentity = format!(
            "{:x}",
            Sha256::new()
                .chain_update(ACCOUNT)
                .chain_update(b"\0")
                .chain_update(&worker)
                .finalize()
        )
        .parse()
        .unwrap();
        let other_owner = PersonalHostKey::new(ACCOUNT, "other@example.test", "dev").unwrap();
        for (reported_key, succeeds) in [(other_owner, false), (key.clone(), true)] {
            let api = Arc::new(Api {
                probe: Some(ProbeResponse {
                    reports: vec![],
                    host_identity: Some(identity.clone()),
                    personal_host: Some(reported_key),
                    guest_arch: None,
                }),
                ..Api::default()
            });
            assert_eq!(
                verify_personal_control_plane(
                    &Ctx::host(),
                    api.client(),
                    &key,
                    &address,
                    Secret::new("fixture-control-token"),
                    SandboxLimits {
                        boot_timeout: std::time::Duration::from_secs(2),
                        rpc_timeout: std::time::Duration::from_secs(1),
                        ..SandboxLimits::default()
                    },
                )
                .await,
                succeeds
            );
            assert_eq!(api.lists.load(Ordering::SeqCst), usize::from(succeeds));
        }
    });
}

#[test]
fn a_registry_image_prepares_without_a_docker_client() {
    crate::pool::block_on(async {
        let api = Arc::new(Api::default());
        let host = cloudflare_project_host_for_image(
            None,
            api.client(),
            account(),
            WORKER,
            &registry_image(),
        )
        .await
        .expect("a digest-pinned registry image needs no Docker Engine");
        assert_eq!(
            host.worker_url,
            format!("https://{WORKER}.test.workers.dev")
        );
        assert_eq!(api.requests.load(Ordering::SeqCst), 1);
    });
}

#[test]
fn a_local_image_without_a_docker_client_is_rejected() {
    crate::pool::block_on(async {
        let api = Arc::new(Api::default());
        let result = cloudflare_project_host_for_image(
            None,
            api.client(),
            account(),
            WORKER,
            &ContainerImage::LocalImage("guest:latest".to_owned()),
        )
        .await;
        let error = result.err().expect("a local image needs Docker Engine");
        assert!(matches!(
            error,
            CloudflareDeploymentError::Input(message) if message.contains("Docker Engine")
        ));
        assert_eq!(
            api.requests.load(Ordering::SeqCst),
            0,
            "the task stops before it contacts Cloudflare"
        );
    });
}

#[cfg(unix)]
#[test]
fn a_local_image_inspects_the_docker_engine() {
    use foundation_deployment_docker::client::DockerClient;

    crate::pool::block_on(async {
        let directory = std::env::temp_dir().join(format!(
            "ewe-preset-engine-{}",
            SandboxId::generate(&Ctx::host())
        ));
        let socket = directory.join("docker.sock");
        let api = Arc::new(Api::default());
        let result = cloudflare_project_host_for_image(
            Some(DockerClient::connect_unix(socket)),
            api.client(),
            account(),
            WORKER,
            &ContainerImage::LocalImage("guest:latest".to_owned()),
        )
        .await;
        let error = result
            .err()
            .expect("the absent Docker Engine cannot inspect the image");
        assert!(
            matches!(
                error,
                CloudflareDeploymentError::Input(message) if message.contains("cannot inspect")
            ),
            "{error:?}"
        );
        assert_eq!(
            api.requests.load(Ordering::SeqCst),
            1,
            "the local image inspects Docker after the account check"
        );
    });
}

#[test]
fn a_registry_layer_commit_timeout_reports_only_safe_details() {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::time::Duration;

    use foundation_deployment_docker::client::DockerClient;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind the Docker fixture");
    let address = listener.local_addr().unwrap().to_string();
    let daemon = std::thread::spawn(move || {
        for (request_part, body) in [
            ("/version", r#"{"ApiVersion":"1.47","MinAPIVersion":"1.24"}"#.to_owned()),
            (
                "/json",
                serde_json::json!({"Id": format!("sha256:{}", "a".repeat(64)), "Os": "linux", "Architecture": "amd64"}).to_string(),
            ),
            (
                "/push?",
                format!("{}\n{}\n",
                    serde_json::json!({"status":"Pushing"}),
                    serde_json::json!({"errorDetail":{"message":"failed to commit layer: Put https://registry.invalid/v2/demo/blobs/uploads/test?signature=fixture-signed-secret: context deadline exceeded"}}),
                ),
            ),
        ] {
            let (mut connection, _) = listener.accept().expect("accept a Docker call");
            connection.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            let mut lines = BufReader::new(&mut connection).lines();
            let request = lines.next().unwrap().unwrap();
            assert!(request.contains(request_part), "unexpected request {request}");
            for line in lines.take(32) {
                if line.unwrap().is_empty() {
                    break;
                }
            }
            write!(connection, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
        }
    });
    let error = crate::pool::block_on(async move {
        let api = Arc::new(Api::default());
        let engine = DockerClient::connect_tcp(&address);
        let host = cloudflare_project_host_for_image(
            Some(engine),
            api.client(),
            account(),
            WORKER,
            &ContainerImage::LocalImage("guest:latest".to_owned()),
        )
        .await
        .expect("inspect the staged guest image");
        host.deployment
            .images
            .unwrap()
            .push("registry.cloudflare.com/fixture:latest")
            .await
            .expect_err("the registry times out during the layer commit")
    });
    daemon
        .join()
        .expect("the Docker fixture answers every call");
    let message = error.to_string();
    assert!(
        message.contains("registry layer commit timed out"),
        "{message}"
    );
    assert!(message.contains("retryable"), "{message}");
    assert!(!message.contains("fixture-signed-secret"), "{message}");
    assert!(!message.contains("fixture-registry-secret"), "{message}");
}

/// A preset Worker does not serve the sandbox control plane.
///
/// The provider must not probe it with the sandbox control token. The probe is
/// injected here so a wrong mode shows as a failed assertion.
#[test]
fn a_preset_worker_skips_the_sandbox_control_plane_probe() {
    crate::pool::block_on(async {
        let calls = Arc::new(AtomicUsize::new(0));
        let probe = {
            let calls = Arc::clone(&calls);
            async move {
                calls.fetch_add(1, Ordering::SeqCst);
                false
            }
        };
        assert!(
            verify_deployment_address(DeploymentVerification::PresetWorker, probe).await,
            "the preset Worker address stays valid without a sandbox probe"
        );
        assert_eq!(
            calls.load(Ordering::SeqCst),
            0,
            "the preset Worker must not probe the sandbox control plane"
        );
    });
}

/// A sandbox Worker still runs the control-plane probe.
#[test]
fn a_sandbox_worker_runs_the_control_plane_probe() {
    crate::pool::block_on(async {
        let calls = Arc::new(AtomicUsize::new(0));
        let probe = {
            let calls = Arc::clone(&calls);
            async move {
                calls.fetch_add(1, Ordering::SeqCst);
                false
            }
        };
        assert!(
            !verify_deployment_address(DeploymentVerification::SandboxControlPlane, probe).await,
            "a refused control plane fails the verification"
        );
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    });
}

/// The preset form selects the verification mode.
#[test]
fn the_preset_form_selects_the_verification_mode() {
    assert_eq!(
        DeploymentVerification::from(PresetForm::Worker),
        DeploymentVerification::PresetWorker
    );
    assert_eq!(
        DeploymentVerification::from(PresetForm::Container),
        DeploymentVerification::SandboxControlPlane
    );
}
