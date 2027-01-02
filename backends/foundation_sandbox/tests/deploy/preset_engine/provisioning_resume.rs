//! Checks for the persisted personal provisioning workflow.

use std::{
    collections::VecDeque,
    path::Path,
    sync::{atomic::Ordering, Arc, Mutex},
};

use foundation_context::Ctx;
use foundation_deployment::providers::common::{MultipartBody, MultipartPart};
use foundation_deployment_cloudflare::deploy::{
    Binding, ContainerDeployment, ContainerImage, DeployError, DeployFuture, DeploymentId,
    DeploymentPlan, SecretRef, SecretSource, SecretStore, WorkerDeployment,
};
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_sandbox::host_client::{HostIdentity, HOST_IDENTITY_BINDING};
use foundation_sandbox::project_deploy::{DeploymentKey, FileRegistry, PersonalWorkerRequest};
use foundation_sandbox::shared::{
    limits::SandboxLimits, personal_host::PersonalHostKey, rpc::messages::ProbeResponse, Secret,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use super::{account, denied, image_inspection_engine, step, Api, ProviderStep, ACCOUNT};

const WORKER_ID: &str = "worker-reservation-id";
const BOOTSTRAP_ID: &str = "bootstrap-deployment-id";
const FINAL_VERSION: &str = "c1b2c3d4-e5f6-4788-90ab-cdef12345678";
const FINAL_DEPLOYMENT: &str = "final-deployment-id";
const ACCESS_APP_ID: &str = "owned-access-app";
const ACCESS_AUDIENCE: &str = "access-audience";
const POLICY_ID: &str = "owned-access-policy";
const BOOTSTRAP_RECEIPT: &str = "a1b2c3d4e5f6478890abcdef12345678";
const BOOTSTRAP_VERSION: &str = "a1b2c3d4-e5f6-4788-90ab-cdef12345678";
const OTHER_VERSION: &str = "b1b2c3d4-e5f6-4788-90ab-cdef12345678";
const ENTRY: &str = "build/index.js";
const DATE: &str = "2026-05-12";
const APP: &str = "/access/apps";
const WORKER_PATH: &str = "/workers/workers/worker-reservation-id";

struct NoSecrets;

impl SecretStore for NoSecrets {
    fn get(&self, _: &str, _: &SecretSource) -> DeployFuture<'_, Result<Secret, DeployError>> {
        panic!("Access bootstrap requires no Worker secrets");
    }
}

struct TokenSecret(Secret);

impl SecretStore for TokenSecret {
    fn get(
        &self,
        name: &str,
        source: &SecretSource,
    ) -> DeployFuture<'_, Result<Secret, DeployError>> {
        assert_eq!(name, "SANDBOX_TOKEN");
        assert_eq!(*source, SecretSource::WorkerSecret);
        let value = self.0.clone();
        Box::pin(async move { Ok(value) })
    }
}

fn module_bundle(root: &Path, owner: &PersonalHostKey, worker: &str) {
    let identity = HostIdentity::new(
        Sha256::new()
            .chain_update(ACCOUNT)
            .chain_update([0])
            .chain_update(worker)
            .finalize()
            .into(),
    );
    let mut bindings = vec![
        json!({"type":"durable_object_namespace","name":"SANDBOX","class_name":"SandboxDo"}),
        json!({"type":"durable_object_namespace","name":"SANDBOX_INDEX","class_name":"SandboxIndexDo"}),
        json!({"type":"durable_object_namespace","name":"AGENT_RUNTIME","class_name":"AgentDo"}),
        json!({"type":"ai","name":"AI"}),
    ];
    let url = format!("https://{worker}.test.workers.dev");
    for (name, text) in [
        (HOST_IDENTITY_BINDING, identity.to_string()),
        ("EWE_SANDBOX_ACCOUNT_ID", ACCOUNT.to_owned()),
        ("EWE_SANDBOX_HOST_NAME", owner.name().to_owned()),
        ("EWE_SANDBOX_OWNER_EMAIL", owner.owner().to_owned()),
        ("AGENT_RPC_LOCAL_PRINCIPAL", worker.to_owned()),
        ("AGENT_RPC_PUBLIC_URL", url),
    ] {
        bindings.push(json!({"type":"plain_text","name":name,"text":text}));
    }
    let metadata = json!({
        "main_module": ENTRY, "compatibility_date": DATE, "bindings": bindings,
        "containers":[{"name":worker,"class_name":"SandboxDo"}],
    });
    let (_, bytes) = MultipartBody::new()
        .with_boundary("personal-provisioning-fixture")
        .with_part(MultipartPart::new(
            "metadata",
            metadata.to_string().into_bytes(),
        ))
        .with_part(
            MultipartPart::new(ENTRY, b"export default {};")
                .with_filename(ENTRY)
                .with_content_type("application/javascript+module"),
        )
        .encode()
        .unwrap();
    std::fs::write(root.join("upload"), bytes).unwrap();
}

