//! Check local provider publication. See the guide for the named Worker workflow.
//!
//! [Operator guide](../../docs/guides/cloudflare/how-to-deploy-worker-to-project.md)
//! [Recovery guide](../../docs/guides/local/how-to-recover-a-sandbox-task.md)

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use foundation_context::Ctx;
use foundation_core::valtron::block_on_future;
use foundation_deployment_cloudflare::deploy::wrangler::WranglerOutputLimits;
use foundation_deployment_cloudflare::deploy::{
    Binding, CommandOutput, CommandRunner, CommandSpec, DeployError, DeployFuture, DeploymentPlan,
    FoundationCloudflareDeployer, SecretSource, SecretStore, WorkerDeployment,
};
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_netio::shared::client::body_reader::collect_bytes_async;
use foundation_netio::shared::client::http_client::{
    BoxedSseFutureStream, BoxedSseIterator, HttpClient,
};
use foundation_netio::shared::client::request::{NoRedirects, PreparedRequest};
use foundation_netio::shared::client::request_task::HttpExchangeClientTask;
use foundation_netio::shared::http::{
    HttpClientError, SendSafeBody, SimpleHeader, SimpleHeaders, SimpleResponse, Status,
};
use foundation_netio::websocket::shared::{
    client::{MessageDelivery, WebSocketClient, WebSocketConnectConfig},
    connector::{WebSocketConnector, WsExchangeTask},
    error::WebSocketError,
};
use foundation_sandbox::host_client::HostIdentity;
use foundation_sandbox::project_deploy::workload_build::prepare_ewe_project;
use foundation_sandbox::project_deploy::workload_provider::{
    WorkerPublishOptions, WorkerWorkloadDeployer,
};
use foundation_sandbox::shared::ids::SandboxId;
use foundation_sandbox::shared::personal_host::PersonalHostKey;
use foundation_sandbox::shared::sandboxfile::WorkerBase;
use foundation_sandbox::shared::worker_workload::{
    WorkerPublicationDestination, WorkerPublicationTarget,
};
use foundation_sandbox::shared::Secret;
use sha2::{Digest, Sha256};

pub(crate) const ACCOUNT: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
pub(crate) const TOKEN: &str = "test-provider-only";
const JAVASCRIPT: &[u8] = b"export default {};";
const WASM: &[u8] = b"\0asm\x01\0\0\0";

#[derive(Default)]
pub(crate) struct Provider {
    exchanges: Mutex<VecDeque<(String, SimpleResponse<SendSafeBody>)>>,
    on_deployment_read: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    captured_bodies: Mutex<Vec<(String, Vec<u8>)>>,
}

impl Provider {
    pub(crate) fn expect(&self, path: String, status: Status, body: &str) {
        self.expect_response(
            path,
            SimpleResponse::new(
                status,
                SimpleHeaders::new(),
                SendSafeBody::Text(format!(
                    r#"{{"success":true,"errors":[],"messages":[],"result":{body}}}"#
                )),
            ),
        );
    }

    fn expect_response(&self, path: String, response: SimpleResponse<SendSafeBody>) {
        self.exchanges.lock().unwrap().push_back((path, response));
    }

    pub(crate) fn expect_modules(&self, script: &str, javascript: &[u8]) {
        let mut body = Vec::new();
        for (name, media_type, data) in [
            ("index.js", "application/javascript+module", javascript),
            ("module.wasm", "application/wasm", WASM),
        ] {
            body.extend_from_slice(
                format!("--stored\r\nContent-Disposition: form-data; name=\"{name}\"\r\nContent-Type: {media_type}\r\n\r\n").as_bytes(),
            );
            body.extend_from_slice(data);
            body.extend_from_slice(b"\r\n");
        }
        body.extend_from_slice(b"--stored--\r\n");
        let mut headers = SimpleHeaders::new();
        headers.insert(
            SimpleHeader::CONTENT_TYPE,
            vec!["multipart/form-data; boundary=stored".into()],
        );
        self.expect_response(
            format!("GET {script}/content/v2"),
            SimpleResponse::new(Status::OK, headers, SendSafeBody::Bytes(body)),
        );
    }

