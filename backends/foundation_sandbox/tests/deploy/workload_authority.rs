//! Verify project scope and module checks before provider publication.

use std::path::PathBuf;
use std::sync::Arc;

use foundation_auth::server_credential::Secret;
use foundation_context::Ctx;
use foundation_core::valtron::block_on_future;
use foundation_deployment_cloudflare::deploy::{
    DeployError, DeployFuture, PreparedWorkerBundle, PreparedWorkerModule, SecretRef, SecretSource,
    SecretStore, WorkerModuleKind,
};
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_sandbox::host_client::HostIdentity;
use foundation_sandbox::project_deploy::workload_authority::{
    WorkerPublicationAuthority, WorkerPublicationPolicy,
};
use foundation_sandbox::shared::guest_deploy::WorkloadMember;
use foundation_sandbox::shared::ids::SandboxId;
use foundation_sandbox::shared::limits::SandboxLimits;
use foundation_sandbox::shared::sandboxfile::WorkerBase;
use foundation_sandbox::shared::worker_workload::{WorkerWorkload, WorkerWorkloadModule};
use sha2::{Digest as _, Sha256};

struct ModuleFile(PathBuf);

impl Drop for ModuleFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

struct MissingCredential;

impl SecretStore for MissingCredential {
    fn get(
        &self,
        _name: &str,
        _source: &SecretSource,
    ) -> DeployFuture<'_, Result<Secret, DeployError>> {
        Box::pin(std::future::ready(Err(DeployError::Auth {
            message: "the test has no provider credential".into(),
        })))
    }
}

fn receipt() -> SandboxId {
    "0123456789ab".parse().unwrap()
}

fn identity(value: char) -> HostIdentity {
    value.to_string().repeat(64).parse().unwrap()
}

fn authority() -> WorkerPublicationAuthority {
    project_authority(Arc::new(MissingCredential))
}

fn project_authority(secrets: Arc<dyn SecretStore>) -> WorkerPublicationAuthority {
    authority_with_client(secrets, foundation_netio::HttpClientBuilder::new().build())
}

fn authority_with_client(
    secrets: Arc<dyn SecretStore>,
    client: foundation_netio::DynNetClient,
) -> WorkerPublicationAuthority {
    authority_with_limits(secrets, client, SandboxLimits::default())
}

fn authority_with_limits(
    secrets: Arc<dyn SecretStore>,
    client: foundation_netio::DynNetClient,
    limits: SandboxLimits,
) -> WorkerPublicationAuthority {
    WorkerPublicationAuthority::new(
        client,
        WorkerPublicationPolicy {
            project: identity('a'),
            tools: vec![
                WorkerBase::Ewe("0.1.0".into()),
                WorkerBase::Wrangler("4.168.0".into()),
            ],
            account: "test-account".into(),
            prefix: "test-project".into(),
            subdomain: "test-account".into(),
            compatibility_date: "2026-05-12".into(),
            bindings: Vec::new(),
            workload_secrets: Vec::new(),
            credential: SecretRef {
                name: "PUBLISH".into(),
                source: SecretSource::WorkerSecret,
            },
        },
        secrets,
        limits,
        foundation_deployment_cloudflare::deploy::wrangler::WranglerOutputLimits::default(),
    )
}

fn workload(bytes: &[u8], tool: WorkerBase) -> WorkerWorkload {
    WorkerWorkload {
        project: identity('a'),
        name: "web".parse().unwrap(),
        script_name: None,
        tool,
        source_sha256: "c".repeat(64),
        sandboxfile_sha256: "d".repeat(64),
        main_module: "index.js".into(),
        modules: vec![WorkerWorkloadModule {
            name: "index.js".into(),
            content_type: "application/javascript+module".into(),
            artifact: WorkloadMember {
                length: bytes.len() as u64,
                sha256: format!("{:x}", Sha256::digest(bytes)),
            },
        }],
    }
}

#[test]
fn signed_project_selects_the_same_scope_for_both_tool_selectors() {
    for selector in [
        WorkerBase::Ewe("0.1.0".into()),
        WorkerBase::Wrangler("4.168.0".into()),
    ] {
        let authority = authority();
        let mut request = workload(b"export default {};", selector);
        let plan = authority.plan(&request, &receipt()).unwrap();
        assert_eq!(plan.worker.name, "test-project-candidate-0123456789ab");
        assert_eq!(plan.worker.main, PathBuf::from("index.js"));
        assert_eq!(plan.routes.len(), 0);
        request.project = identity('b');
        assert!(matches!(
            authority.plan(&request, &receipt()),
            Err(DeployError::InvalidPlan { .. })
        ));
    }
}