fn worker_response(worker: &str, deployed: bool) -> Value {
    json!({
        "id":WORKER_ID, "name":worker, "created_on":"2026-12-16T00:00:00Z",
        "updated_on":"2026-12-16T00:00:00Z", "deployed_on":deployed.then_some("2026-12-16T00:00:00Z"),
        "logpush":false, "observability":{}, "references":{}, "tags":[], "tail_consumers":[],
        "subdomain":{"enabled":false,"previews_enabled":false},
    })
}

fn deployment_response(version: &str) -> Value {
    json!({
        "id":BOOTSTRAP_ID, "created_on":"2026-12-16T00:00:00Z", "source":"api",
        "strategy":"percentage", "versions":[{"version_id":version,"percentage":100}]
    })
}

fn prefix(worker: &str, resumed: bool) -> VecDeque<ProviderStep> {
    let scripts = if resumed {
        json!([{"id":worker,"tag":WORKER_ID}])
    } else {
        json!([])
    };
    let mut steps = VecDeque::from([
        step("GET", "/workers/subdomain", json!({"subdomain":"test"})),
        step("GET", "/workers/scripts", scripts.clone()),
        step("GET", "/workers/scripts", scripts),
    ]);
    if resumed {
        steps.push_back(step("GET", WORKER_PATH, worker_response(worker, true)));
    }
    steps.extend([
        step("GET", "/containers/applications", json!([])),
        step("GET", APP, json!([])),
    ]);
    steps
}

fn deployment_history(worker: &str, version: &str) -> ProviderStep {
    step(
        "GET",
        format!("/workers/scripts/{worker}/deployments"),
        json!({"deployments":[deployment_response(version)]}),
    )
}

fn confirm_closed(worker: &str) -> [ProviderStep; 5] {
    [
        step("GET", WORKER_PATH, worker_response(worker, true)),
        deployment_history(worker, BOOTSTRAP_VERSION),
        step(
            "GET",
            format!("/workers/scripts/{worker}/deployments/{BOOTSTRAP_ID}"),
            deployment_response(BOOTSTRAP_VERSION),
        ),
        deployment_history(worker, BOOTSTRAP_VERSION),
        step(
            "GET",
            format!("/workers/scripts/{worker}/subdomain"),
            json!({"enabled":false,"previews_enabled":false}),
        ),
    ]
}

fn provision(root: &Path, owner: &PersonalHostKey, steps: VecDeque<ProviderStep>) -> String {
    provision_with_confirmation(root, owner, steps, None)
}

fn provision_with_confirmation(
    root: &Path,
    owner: &PersonalHostKey,
    steps: VecDeque<ProviderStep>,
    confirmation: Option<&str>,
) -> String {
    let ctx = Ctx::host();
    let files = NativeFs::for_host(root).unwrap();
    ctx.store(files.clone());
    let key = DeploymentKey::new("example", owner.name()).unwrap();
    let registry = FileRegistry::new(&ctx, key.project(), files).unwrap();
    let api = Arc::new(Api {
        steps: Some(Mutex::new(steps)),
        ..Api::default()
    });
    let (engine, fixture) = image_inspection_engine();
    let mut plan = DeploymentPlan::sandbox_worker();
    plan.containers[0].image = ContainerImage::LocalImage("guest:latest".into());
    let request = PersonalWorkerRequest {
        key: &key,
        host: owner,
        with_cf_access: true,
        expected_endpoint: None,
        team: "test",
        account: account(),
        plan,
        worker_upload: root.join("upload"),
        secrets: Arc::new(NoSecrets),
        engine: Some(engine),
        http: api.client(),
        limits: &SandboxLimits::default(),
    };
    let failure = crate::pool::block_on(async {
        if let Some(name) = confirmation {
            registry
                .recover_personal_worker_container(&ctx, request, name)
                .await
        } else {
            registry.provision_personal_worker(&ctx, request).await
        }
    })
    .expect_err("the scripted provider responses stop provisioning");
    assert!(
        api.steps.as_ref().unwrap().lock().unwrap().is_empty(),
        "{failure}"
    );
    fixture.join().unwrap();
    failure.to_string()
}

