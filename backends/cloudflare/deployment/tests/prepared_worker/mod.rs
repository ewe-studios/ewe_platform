use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use foundation_context::Ctx;
use foundation_core::valtron::SimulatedClock;
use foundation_deployment_cloudflare::{
    CloudflareDeployHost, DeployError, DeploymentPlan, FoundationCloudflareDeployer,
    PreparedWorkerBundle, PreparedWorkerModule, WorkerModuleKind,
};

use super::{
    block_on_future, envelope, initialize_pool, mock_server_with, Binding, DeploymentApi,
    GeneratedCloudflareApi, HttpClientBuilder, Secret, WorkerDeployment,
};

const WORKER: &str = "edge-web";
const ENTRY: &str = "bundle/index.js";
const JAVASCRIPT: &[u8] =
    b"import guest from '../assets/compute.wasm'; export default {fetch() {return Response.json(guest)}};";
const WASM: &[u8] = b"\0asm\x01\0\0\0\0\x06\x01x\xff\0\r\n";

fn fixture_dir() -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../.git-local-diagnostics")
        .join(format!(
            "prepared-worker-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
    fs::create_dir_all(&directory).expect("make a directory for the prepared build");
    directory
}

fn plan() -> DeploymentPlan {
    DeploymentPlan {
        worker: WorkerDeployment {
            name: WORKER.to_string(),
            main: PathBuf::from(ENTRY),
            compatibility_date: "2026-05-12".to_string(),
            cpu_ms: None,
        },
        bindings: vec![Binding::PlainText {
            name: "APP_MODE".to_string(),
            value: "public".to_string(),
        }],
        migrations: Vec::new(),
        containers: Vec::new(),
        routes: Vec::new(),
        secrets: Vec::new(),
    }
}

fn bundle(directory: &Path) -> PreparedWorkerBundle {
    let main = directory.join("built-file.js");
    let wasm = directory.join("built-file.wasm");
    fs::write(&main, JAVASCRIPT).expect("write the entry module");
    fs::write(&wasm, WASM).expect("write the WebAssembly module");
    fs::write(directory.join("extra.js"), b"unused").expect("write an unlisted module");
    PreparedWorkerBundle {
        main_module: ENTRY.to_string(),
        modules: vec![
            PreparedWorkerModule {
                name: ENTRY.to_string(),
                kind: WorkerModuleKind::EsModule,
                path: main,
            },
            PreparedWorkerModule {
                name: "./assets/compute.wasm".to_string(),
                kind: WorkerModuleKind::Wasm,
                path: wasm,
            },
        ],
    }
}

fn has_bytes(request: &[u8], expected: &[u8]) -> bool {
    request
        .windows(expected.len())
        .any(|bytes| bytes == expected)
}

fn multipart_start(request: &[u8]) -> &[u8] {
    let body = request
        .windows(4)
        .position(|bytes| bytes == b"\r\n\r\n")
        .map(|pos| &request[pos + 4..])
        .expect("find the multipart body");
    let line_end = body
        .windows(2)
        .position(|bytes| bytes == b"\r\n")
        .expect("find the multipart boundary");
    &body[..line_end]
}

fn metadata(request: &[u8]) -> serde_json::Value {
    let header = b"name=\"metadata\"\r\nContent-Type: application/json\r\n\r\n";
    let payload = request
        .windows(header.len())
        .position(|bytes| bytes == header)
        .map(|pos| &request[pos + header.len()..])
        .expect("find the metadata part");
    let end = payload
        .windows(2)
        .position(|bytes| bytes == b"\r\n")
        .expect("find the end of the metadata part");
    serde_json::from_slice(&payload[..end]).expect("read the Worker metadata")
}

#[test]
fn prepared_bundle_creates_and_updates_only_the_named_worker() {
    let directory = fixture_dir();
    let bundle = bundle(&directory);
    let (address, server) = mock_server_with(
        vec![
            (200, envelope(r#"[{"id":"edge-control"}]"#)),
            (
                200,
                envelope(r#"{"id":"edge-web","deployment_id":"first","startup_time_ms":1}"#),
            ),
            (200, envelope(r#"{"subdomain":"example"}"#)),
            (
                200,
                envelope(r#"{"enabled":true,"previews_enabled":false}"#),
            ),
            (
                200,
                envelope(r#"[{"id":"edge-control"},{"id":"edge-web"}]"#),
            ),
            (200, envelope(r#"{"id":"version-2","resources":{}}"#)),
            (200, envelope(r#"{"id":"second"}"#)),
            (200, envelope(r#"{"subdomain":"example"}"#)),
        ],
        |request| request,
    );
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        WORKER,
        format!("http://{address}"),
        Secret::new("test-api-token"),
    );
    let ctx = Ctx::fixed(Arc::new(SimulatedClock::new(Duration::ZERO)));
    ctx.store(CloudflareDeployHost::new().with_api(Arc::new(api)));
    let _pool = initialize_pool(15, Some(3));

    let (first, second) = block_on_future(async move {
        let deployer = FoundationCloudflareDeployer::new();
        let first = deployer
            .deploy_prepared(ctx.clone(), plan(), bundle.clone())
            .await
            .expect("publish the first Worker");
        let second = deployer
            .deploy_prepared(ctx, plan(), bundle)
            .await
            .expect("promote the next version");
        (first, second)
    });
    let requests = server.join().expect("join the local API server");
    fs::remove_dir_all(directory).expect("remove the prepared build");

    assert_eq!(first.worker_url, "https://edge-web.example.workers.dev");
    assert_eq!(second.worker_url, first.worker_url);
    assert_eq!(first.id.as_str(), "first");
    assert_eq!(second.id.as_str(), "second");
    assert!(requests[1].starts_with(b"PUT /accounts/account/workers/scripts/edge-web "));
    assert!(requests[3].starts_with(b"POST /accounts/account/workers/scripts/edge-web/subdomain "));
    assert!(requests[5].starts_with(b"POST /accounts/account/workers/scripts/edge-web/versions "));
    assert!(
        requests[6].starts_with(b"POST /accounts/account/workers/scripts/edge-web/deployments ")
    );
    assert!(requests
        .iter()
        .all(|request| !has_bytes(request, b"edge-control")));
    assert_ne!(multipart_start(&requests[1]), multipart_start(&requests[5]));
    for upload in [&requests[1], &requests[5]] {
        assert!(multipart_start(upload).starts_with(b"--ewe-"));
        let metadata = metadata(upload);
        assert_eq!(metadata["main_module"], ENTRY);
        assert_eq!(metadata["compatibility_date"], "2026-05-12");
        assert_eq!(
            metadata["bindings"],
            serde_json::json!([{"name":"APP_MODE","text":"public","type":"plain_text"}])
        );
        assert!(has_bytes(upload, b"name=\"bundle/index.js\"; filename=\"bundle/index.js\"\r\nContent-Type: application/javascript+module\r\n\r\n"));
        assert!(has_bytes(upload, b"name=\"./assets/compute.wasm\"; filename=\"./assets/compute.wasm\"\r\nContent-Type: application/wasm\r\n\r\n"));
        assert!(has_bytes(upload, JAVASCRIPT));
        assert!(has_bytes(upload, WASM));
        assert!(!has_bytes(upload, b"built-file"));
        assert!(!has_bytes(upload, b"extra.js"));
    }
}

#[test]
fn prepared_upload_refuses_an_unconfigured_target() {
    let directory = fixture_dir();
    let bundle = bundle(&directory);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "edge-control",
        "http://127.0.0.1:0",
        Secret::new("test-api-token"),
    );
    let _pool = initialize_pool(16, Some(3));
    let failure = block_on_future(async move {
        let ctx = Ctx::fixed(Arc::new(SimulatedClock::new(Duration::ZERO)));
        api.stage_prepared_worker(&ctx, &plan(), &bundle, &[]).await
    })
    .expect_err("refuse to write to the unconfigured Worker");
    fs::remove_dir_all(directory).expect("remove the prepared build");
    assert!(matches!(failure, DeployError::InvalidPlan { field, .. } if field == "worker.name"));
}

#[test]
fn prepared_deploy_rejects_invalid_entry_names_types_and_files_before_upload() {
    let directory = fixture_dir();
    let original = bundle(&directory);
    let mut bad_entry = original.clone();
    bad_entry.main_module = "other.js".to_string();
    let mut missing_entry = original.clone();
    missing_entry.modules.remove(0);
    let mut wrong_type = original.clone();
    wrong_type.modules[0].kind = WorkerModuleKind::Text;
    let mut duplicate = original.clone();
    duplicate.modules.push(original.modules[0].clone());
    let mut alias = original.clone();
    alias.modules[1].name = "assets/compute.wasm".to_string();
    alias.modules.push(original.modules[1].clone());
    let mut unsafe_name = original.clone();
    unsafe_name.modules[1].name = "../compute.wasm".to_string();
    let mut invalid_wasm = original;
    invalid_wasm.modules[1].path = invalid_wasm.modules[0].path.clone();
    let _pool = initialize_pool(17, Some(3));

    let failures = block_on_future(async move {
        let deployer = FoundationCloudflareDeployer::new();
        let ctx = Ctx::fixed(Arc::new(SimulatedClock::new(Duration::ZERO)));
        let mut failures = Vec::new();
        for bundle in [
            bad_entry,
            missing_entry,
            wrong_type,
            duplicate,
            alias,
            unsafe_name,
            invalid_wasm,
        ] {
            failures.push(
                deployer
                    .deploy_prepared(ctx.clone(), plan(), bundle)
                    .await
                    .expect_err("refuse the invalid bundle"),
            );
        }
        failures
    });
    fs::remove_dir_all(directory).expect("remove the prepared build");

    for failure in failures {
        assert!(
            matches!(failure, DeployError::InvalidPlan { field, .. } if field == "worker.modules")
        );
    }
}

#[cfg(feature = "cloudflare_access")]
#[test]
fn empty_reservation_keeps_initial_migrations_and_rejects_a_replaced_worker() {
    use super::personal_access::worker_state;
    let _pool = initialize_pool(4, None);
    let directory = fixture_dir();
    let bundle = bundle(&directory);
    let (address, server) = mock_server_with(
        vec![
            (200, worker_state(WORKER, "new-id", false)),
            (200, envelope(r#"[{"id":"edge-web","tag":"new-id"}]"#)),
            (200, worker_state(WORKER, "new-id", false)),
            (
                200,
                envelope(
                    r#"{"id":"edge-web","tag":"new-id","deployment_id":"first","startup_time_ms":1}"#,
                ),
            ),
            (
                200,
                envelope(
                    r#"[{"id":"edge-web","tag":"new-id","migration_tag":"v1","deployment_id":"first"}]"#,
                ),
            ),
            (200, worker_state(WORKER, "new-id", true)),
            (200, envelope(r#"{"id":"version-2","resources":{}}"#)),
            (200, envelope(r#"[{"id":"edge-web","tag":"other-id"}]"#)),
        ],
        |request| request,
    );
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        WORKER,
        format!("http://{address}"),
        Secret::new("test-api-token"),
    );
    let ctx = Ctx::fixed(Arc::new(SimulatedClock::new(Duration::ZERO)));
    block_on_future(async move {
        let reservation = api.reserve_personal_worker().await.unwrap();
        let bound = api.with_personal_worker(reservation.id().to_owned());
        let mut plan = plan();
        plan.migrations
            .push(foundation_deployment_cloudflare::DoMigration {
                tag: "v1".into(),
                new_sqlite_classes: vec!["SandboxDo".into()],
                renamed_classes: vec![],
            });
        bound
            .stage_prepared_worker(&ctx, &plan, &bundle, &[])
            .await
            .unwrap();
        bound
            .stage_prepared_worker(&ctx, &plan, &bundle, &[])
            .await
            .expect("reuse the same Worker for an update");
        assert!(matches!(
            bound.stage_prepared_worker(&ctx, &plan, &bundle, &[]).await,
            Err(DeployError::Conflict { .. })
        ));
    });
    let requests = server.join().unwrap();
    fs::remove_dir_all(directory).unwrap();
    assert!(requests[2].starts_with(b"GET /accounts/account/workers/workers/new-id "));
    assert!(requests[3].starts_with(b"PUT /accounts/account/workers/scripts/edge-web "));
    assert_eq!(metadata(&requests[3])["migrations"]["new_tag"], "v1");
    assert!(requests[6].starts_with(b"POST /accounts/account/workers/scripts/edge-web/versions "));
    assert!(metadata(&requests[6]).get("migrations").is_none());
    assert_eq!(requests.len(), 8);
}

#[test]
fn first_deployment_id_survives_container_create_denial() {
    let directory = fixture_dir();
    let bundle = bundle(&directory);
    let mut plan = plan();
    let mut container = super::container();
    container.image = super::ContainerImage::Registry {
        tag: "registry.example.test/fixture:latest".into(),
        digest: None,
    };
    plan.bindings.push(Binding::DurableObject {
        name: "SANDBOX".into(),
        class_name: container.class_name.clone(),
    });
    plan.migrations.push(super::DoMigration {
        tag: "v1".into(),
        new_sqlite_classes: vec![container.class_name.clone()],
        renamed_classes: Vec::new(),
    });
    plan.containers.push(container);
    let (address, server) = super::mock_server(vec![
        (200, envelope("[]")),
        (
            200,
            envelope(r#"{"id":"edge-web","deployment_id":"first","startup_time_ms":1}"#),
        ),
        (200, super::no_applications()),
        (403, super::failed_envelope("null")),
    ]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        WORKER,
        format!("http://{address}"),
        Secret::new("test-api-token"),
    );
    let ctx = Ctx::fixed(Arc::new(SimulatedClock::new(Duration::ZERO)));
    ctx.store(CloudflareDeployHost::new().with_api(Arc::new(api)));
    let _pool = initialize_pool(15, Some(3));
    let error = block_on_future(async move {
        FoundationCloudflareDeployer::new()
            .deploy_prepared(ctx, plan, bundle)
            .await
    })
    .expect_err("the provider denied container creation");
    fs::remove_dir_all(directory).expect("remove the prepared build");
    let DeployError::PartialDeployment { deployment, source } = error else {
        panic!("the failure must preserve the first deployment identifier: {error}");
    };
    assert_eq!(deployment.as_str(), "first");
    assert!(matches!(*source, DeployError::Api { status: 403, .. }));
    assert!(source
        .to_string()
        .contains("create the container application"));
    assert!(source.to_string().contains("10000"));
    let requests = server.join().expect("join the local API server");
    assert!(requests[1].starts_with("PUT /accounts/account/workers/scripts/edge-web "));
    assert!(requests[3].starts_with("POST /accounts/account/containers/applications "));
}