#[test]
fn changed_module_fails_before_resolving_provider_credential() {
    let _pool = foundation_core::valtron::initialize_pool(69, Some(2));
    let valid = b"export default {};";
    let ctx = Ctx::host();
    let directory = std::env::temp_dir();
    let module = ModuleFile(directory.join(format!(
        "ewe-test-worker-module-{}.js",
        SandboxId::generate(&ctx)
    )));
    ctx.store(NativeFs::for_host(&directory).unwrap());
    let bundle = PreparedWorkerBundle {
        main_module: "index.js".into(),
        modules: vec![PreparedWorkerModule {
            name: "index.js".into(),
            kind: WorkerModuleKind::EsModule,
            path: module.0.clone(),
        }],
    };
    let request = workload(valid, WorkerBase::Wrangler("4.168.0".into()));
    std::fs::write(&module.0, b"export default [];").unwrap();
    let error = block_on_future({
        let ctx = ctx.clone();
        let request = request.clone();
        let bundle = bundle.clone();
        async move {
            authority()
                .publish(&ctx, &request, &receipt(), bundle)
                .await
                .unwrap_err()
        }
    });
    assert!(matches!(error, DeployError::InvalidPlan { .. }));
    std::fs::write(&module.0, valid).unwrap();
    let error = block_on_future(async move {
        authority()
            .publish(&ctx, &request, &receipt(), bundle)
            .await
            .unwrap_err()
    });
    assert!(matches!(error, DeployError::Auth { .. }));
}

fn rpc_context(context: &Ctx, subject: &str) -> foundation_connectrpc::RpcCtx {
    let mut auth =
        foundation_auth::shared::middleware::AuthContext::new("/publish".into(), None, None);
    auth.sub = Some(subject.into());
    foundation_connectrpc::RpcCtx::client(context.clone())
        .with_extension(foundation_auth::AuthInfo::new(auth))
}

#[test]
fn publication_stream_requires_project_and_validates_split_modules() {
    use foundation_connectrpc::{Code, Request};
    use foundation_sandbox::project_deploy::workload_authority::WorkerPublicationRpc;
    use foundation_sandbox::shared::rpc::worker_publication::{
        WorkerPublicationBegin, WorkerPublicationInput, WorkerPublicationService,
    };
    use foundation_sandbox::shared::worker_workload::WorkerPublicationTarget;

    let _pool = foundation_core::valtron::initialize_pool(132, Some(2));
    let ctx = Ctx::host();
    let root =
        std::env::temp_dir().join(format!("ewe-authority-stage-{}", SandboxId::generate(&ctx)));
    std::fs::create_dir(&root).unwrap();
    let files = NativeFs::for_host(&root).unwrap();
    ctx.store(files);
    let rpc = WorkerPublicationRpc::new(
        ctx.clone(),
        Arc::new(authority()),
        "publisher".into(),
        root.clone(),
    );
    let javascript = b"import wasm from './app.wasm'; export default {};";
    let wasm = b"\0asm\x01\0\0\0";
    let mut entry = workload(javascript, WorkerBase::Wrangler("4.168.0".into()));
    entry.modules.push(WorkerWorkloadModule {
        name: "./app.wasm".into(),
        content_type: "application/wasm".into(),
        artifact: WorkloadMember {
            length: wasm.len() as u64,
            sha256: format!("{:x}", Sha256::digest(wasm)),
        },
    });
    let joined = [javascript.as_slice(), wasm.as_slice()].concat();
    let begin = WorkerPublicationBegin {
        receipt: receipt(),
        workload: entry,
        archive: WorkloadMember {
            length: joined.len() as u64,
            sha256: format!("{:x}", Sha256::digest(&joined)),
        },
    };
    let proof_root = root.clone();
    block_on_future(async move {
        let target = WorkerPublicationTarget {
            project: begin.workload.project.clone(),
            tool: begin.workload.tool.clone(),
            name: begin.workload.name.clone(),
        };
        let wrong = rpc
            .preflight(
                rpc_context(&ctx, "another-project"),
                Request::new(target.clone()),
            )
            .await;
        assert_eq!(
            wrong.unwrap_err().current_context().code(),
            Code::PermissionDenied
        );
        rpc.preflight(rpc_context(&ctx, "publisher"), Request::new(target))
            .await
            .unwrap();
        let before = javascript.len() - 1;
        let frames = |begin: WorkerPublicationBegin| {
            futures::stream::iter([
                Ok(WorkerPublicationInput::Begin(Box::new(begin))),
                Ok(WorkerPublicationInput::Chunk(joined[..before].to_vec())),
                Ok(WorkerPublicationInput::Chunk(joined[before..].to_vec())),
            ])
        };
        let mut corrupt = begin.clone();
        corrupt.archive.sha256 = "0".repeat(64);
        let error = rpc
            .publish(rpc_context(&ctx, "publisher"), frames(corrupt))
            .await
            .unwrap_err();
        assert_eq!(error.current_context().code(), Code::InvalidArgument);
        assert_eq!(std::fs::read_dir(&proof_root).unwrap().count(), 0);
        let error = rpc
            .publish(rpc_context(&ctx, "publisher"), frames(begin))
            .await
            .unwrap_err();
        assert_eq!(error.current_context().code(), Code::Unavailable);
        assert_eq!(std::fs::read_dir(&proof_root).unwrap().count(), 0);
    });
    std::fs::remove_dir(root).unwrap();
}