/// [Recover after a creation conflict](../../../docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md#recover-after-a-creation-conflict).
#[test]
fn denied_access_creation_resumes_the_saved_closed_bootstrap() {
    check_interrupted_access_setup(BOOTSTRAP_ID);
}

/// [Recover after a creation conflict](../../../docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md#recover-after-a-creation-conflict).
#[test]
fn denied_access_creation_resumes_from_the_bootstrap_version_receipt() {
    check_interrupted_access_setup(BOOTSTRAP_RECEIPT);
}

/// [Recover a failed container read](../../../docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md#recover-a-failed-container-read).
#[test]
fn container_recovery_without_the_saved_worker_cannot_start_a_deployment() {
    let scratch = tempfile::tempdir().unwrap();
    let owner = PersonalHostKey::new(ACCOUNT, "owner@example.test", "test-plane").unwrap();
    let worker = format!("ewe-ph-{}", &owner.digest()[..56]);
    module_bundle(scratch.path(), &owner, &worker);
    let steps = VecDeque::from([
        step("GET", "/workers/subdomain", json!({"subdomain":"test"})),
        step("GET", "/workers/scripts", json!([])),
    ]);
    let error = provision_with_confirmation(scratch.path(), &owner, steps, Some(&worker));
    assert!(
        error.contains("the saved Worker identity changed"),
        "{error}"
    );
    assert!(!scratch.path().join("personal-deployments").exists());
}

fn bootstrap_upload_steps(worker: &str, upload_receipt: &str) -> VecDeque<ProviderStep> {
    let mut steps = prefix(worker, false);
    steps.extend([
        step("POST", "/workers/workers", worker_response(worker, false)),
        step("GET", WORKER_PATH, worker_response(worker, false)),
        step(
            "GET",
            "/workers/scripts",
            json!([{"id":worker,"tag":WORKER_ID}]),
        ),
        step("GET", WORKER_PATH, worker_response(worker, false)),
        step(
            "PUT",
            format!("/workers/scripts/{worker}"),
            json!({"id":worker,"tag":WORKER_ID,"deployment_id":upload_receipt,"startup_time_ms":1}),
        ),
    ]);
    steps
}

