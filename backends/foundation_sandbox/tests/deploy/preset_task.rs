//! Apply a Cloudflare preset through a stub project deployment authority.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use async_trait::async_trait;
use foundation_context::Ctx;
use foundation_deployment::providers::common::{MultipartBody, MultipartPart};
use foundation_deployment_cloudflare::deploy::wrangler::WranglerOutputLimits;
use foundation_deployment_cloudflare::deploy::{
    ContainerImage, DeploymentPlan, PreparedWorkerBundle, SecretSource, WorkerModuleKind,
};
use foundation_sandbox::project_deploy::tasks::{
    deploy_preset, PresetDeploymentError, PresetForm, ProjectDeploymentAuthority,
};
use foundation_sandbox::project_deploy::{
    CloudflarePresetDeployment, DeploymentDefinition, DeploymentKey, DeploymentRecord,
    DeploymentUpdate, ProjectDeploymentError, ProviderResources, VerifiedDeployment,
};
use foundation_sandbox::shared::ids::SandboxId;
use foundation_sandbox_release::preset::{
    PresetArtifact, PresetArtifacts, PresetEntry, AGENT_RPC_BASE,
};
use foundation_sandbox_release::GuestArch;
use sha2::{Digest as _, Sha256};

const ACCOUNT: &str = "a0123456789abcdef0123456789abcde";
const ENTRY: &str = "index.js";
const JAVASCRIPT: &[u8] = b"export default {fetch() {return new Response('preset module')}};";

fn test_dir() -> PathBuf {
    let ctx = Ctx::host();
    let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("preset-task-{}", SandboxId::generate(&ctx)));
    std::fs::create_dir_all(&directory).expect("create the test directory");
    directory
}

/// A context with the host filesystem that the preset task reads.
fn test_ctx() -> Ctx {
    let ctx = Ctx::host();
    ctx.store(
        foundation_sandbox::native::host::native_host_file_system()
            .expect("open the test filesystem"),
    );
    ctx
}

fn artifact(location: &str, sha256: String) -> PresetArtifact {
    PresetArtifact {
        location: location.to_owned(),
        sha256,
    }
}

fn image_artifact() -> PresetArtifact {
    let sha256 = "a".repeat(64);
    artifact(
        &format!("docker.io/ewe/agent-rpc-worker@sha256:{sha256}"),
        sha256,
    )
}

fn worker_entry(modules_sha256: String) -> PresetEntry {
    PresetEntry {
        base: AGENT_RPC_BASE.to_owned(),
        arch: GuestArch::X86_64,
        artifacts: PresetArtifacts::CloudflareWorker {
            modules: artifact("agent-rpc-worker.tar.gz", modules_sha256),
            image: image_artifact(),
        },
        program: None,
    }
}

fn container_entry() -> PresetEntry {
    PresetEntry {
        base: "ewe/container-app:1.0.0".to_owned(),
        arch: GuestArch::X86_64,
        artifacts: PresetArtifacts::CloudflareContainer {
            image: image_artifact(),
        },
        program: None,
    }
}

fn definition(project: &str) -> DeploymentDefinition {
    DeploymentDefinition {
        key: DeploymentKey::new(project, "preview").expect("the deployment key"),
        account_id: ACCOUNT.to_owned(),
        worker_name: "project-preview".to_owned(),
        container_name: "application-preview".to_owned(),
        plan_ref: "src/tasks/deploy.rs".to_owned(),
        durable_object_location_hint: None,
    }
}

/// Write the release envelope with one prepared Worker upload.
fn write_archive(path: &Path, promise: &[u8]) -> String {
    let metadata = serde_json::json!({
        "main_module": ENTRY,
        "compatibility_date": "2026-05-12",
        "bindings": [],
    })
    .to_string();
    let upload = MultipartBody::new()
        .with_boundary("----preset-task-test")
        .with_part(MultipartPart::new("metadata", metadata.into_bytes()))
        .with_part(
            MultipartPart::new(ENTRY, promise.to_vec())
                .with_filename(ENTRY)
                .with_content_type("application/javascript+module"),
        );
    let (_, wire) = upload.encode().expect("encode the Worker upload");
    let mut compressed = Vec::new();
    {
        let encoder =
            flate2::write::GzEncoder::new(&mut compressed, flate2::Compression::default());
        let mut tar = tar::Builder::new(encoder);
        let mut header = tar::Header::new_ustar();
        header
            .set_path("worker.multipart")
            .expect("set the archive member name");
        header.set_size(u64::try_from(wire.len()).expect("the upload length"));
        header.set_mode(0o600);
        header.set_entry_type(tar::EntryType::Regular);
        header.set_cksum();
        tar.append(&header, wire.as_slice())
            .expect("append the Worker upload");
        tar.into_inner()
            .expect("finish the tar archive")
            .finish()
            .expect("finish the gzip archive");
    }
    std::fs::write(path, &compressed).expect("write the Worker archive");
    format!("{:x}", Sha256::digest(&compressed))
}

