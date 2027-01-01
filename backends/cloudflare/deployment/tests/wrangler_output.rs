use std::fs;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use foundation_core::valtron::{block_on_future, initialize_pool};
use foundation_deployment::providers::common::{MultipartBody, MultipartPart};
use foundation_deployment_cloudflare::deploy::wrangler::{
    prepare_wrangler_output, wrangler_toml, WranglerOutputLimits,
};
use foundation_deployment_cloudflare::{
    Binding, ContainerDeployment, ContainerImage, DeployError, DeploymentPlan, DoMigration,
    PreparedWorkerBundle, Route, WorkerDeployment, WorkerModuleKind,
};
use serde_json::{json, Value};

const ENTRY: &str = "index.js";
const DATE: &str = "2026-05-12";
const WASM_NAME: &str = "./20aa-guest.wasm";
const WASM: &[u8] = b"\0asm\x01\0\0\0\0\x06\x01x\xff\0\r\n";
const JAVASCRIPT: &[u8] = b"import guest from './20aa-guest.wasm'; export default {fetch(){return new Response(String(guest))}};";

fn plan() -> DeploymentPlan {
    DeploymentPlan {
        worker: WorkerDeployment {
            name: "edge-web".to_string(),
            main: PathBuf::from(ENTRY),
            compatibility_date: DATE.to_string(),
            cpu_ms: None,
        },
        bindings: vec![Binding::PlainText {
            name: "MODE".to_string(),
            value: "public".to_string(),
        }],
        migrations: Vec::new(),
        containers: Vec::new(),
        routes: Vec::new(),
        secrets: Vec::new(),
    }
}

fn metadata() -> Value {
    json!({
        "main_module": ENTRY,
        "compatibility_date": DATE,
        "compatibility_flags": [],
        "keep_bindings": ["secret_text", "secret_key"],
        "bindings": [{"name":"MODE", "text":"public", "type":"plain_text"}]
    })
}

fn module(name: &str, media_type: &str, body: &[u8]) -> MultipartPart {
    MultipartPart::new(name, body)
        .with_filename(name)
        .with_content_type(media_type)
}

fn dry_run(metadata: &Value) -> MultipartBody {
    MultipartBody::new()
        .with_boundary("----wrangler-test-boundary")
        .with_part(MultipartPart::new(
            "metadata",
            metadata.to_string().into_bytes(),
        ))
        .with_part(module(ENTRY, "application/javascript+module", JAVASCRIPT))
        .with_part(module(WASM_NAME, "application/wasm", WASM))
        .with_part(module("index.js.map", "application/source-map", b"{}"))
}

struct Fixture {
    root: PathBuf,
    upload: PathBuf,
    modules: PathBuf,
}