fn check_interrupted_access_setup(upload_receipt: &str) {
    let scratch = tempfile::tempdir().unwrap();
    let owner = PersonalHostKey::new(ACCOUNT, "owner@example.test", "test-plane").unwrap();
    let worker = format!("ewe-ph-{}", &owner.digest()[..56]);
    module_bundle(scratch.path(), &owner, &worker);
    let mut first = bootstrap_upload_steps(&worker, upload_receipt);
    let receipt = scratch
        .path()
        .join("personal-deployments/client/example")
        .join(owner.digest())
        .join("repository/deploy/cf/sandboxes")
        .join(owner.digest())
        .join("provisioning.json");
    let read_journal =
        || serde_json::from_slice::<Value>(&std::fs::read(&receipt).unwrap()).unwrap();
    if upload_receipt == BOOTSTRAP_RECEIPT {
        first.extend([
            step("GET", WORKER_PATH, worker_response(&worker, true)),
            denied(format!("/workers/scripts/{worker}/deployments")),
        ]);
        let error = provision(scratch.path(), &owner, first);
        assert!(
            error.contains("read the active Worker deployment") && error.contains("403"),
            "{error}"
        );
        let journal = read_journal();
        assert_eq!(journal["bootstrap"], upload_receipt);
        assert_eq!(journal["bootstrap_closed"], false);

        first = prefix(&worker, true);
        first.push_back(step("GET", WORKER_PATH, worker_response(&worker, true)));
    }
    first.extend(confirm_closed(&worker));
    let mut denial = denied(APP);
    denial.method = "POST";
    first.push_back(denial);
    assert!(provision(scratch.path(), &owner, first).contains("create the Access application"));

    if upload_receipt == BOOTSTRAP_RECEIPT {
        let mut changed_worker = prefix(&worker, true);
        let mut different_identity = worker_response(&worker, true);
        different_identity["id"] = json!("different-worker-id");
        changed_worker.extend([
            step("GET", WORKER_PATH, worker_response(&worker, true)),
            step("GET", WORKER_PATH, different_identity),
        ]);
        let error = provision(scratch.path(), &owner, changed_worker);
        assert!(
            error.contains("the personal Worker identity changed"),
            "{error}"
        );

        let mut changed_version = prefix(&worker, true);
        changed_version.extend([
            step("GET", WORKER_PATH, worker_response(&worker, true)),
            step("GET", WORKER_PATH, worker_response(&worker, true)),
            deployment_history(&worker, OTHER_VERSION),
        ]);
        let error = provision(scratch.path(), &owner, changed_version);
        assert!(
            error.contains("the active Worker version does not match the initial upload"),
            "{error}"
        );
    }

    let mut retry = prefix(&worker, true);
    retry.push_back(step("GET", WORKER_PATH, worker_response(&worker, true)));
    retry.extend(confirm_closed(&worker));
    retry.extend([
        step(
            "POST",
            APP,
            json!({
                "id":"owned-access-app", "aud":"access-audience", "type":"self_hosted",
                "destinations":[{"type":"worker","worker_id":WORKER_ID}],
                "oauth_configuration":{"enabled":true},
            }),
        ),
        denied("/access/apps/owned-access-app"),
    ]);
    let later = provision(scratch.path(), &owner, retry);
    assert!(
        later.contains("read the Access application") && later.contains("owned-access-app"),
        "{later}"
    );
    let journal = read_journal();
    assert_eq!(journal["bootstrap"], upload_receipt);
    assert_eq!(journal["bootstrap_closed"], true);
    assert!(journal["last_verified"].is_null());
    let personal = std::fs::read_to_string(receipt.with_file_name("personal.toml")).unwrap();
    assert!(
        personal.contains("owned-access-app") && !personal.contains("fixture-secret"),
        "{personal}"
    );
}

fn worker_only_plan(with_token: bool) -> DeploymentPlan {
    DeploymentPlan {
        worker: WorkerDeployment {
            name: "placeholder".into(),
            main: ENTRY.into(),
            compatibility_date: DATE.into(),
            cpu_ms: None,
        },
        bindings: vec![Binding::Ai { name: "AI".into() }],
        migrations: Vec::new(),
        containers: Vec::new(),
        routes: Vec::new(),
        secrets: if with_token {
            vec![SecretRef {
                name: "SANDBOX_TOKEN".into(),
                source: SecretSource::WorkerSecret,
            }]
        } else {
            Vec::new()
        },
    }
}

fn worker_only_bundle(root: &Path, owner: &PersonalHostKey, worker: &str) -> HostIdentity {
    let identity = HostIdentity::new(
        Sha256::new()
            .chain_update(ACCOUNT)
            .chain_update([0])
            .chain_update(worker)
            .finalize()
            .into(),
    );
    let mut bindings = vec![json!({"type":"ai","name":"AI"})];
    let url = format!("https://{worker}.test.workers.dev");
    for (name, text) in [
        (HOST_IDENTITY_BINDING, identity.to_string()),
        ("EWE_SANDBOX_ACCOUNT_ID", ACCOUNT.to_owned()),
        ("EWE_SANDBOX_HOST_NAME", owner.name().to_owned()),
        ("EWE_SANDBOX_OWNER_EMAIL", owner.owner().to_owned()),
        ("AGENT_RPC_LOCAL_PRINCIPAL", worker.to_owned()),
        ("AGENT_RPC_PUBLIC_URL", url),
    ] {
        bindings.push(json!({"type":"plain_text","name":name,"text":text}));
    }
    let metadata = json!({
        "main_module": ENTRY,
        "compatibility_date": DATE,
        "bindings": bindings,
    });
    let (_, bytes) = MultipartBody::new()
        .with_boundary("worker-only-personal-fixture")
        .with_part(MultipartPart::new(
            "metadata",
            metadata.to_string().into_bytes(),
        ))
        .with_part(
            MultipartPart::new(ENTRY, b"export default {};")
                .with_filename(ENTRY)
                .with_content_type("application/javascript+module"),
        )
        .encode()
        .unwrap();
    std::fs::write(root.join("upload"), bytes).unwrap();
    identity
}