#[test]
fn separate_receipts_have_separate_provider_identities() {
    let authority = authority();
    let workload = workload(b"export default {};", WorkerBase::Ewe("0.1.0".into()));
    let first = authority.plan(&workload, &receipt()).unwrap();
    let second = authority
        .plan(&workload, &"0123456789ac".parse().unwrap())
        .unwrap();
    assert_ne!(first.worker.name, second.worker.name);
    assert!(first.worker.name.starts_with("test-project-candidate-"));
    assert!(second.worker.name.starts_with("test-project-candidate-"));
}

#[cfg(feature = "native-lan")]
#[test]
fn project_publisher_streams_through_authenticated_http() {
    use foundation_auth::server_credential::StaticToken;
    use foundation_connectrpc::{ConnectRpcServe, H1Transport, Router};
    use foundation_connectrpc_auth::ClientAuthInterceptor;
    use foundation_http::native::server::{HttpServer, ServerConfig};
    use foundation_http::shared::app::HttpApp;
    use foundation_http::{Serve, ShutdownSignal};
    use foundation_sandbox::project_deploy::workload_authority::WorkerPublicationRpc;
    use foundation_sandbox::shared::rpc::worker_publication::{
        procedure, register_worker_publication_service, WorkerPublicationBegin,
    };
    use foundation_sandbox::shared::worker_publication_client::WorkerPublisher;
    use foundation_sandbox::shared::worker_workload::WorkerPublicationTarget;

    let _pool = foundation_core::valtron::initialize_pool(152, Some(4));
    let ctx = Ctx::host();
    ctx.store(foundation_core::env::system(&ctx).unwrap());
    let root = std::env::temp_dir().join(format!("ewe-publication-{}", SandboxId::generate(&ctx)));
    std::fs::create_dir(&root).unwrap();
    ctx.store(NativeFs::for_host(&root).unwrap());
    let credential = Secret::new("private-test-publisher");
    let auth = Arc::new(ClientAuthInterceptor::new(Arc::new(
        StaticToken::new(credential.clone()).named("publisher"),
    )));
    let mut router = Router::new().with_global_interceptors(vec![auth]);
    register_worker_publication_service(
        &mut router,
        Arc::new(WorkerPublicationRpc::new(
            ctx.clone(),
            Arc::new(authority()),
            "publisher".into(),
            root.clone(),
        )),
    );
    let serve: Arc<dyn Serve> = Arc::new(ConnectRpcServe::new(router.into_handler()));
    let mut app = HttpApp::with_ctx(ctx.clone());
    for procedure in [procedure::PREFLIGHT, procedure::PUBLISH, procedure::CLEANUP] {
        app.router.add_route_any(procedure, &serve);
    }
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let shutdown = Arc::new(ShutdownSignal::new());
    let server = HttpServer::with_config(app, &address.to_string(), ServerConfig::defaults());
    let stop = Arc::clone(&shutdown);
    let thread = std::thread::spawn(move || server.serve_with_listener(&listener, &stop));
    block_on_future(async move {
        let endpoint = format!("http://{address}/");
        let transport = || {
            Arc::new(H1Transport::new(
                foundation_netio::HttpClientBuilder::new().build(),
            ))
        };
        let timeout = std::time::Duration::from_secs(5);
        let target = WorkerPublicationTarget {
            project: identity('a'),
            tool: WorkerBase::Wrangler("4.168.0".into()),
            name: "web".parse().unwrap(),
        };
        let denied = WorkerPublisher::new(
            ctx.clone(),
            transport(),
            &endpoint,
            &Secret::new("wrong-token"),
            timeout,
        )
        .unwrap();
        assert!(denied.preflight(target.clone()).await.is_err());
        let caller =
            WorkerPublisher::new(ctx, transport(), &endpoint, &credential, timeout).unwrap();
        caller.preflight(target.clone()).await.unwrap();
        let bytes = b"export default {};";
        let begin = WorkerPublicationBegin {
            receipt: receipt(),
            workload: workload(bytes, target.tool),
            archive: WorkloadMember {
                length: bytes.len() as u64,
                sha256: format!("{:x}", Sha256::digest(bytes)),
            },
        };
        let split = bytes.chunks(3).map(|chunk| Ok(chunk.to_vec()));
        let error = caller
            .publish(begin, Box::pin(futures::stream::iter(split)))
            .await
            .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("the project publisher could not activate the Worker"),
            "{error}"
        );
    });
    shutdown.turn_on();
    thread.join().unwrap();
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
    std::fs::remove_dir(&root).unwrap();
}