    pub(crate) fn expect_deployment(&self, script: &str, deployment: &str) {
        self.expect(
            format!("GET {script}/deployments"),
            Status::OK,
            &deployment_body(deployment),
        );
    }

    pub(crate) fn expect_publication(&self, account: &str, script: &str, deployment: &str) {
        let active = deployment_body(deployment);
        for (method, path, body) in [
            (
                "GET",
                format!("{account}/subdomain"),
                r#"{"subdomain":"example"}"#,
            ),
            ("GET", format!("{account}/scripts"), "[]"),
            (
                "PUT",
                script.to_owned(),
                r#"{"id":"fixture","deployment_id":"first","startup_time_ms":1}"#,
            ),
            (
                "GET",
                format!("{account}/subdomain"),
                r#"{"subdomain":"example"}"#,
            ),
            (
                "POST",
                format!("{script}/subdomain"),
                r#"{"enabled":true,"previews_enabled":false}"#,
            ),
            ("GET", format!("{script}/deployments"), &active),
        ] {
            self.expect(format!("{method} {path}"), Status::OK, body);
        }
    }

    #[cfg(all(feature = "deploy-cloudflare-cli", feature = "workload-delivery"))]
    pub(crate) fn on_next_deployment_read(&self, action: impl FnOnce() + Send + 'static) {
        *self.on_deployment_read.lock().unwrap() = Some(Box::new(action));
    }

    pub(crate) fn assert_idle(&self) {
        assert!(self.exchanges.lock().unwrap().is_empty());
    }

    pub(crate) fn take_captured_bodies(&self) -> Vec<(String, Vec<u8>)> {
        std::mem::take(&mut *self.captured_bodies.lock().unwrap())
    }
}

#[async_trait::async_trait]
impl HttpClient for Provider {
    async fn send_async(
        &self,
        request: PreparedRequest,
    ) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        assert_eq!(
            request.url.host_str().as_deref(),
            Some("api.cloudflare.com")
        );
        assert_eq!(
            request.headers.get(&SimpleHeader::AUTHORIZATION).unwrap(),
            &[format!("Bearer {TOKEN}")]
        );
        assert!(request.extensions.get::<NoRedirects>().is_some());
        let (expected, response) = self.exchanges.lock().unwrap().pop_front().unwrap();
        assert_eq!(
            format!("{} {}", request.method, request.url.path()),
            expected
        );
        if expected.starts_with("PUT ") || expected.starts_with("POST ") {
            let mut incoming = request.into_simple_incoming_request()?;
            if let Some(body) = incoming.take_async_body() {
                let data = collect_bytes_async(body).await.unwrap();
                if expected.starts_with("PUT ") && expected.contains("/workers/scripts/") {
                    assert!(data
                        .windows(JAVASCRIPT.len())
                        .any(|part| part == JAVASCRIPT));
                    assert!(data.windows(WASM.len()).any(|part| part == WASM));
                }
                assert!(!data
                    .windows(TOKEN.len())
                    .any(|part| part == TOKEN.as_bytes()));
                self.captured_bodies
                    .lock()
                    .unwrap()
                    .push((expected.clone(), data));
            }
        }
        if expected.starts_with("GET ") && expected.ends_with("/deployments") {
            let action = self.on_deployment_read.lock().unwrap().take();
            if let Some(action) = action {
                action();
            }
        }
        Ok(response)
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
        panic!("the provider uses asynchronous requests")
    }
}

impl WebSocketConnector for Provider {
    fn open_websocket(
        &self,
        _url: &str,
        _config: WebSocketConnectConfig,
    ) -> Result<WebSocketClient, WebSocketError> {
        Err(WebSocketError::ProtocolError(
            "the provider has no WebSocket".into(),
        ))
    }