fn forbid_container_requests() -> Arc<super::RequestHook> {
    Arc::new(|method: &str, path: &str| {
        assert!(
            !path.contains("/containers/"),
            "Worker-only provisioning must not call container endpoints: {method} {path}"
        );
    })
}

fn access_app_response() -> Value {
    json!({
        "id": ACCESS_APP_ID,
        "aud": ACCESS_AUDIENCE,
        "type": "self_hosted",
        "destinations": [{"type": "worker", "worker_id": WORKER_ID}],
        "oauth_configuration": {"enabled": true},
    })
}

fn access_policies_response() -> Value {
    json!([{
        "id": POLICY_ID,
        "name": "Initial access",
        "decision": "allow",
        "include": [],
        "reusable": false,
    }])
}

fn protected_version_detail(owner: &PersonalHostKey) -> Value {
    json!({
        "id": FINAL_VERSION,
        "resources": {
            "bindings": [
                {"type": "plain_text", "name": "EWE_SANDBOX_ACCOUNT_ID", "text": owner.account()},
                {"type": "plain_text", "name": "EWE_SANDBOX_HOST_NAME", "text": owner.name()},
                {"type": "plain_text", "name": "EWE_SANDBOX_OWNER_EMAIL", "text": owner.owner()},
                {"type": "plain_text", "name": "EWE_SANDBOX_ACCESS_MODE", "text": "personal"},
                {"type": "plain_text", "name": "EWE_SANDBOX_ACCESS_APPLICATION", "text": ACCESS_APP_ID},
                {"type": "plain_text", "name": "EWE_SANDBOX_ACCESS_AUDIENCE", "text": ACCESS_AUDIENCE},
            ]
        }
    })
}

fn read_journal_json(root: &Path, owner: &PersonalHostKey) -> Value {
    let receipt = root
        .join("personal-deployments/client/example")
        .join(owner.digest())
        .join("repository/deploy/cf/sandboxes")
        .join(owner.digest())
        .join("provisioning.json");
    serde_json::from_slice(&std::fs::read(&receipt).unwrap()).unwrap()
}

fn worker_only_token_steps(worker: &str) -> VecDeque<ProviderStep> {
    let mut steps = VecDeque::from([
        step("GET", "/workers/subdomain", json!({"subdomain": "test"})),
        step("GET", "/workers/scripts", json!([])),
        step("GET", "/workers/scripts", json!([])),
        step("POST", "/workers/workers", worker_response(worker, false)),
        step("GET", WORKER_PATH, worker_response(worker, false)),
        step(
            "GET",
            "/workers/scripts",
            json!([{"id": worker, "tag": WORKER_ID}]),
        ),
        step("GET", WORKER_PATH, worker_response(worker, false)),
        step(
            "PUT",
            format!("/workers/scripts/{worker}"),
            json!({"id": worker, "tag": WORKER_ID, "deployment_id": BOOTSTRAP_ID, "startup_time_ms": 1}),
        ),
    ]);
    for _ in 0..3 {
        steps.extend([
            step("GET", WORKER_PATH, worker_response(worker, true)),
            deployment_history(worker, BOOTSTRAP_VERSION),
            step(
                "GET",
                format!("/workers/scripts/{worker}/deployments/{BOOTSTRAP_ID}"),
                deployment_response(BOOTSTRAP_VERSION),
            ),
            deployment_history(worker, BOOTSTRAP_VERSION),
        ]);
    }
    steps.extend([
        step("GET", "/workers/subdomain", json!({"subdomain": "test"})),
        step(
            "GET",
            format!("/workers/scripts/{worker}/subdomain"),
            json!({"enabled": false, "previews_enabled": false}),
        ),
        step(
            "POST",
            format!("/workers/scripts/{worker}/subdomain"),
            json!({"enabled": true, "previews_enabled": false}),
        ),
    ]);
    steps
}