#[cfg(feature = "native-lan")]
mod provider {
    use super::*;
    use foundation_netio::shared::client::{
        body_reader::collect_bytes_async,
        http_client::{BoxedSseFutureStream, BoxedSseIterator, HttpClient},
        request::PreparedRequest,
        request_task::HttpExchangeClientTask,
    };
    use foundation_netio::shared::http::{
        HttpClientError, SendSafeBody, SimpleHeaders, SimpleResponse, Status,
    };
    use foundation_netio::websocket::shared::{
        client::{MessageDelivery, WebSocketClient, WebSocketConnectConfig},
        connector::{WebSocketConnector, WsExchangeTask},
        error::WebSocketError,
    };
    use std::collections::{BTreeSet, VecDeque};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    pub(super) struct FixtureCredential;

    impl SecretStore for FixtureCredential {
        fn get(
            &self,
            name: &str,
            _source: &SecretSource,
        ) -> DeployFuture<'_, Result<Secret, DeployError>> {
            assert_eq!(name, "PUBLISH");
            Box::pin(std::future::ready(Ok(Secret::new("test-provider-only"))))
        }
    }

    pub(super) struct PutGate {
        pub(super) entered: futures::channel::oneshot::Sender<()>,
        pub(super) resume: futures::channel::oneshot::Receiver<()>,
    }

    pub(super) struct Provider {
        pub(super) exchanges: Mutex<VecDeque<(String, &'static str)>>,
        pub(super) live: Mutex<BTreeSet<String>>,
        pub(super) put: Mutex<Option<PutGate>>,
        pub(super) route: Mutex<Option<PutGate>>,
        pub(super) route_checks: AtomicUsize,
        pub(super) unavailable_routes: usize,
    }

    #[async_trait::async_trait]
    impl HttpClient for Provider {
        async fn send_async(
            &self,
            request: PreparedRequest,
        ) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
            if let Some(script) = request
                .url
                .host_str()
                .as_deref()
                .and_then(|host| host.strip_suffix(".test-account.workers.dev"))
            {
                assert!(self
                    .live
                    .lock()
                    .unwrap()
                    .iter()
                    .any(|path| path.ends_with(script)));
                assert_eq!(request.method.to_string(), "GET");
                assert_eq!(request.url.path(), "/");
                assert!(!request
                    .headers
                    .contains_key(&foundation_netio::shared::http::SimpleHeader::AUTHORIZATION));
                let attempt = self.route_checks.fetch_add(1, Ordering::Relaxed);
                let gate = self.route.lock().unwrap().take();
                if let Some(gate) = gate {
                    gate.entered.send(()).unwrap();
                    gate.resume.await.unwrap();
                }
                let mut headers = SimpleHeaders::new();
                headers.insert(
                    foundation_netio::shared::http::SimpleHeader::custom("cf-ray"),
                    vec!["fixture-ray".into()],
                );
                let body = if attempt < self.unavailable_routes {
                    "error code: 1042\n"
                } else {
                    "application returned 404"
                };
                return Ok(SimpleResponse::new(
                    Status::NotFound,
                    headers,
                    SendSafeBody::Bytes(body.as_bytes().to_vec()),
                ));
            }
            let (expected, body) = self.exchanges.lock().unwrap().pop_front().unwrap();
            let path = format!("{} {}", request.method, request.url.path());
            assert_eq!(path, expected);
            if let Some(script) = path.strip_prefix("PUT ") {
                let mut request = request.into_simple_incoming_request()?;
                let bytes = collect_bytes_async(request.take_async_body().unwrap())
                    .await
                    .unwrap();
                assert!(bytes.windows(18).any(|part| part == b"export default {};"));
                let gate = self.put.lock().unwrap().take();
                if let Some(gate) = gate {
                    gate.entered.send(()).unwrap();
                    gate.resume.await.unwrap();
                }
                assert!(self.live.lock().unwrap().insert(script.into()));
            } else if let Some(script) = path.strip_prefix("DELETE ") {
                assert!(self.live.lock().unwrap().remove(script));
            }
            let response =
                format!(r#"{{"success":true,"errors":[],"messages":[],"result":{body}}}"#);
            Ok(SimpleResponse::new(
                Status::OK,
                SimpleHeaders::new(),
                SendSafeBody::Bytes(response.into_bytes()),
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
            panic!("the provider should use asynchronous HTTP")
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
}

#[cfg(feature = "native-lan")]
#[derive(Clone, Copy)]
enum PublicationTiming {
    Immediate,
    Active,
    Idle,
    Deadline,
    RouteUnavailable,
}

#[cfg(feature = "native-lan")]
#[test]
fn project_publisher_enables_the_scoped_workers_dev_route() {
    verify_publication(PublicationTiming::Immediate, 1);
}

#[cfg(feature = "native-lan")]
#[test]
fn route_timeout_removes_the_unselected_worker() {
    verify_publication(PublicationTiming::RouteUnavailable, usize::MAX);
}

#[cfg(feature = "native-lan")]
#[test]
fn worker_publication_distinguishes_idle_from_total_time() {
    for timing in [
        PublicationTiming::Active,
        PublicationTiming::Idle,
        PublicationTiming::Deadline,
    ] {
        verify_publication(timing, 0);
    }
}

#[cfg(feature = "native-lan")]
fn verify_publication(timing: PublicationTiming, unavailable_routes: usize) {
    use foundation_auth::server_credential::StaticToken;
    use foundation_connectrpc::{ConnectRpcServe, H1Transport, Router};
    use foundation_connectrpc_auth::ClientAuthInterceptor;
    use foundation_http::native::server::{HttpServer, ServerConfig};
    use foundation_http::shared::app::HttpApp;
    use foundation_http::{Serve, ShutdownSignal};
    use foundation_sandbox::project_deploy::workload_authority::WorkerPublicationRpc;
    use foundation_sandbox::shared::rpc::worker_publication::{
        procedure, register_worker_publication_service,
    };
    use foundation_sandbox::shared::worker_publication_client::WorkerPublisher;

    // Use eight threads (four task workers) so client and server tasks do not
    // starve on Windows when blocking response reads hold a worker thread.
    let _pool = foundation_core::valtron::initialize_pool(153, Some(8));
    let ctx = Ctx::host();
    ctx.store(foundation_core::env::system(&ctx).unwrap());
    let root =
        std::env::temp_dir().join(format!("ewe-worker-provider-{}", SandboxId::generate(&ctx)));
    std::fs::create_dir(&root).unwrap();
    ctx.store(NativeFs::for_host(&root).unwrap());
    let provider = provider_fixture(unavailable_routes);
    let mut app = HttpApp::with_ctx(ctx.clone());
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let endpoint = format!("http://{address}");
    let secret = Secret::new("test-project-only");
    let auth = Arc::new(ClientAuthInterceptor::new(Arc::new(
        StaticToken::new(secret.clone()).named("publisher"),
    )));
    let mut router = Router::new().with_global_interceptors(vec![auth]);
    let idle = match timing {
        PublicationTiming::Idle => std::time::Duration::from_millis(250),
        _ => std::time::Duration::from_secs(3),
    };
    let authority = authority_with_limits(
        Arc::new(provider::FixtureCredential),
        provider.clone(),
        SandboxLimits::default()
            .with_upload_idle_timeout(idle)
            .with_cloudflare_route_readiness(
                std::time::Duration::from_millis(200),
                std::time::Duration::from_millis(20),
            ),
    );
    register_worker_publication_service(
        &mut router,
        Arc::new(WorkerPublicationRpc::new(
            ctx.clone(),
            Arc::new(authority),
            "publisher".into(),
            root.clone(),
        )),
    );
    let rpc: Arc<dyn Serve> = Arc::new(ConnectRpcServe::new(router.into_handler()));
    for procedure in [procedure::PREFLIGHT, procedure::PUBLISH, procedure::CLEANUP] {
        app.router.add_route_any(procedure, &rpc);
    }
    let shutdown = Arc::new(ShutdownSignal::new());
    let server = HttpServer::with_config(app, &address.to_string(), ServerConfig::defaults());
    let stop = Arc::clone(&shutdown);
    let thread = std::thread::spawn(move || server.serve_with_listener(&listener, &stop));

    let transport = Arc::new(H1Transport::new(
        foundation_netio::HttpClientBuilder::new().build(),
    ));
    let total = match timing {
        PublicationTiming::Active => std::time::Duration::from_secs(15),
        PublicationTiming::Deadline => std::time::Duration::from_secs(2),
        _ => std::time::Duration::from_secs(5),
    };
    let caller = WorkerPublisher::new(ctx.clone(), transport, &endpoint, &secret, total)
        .unwrap()
        .with_upload_idle_timeout(idle);
    block_on_future(async move { publish_then_clean(&caller, timing, ctx).await });
    if !matches!(
        timing,
        PublicationTiming::Idle | PublicationTiming::Deadline
    ) {
        assert!(provider.exchanges.lock().unwrap().is_empty());
        let checks = provider
            .route_checks
            .load(std::sync::atomic::Ordering::Relaxed);
        if matches!(timing, PublicationTiming::RouteUnavailable) {
            assert!(checks > 1);
        } else {
            assert_eq!(checks, unavailable_routes + 1);
        }
    }
    shutdown.turn_on();
    thread.join().unwrap();
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
    std::fs::remove_dir(&root).unwrap();
}

#[cfg(feature = "native-lan")]
fn provider_fixture(unavailable_routes: usize) -> Arc<provider::Provider> {
    Arc::new(provider::Provider {
        put: std::sync::Mutex::new(None),
        route: std::sync::Mutex::new(None),
        live: std::sync::Mutex::default(),
        route_checks: std::sync::atomic::AtomicUsize::new(0),
        unavailable_routes,
        exchanges: std::sync::Mutex::new(provider_exchanges("0123456789ab").into()),
    })
}

#[cfg(feature = "native-lan")]
fn provider_exchanges(receipt: &str) -> [(String, &'static str); 6] {
    let script = format!(
        "/client/v4/accounts/test-account/workers/scripts/test-project-candidate-{receipt}"
    );
    let subdomain = (
        "GET /client/v4/accounts/test-account/workers/subdomain".into(),
        r#"{"subdomain":"test-account"}"#,
    );
    [
        subdomain.clone(),
        (
            "GET /client/v4/accounts/test-account/workers/scripts".into(),
            "[]",
        ),
        (
            format!("PUT {script}"),
            r#"{"id":"candidate","deployment_id":"first","startup_time_ms":1}"#,
        ),
        subdomain,
        (
            format!("POST {script}/subdomain"),
            r#"{"enabled":true,"previews_enabled":false}"#,
        ),
        (format!("DELETE {script}"), "null"),
    ]
}

#[cfg(feature = "native-lan")]
#[allow(
    clippy::too_many_lines,
    reason = "the fixture checks publication and cleanup on one authority"
)]
async fn publish_then_clean(
    caller: &foundation_sandbox::shared::worker_publication_client::WorkerPublisher,
    timing: PublicationTiming,
    ctx: Ctx,
) {
    use foundation_sandbox::shared::rpc::worker_publication::{
        WorkerPublicationBegin, WorkerPublicationCleanup,
    };
    use foundation_sandbox::shared::worker_workload::WorkerPublicationTarget;
    use futures::StreamExt as _;
    let bytes = b"export default {};";
    let tool = WorkerBase::Wrangler("4.168.0".into());
    let workload = workload(bytes, tool.clone());
    let target = WorkerPublicationTarget {
        project: workload.project.clone(),
        name: workload.name.clone(),
        tool,
    };
    caller.preflight(target).await.unwrap();
    let begin = WorkerPublicationBegin {
        receipt: receipt(),
        workload,
        archive: WorkloadMember {
            length: bytes.len() as u64,
            sha256: format!("{:x}", Sha256::digest(bytes)),
        },
    };
    let delay = match timing {
        PublicationTiming::Immediate | PublicationTiming::RouteUnavailable => {
            std::time::Duration::ZERO
        }
        PublicationTiming::Active | PublicationTiming::Deadline => {
            std::time::Duration::from_millis(1050)
        }
        PublicationTiming::Idle => std::time::Duration::from_millis(500),
    };
    let clock = ctx.clock();
    let started = clock.now();
    let chunks = futures::stream::iter(bytes.chunks(3)).then(move |chunk| {
        let ctx = ctx.clone();
        async move {
            if !delay.is_zero() {
                ctx.timer()
                    .sleep_until(ctx.clone(), ctx.clock().now() + delay)
                    .await;
            }
            Ok(chunk.to_vec())
        }
    });
    let result = caller.publish(begin, Box::pin(chunks)).await;
    if matches!(timing, PublicationTiming::RouteUnavailable) {
        let error = result.unwrap_err();
        assert_eq!(
            error.current_context().code(),
            foundation_connectrpc::Code::DeadlineExceeded
        );
        assert!(error.to_string().contains("Worker route"), "{error}");
        return;
    }
    if matches!(
        timing,
        PublicationTiming::Idle | PublicationTiming::Deadline
    ) {
        let error = result.unwrap_err();
        assert_eq!(
            error.current_context().code(),
            foundation_connectrpc::Code::DeadlineExceeded,
            "{error}"
        );
        let message = error.to_string();
        match timing {
            PublicationTiming::Idle => {
                assert!(message.contains("module source stopped"), "{message}");
            }
            PublicationTiming::Deadline => assert!(message.contains("call deadline"), "{message}"),
            _ => unreachable!(),
        }
        return;
    }
    let result = result.unwrap();
    if matches!(timing, PublicationTiming::Active) {
        assert!(clock.now().saturating_duration_since(started) > std::time::Duration::from_secs(5));
    }
    assert_eq!(
        result.address,
        "https://test-project-candidate-0123456789ab.test-account.workers.dev"
    );
    assert_eq!(result.deployment, "first");
    let denied = caller
        .cleanup(WorkerPublicationCleanup {
            project: identity('b'),
            receipt: receipt(),
        })
        .await
        .unwrap_err();
    assert_eq!(
        denied.current_context().code(),
        foundation_connectrpc::Code::PermissionDenied
    );
    caller
        .cleanup(WorkerPublicationCleanup {
            project: identity('a'),
            receipt: receipt(),
        })
        .await
        .unwrap();
}

#[cfg(feature = "native-lan")]
#[test]
fn cleanup_waits_for_the_receipt_owned_put() {
    verify_canceled_publication(false);
}

#[cfg(feature = "native-lan")]
#[test]
fn canceled_route_probe_removes_the_candidate_before_the_probe_can_finish() {
    verify_canceled_publication(true);
}

#[cfg(feature = "native-lan")]
#[test]
fn overlapping_receipts_keep_independent_candidates_and_cleanup() {
    use foundation_connectrpc::Request;
    use foundation_sandbox::project_deploy::workload_authority::WorkerPublicationRpc;
    use foundation_sandbox::shared::rpc::worker_publication::{
        WorkerPublicationBegin, WorkerPublicationCleanup, WorkerPublicationInput,
        WorkerPublicationService,
    };
    use futures::future::{select, Either};

    let _pool = foundation_core::valtron::initialize_pool(155, Some(4));
    let ctx = Ctx::host();
    ctx.store(foundation_core::env::system(&ctx).unwrap());
    let root = tempfile::tempdir().expect("stage independent receipts");
    ctx.store(NativeFs::for_host(root.path()).unwrap());
    let provider = provider_fixture(0);
    let mut first_exchanges = provider_exchanges("0123456789ab").into_iter();
    let mut second_exchanges = provider_exchanges("0123456789ac").into_iter();
    {
        let mut exchanges = provider.exchanges.lock().unwrap();
        exchanges.clear();
        exchanges.extend(first_exchanges.by_ref().take(3));
        exchanges.extend(second_exchanges.by_ref().take(5));
        exchanges.extend(first_exchanges);
        exchanges.extend(second_exchanges);
    }
    let (entered, started) = futures::channel::oneshot::channel();
    let (release, resume) = futures::channel::oneshot::channel();
    *provider.put.lock().unwrap() = Some(provider::PutGate { entered, resume });
    let authority = authority_with_client(Arc::new(provider::FixtureCredential), provider.clone());
    let rpc = WorkerPublicationRpc::new(
        ctx.clone(),
        Arc::new(authority),
        "publisher".into(),
        root.path().into(),
    );
    let check = provider.clone();

    block_on_future(async move {
        let bytes = b"export default {};";
        let first = receipt();
        let second: SandboxId = "0123456789ac".parse().unwrap();
        let request_context = || rpc_context(&ctx, "publisher");
        let frames = |id: SandboxId| {
            futures::stream::iter([
                Ok(WorkerPublicationInput::Begin(Box::new(
                    WorkerPublicationBegin {
                        receipt: id,
                        workload: workload(bytes, WorkerBase::Wrangler("4.168.0".into())),
                        archive: WorkloadMember {
                            length: bytes.len() as u64,
                            sha256: format!("{:x}", Sha256::digest(bytes)),
                        },
                    },
                ))),
                Ok(WorkerPublicationInput::Chunk(bytes.to_vec())),
            ])
        };
        let cleanup = |id: SandboxId| {
            rpc.cleanup(
                request_context(),
                Request::new(WorkerPublicationCleanup {
                    project: identity('a'),
                    receipt: id,
                }),
            )
        };

        let publish_first = Box::pin(rpc.publish(request_context(), frames(first.clone())));
        let Either::Right((Ok(()), pending_first)) = select(publish_first, Box::pin(started)).await
        else {
            panic!("the first receipt must reach its paused publication");
        };
        drop(pending_first);
        let mut clean_first = Box::pin(cleanup(first.clone()));
        assert!(futures::poll!(&mut clean_first).is_pending());

        let publish_second = Box::pin(rpc.publish(request_context(), frames(second.clone())));
        let deadline = ctx.clock().now() + std::time::Duration::from_secs(5);
        let wake = Box::pin(ctx.timer().sleep_until(ctx.clone(), deadline));
        let Either::Left((Ok(published), _)) = select(publish_second, wake).await else {
            panic!("the second receipt must publish while the first receipt is paused");
        };
        assert!(published
            .msg
            .address
            .contains("test-project-candidate-0123456789ac."));
        let second_only = check.live.lock().unwrap().clone();
        assert_eq!(second_only.len(), 1);
        assert!(second_only
            .iter()
            .all(|path| path.ends_with("0123456789ac")));
        assert!(futures::poll!(&mut clean_first).is_pending());

        release.send(()).unwrap();
        clean_first.await.unwrap();
        cleanup(first).await.unwrap();
        assert_eq!(*check.live.lock().unwrap(), second_only);
        cleanup(second.clone()).await.unwrap();
        cleanup(second).await.unwrap();
    });
    assert!(provider.live.lock().unwrap().is_empty());
    assert!(provider.exchanges.lock().unwrap().is_empty());
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
}

#[cfg(feature = "native-lan")]
fn verify_canceled_publication(during_route: bool) {
    use foundation_connectrpc::Code;
    use foundation_sandbox::project_deploy::workload_authority::WorkerPublicationRpc;

    let _pool = foundation_core::valtron::initialize_pool(154, Some(4));
    let ctx = Ctx::host();
    ctx.store(foundation_core::env::system(&ctx).unwrap());
    let root = std::env::temp_dir().join(format!(
        "ewe-publication-race-{}",
        SandboxId::generate(&ctx)
    ));
    std::fs::create_dir(&root).unwrap();
    ctx.store(NativeFs::for_host(&root).unwrap());
    let provider = provider_fixture(0);
    let (entered, put_started) = futures::channel::oneshot::channel();
    let (release_put, resume) = futures::channel::oneshot::channel();
    let gate = if during_route {
        &provider.route
    } else {
        &provider.put
    };
    *gate.lock().unwrap() = Some(provider::PutGate { entered, resume });
    let authority = authority_with_client(Arc::new(provider::FixtureCredential), provider.clone());
    let rpc = WorkerPublicationRpc::new(
        ctx.clone(),
        Arc::new(authority),
        "publisher".into(),
        root.clone(),
    );
    let replay = block_on_future(cancel_publish_and_cleanup(
        rpc,
        ctx,
        put_started,
        release_put,
        during_route,
    ));
    assert_eq!(replay, Code::FailedPrecondition);
    assert!(provider.exchanges.lock().unwrap().is_empty());
    assert!(provider.live.lock().unwrap().is_empty());
    if during_route {
        assert_eq!(
            provider
                .route_checks
                .load(std::sync::atomic::Ordering::Relaxed),
            1
        );
    }
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
    std::fs::remove_dir(&root).unwrap();
}

#[cfg(feature = "native-lan")]
async fn cancel_publish_and_cleanup(
    rpc: foundation_sandbox::project_deploy::workload_authority::WorkerPublicationRpc,
    ctx: Ctx,
    put_started: futures::channel::oneshot::Receiver<()>,
    release_put: futures::channel::oneshot::Sender<()>,
    during_route: bool,
) -> foundation_connectrpc::Code {
    use foundation_connectrpc::Request;
    use foundation_sandbox::shared::rpc::worker_publication::{
        WorkerPublicationBegin, WorkerPublicationCleanup, WorkerPublicationInput,
        WorkerPublicationService,
    };
    use futures::future::{select, Either};

    let bytes = b"export default {};";
    let workload = workload(bytes, WorkerBase::Wrangler("4.168.0".into()));
    let begin = WorkerPublicationBegin {
        receipt: receipt(),
        workload,
        archive: WorkloadMember {
            length: bytes.len() as u64,
            sha256: format!("{:x}", Sha256::digest(bytes)),
        },
    };
    let frames = || {
        futures::stream::iter([
            Ok(WorkerPublicationInput::Begin(Box::new(begin.clone()))),
            Ok(WorkerPublicationInput::Chunk(bytes.to_vec())),
        ])
    };
    let request_context = || rpc_context(&ctx, "publisher");
    let publish = Box::pin(rpc.publish(request_context(), frames()));
    let Either::Right((Ok(()), pending_publish)) = select(publish, Box::pin(put_started)).await
    else {
        panic!("the provider must reach its pause before publication completes");
    };
    drop(pending_publish);

    let mut cleanup = Box::pin(rpc.cleanup(
        request_context(),
        Request::new(WorkerPublicationCleanup {
            project: identity('a'),
            receipt: receipt(),
        }),
    ));
    if during_route {
        let start = ctx.clock().now();
        cleanup.await.unwrap();
        assert!(
            ctx.clock().now().saturating_duration_since(start) < std::time::Duration::from_secs(5)
        );
        assert!(
            release_put.send(()).is_err(),
            "the probe drops its pending provider request"
        );
    } else {
        assert!(futures::poll!(&mut cleanup).is_pending());
        release_put.send(()).unwrap();
        cleanup.await.unwrap();
    }
    rpc.cleanup(
        request_context(),
        Request::new(WorkerPublicationCleanup {
            project: identity('a'),
            receipt: receipt(),
        }),
    )
    .await
    .expect("repeated cleanup needs no second provider deletion");
    rpc.publish(request_context(), frames())
        .await
        .unwrap_err()
        .current_context()
        .code()
}