    fn open_websocket_task(
        &self,
        _url: &str,
        _config: WebSocketConnectConfig,
    ) -> Result<(WsExchangeTask, MessageDelivery), WebSocketError> {
        Err(WebSocketError::ProtocolError(
            "the provider has no WebSocket".into(),
        ))
    }
}

fn deployment_body(deployment: &str) -> String {
    serde_json::json!({"deployments": [{
        "id": deployment,
        "created_on": "",
        "source": "upload",
        "strategy": "percentage",
        "versions": [],
    }]})
    .to_string()
}

pub(crate) struct BuildFixture;

impl CommandRunner for BuildFixture {
    fn run(&self, spec: CommandSpec) -> DeployFuture<'_, Result<CommandOutput, DeployError>> {
        assert_eq!(spec.program, "worker-build");
        let build = spec.cwd.unwrap().join("build");
        std::fs::create_dir_all(&build).unwrap();
        std::fs::write(build.join("index.js"), JAVASCRIPT).unwrap();
        std::fs::write(build.join("module.wasm"), WASM).unwrap();
        Box::pin(std::future::ready(Ok(CommandOutput {
            code: 0,
            stdout: String::new(),
            stderr: String::new(),
        })))
    }
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "the fixture checks validation, publication and cleanup for one receipt"
)]
fn named_publication_verifies_the_candidate_and_uses_scoped_cleanup() {
    let _pool = foundation_core::valtron::initialize_pool(63, Some(2));
    block_on_future(async {
        let ctx = Ctx::host();
        let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
        let files = NativeFs::for_host(root.path()).unwrap();
        ctx.store(files.clone());
        let provider = Arc::new(Provider::default());
        let deployer =
            WorkerWorkloadDeployer::new(provider.clone(), WranglerOutputLimits::default());
        let host = PersonalHostKey::new(ACCOUNT, "owner@example.com", "dev").unwrap();
        let plane = format!("ewe-ph-{}", &host.digest()[..56]);
        let project = HostIdentity::new(
            Sha256::new()
                .chain_update(ACCOUNT)
                .chain_update([0])
                .chain_update(&plane)
                .finalize()
                .into(),
        );
        let endpoint = format!("https://{plane}.example.workers.dev");
        let receipt: SandboxId = "0123456789ab".parse().unwrap();
        let destination =
            WorkerPublicationDestination::for_receipt(&host, &project, &endpoint, &receipt)
                .unwrap();
        let version = FoundationCloudflareDeployer::VERSION;
        let tool = WorkerBase::Ewe(version.into());
        let plan = DeploymentPlan {
            worker: WorkerDeployment {
                name: "web".into(),
                main: "build/index.js".into(),
                compatibility_date: "2026-05-12".into(),
                cpu_ms: None,
            },
            bindings: vec![],
            migrations: vec![],
            containers: vec![],
            routes: vec![],
            secrets: vec![],
        };
        let modules = prepare_ewe_project(
            &ctx,
            &BuildFixture,
            root.path(),
            root.path(),
            &plan,
            version,
            WranglerOutputLimits::default(),
        )
        .await
        .unwrap();
        let work = modules
            .describe(
                &files,
                WorkerPublicationTarget {
                    project: project.clone(),
                    tool,
                    name: "web".parse().unwrap(),
                },
                "a".repeat(64),
                format!("FROM ewe/Cloudflare:{version}\n").as_bytes(),
                WranglerOutputLimits::default(),
            )
            .await
            .unwrap()
            .manifest;

        let mut forged = destination.clone();
        forged.script = "foreign".into();
        assert!(matches!(
            deployer
                .publish(
                    &ctx,
                    &host,
                    &endpoint,
                    &receipt,
                    &forged,
                    &work,
                    &modules,
                    Secret::new(TOKEN)
                )
                .await,
            Err(DeployError::InvalidPlan { .. })
        ));
        assert!(matches!(
            deployer
                .cleanup(
                    &host,
                    &project,
                    &endpoint,
                    &receipt,
                    &forged,
                    None,
                    Secret::new(TOKEN)
                )
                .await,
            Err(DeployError::InvalidPlan { .. })
        ));

        let mut changed = work.clone();
        changed.modules[0].artifact.sha256 = "0".repeat(64);
        assert!(matches!(
            deployer
                .publish(
                    &ctx,
                    &host,
                    &endpoint,
                    &receipt,
                    &destination,
                    &changed,
                    &modules,
                    Secret::new(TOKEN)
                )
                .await,
            Err(DeployError::InvalidPlan { .. })
        ));

        let account = format!("/client/v4/accounts/{ACCOUNT}/workers");
        let script = format!("{account}/scripts/{}", destination.script);
        let subdomain = format!("GET {account}/subdomain");
        provider.expect(subdomain.clone(), Status::OK, r#"{"subdomain":"foreign"}"#);
        assert!(matches!(
            deployer
                .cleanup(
                    &host,
                    &project,
                    &endpoint,
                    &receipt,
                    &destination,
                    None,
                    Secret::new(TOKEN)
                )
                .await,
            Err(DeployError::InvalidPlan { .. })
        ));

        provider.expect_publication(&account, &script, "first");
        let result = deployer
            .publish(
                &ctx,
                &host,
                &endpoint,
                &receipt,
                &destination,
                &work,
                &modules,
                Secret::new(TOKEN),
            )
            .await
            .unwrap();
        assert_eq!(result.address, destination.address);
        assert_eq!(result.deployment, "first");

        let recover = |publication| {
            deployer.reconcile(
                &host,
                &endpoint,
                &receipt,
                &destination,
                &work,
                publication,
                Secret::new(TOKEN),
            )
        };
        // A lost upload reply requires readback only.
        provider.expect(subdomain.clone(), Status::OK, r#"{"subdomain":"example"}"#);
        provider.expect_deployment(&script, "first");
        provider.expect_modules(&script, JAVASCRIPT);
        provider.expect_deployment(&script, "first");
        assert_eq!(recover(None).await.unwrap(), result);

        provider.expect(subdomain.clone(), Status::OK, r#"{"subdomain":"example"}"#);
        provider.expect_deployment(&script, "first");
        provider.expect_modules(&script, b"export default [];");
        assert!(matches!(
            recover(None).await,
            Err(DeployError::Conflict { .. })
        ));

        provider.expect(subdomain.clone(), Status::OK, r#"{"subdomain":"example"}"#);
        provider.expect_deployment(&script, "changed");
        assert!(matches!(
            recover(Some(&result)).await,
            Err(DeployError::Conflict { .. })
        ));

        provider.expect(subdomain.clone(), Status::OK, r#"{"subdomain":"example"}"#);
        provider.expect(
            format!("GET {script}/deployments"),
            Status::NotFound,
            "null",
        );
        assert!(recover(None).await.is_err());

        provider.expect_publication(&account, &script, "foreign");
        assert!(matches!(
            deployer
                .publish(
                    &ctx,
                    &host,
                    &endpoint,
                    &receipt,
                    &destination,
                    &work,
                    &modules,
                    Secret::new(TOKEN),
                )
                .await,
            Err(DeployError::Conflict { .. })
        ));

        for status in [Status::OK, Status::NotFound] {
            provider.expect(subdomain.clone(), Status::OK, r#"{"subdomain":"example"}"#);
            provider.expect(
                format!("GET /client/v4/accounts/{ACCOUNT}/access/apps"),
                Status::OK,
                "[]",
            );
            provider.expect(format!("DELETE {script}"), status, "null");
            deployer
                .cleanup(
                    &host,
                    &project,
                    &endpoint,
                    &receipt,
                    &destination,
                    None,
                    Secret::new(TOKEN),
                )
                .await
                .unwrap();
        }
        provider.assert_idle();
    });
}

struct MapSecretStore(std::collections::BTreeMap<String, Secret>);

impl SecretStore for MapSecretStore {
    fn get(
        &self,
        name: &str,
        source: &SecretSource,
    ) -> DeployFuture<'_, Result<Secret, DeployError>> {
        let value = (*source == SecretSource::WorkerSecret)
            .then(|| self.0.get(name).cloned())
            .flatten();
        let name = name.to_owned();
        Box::pin(async move {
            value.ok_or_else(|| DeployError::Auth {
                message: format!("missing secret {name}"),
            })
        })
    }
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "verifies vars, secrets, Access creation, and Access cleanup for one workload"
)]
fn publish_with_options_binds_vars_secrets_and_scoped_cloudflare_access() {
    let _pool = foundation_core::valtron::initialize_pool(63, Some(2));
    block_on_future(async {
        let ctx = Ctx::host();
        let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
        let files = NativeFs::for_host(root.path()).unwrap();
        ctx.store(files.clone());
        let provider = Arc::new(Provider::default());
        let deployer =
            WorkerWorkloadDeployer::new(provider.clone(), WranglerOutputLimits::default());
        let host = PersonalHostKey::new(ACCOUNT, "owner@example.com", "dev").unwrap();
        let plane = format!("ewe-ph-{}", &host.digest()[..56]);
        let project = HostIdentity::new(
            Sha256::new()
                .chain_update(ACCOUNT)
                .chain_update([0])
                .chain_update(&plane)
                .finalize()
                .into(),
        );
        let endpoint = format!("https://{plane}.example.workers.dev");
        let receipt: SandboxId = "0123456789ab".parse().unwrap();
        let destination =
            WorkerPublicationDestination::for_receipt(&host, &project, &endpoint, &receipt)
                .unwrap();
        let version = FoundationCloudflareDeployer::VERSION;
        let plan = DeploymentPlan {
            worker: WorkerDeployment {
                name: "web".into(),
                main: "build/index.js".into(),
                compatibility_date: "2026-05-12".into(),
                cpu_ms: None,
            },
            bindings: vec![Binding::PlainText {
                name: "ALLOWED_EMAILS".into(),
                value: "owner@example.com,guest@example.com".into(),
            }],
            migrations: vec![],
            containers: vec![],
            routes: vec![],
            secrets: vec![],
        };
        let modules = prepare_ewe_project(
            &ctx,
            &BuildFixture,
            root.path(),
            root.path(),
            &plan,
            version,
            WranglerOutputLimits::default(),
        )
        .await
        .unwrap();
        let work = modules
            .describe(
                &files,
                WorkerPublicationTarget {
                    project: project.clone(),
                    tool: WorkerBase::Ewe(version.into()),
                    name: "web".parse().unwrap(),
                },
                "a".repeat(64),
                format!("FROM ewe/Cloudflare:{version}\n").as_bytes(),
                WranglerOutputLimits::default(),
            )
            .await
            .unwrap()
            .manifest;

        let store = Arc::new(MapSecretStore(std::collections::BTreeMap::from([
            ("OPENAI_API_KEY".into(), Secret::new("sk-openai-test")),
            ("GEMINI_API_KEY".into(), Secret::new("gm-gemini-test")),
        ])));

        // Validation failures reject before any network call.
        for bad in [
            WorkerPublishOptions {
                secrets: vec!["CLOUDFLARE_API_TOKEN".into()],
                secret_store: Some(store.clone()),
                ..Default::default()
            },
            WorkerPublishOptions {
                secrets: vec![String::new()],
                secret_store: Some(store.clone()),
                ..Default::default()
            },
            WorkerPublishOptions {
                secrets: vec!["ALLOWED_EMAILS".into()],
                secret_store: Some(store.clone()),
                ..Default::default()
            },
            WorkerPublishOptions {
                secrets: vec!["OPENAI_API_KEY".into()],
                secret_store: None,
                ..Default::default()
            },
            WorkerPublishOptions {
                with_cf_access: false,
                allow_emails: vec!["guest@example.com".into()],
                ..Default::default()
            },
            WorkerPublishOptions {
                with_cf_access: true,
                allow_emails: vec!["not-an-email".into()],
                ..Default::default()
            },
        ] {
            let err = deployer
                .publish_with_options(
                    &ctx,
                    &host,
                    &endpoint,
                    &receipt,
                    &destination,
                    &work,
                    &modules,
                    Secret::new(TOKEN),
                    &bad,
                )
                .await
                .unwrap_err();
            assert!(
                matches!(
                    err,
                    DeployError::InvalidPlan { .. } | DeployError::HostNotConfigured { .. }
                ),
                "unexpected error: {err}"
            );
        }
        provider.assert_idle();

        let account = format!("/client/v4/accounts/{ACCOUNT}/workers");
        let script = format!("{account}/scripts/{}", destination.script);
        let access_apps = format!("/client/v4/accounts/{ACCOUNT}/access/apps");
        let app_result = serde_json::json!({
            "id": "wl-access-app",
            "aud": "wl-access-aud",
            "type": "self_hosted",
            "destinations": [{ "type": "worker", "worker_id": "wl-tag-abc" }],
            "oauth_configuration": { "enabled": true }
        });

        provider.expect_publication(&account, &script, "first");
        provider.expect(
            format!("GET {account}/scripts"),
            Status::OK,
            &serde_json::json!([{ "id": destination.script, "tag": "wl-tag-abc" }]).to_string(),
        );
        provider.expect(format!("GET {access_apps}"), Status::OK, "[]");
        provider.expect(
            format!("POST {access_apps}"),
            Status::OK,
            &app_result.to_string(),
        );
        provider.expect(
            format!("GET {access_apps}/wl-access-app"),
            Status::OK,
            &app_result.to_string(),
        );

        let options = WorkerPublishOptions {
            secrets: vec![
                "GEMINI_API_KEY".into(),
                "OPENAI_API_KEY".into(),
                "OPENAI_API_KEY".into(),
            ],
            secret_store: Some(store),
            with_cf_access: true,
            allow_emails: vec!["  Guest@Example.COM ".into(), "owner@example.com".into()],
        };
        let published = deployer
            .publish_with_options(
                &ctx,
                &host,
                &endpoint,
                &receipt,
                &destination,
                &work,
                &modules,
                Secret::new(TOKEN),
                &options,
            )
            .await
            .expect("publish with vars, secrets, and Access succeeds");
        assert_eq!(published.address, destination.address);
        assert_eq!(published.deployment, "first");

        let bodies = provider.take_captured_bodies();
        let (_, upload_body) = bodies
            .iter()
            .find(|(path, _)| path == &format!("PUT {script}"))
            .expect("captured Worker upload body");
        let upload_text = String::from_utf8_lossy(upload_body);
        assert!(upload_text.contains(r#""type":"plain_text""#));
        assert!(upload_text.contains(r#""name":"ALLOWED_EMAILS""#));
        assert!(upload_text.contains(r#""text":"owner@example.com,guest@example.com""#));
        assert!(upload_text.contains(r#""type":"secret_text""#));
        assert!(upload_text.contains(r#""name":"OPENAI_API_KEY""#));
        assert!(upload_text.contains(r#""text":"sk-openai-test""#));
        assert!(upload_text.contains(r#""name":"GEMINI_API_KEY""#));
        assert!(upload_text.contains(r#""text":"gm-gemini-test""#));

        let (_, access_body) = bodies
            .iter()
            .find(|(path, _)| path == &format!("POST {access_apps}"))
            .expect("captured Access creation body");
        let access_json: serde_json::Value = serde_json::from_slice(access_body).unwrap();
        assert_eq!(access_json["name"], destination.script);
        assert_eq!(
            access_json["destinations"],
            serde_json::json!([{ "type": "worker", "worker_id": "wl-tag-abc" }])
        );
        assert_eq!(
            access_json["policies"][0]["include"],
            serde_json::json!([
                { "email": { "email": "guest@example.com" } },
                { "email": { "email": "owner@example.com" } },
            ])
        );

        // Cleanup deletes the Access application before deleting the Worker script.
        provider.expect(
            format!("GET {account}/subdomain"),
            Status::OK,
            r#"{"subdomain":"example"}"#,
        );
        provider.expect(
            format!("GET {access_apps}"),
            Status::OK,
            &serde_json::json!([app_result]).to_string(),
        );
        provider.expect(
            format!("GET {account}/scripts"),
            Status::OK,
            &serde_json::json!([{ "id": destination.script, "tag": "wl-tag-abc" }]).to_string(),
        );
        provider.expect(
            format!("DELETE {access_apps}/wl-access-app"),
            Status::OK,
            r#"{"id":"wl-access-app"}"#,
        );
        provider.expect(format!("DELETE {script}"), Status::OK, "null");
        deployer
            .cleanup(
                &host,
                &project,
                &endpoint,
                &receipt,
                &destination,
                None,
                Secret::new(TOKEN),
            )
            .await
            .expect("cleanup deletes Access app and Worker script");
        provider.assert_idle();
    });
}

#[cfg(feature = "workload-client")]
#[test]
fn publish_with_options_uses_explicit_sandboxfile_name_when_declared() {
    let _pool = foundation_core::valtron::initialize_pool(63, Some(2));
    block_on_future(async {
        let ctx = Ctx::host();
        let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
        let project_dir = root.path().join("project");
        let staging_dir = root.path().join("staging");
        std::fs::create_dir_all(&project_dir).unwrap();
        std::fs::create_dir_all(&staging_dir).unwrap();
        ctx.store(NativeFs::for_host(root.path()).unwrap());

        let version = FoundationCloudflareDeployer::VERSION;
        std::fs::write(
            project_dir.join("Sandboxfile"),
            format!(
                "FROM ewe/Cloudflare:{version}\n\
NAME cf-multitenant-auth-app\n\
COMPATIBILITY_DATE 2026-05-12\n\
MAIN build/index.js\n\
ENV EMAIL_FROM=auth@ewetumo.com\n"
            ),
        )
        .unwrap();

        let provider = Arc::new(Provider::default());
        let deployer =
            WorkerWorkloadDeployer::new(provider.clone(), WranglerOutputLimits::default());
        let host = PersonalHostKey::new(ACCOUNT, "owner@example.com", "dev").unwrap();
        let plane = format!("ewe-ph-{}", &host.digest()[..56]);
        let project = HostIdentity::new(
            Sha256::new()
                .chain_update(ACCOUNT)
                .chain_update([0])
                .chain_update(&plane)
                .finalize()
                .into(),
        );
        let endpoint = format!("https://{plane}.example.workers.dev");
        let receipt: SandboxId = "0123456789ef".parse().unwrap();
        let receipt_destination =
            WorkerPublicationDestination::for_receipt(&host, &project, &endpoint, &receipt)
                .unwrap();
        let named_destination = WorkerPublicationDestination::for_receipt_with_name(
            &host,
            &project,
            &endpoint,
            &receipt,
            Some("cf-multitenant-auth-app"),
        )
        .unwrap();

        let target = WorkerPublicationTarget {
            project: project.clone(),
            tool: WorkerBase::Ewe(version.into()),
            name: "auth".parse().unwrap(),
        };
        let limits = foundation_sandbox::shared::limits::SandboxLimits::default();
        let prepared = foundation_sandbox::project_deploy::workload_build::build_project_worker(
            &ctx,
            Arc::new(BuildFixture),
            &project_dir,
            &staging_dir,
            target,
            limits,
        )
        .await
        .expect("build_project_worker prepares explicit NAME recipe");
        assert_eq!(
            prepared.modules.script_name(),
            Some("cf-multitenant-auth-app")
        );

        let opts = WorkerPublishOptions::default();
        let mismatch = deployer
            .publish_with_options(
                &ctx, &host, &endpoint, &receipt, &receipt_destination,
                &prepared.manifest, &prepared.modules, Secret::new(TOKEN), &opts,
            )
            .await;
        assert!(matches!(mismatch, Err(DeployError::InvalidPlan { .. })));

        let account = format!("/client/v4/accounts/{ACCOUNT}/workers");
        let script = format!("{account}/scripts/cf-multitenant-auth-app");
        provider.expect_publication(&account, &script, "first");

        let publication = deployer
            .publish_with_options(
                &ctx, &host, &endpoint, &receipt, &named_destination,
                &prepared.manifest, &prepared.modules, Secret::new(TOKEN), &opts,
            )
            .await
            .expect("publish_with_options publishes to the explicit NAME script");
        assert_eq!(publication.deployment, "first");
        assert_eq!(
            publication.address,
            "https://cf-multitenant-auth-app.example.workers.dev"
        );
        provider.assert_idle();
    });
}

#[test]
fn resume_route_and_cleanup_support_explicit_name_worker() {
    let _pool = foundation_core::valtron::initialize_pool(64, Some(2));
    block_on_future(async {
        let provider = Arc::new(Provider::default());
        let deployer =
            WorkerWorkloadDeployer::new(provider.clone(), WranglerOutputLimits::default());
        let host = PersonalHostKey::new(ACCOUNT, "owner@example.com", "dev").unwrap();
        let plane = format!("ewe-ph-{}", &host.digest()[..56]);
        let project = HostIdentity::new(
            Sha256::new()
                .chain_update(ACCOUNT)
                .chain_update([0])
                .chain_update(&plane)
                .finalize()
                .into(),
        );
        let endpoint = format!("https://{plane}.example.workers.dev");
        let receipt: SandboxId = "0123456789ef".parse().unwrap();
        let named_destination = WorkerPublicationDestination::for_receipt_with_name(
            &host,
            &project,
            &endpoint,
            &receipt,
            Some("cf-multitenant-auth-app"),
        )
        .unwrap();
        let publication = foundation_sandbox::shared::worker_workload::WorkerPublication {
            deployment: "first".into(),
            address: named_destination.address.clone(),
        };

        let account = format!("/client/v4/accounts/{ACCOUNT}/workers");
        let script = format!("{account}/scripts/cf-multitenant-auth-app");
        let active = deployment_body("first");
        for (method, path, body) in [
            ("GET", format!("{account}/subdomain"), r#"{"subdomain":"example"}"#),
            ("GET", format!("{account}/subdomain"), r#"{"subdomain":"example"}"#),
            ("GET", format!("{script}/deployments"), active.as_str()),
            ("GET", format!("{account}/subdomain"), r#"{"subdomain":"example"}"#),
            (
                "GET",
                format!("{script}/subdomain"),
                r#"{"enabled":false,"previews_enabled":false}"#,
            ),
            (
                "POST",
                format!("{script}/subdomain"),
                r#"{"enabled":true,"previews_enabled":false}"#,
            ),
            ("GET", format!("{script}/deployments"), active.as_str()),
        ] {
            provider.expect(format!("{method} {path}"), Status::OK, body);
        }
        deployer
            .resume_route(
                &host,
                &project,
                &endpoint,
                &receipt,
                &named_destination,
                Some("cf-multitenant-auth-app"),
                &publication,
                Secret::new(TOKEN),
            )
            .await
            .expect("resume_route succeeds for explicit NAME Worker");

        provider.expect(
            format!("GET {account}/subdomain"),
            Status::OK,
            r#"{"subdomain":"example"}"#,
        );
        provider.expect(
            format!("GET /client/v4/accounts/{ACCOUNT}/access/apps"),
            Status::OK,
            "[]",
        );
        provider.expect(format!("DELETE {script}"), Status::OK, "null");
        deployer
            .cleanup(
                &host,
                &project,
                &endpoint,
                &receipt,
                &named_destination,
                Some("cf-multitenant-auth-app"),
                Secret::new(TOKEN),
            )
            .await
            .expect("cleanup succeeds for explicit NAME Worker");

        provider.assert_idle();
    });
}