fn worker_only_access_steps(owner: &PersonalHostKey, worker: &str) -> VecDeque<ProviderStep> {
    let scripts = || {
        step(
            "GET",
            "/workers/scripts",
            json!([{"id": worker, "tag": WORKER_ID}]),
        )
    };
    let mut steps = VecDeque::from([
        step("GET", "/workers/subdomain", json!({"subdomain": "test"})),
        step("GET", "/workers/scripts", json!([])),
        step("GET", "/workers/scripts", json!([])),
        step("GET", APP, json!([])),
        step("POST", "/workers/workers", worker_response(worker, false)),
        step("GET", WORKER_PATH, worker_response(worker, false)),
        scripts(),
        step("GET", WORKER_PATH, worker_response(worker, false)),
        step(
            "PUT",
            format!("/workers/scripts/{worker}"),
            json!({"id": worker, "tag": WORKER_ID, "deployment_id": BOOTSTRAP_ID, "startup_time_ms": 1}),
        ),
    ]);
    steps.extend(confirm_closed(worker));
    steps.extend([
        step("POST", APP, access_app_response()),
        step(
            "GET",
            format!("{APP}/{ACCESS_APP_ID}"),
            access_app_response(),
        ),
        step(
            "GET",
            format!("{APP}/{ACCESS_APP_ID}/policies"),
            access_policies_response(),
        ),
        scripts(),
        step(
            "GET",
            format!("{APP}/{ACCESS_APP_ID}"),
            access_app_response(),
        ),
    ]);
    steps.extend(worker_only_access_release_steps(owner, worker));
    steps
}

fn worker_only_access_release_steps(owner: &PersonalHostKey, worker: &str) -> Vec<ProviderStep> {
    let final_deployment = json!({
        "id": FINAL_DEPLOYMENT,
        "created_on": "2026-12-16T00:00:00Z",
        "source": "api",
        "strategy": "percentage",
        "versions": [{"version_id": FINAL_VERSION, "percentage": 100}],
    });
    let final_history = || {
        step(
            "GET",
            format!("/workers/scripts/{worker}/deployments"),
            json!({"deployments": [final_deployment.clone()]}),
        )
    };
    let scripts = || {
        step(
            "GET",
            "/workers/scripts",
            json!([{"id": worker, "tag": WORKER_ID}]),
        )
    };
    vec![
        step("GET", WORKER_PATH, worker_response(worker, true)),
        scripts(),
        step("GET", WORKER_PATH, worker_response(worker, true)),
        step(
            "POST",
            format!("/workers/scripts/{worker}/versions"),
            json!({"id": FINAL_VERSION, "resources": {}}),
        ),
        step("GET", WORKER_PATH, worker_response(worker, true)),
        step(
            "POST",
            format!("/workers/scripts/{worker}/deployments"),
            final_deployment.clone(),
        ),
        step("GET", WORKER_PATH, worker_response(worker, true)),
        final_history(),
        step("GET", "/workers/subdomain", json!({"subdomain": "test"})),
        step("GET", WORKER_PATH, worker_response(worker, true)),
        step(
            "GET",
            format!("/workers/scripts/{worker}/deployments/{FINAL_DEPLOYMENT}"),
            final_deployment.clone(),
        ),
        final_history(),
        scripts(),
        step(
            "GET",
            format!("{APP}/{ACCESS_APP_ID}"),
            access_app_response(),
        ),
        step(
            "GET",
            format!("{APP}/{ACCESS_APP_ID}/policies"),
            access_policies_response(),
        ),
        step(
            "GET",
            format!("/workers/scripts/{worker}/versions/{FINAL_VERSION}"),
            protected_version_detail(owner),
        ),
        step(
            "GET",
            format!("/workers/scripts/{worker}/subdomain"),
            json!({"enabled": false, "previews_enabled": false}),
        ),
        step(
            "POST",
            format!("/workers/scripts/{worker}/subdomain"),
            json!({"enabled": true, "previews_enabled": false}),
        ),
    ]
}