#[derive(Default)]
struct SeenAuthority {
    calls: AtomicUsize,
    plan: Mutex<Option<DeploymentPlan>>,
    bundle: Mutex<Option<PreparedWorkerBundle>>,
    failure: Mutex<Option<ProjectDeploymentError>>,
}

impl SeenAuthority {
    fn with_failure(failure: ProjectDeploymentError) -> Self {
        Self {
            failure: Mutex::new(Some(failure)),
            ..Self::default()
        }
    }
}

#[async_trait]
impl ProjectDeploymentAuthority for SeenAuthority {
    async fn apply(
        &self,
        _ctx: &Ctx,
        definition: &DeploymentDefinition,
        _expected_revision: u64,
        plan: DeploymentPlan,
        bundle: Option<PreparedWorkerBundle>,
    ) -> Result<DeploymentRecord, ProjectDeploymentError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        *self.plan.lock().expect("the recorded plan") = Some(plan);
        *self.bundle.lock().expect("the recorded bundle") = bundle;
        if let Some(failure) = self.failure.lock().expect("the staged failure").take() {
            return Err(failure);
        }
        let record = DeploymentRecord::registered(definition.clone())
            .map_err(ProjectDeploymentError::from)?;
        record
            .apply(
                1,
                DeploymentUpdate::Confirmed(VerifiedDeployment {
                    worker_address: "https://project-preview.example.workers.dev".to_owned(),
                    resources: ProviderResources {
                        worker_id: "worker".to_owned(),
                        container_id: "container".to_owned(),
                        deployment_id: Some("deployment".to_owned()),
                    },
                }),
            )
            .map_err(ProjectDeploymentError::from)
    }
}

#[test]
fn worker_preset_applies_verified_modules_and_the_pinned_image() {
    crate::pool::block_on(async {
        let directory = test_dir();
        let archive = directory.join("worker.tar.gz");
        let modules_sha256 = write_archive(&archive, JAVASCRIPT);
        let entry = worker_entry(modules_sha256);
        let preset = CloudflarePresetDeployment::for_entry(&entry).expect("the Worker preset");
        assert!(
            !preset.uses_native_archive(),
            "the native archive is not used"
        );

        let plan = DeploymentPlan::sandbox_worker().with_open_router_key();
        let authority = SeenAuthority::default();
        let ctx = test_ctx();
        let record = deploy_preset(
            &ctx,
            "project",
            &definition("project"),
            1,
            &preset,
            PresetForm::Worker,
            plan,
            Some(&archive),
            &directory,
            WranglerOutputLimits::default(),
            &authority,
        )
        .await
        .expect("the preset deploys");
        assert!(record.confirmed.is_some());

        let plan = authority
            .plan
            .lock()
            .expect("the recorded plan")
            .clone()
            .expect("the authority received the plan");
        let [container] = plan.containers.as_slice() else {
            panic!("the plan must name one container");
        };
        assert_eq!(
            container.image,
            ContainerImage::Registry {
                tag: "docker.io/ewe/agent-rpc-worker".to_owned(),
                digest: Some(format!("sha256:{}", "a".repeat(64))),
            }
        );
        assert_eq!(plan.worker.main, PathBuf::from(ENTRY));
        assert!(
            plan.secrets.iter().any(|secret| {
                secret.name == "MODEL_API_KEY" && secret.source == SecretSource::WorkerSecret
            }),
            "the model credential stays a Worker secret reference"
        );

        let bundle = authority
            .bundle
            .lock()
            .expect("the recorded bundle")
            .clone()
            .expect("the authority received the modules");
        assert_eq!(bundle.main_module, ENTRY);
        assert_eq!(bundle.modules.len(), 1);
        assert_eq!(bundle.modules[0].kind, WorkerModuleKind::EsModule);
        assert_eq!(
            std::fs::read(&bundle.modules[0].path).expect("the staged module"),
            JAVASCRIPT
        );
        std::fs::remove_dir_all(directory).expect("remove the test directory");
    });
}

#[test]
fn a_digest_mismatch_is_rejected_before_the_authority_runs() {
    crate::pool::block_on(async {
        let directory = test_dir();
        let archive = directory.join("worker.tar.gz");
        write_archive(&archive, JAVASCRIPT);
        let entry = worker_entry("b".repeat(64));
        let preset = CloudflarePresetDeployment::for_entry(&entry).expect("the Worker preset");
        let authority = SeenAuthority::default();
        let ctx = test_ctx();
        let error = deploy_preset(
            &ctx,
            "project",
            &definition("project"),
            1,
            &preset,
            PresetForm::Worker,
            DeploymentPlan::sandbox_worker(),
            Some(&archive),
            &directory,
            WranglerOutputLimits::default(),
            &authority,
        )
        .await
        .expect_err("the digest mismatch must fail before the provider");
        assert!(matches!(error, PresetDeploymentError::Artifact(_)));
        assert_eq!(
            authority.calls.load(Ordering::SeqCst),
            0,
            "no provider call follows a digest mismatch"
        );
        std::fs::remove_dir_all(directory).expect("remove the test directory");
    });
}