impl Fixture {
    fn new(artifact: &MultipartBody) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../.git-local-diagnostics")
            .join(format!(
                "wrangler-output-{}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
        let modules = root.join("modules");
        let upload = root.join("worker.multipart");
        fs::create_dir_all(&modules).expect("create the private test directory");
        let (_, wire) = artifact
            .encode()
            .expect("encode the Wrangler upload fixture");
        fs::write(&upload, wire).expect("write the Wrangler upload fixture");
        Self {
            root,
            upload,
            modules,
        }
    }

    fn prepare(&self, limits: WranglerOutputLimits) -> Result<PreparedWorkerBundle, DeployError> {
        self.prepare_for(plan(), limits)
    }

    fn prepare_for(
        &self,
        plan: DeploymentPlan,
        limits: WranglerOutputLimits,
    ) -> Result<PreparedWorkerBundle, DeployError> {
        let upload = self.upload.clone();
        let modules = self.modules.clone();
        let _pool = initialize_pool(59, Some(3));
        block_on_future(
            async move { prepare_wrangler_output(&upload, &modules, &plan, limits).await },
        )
    }

    fn clean(self) {
        fs::remove_dir_all(self.root).expect("remove the test directory");
    }
}

#[test]
fn prepares_the_names_formats_and_exact_wrangler_module_bytes() {
    let fixture = Fixture::new(&dry_run(&metadata()));
    let bundle = fixture
        .prepare(
            WranglerOutputLimits::default()
                .with_read_chunk_bytes(NonZeroUsize::new(13).expect("the split read size")),
        )
        .expect("prepare the upload across multipart reads");
    assert_eq!(bundle.main_module, ENTRY);
    assert_eq!(bundle.modules.len(), 2);
    assert_eq!(bundle.modules[0].name, ENTRY);
    assert_eq!(bundle.modules[0].kind, WorkerModuleKind::EsModule);
    assert_eq!(
        fs::read(&bundle.modules[0].path).expect("read the staged JavaScript"),
        JAVASCRIPT
    );
    assert_eq!(bundle.modules[1].name, WASM_NAME);
    assert_eq!(bundle.modules[1].kind, WorkerModuleKind::Wasm);
    assert_eq!(
        fs::read(&bundle.modules[1].path).expect("read the staged WebAssembly"),
        WASM
    );
    assert_eq!(
        fs::read_dir(&fixture.modules)
            .expect("list the staged files")
            .count(),
        2
    );
    fixture.clean();
}

#[test]
fn accepts_the_supported_wrangler_bindings_and_matching_cpu_limit() {
    let mut plan = plan();
    plan.worker.cpu_ms = Some(25);
    plan.bindings.extend([
        Binding::Ai {
            name: "AI".to_string(),
        },
        Binding::Service {
            name: "OTHER".to_string(),
            service: "fixture-service".to_string(),
        },
        Binding::D1 {
            name: "DB".to_string(),
            database_id: "2106e6f0-f9cf-4220-9096-39ee666c3640".to_string(),
        },
        Binding::R2 {
            name: "BUCKET".to_string(),
            bucket_name: "fixture".to_string(),
        },
        Binding::DurableObject {
            name: "SANDBOX".to_string(),
            class_name: "SandboxDo".to_string(),
        },
        Binding::Kv {
            name: "KV".to_string(),
            namespace_id: "01234567890123456789012345678901".to_string(),
        },
    ]);
    plan.migrations.push(DoMigration {
        tag: "v1".to_string(),
        new_sqlite_classes: vec!["SandboxDo".to_string()],
        renamed_classes: Vec::new(),
    });
    plan.containers.push(ContainerDeployment {
        name: "dry-bindings".to_string(),
        class_name: "SandboxDo".to_string(),
        image: ContainerImage::Dockerfile(PathBuf::from("Dockerfile")),
        max_instances: 1,
        instance_type: "lite".to_string(),
    });
    let mut wire_metadata = metadata();
    wire_metadata["limits"] = json!({"cpu_ms":25});
    wire_metadata["containers"] = json!([{"name":"dry-bindings","class_name":"SandboxDo"}]);
    wire_metadata["code_update_strategy"] = json!({"mode":"deferred","max_delay":300});
    wire_metadata["bindings"].as_array_mut().expect("the fixture bindings").extend([
        json!({"name":"KV","type":"kv_namespace","namespace_id":"01234567890123456789012345678901"}),
        json!({"name":"SANDBOX","type":"durable_object_namespace","class_name":"SandboxDo"}),
        json!({"name":"BUCKET","type":"r2_bucket","bucket_name":"fixture"}),
        json!({"name":"DB","type":"d1","id":"2106e6f0-f9cf-4220-9096-39ee666c3640"}),
        json!({"name":"OTHER","type":"service","service":"fixture-service"}),
        json!({"name":"AI","type":"ai"}),
    ]);
    let fixture = Fixture::new(&dry_run(&wire_metadata));
    let bundle = fixture
        .prepare_for(plan, WranglerOutputLimits::default())
        .expect("match the approved deployment");
    assert_eq!(bundle.main_module, ENTRY);
    assert_eq!(bundle.modules.len(), 2);
    fixture.clean();
}

#[test]
fn rejects_incompatible_wrangler_metadata_before_staging_files() {
    for (key, value, field) in [
        ("main_module", json!("other.js"), "worker.main"),
        (
            "compatibility_date",
            json!("2026-05-13"),
            "worker.compatibility_date",
        ),
        (
            "compatibility_flags",
            json!(["nodejs_compat"]),
            "worker.compatibility_flags",
        ),
        ("keep_bindings", json!(["plain_text"]), "worker.bindings"),
        (
            "bindings",
            json!([{"name":"MODE", "text":"other", "type":"plain_text"}]),
            "worker.bindings",
        ),
        (
            "bindings",
            json!([{"name":"MODE", "text":"public", "type":"secret_text"}]),
            "worker.bundle",
        ),
        ("assets", json!({}), "worker.bundle"),
        (
            "code_update_strategy",
            json!({"mode":"immediate"}),
            "worker.code_update_strategy",
        ),
        (
            "code_update_strategy",
            json!({"mode":"deferred","max_delay":60}),
            "worker.code_update_strategy",
        ),
        (
            "code_update_strategy",
            json!({"mode":"deferred","max_delay":300,"unknown":true}),
            "worker.bundle",
        ),
        (
            "containers",
            json!([{"name":"unspecified","class_name":"SandboxDo"}]),
            "worker.containers",
        ),
        (
            "containers",
            json!([{"name":"unspecified","class_name":"SandboxDo","images": {}}]),
            "worker.bundle",
        ),
        ("limits", json!({"cpu_ms": 25}), "worker.cpu_ms"),
        (
            "limits",
            json!({"cpu_ms": 25, "subrequests": 3}),
            "worker.bundle",
        ),
    ] {
        let mut changed = metadata();
        changed[key] = value;
        let fixture = Fixture::new(&dry_run(&changed));
        let error = fixture
            .prepare(WranglerOutputLimits::default())
            .expect_err("refuse incompatible metadata");
        assert!(matches!(error, DeployError::InvalidPlan { field: actual, .. } if actual == field));
        assert_eq!(
            fs::read_dir(&fixture.modules)
                .expect("list the staged files")
                .count(),
            0
        );
        fixture.clean();
    }
}

#[test]
fn bounds_metadata_and_refuses_to_replace_a_staged_file() {
    let fixture = Fixture::new(&dry_run(&metadata()));
    let small = WranglerOutputLimits::default().with_max_metadata_bytes(20);
    let error = fixture
        .prepare(small)
        .expect_err("refuse the oversized metadata");
    assert!(
        matches!(error, DeployError::InvalidPlan { field, reason } if field == "worker.bundle" && reason.contains("size limit"))
    );

    let existing = fixture.modules.join("module-0");
    fs::write(&existing, b"keep this file").expect("write the existing staged file");
    let error = fixture
        .prepare(WranglerOutputLimits::default())
        .expect_err("refuse to overwrite an existing file");
    assert!(matches!(error, DeployError::Io { .. }));
    assert_eq!(
        fs::read(existing).expect("read the existing file"),
        b"keep this file"
    );
    fixture.clean();
}

#[test]
fn refuses_unsupported_module_media_types_and_excess_modules() {
    let unsupported = dry_run(&metadata()).with_part(module(
        "schema.bin",
        "application/unsupported",
        b"unsupported",
    ));
    let fixture = Fixture::new(&unsupported);
    let error = fixture
        .prepare(WranglerOutputLimits::default())
        .expect_err("refuse an unsupported module type");
    assert!(matches!(
        error,
        DeployError::InvalidPlan { field, reason }
            if field == "worker.bundle" && reason.contains("unsupported media type")
    ));
    assert_eq!(
        fs::read_dir(&fixture.modules)
            .expect("list the staged files")
            .count(),
        2
    );
    fixture.clean();

    let fixture = Fixture::new(&dry_run(&metadata()));
    let error = fixture
        .prepare(WranglerOutputLimits::default().with_max_modules(1))
        .expect_err("refuse excess modules");
    assert!(matches!(
        error,
        DeployError::InvalidPlan { field, reason }
            if field == "worker.bundle" && reason.contains("too many modules")
    ));
    assert_eq!(
        fs::read_dir(&fixture.modules)
            .expect("list the staged files")
            .count(),
        1
    );
    fixture.clean();
}

#[test]
fn routes_stay_at_the_top_level_when_the_plan_builds_its_entry() {
    let mut plan = plan();
    plan.routes.push(Route {
        pattern: "edge.example.org/*".to_string(),
        zone: Some("example.org".to_string()),
    });
    let config: toml::Table =
        toml::from_str(&wrangler_toml(&plan)).expect("parse the generated Wrangler configuration");
    assert_eq!(
        config["routes"][0]["pattern"].as_str(),
        Some("edge.example.org/*")
    );
    assert_eq!(
        config["routes"][0]["zone_name"].as_str(),
        Some("example.org")
    );
    assert_eq!(
        config["build"]["command"].as_str(),
        Some("worker-build --release")
    );
    assert!(config["build"].get("routes").is_none());
}

#[test]
fn accepts_send_email_bindings_in_wrangler_metadata_and_renders_toml() {
    let mut plan = plan();
    plan.bindings.extend([
        Binding::SendEmail {
            name: "SEND_EMAIL".to_string(),
            destination_address: None,
            allowed_destination_addresses: Vec::new(),
        },
        Binding::SendEmail {
            name: "ALERT_EMAIL".to_string(),
            destination_address: Some("alerts@example.com".to_string()),
            allowed_destination_addresses: Vec::new(),
        },
        Binding::SendEmail {
            name: "TEAM_EMAIL".to_string(),
            destination_address: None,
            allowed_destination_addresses: vec![
                "alice@example.com".to_string(),
                "bob@example.com".to_string(),
            ],
        },
    ]);

    let config: toml::Table =
        toml::from_str(&wrangler_toml(&plan)).expect("parse generated send_email wrangler.toml");
    let send_email = config["send_email"]
        .as_array()
        .expect("send_email array in wrangler.toml");
    assert_eq!(send_email.len(), 3);
    assert_eq!(send_email[0]["name"].as_str(), Some("SEND_EMAIL"));
    assert!(send_email[0].get("destination_address").is_none());
    assert!(send_email[0].get("allowed_destination_addresses").is_none());
    assert_eq!(send_email[1]["name"].as_str(), Some("ALERT_EMAIL"));
    assert_eq!(
        send_email[1]["destination_address"].as_str(),
        Some("alerts@example.com")
    );
    assert!(send_email[1].get("allowed_destination_addresses").is_none());
    assert_eq!(send_email[2]["name"].as_str(), Some("TEAM_EMAIL"));
    assert!(send_email[2].get("destination_address").is_none());
    assert_eq!(
        send_email[2]["allowed_destination_addresses"]
            .as_array()
            .expect("allowed_destination_addresses array")
            .iter()
            .filter_map(toml::Value::as_str)
            .collect::<Vec<_>>(),
        vec!["alice@example.com", "bob@example.com"]
    );

    let mut wire_metadata = metadata();
    wire_metadata["bindings"]
        .as_array_mut()
        .expect("the fixture bindings")
        .extend([
            json!({"name": "SEND_EMAIL", "type": "send_email"}),
            json!({
                "name": "ALERT_EMAIL",
                "type": "send_email",
                "destination_address": "alerts@example.com"
            }),
            json!({
                "name": "TEAM_EMAIL",
                "type": "send_email",
                "allowed_destination_addresses": ["alice@example.com", "bob@example.com"]
            }),
        ]);
    let fixture = Fixture::new(&dry_run(&wire_metadata));
    let bundle = fixture
        .prepare_for(plan, WranglerOutputLimits::default())
        .expect("accept send_email bindings in Wrangler metadata");
    assert_eq!(bundle.main_module, ENTRY);
    fixture.clean();
}