#[test]
fn worker_only_personal_plane_provisions_in_token_mode_without_docker() {
    let scratch = tempfile::tempdir().unwrap();
    let owner = PersonalHostKey::new(ACCOUNT, "owner@example.test", "worker-token").unwrap();
    let worker = format!("ewe-ph-{}", &owner.digest()[..56]);
    let identity = worker_only_bundle(scratch.path(), &owner, &worker);
    let expected_url = format!("https://{worker}.test.workers.dev");
    let api = Arc::new(Api {
        probe: Some(ProbeResponse {
            reports: vec![],
            host_identity: Some(identity),
            personal_host: Some(owner.clone()),
            guest_arch: None,
            workload_capabilities: None,
        }),
        steps: Some(Mutex::new(worker_only_token_steps(&worker))),
        step_hook: Some(forbid_container_requests()),
        ..Api::default()
    });
    let ctx = Ctx::host();
    let files = NativeFs::for_host(scratch.path()).unwrap();
    ctx.store(files.clone());
    let key = DeploymentKey::new("example", owner.name()).unwrap();
    let registry = FileRegistry::new(&ctx, key.project(), files).unwrap();
    let (endpoint, token) = crate::pool::block_on(registry.provision_personal_worker(
        &ctx,
        PersonalWorkerRequest {
            key: &key,
            host: &owner,
            with_cf_access: false,
            expected_endpoint: None,
            team: "",
            account: account(),
            plan: worker_only_plan(true),
            worker_upload: scratch.path().join("upload"),
            secrets: Arc::new(TokenSecret(Secret::new("fixture-control-token"))),
            engine: None,
            http: api.client(),
            limits: &SandboxLimits::default(),
        },
    ))
    .expect("Worker-only token-mode provisioning must succeed without Docker");
    assert_eq!(endpoint, expected_url);
    assert_eq!(
        token
            .expect("token mode returns the control token")
            .expose(),
        "fixture-control-token"
    );
    assert_eq!(api.lists.load(Ordering::SeqCst), 1);
    assert!(api.steps.as_ref().unwrap().lock().unwrap().is_empty());

    let journal = read_journal_json(scratch.path(), &owner);
    assert_eq!(journal["last_verified"]["address"], expected_url);
    assert_eq!(journal["last_verified"]["images"], json!([]));
    assert_eq!(
        journal["last_verified"]["progress"]["containers"],
        json!({})
    );
}

#[test]
fn worker_only_personal_plane_provisions_with_cf_access_without_docker() {
    let scratch = tempfile::tempdir().unwrap();
    let owner = PersonalHostKey::new(ACCOUNT, "owner@example.test", "worker-access").unwrap();
    let worker = format!("ewe-ph-{}", &owner.digest()[..56]);
    worker_only_bundle(scratch.path(), &owner, &worker);
    let expected_url = format!("https://{worker}.test.workers.dev");
    let api = Arc::new(Api {
        steps: Some(Mutex::new(worker_only_access_steps(&owner, &worker))),
        step_hook: Some(forbid_container_requests()),
        ..Api::default()
    });
    let ctx = Ctx::host();
    let files = NativeFs::for_host(scratch.path()).unwrap();
    ctx.store(files.clone());
    let key = DeploymentKey::new("example", owner.name()).unwrap();
    let registry = FileRegistry::new(&ctx, key.project(), files).unwrap();
    let (endpoint, token) = crate::pool::block_on(registry.provision_personal_worker(
        &ctx,
        PersonalWorkerRequest {
            key: &key,
            host: &owner,
            with_cf_access: true,
            expected_endpoint: None,
            team: "test",
            account: account(),
            plan: worker_only_plan(false),
            worker_upload: scratch.path().join("upload"),
            secrets: Arc::new(NoSecrets),
            engine: None,
            http: api.client(),
            limits: &SandboxLimits::default(),
        },
    ))
    .expect("Worker-only Access-mode provisioning must succeed without Docker");
    assert_eq!(endpoint, expected_url);
    assert!(token.is_none());
    assert!(api.steps.as_ref().unwrap().lock().unwrap().is_empty());

    crate::pool::block_on(registry.check_personal_worker_candidate(
        &ctx,
        &key,
        &owner,
        &endpoint,
        &DeploymentId::new(FINAL_DEPLOYMENT),
    ))
    .expect("Worker-only Access candidate must be ready for registration");

    let journal = read_journal_json(scratch.path(), &owner);
    assert_eq!(journal["attempt"]["candidate"]["address"], expected_url);
    assert_eq!(journal["attempt"]["candidate"]["images"], json!([]));
    assert_eq!(
        journal["attempt"]["candidate"]["progress"]["containers"],
        json!({})
    );
    let personal_path = scratch
        .path()
        .join("personal-deployments/client/example")
        .join(owner.digest())
        .join("repository/deploy/cf/sandboxes")
        .join(owner.digest())
        .join("personal.toml");
    let personal = std::fs::read_to_string(personal_path).unwrap();
    assert!(personal.contains(ACCESS_APP_ID), "{personal}");
    assert!(personal.contains(POLICY_ID), "{personal}");
}

