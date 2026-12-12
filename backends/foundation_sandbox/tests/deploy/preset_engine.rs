//! Check when a project deployment opens a Docker Engine client.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[cfg(unix)]
use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::ContainerImage;
use foundation_netio::shared::client::http_client::{
    BoxedSseFutureStream, BoxedSseIterator, HttpClient,
};
use foundation_netio::shared::client::request::PreparedRequest;
use foundation_netio::shared::client::request_task::HttpExchangeClientTask;
use foundation_netio::shared::http::{
    HttpClientError, SendSafeBody, SimpleHeaders, SimpleResponse, Status,
};
use foundation_netio::websocket::shared::client::{
    MessageDelivery, WebSocketClient, WebSocketConnectConfig,
};
use foundation_netio::websocket::shared::connector::{WebSocketConnector, WsExchangeTask};
use foundation_netio::websocket::shared::error::WebSocketError;
use foundation_netio::DynNetClient;
use foundation_sandbox::native::deploy::{
    cloudflare_project_host_for_image, CloudflareAccount, CloudflareDeploymentError,
};
#[cfg(unix)]
use foundation_sandbox::shared::ids::SandboxId;
use foundation_sandbox::shared::Secret;

const ACCOUNT: &str = "a0123456789abcdef0123456789abcde";
const WORKER: &str = "project-preview";

/// A Cloudflare API that answers only the Worker subdomain lookup.
#[derive(Default)]
struct Api {
    requests: AtomicUsize,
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
        let request_line = format!("{} {}", request.method, request.url.path());
        assert!(
            request_line.starts_with("GET ")
                && request_line.ends_with(&format!("/accounts/{ACCOUNT}/workers/subdomain")),
            "{request_line}"
        );
        let body = r#"{"success":true,"errors":[],"messages":[],"result":{"subdomain":"test"}}"#;
        Ok(SimpleResponse::new(
            Status::OK,
            SimpleHeaders::new(),
            SendSafeBody::Bytes(body.as_bytes().to_vec()),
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

    fn open_exchange(&self, _request: PreparedRequest) -> HttpExchangeClientTask {
        panic!("the project deployment uses asynchronous HTTP")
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