#[test]
fn a_worker_preset_without_modules_is_rejected() {
    crate::pool::block_on(async {
        let directory = test_dir();
        let entry = worker_entry("c".repeat(64));
        let preset = CloudflarePresetDeployment::for_entry(&entry).expect("the Worker preset");
        let authority = SeenAuthority::default();
        let error = deploy_preset(
            &Ctx::host(),
            "project",
            &definition("project"),
            1,
            &preset,
            PresetForm::Worker,
            DeploymentPlan::sandbox_worker(),
            None,
            &directory,
            WranglerOutputLimits::default(),
            &authority,
        )
        .await
        .expect_err("the modules archive is required");
        assert!(matches!(error, PresetDeploymentError::MissingModules));
        assert_eq!(authority.calls.load(Ordering::SeqCst), 0);
        std::fs::remove_dir_all(directory).expect("remove the test directory");
    });
}

#[test]
fn another_project_is_rejected_before_the_authority_runs() {
    crate::pool::block_on(async {
        let directory = test_dir();
        let entry = container_entry();
        let preset = CloudflarePresetDeployment::for_entry(&entry).expect("the container preset");
        let authority = SeenAuthority::default();
        let error = deploy_preset(
            &Ctx::host(),
            "project",
            &definition("other-project"),
            1,
            &preset,
            PresetForm::Container,
            DeploymentPlan::sandbox_worker(),
            None,
            &directory,
            WranglerOutputLimits::default(),
            &authority,
        )
        .await
        .expect_err("another project must fail before the provider");
        assert!(matches!(error, PresetDeploymentError::WrongProject));
        assert_eq!(authority.calls.load(Ordering::SeqCst), 0);
        std::fs::remove_dir_all(directory).expect("remove the test directory");
    });
}

#[test]
fn a_missing_deployment_authority_is_reported() {
    crate::pool::block_on(async {
        let directory = test_dir();
        let entry = container_entry();
        let preset = CloudflarePresetDeployment::for_entry(&entry).expect("the container preset");
        let authority = SeenAuthority::with_failure(ProjectDeploymentError::Credentials);
        let error = deploy_preset(
            &Ctx::host(),
            "project",
            &definition("project"),
            1,
            &preset,
            PresetForm::Container,
            DeploymentPlan::sandbox_worker(),
            None,
            &directory,
            WranglerOutputLimits::default(),
            &authority,
        )
        .await
        .expect_err("the missing deployment credential must fail");
        assert!(matches!(
            error,
            PresetDeploymentError::Deployment(error)
                if matches!(*error, ProjectDeploymentError::Credentials)
        ));
        assert_eq!(authority.calls.load(Ordering::SeqCst), 1);
        std::fs::remove_dir_all(directory).expect("remove the test directory");
    });
}

#[test]
fn container_preset_pins_the_image_without_worker_modules() {
    crate::pool::block_on(async {
        let directory = test_dir();
        let entry = container_entry();
        let preset = CloudflarePresetDeployment::for_entry(&entry).expect("the container preset");
        assert!(
            !preset.uses_native_archive(),
            "the native archive is not used"
        );
        let authority = SeenAuthority::default();
        deploy_preset(
            &Ctx::host(),
            "project",
            &definition("project"),
            1,
            &preset,
            PresetForm::Container,
            DeploymentPlan::sandbox_worker(),
            None,
            &directory,
            WranglerOutputLimits::default(),
            &authority,
        )
        .await
        .expect("the container preset deploys");

        let plan = authority
            .plan
            .lock()
            .expect("the recorded plan")
            .clone()
            .expect("the authority received the plan");
        let [container] = plan.containers.as_slice() else {
            panic!("the plan must name one container");
        };
        assert_eq!(
            container.image,
            ContainerImage::Registry {
                tag: "docker.io/ewe/agent-rpc-worker".to_owned(),
                digest: Some(format!("sha256:{}", "a".repeat(64))),
            }
        );
        assert_eq!(plan.worker.main, PathBuf::from("build/index.js"));
        assert!(
            authority
                .bundle
                .lock()
                .expect("the recorded bundle")
                .is_none(),
            "the container form uses the project Worker"
        );
        std::fs::remove_dir_all(directory).expect("remove the test directory");
    });
}