fn reject_without_docker(
    root: &Path,
    owner: &PersonalHostKey,
    plan: DeploymentPlan,
    recovery: Option<&str>,
) -> String {
    let ctx = Ctx::host();
    let files = NativeFs::for_host(root).unwrap();
    ctx.store(files.clone());
    let key = DeploymentKey::new("example", owner.name()).unwrap();
    let registry = FileRegistry::new(&ctx, key.project(), files).unwrap();
    let api = Arc::new(Api {
        steps: Some(Mutex::new(VecDeque::new())),
        ..Api::default()
    });
    let request = PersonalWorkerRequest {
        key: &key,
        host: owner,
        with_cf_access: true,
        expected_endpoint: None,
        team: "test",
        account: account(),
        plan,
        worker_upload: root.join("unused"),
        secrets: Arc::new(NoSecrets),
        engine: None,
        http: api.client(),
        limits: &SandboxLimits::default(),
    };
    let error = crate::pool::block_on(async {
        if let Some(name) = recovery {
            registry
                .recover_personal_worker_container(&ctx, request, name)
                .await
        } else {
            registry.provision_personal_worker(&ctx, request).await
        }
    })
    .expect_err("invalid personal Worker configuration must fail");
    assert_eq!(api.requests.load(Ordering::SeqCst), 0);
    error.to_string()
}

#[test]
fn personal_plane_rejects_multiple_containers_and_zero_container_recovery() {
    let scratch = tempfile::tempdir().unwrap();
    let owner = PersonalHostKey::new(ACCOUNT, "owner@example.test", "invalid-plan").unwrap();
    let worker = format!("ewe-ph-{}", &owner.digest()[..56]);

    let mut two_containers = DeploymentPlan::sandbox_worker();
    two_containers.containers[0].image = ContainerImage::LocalImage("guest:a".into());
    two_containers.containers.push(ContainerDeployment {
        name: "extra".into(),
        class_name: "SandboxDo".into(),
        image: ContainerImage::LocalImage("guest:b".into()),
        max_instances: 1,
        instance_type: "lite".into(),
    });
    let error = reject_without_docker(scratch.path(), &owner, two_containers, None);
    assert!(
        error.contains("accepts zero or one sandbox container"),
        "{error}"
    );

    let mut non_local = DeploymentPlan::sandbox_worker();
    non_local.containers[0].image = ContainerImage::Registry {
        tag: "docker.io/ewe/guest".into(),
        digest: Some(format!("sha256:{}", "a".repeat(64))),
    };
    let error = reject_without_docker(scratch.path(), &owner, non_local, None);
    assert!(error.contains("prepared Docker image"), "{error}");

    let mut single_local = DeploymentPlan::sandbox_worker();
    single_local.containers[0].image = ContainerImage::LocalImage("guest:latest".into());
    let error = reject_without_docker(scratch.path(), &owner, single_local, None);
    assert!(
        error.contains("Docker Engine is required to inspect the local guest image"),
        "{error}"
    );

    let error = reject_without_docker(
        scratch.path(),
        &owner,
        worker_only_plan(false),
        Some(&worker),
    );
    assert!(
        error.contains("container recovery does not apply to a Worker-only plan with no container"),
        "{error}"
    );
}
