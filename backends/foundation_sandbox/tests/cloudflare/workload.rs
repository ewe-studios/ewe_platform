//! Checks the receipt behind the ordinary named Cloudflare deployment.
//!
//! The [deployment guide](../../docs/guides/hosts/how-to-deploy-a-remote-workload.md)
//! describes the operator path.
//! See the [rejected upload check](../../docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-a-rejected-upload).

use std::sync::Arc;
use std::time::Duration;

use foundation_sandbox::host_client::HostIdentity;
use foundation_sandbox::shared::cloudflare::testing::{FakeAlarm, MemoryDoStorage};
use foundation_sandbox::shared::cloudflare::workload::{
    ClaimedWorkload, CloudflareWorkloadLimits, WorkloadOwner, WorkloadSlot,
};
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::guest_deploy::{
    ProgramRuntimeRequirements, WorkloadBegin, WorkloadKind, WorkloadManifest,
    WorkloadRequirements, WorkloadResult, WorkloadUpload,
};
use foundation_sandbox::shared::limits::SandboxLimits;
use foundation_sandbox::shared::{spec::GuestArch, Secret};
use futures::{StreamExt as _, TryStreamExt as _};
use sha2::{Digest as _, Sha256};

use super::support::{block_on, simulated_ctx, Harness};

const PYTHON_RECIPE: &[u8] = b"FROM oci:docker.io/library/python@sha256:5d6f524024bca435ef0e1202bdc601fa883718491fc0a53bd139d08aeef2d419\nCMD [\"python3\",\"server.py\"]\n";

pub(super) fn begin(bytes: &[u8]) -> WorkloadBegin {
    WorkloadBegin {
        requirements: WorkloadRequirements {
            firecracker_launch: foundation_sandbox::shared::spec::FirecrackerLaunch::HostDefault,
            name: "web".parse().unwrap(),
            expected_id: None,
            runtime: Some(ProgramRuntimeRequirements::from_recipe(PYTHON_RECIPE).unwrap()),
            preset: None,
            kind: WorkloadKind::Program {
                arch: GuestArch::X86_64,
            },
        },
        length: bytes.len() as u64,
        sha256: format!("{:x}", Sha256::digest(bytes)),
        manifest: WorkloadManifest {
            sandboxfile_sha256: "a".repeat(64),
            startup: vec!["python3".into(), "server.py".into()],
            service_port: Some(8080),
            guest: None,
            worker: None,
        },
    }
}

fn owner(project: u8, bearer: &str) -> WorkloadOwner {
    WorkloadOwner::from_bearer(HostIdentity::new([project; 32]), &Secret::new(bearer))
}

#[test]
fn staging_keeps_parts_scoped_and_repeats_the_selected_result() {
    let (ctx, _) = simulated_ctx(591);
    let storage = Arc::new(MemoryDoStorage::new());
    let slot = WorkloadSlot::new(
        storage.clone(),
        Arc::new(FakeAlarm::new()),
        CloudflareWorkloadLimits::default(),
    );
    let caller = owner(1, "caller one");
    let foreign_project = owner(2, "caller one");
    let foreign_caller = owner(1, "caller two");
    let result = WorkloadResult {
        id: "1a2b3c4d5e6f".parse().unwrap(),
        service_address: None,
    };
    block_on(async {
        let chunks = futures::stream::iter([
            Ok(WorkloadUpload::Chunk(b"one".to_vec())),
            Ok(WorkloadUpload::Chunk(b"two".to_vec())),
        ]);
        slot.stage(
            &ctx,
            caller.clone(),
            begin(b"onetwo"),
            chunks,
            &SandboxLimits::default(),
        )
        .await
        .unwrap();
        assert!(slot.claim(&ctx, &foreign_project).await.is_err());
        assert!(slot.claim(&ctx, &foreign_caller).await.is_err());
        let (first, second) = futures::join!(slot.claim(&ctx, &caller), slot.claim(&ctx, &caller));
        let ((Ok(ClaimedWorkload::Activate { bytes, .. }), Err(_))
        | (Err(_), Ok(ClaimedWorkload::Activate { bytes, .. }))) = (first, second)
        else {
            panic!("the object must give one caller its bytes");
        };
        assert_eq!(
            bytes.try_collect::<Vec<_>>().await.unwrap(),
            [b"one".to_vec(), b"two".to_vec()]
        );
        slot.complete(&ctx, &caller, result.clone()).await.unwrap();
        assert_eq!(storage.keys(), ["workload:receipt"]);
        let ClaimedWorkload::Complete(saved) = slot.claim(&ctx, &caller).await.unwrap() else {
            panic!("a retry must keep the selected result");
        };
        assert_eq!(saved, result);
    });
}

#[test]
fn disconnect_expires_the_receipt_and_its_written_parts() {
    let (ctx, clock) = simulated_ctx(592);
    let storage = Arc::new(MemoryDoStorage::new());
    let alarm = Arc::new(FakeAlarm::new());
    let deadline = Duration::from_secs(2);
    let slot = WorkloadSlot::new(
        storage.clone(),
        alarm.clone(),
        CloudflareWorkloadLimits {
            receipt_lifetime: deadline,
            ..CloudflareWorkloadLimits::default()
        },
    );
    let caller = owner(1, "caller one");
    let limits = SandboxLimits::default();
    block_on(async {
        let chunks = futures::stream::iter([Ok(WorkloadUpload::Chunk(b"one".to_vec()))])
            .chain(futures::stream::pending());
        let mut stage =
            Box::pin(slot.stage(&ctx, caller.clone(), begin(b"onetwo"), chunks, &limits));
        assert!(futures::poll!(&mut stage).is_pending());
        drop(stage);

        assert!(alarm.value().is_some());
        assert_eq!(storage.keys().len(), 2);
        assert!(slot.claim(&ctx, &caller).await.is_err());
        let elapsed = deadline + Duration::from_millis(1);
        clock.advance(elapsed);
        clock.advance_wall(elapsed);
        slot.expire(&ctx).await.unwrap();
        assert_eq!(storage.keys(), Vec::<String>::new());
        assert!(slot.claim(&ctx, &caller).await.is_err());
    });
}

async fn paired_workload_slot(
    h: &Harness,
    limits: CloudflareWorkloadLimits,
) -> (WorkloadSlot, WorkloadOwner) {
    use foundation_sandbox::shared::cloudflare::storage::{WorkerBinding, WorkerDeploymentManager};
    use foundation_sandbox::shared::personal_host::PersonalHostKey;
    use foundation_storage::DeploymentStoreProvider;

    let key = PersonalHostKey::new(&"a".repeat(32), "owner@example.test", "test").unwrap();
    let input = format!("{}\0ewe-ph-{}", key.account(), &key.digest()[..56]);
    let fingerprint = HostIdentity::new(Sha256::digest(input.as_bytes()).into());
    let binding = WorkerBinding::verify(key.clone(), &fingerprint).unwrap();
    let caller = WorkloadOwner::from_bearer(fingerprint, &Secret::new("caller"));
    let manager = WorkerDeploymentManager::for_test(&h.ctx, &h.host, &binding);
    let pair = manager.open(key).await.unwrap();
    (pair.workload_slot(limits), caller)
}

#[test]
fn paired_worker_removes_parts_after_rejected_transfers() {
    let h = Harness::new_simulated(2170);
    let limits = SandboxLimits::default().with_chunk_bytes(4);
    let cases = [
        (
            b"headlarge".as_slice(),
            vec![b"large".as_slice()],
            "invalid size",
        ),
        (
            b"headtail".as_slice(),
            vec![b"fail".as_slice()],
            "hash mismatch",
        ),
        (
            b"headtail".as_slice(),
            vec![],
            "ended before its declared length",
        ),
        (
            b"headtailmore".as_slice(),
            vec![b"tail".as_slice(), b"more".as_slice()],
            "allowed part count",
        ),
    ];

    block_on(async {
        let (slot, caller) = paired_workload_slot(
            &h,
            CloudflareWorkloadLimits {
                max_parts: 2,
                ..CloudflareWorkloadLimits::default()
            },
        )
        .await;
        let original_keys = h.storage.keys();
        for (archive, tail, reason) in cases {
            let prefix = futures::stream::iter([Ok(WorkloadUpload::Chunk(b"head".to_vec()))]);
            let remaining = futures::stream::once(async {
                assert_eq!(
                    h.storage.value("workload:part:0").as_deref(),
                    Some(b"head".as_slice())
                );
                assert!(h.storage.value("workload:part:1").is_none());
                assert!(h.storage.value("workload:receipt").is_some());
                futures::stream::iter(
                    tail.into_iter()
                        .map(|part| Ok(WorkloadUpload::Chunk(part.to_vec()))),
                )
            })
            .flatten();
            let error = slot
                .stage(
                    &h.ctx,
                    caller.clone(),
                    begin(archive),
                    prefix.chain(remaining),
                    &limits,
                )
                .await
                .unwrap_err();
            assert!(error.to_string().contains(reason), "{error}");
            assert_eq!(h.storage.keys(), original_keys);
            assert!(slot.claim(&h.ctx, &caller).await.is_err());
        }
        assert_paired_upload(&h.ctx, &slot, &caller, &limits).await;
    });
}

#[test]
fn paired_worker_expires_parts_after_a_disconnected_transfer() {
    let h = Harness::new_simulated(2171);
    let lifetime = Duration::from_secs(2);
    let limits = SandboxLimits::default();
    block_on(async {
        let (slot, caller) = paired_workload_slot(
            &h,
            CloudflareWorkloadLimits {
                receipt_lifetime: lifetime,
                ..CloudflareWorkloadLimits::default()
            },
        )
        .await;
        let original_keys = h.storage.keys();
        let interrupted = futures::stream::iter([Ok(WorkloadUpload::Chunk(b"head".to_vec()))])
            .chain(futures::stream::pending());
        let mut stage = Box::pin(slot.stage(
            &h.ctx,
            caller.clone(),
            begin(b"headtail"),
            interrupted,
            &limits,
        ));
        assert!(futures::poll!(&mut stage).is_pending());
        drop(stage);
        assert!(h.alarm.value().is_some());
        assert_eq!(
            h.storage.value("workload:part:0").as_deref(),
            Some(b"head".as_slice())
        );
        assert!(slot.claim(&h.ctx, &caller).await.is_err());
        let elapsed = lifetime + Duration::from_millis(1);
        h.clock.advance(elapsed);
        h.clock.advance_wall(elapsed);
        slot.expire(&h.ctx).await.unwrap();
        assert_eq!(h.storage.keys(), original_keys);
        assert!(slot.claim(&h.ctx, &caller).await.is_err());
        assert_paired_upload(&h.ctx, &slot, &caller, &limits).await;
    });
}

async fn assert_paired_upload(
    ctx: &foundation_context::Ctx,
    slot: &WorkloadSlot,
    caller: &WorkloadOwner,
    limits: &SandboxLimits,
) {
    let parts = [b"head".to_vec(), b"tail".to_vec()];
    slot.stage(
        ctx,
        caller.clone(),
        begin(b"headtail"),
        futures::stream::iter(
            parts
                .clone()
                .into_iter()
                .map(|part| Ok(WorkloadUpload::Chunk(part))),
        ),
        limits,
    )
    .await
    .unwrap();
    let ClaimedWorkload::Activate { bytes, .. } = slot.claim(ctx, caller).await.unwrap() else {
        panic!("the valid replacement upload must become available for activation");
    };
    assert_eq!(bytes.try_collect::<Vec<_>>().await.unwrap(), parts);
}

#[test]
fn preflight_rejects_incompatible_program_and_does_not_claim_a_name() {
    use foundation_sandbox::shared::cloudflare::workload::preflight;

    let runtime = foundation_sandbox::shared::guest_deploy::CloudflareProgramRuntime {
        base: ProgramRuntimeRequirements::from_recipe(PYTHON_RECIPE)
            .unwrap()
            .base,
        entries: vec!["python3".into()],
    };
    let mut requirements = begin(b"unused").requirements;
    let target = preflight(&requirements, &[], Some(&runtime)).unwrap();
    assert_eq!(target.guest_arch, Some(GuestArch::X86_64));
    assert_eq!(target.existing_id, None);
    requirements.expected_id = Some("1a2b3c4d5e6f".parse().unwrap());
    assert!(preflight(&requirements, &[], Some(&runtime)).is_err());
    requirements.expected_id = None;
    requirements.runtime.as_mut().unwrap().entry = "node".into();
    assert!(preflight(&requirements, &[], Some(&runtime)).is_err());
    requirements.runtime.as_mut().unwrap().entry = "python3".into();
    requirements.runtime.as_mut().unwrap().base =
        foundation_sandbox::shared::sandboxfile::BaseRef::Oci(format!(
            "docker.io/library/python@sha256:{}",
            "0".repeat(64)
        ));
    assert!(preflight(&requirements, &[], Some(&runtime)).is_err());
    requirements.runtime.as_mut().unwrap().base = runtime.base.clone();
    requirements.kind = WorkloadKind::Program {
        arch: GuestArch::Aarch64,
    };
    assert!(preflight(&requirements, &[], Some(&runtime)).is_err());
}

#[test]
fn disconnected_activation_leaves_a_reapable_candidate() {
    let (ctx, clock) = simulated_ctx(593);
    let storage = Arc::new(MemoryDoStorage::new());
    let slot = WorkloadSlot::new(
        storage.clone(),
        Arc::new(FakeAlarm::new()),
        CloudflareWorkloadLimits {
            receipt_lifetime: Duration::from_secs(2),
            ..CloudflareWorkloadLimits::default()
        },
    );
    let caller = owner(1, "caller");
    block_on(async {
        slot.stage(
            &ctx,
            caller.clone(),
            begin(b"data"),
            futures::stream::iter([Ok(WorkloadUpload::Chunk(b"data".to_vec()))]),
            &SandboxLimits::default(),
        )
        .await
        .unwrap();
        let opened = slot.claim(&ctx, &caller).await.unwrap();
        drop(opened);
        assert!(slot.expired_activation(&ctx).await.unwrap().is_none());
        clock.advance(Duration::from_secs(3));
        clock.advance_wall(Duration::from_secs(3));
        assert_eq!(
            slot.expired_activation(&ctx)
                .await
                .unwrap()
                .unwrap()
                .as_str(),
            "web",
        );
        assert!(!slot.expire(&ctx).await.unwrap());
        assert_eq!(storage.keys(), Vec::<String>::new());
    });
}

#[test]
fn worker_receipt_verifies_module_boundaries_before_becoming_available() {
    use foundation_sandbox::shared::guest_deploy::WorkloadMember;
    use foundation_sandbox::shared::sandboxfile::WorkerBase;
    use foundation_sandbox::shared::worker_workload::{WorkerWorkload, WorkerWorkloadModule};

    let (ctx, _) = simulated_ctx(596);
    let storage = Arc::new(MemoryDoStorage::new());
    let slot = WorkloadSlot::new(
        storage.clone(),
        Arc::new(FakeAlarm::new()),
        CloudflareWorkloadLimits::default(),
    );
    let caller = owner(1, "caller one");
    let first = b"export default {};";
    let second = b"\0asm\x01\0\0\0";
    let all = [first.as_slice(), second.as_slice()].concat();
    let tool = WorkerBase::Wrangler("4.170.0".into());
    let mut request = begin(&all);
    request.requirements.kind = WorkloadKind::Worker { tool: tool.clone() };
    request.requirements.runtime = None;
    request.manifest.startup.clear();
    request.manifest.service_port = None;
    let module = |name: &str, mime: &str, bytes: &[u8]| WorkerWorkloadModule {
        name: name.into(),
        content_type: mime.into(),
        artifact: WorkloadMember {
            length: bytes.len() as u64,
            sha256: format!("{:x}", Sha256::digest(bytes)),
        },
    };
    request.manifest.worker = Some(WorkerWorkload {
        project: caller.project().clone(),
        name: request.requirements.name.clone(),
        script_name: None,
        tool,
        source_sha256: "b".repeat(64),
        sandboxfile_sha256: request.manifest.sandboxfile_sha256.clone(),
        main_module: "main.js".into(),
        modules: vec![
            module("main.js", "application/javascript+module", first),
            module("data.wasm", "application/wasm", second),
        ],
    });

    block_on(async {
        let limits = SandboxLimits::default();
        let chunks = || {
            futures::stream::iter(
                all.chunks(3)
                    .map(|bytes| Ok(WorkloadUpload::Chunk(bytes.to_vec()))),
            )
        };
        let mut wrong = request.clone();
        wrong.manifest.worker.as_mut().unwrap().modules[1]
            .artifact
            .sha256 = "c".repeat(64);
        let bad = slot
            .stage(&ctx, caller.clone(), wrong, chunks(), &limits)
            .await;
        assert!(bad.unwrap_err().to_string().contains("Worker module"));
        assert_eq!(storage.keys(), Vec::<String>::new());
        let foreign = owner(2, "caller one");
        assert!(slot
            .stage(&ctx, foreign, request.clone(), chunks(), &limits)
            .await
            .is_err());
        assert_eq!(storage.keys(), Vec::<String>::new());
        slot.stage(&ctx, caller.clone(), request, chunks(), &limits)
            .await
            .unwrap();
        let ClaimedWorkload::Activate { bytes, .. } = slot.claim(&ctx, &caller).await.unwrap()
        else {
            panic!("the verified modules must be available for activation");
        };
        assert_eq!(bytes.try_collect::<Vec<_>>().await.unwrap().concat(), all);
    });
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "the fixture checks expiry and ownership on one workload"
)]
fn access_owner_stays_bound_after_the_upload_expires() {
    let (ctx, clock) = simulated_ctx(2167);
    let project = HostIdentity::new([1; 32]);
    let issuer = "https://team.cloudflareaccess.com";
    let caller = WorkloadOwner::from_access(project.clone(), issuer, "owner");
    let renewed = WorkloadOwner::from_access(project.clone(), issuer, "owner");
    let header = serde_json::to_string(&renewed).unwrap();
    assert_eq!(
        WorkloadOwner::from_private_header(&project, Some(&header)).unwrap(),
        caller
    );
    assert!(WorkloadOwner::from_private_header(&project, None).is_err());
    assert!(WorkloadOwner::from_private_header(&project, Some("invalid")).is_err());
    assert!(
        WorkloadOwner::from_private_header(&HostIdentity::new([2; 32]), Some(&header)).is_err()
    );
    let others = [
        WorkloadOwner::from_access(project.clone(), issuer, "other"),
        WorkloadOwner::from_access(
            project.clone(),
            "https://other.cloudflareaccess.com",
            "owner",
        ),
        WorkloadOwner::from_access(HostIdentity::new([2; 32]), issuer, "owner"),
        WorkloadOwner::from_bearer(project, &Secret::new("owner")),
    ];
    let lifetime = Duration::from_secs(2);
    let storage = Arc::new(MemoryDoStorage::new());
    let alarm = Arc::new(FakeAlarm::new());
    let limits = CloudflareWorkloadLimits {
        receipt_lifetime: lifetime,
        ..CloudflareWorkloadLimits::default()
    };
    let slot = WorkloadSlot::new(storage.clone(), alarm.clone(), limits.clone());
    let second = WorkloadSlot::new(
        Arc::new(MemoryDoStorage::new()),
        Arc::new(FakeAlarm::new()),
        limits.clone(),
    );
    let second_owner = WorkloadOwner::from_access(HostIdentity::new([2; 32]), issuer, "second");

    block_on(async {
        assert_eq!(slot.bound_owner().await.unwrap(), None);
        slot.stage(
            &ctx,
            caller.clone(),
            begin(b"python"),
            futures::stream::iter([Ok(WorkloadUpload::Chunk(b"python".to_vec()))]),
            &SandboxLimits::default(),
        )
        .await
        .unwrap();
        second
            .stage(
                &ctx,
                second_owner.clone(),
                begin(b"second"),
                futures::stream::iter([Ok(WorkloadUpload::Chunk(b"second".to_vec()))]),
                &SandboxLimits::default(),
            )
            .await
            .unwrap();
        assert!(second.authorize_receipt(&ctx, &caller).await.is_err());
        assert!(slot.authorize_receipt(&ctx, &second_owner).await.is_err());
        let ClaimedWorkload::Activate { bytes, .. } =
            second.claim(&ctx, &second_owner).await.unwrap()
        else {
            panic!("the second project can claim its own workload");
        };
        assert_eq!(
            bytes.try_collect::<Vec<_>>().await.unwrap(),
            [b"second".to_vec()]
        );
        second.abort(&second_owner).await.unwrap();
        for other in &others {
            assert!(slot.authorize_receipt(&ctx, other).await.is_err());
            assert!(slot.claim(&ctx, other).await.is_err());
            assert!(slot.abort(other).await.is_err());
        }
        slot.authorize_receipt(&ctx, &renewed).await.unwrap();
        assert!(matches!(
            slot.claim(&ctx, &renewed).await.unwrap(),
            ClaimedWorkload::Activate { .. }
        ));
        slot.bind_owner(&renewed).await.unwrap();
        slot.complete(
            &ctx,
            &renewed,
            WorkloadResult {
                id: "1a2b3c4d5e6f".parse().unwrap(),
                service_address: None,
            },
        )
        .await
        .unwrap();

        let elapsed = lifetime + Duration::from_millis(1);
        clock.advance(elapsed);
        clock.advance_wall(elapsed);
        assert!(!slot.expire(&ctx).await.unwrap());
        let reopened = WorkloadSlot::new(storage.clone(), alarm, limits);
        assert_eq!(reopened.bound_owner().await.unwrap(), Some(caller));
        for other in &others {
            assert!(reopened.bind_owner(other).await.is_err());
        }
        reopened.bind_owner(&renewed).await.unwrap();
        assert_eq!(storage.keys(), ["workload:owner"]);
    });
}

#[derive(Default)]
struct CancelOnReceiptRead {
    storage: MemoryDoStorage,
    armed: std::sync::atomic::AtomicBool,
    cancel: foundation_connectrpc::CancelSignal,
}

#[async_trait::async_trait]
impl foundation_db::BlobStore for CancelOnReceiptRead {
    async fn get_blob(&self, key: &str) -> Result<Option<Vec<u8>>, foundation_db::StorageError> {
        let value = self.storage.get_blob(key).await?;
        if key == "workload:receipt" && self.armed.swap(false, std::sync::atomic::Ordering::SeqCst)
        {
            self.cancel.cancel();
        }
        Ok(value)
    }

    async fn put_blob(&self, key: &str, value: &[u8]) -> Result<(), foundation_db::StorageError> {
        self.storage.put_blob(key, value).await
    }

    async fn delete_blob(&self, key: &str) -> Result<(), foundation_db::StorageError> {
        self.storage.delete_blob(key).await
    }

    async fn blob_exists(&self, key: &str) -> Result<bool, foundation_db::StorageError> {
        self.storage.blob_exists(key).await
    }
}

#[test]
fn cancellation_during_receipt_read_does_not_claim_the_archive() {
    use foundation_sandbox::shared::error::SandboxError;

    let (ctx, _) = simulated_ctx(617);
    let storage = Arc::new(CancelOnReceiptRead::default());
    let slot = WorkloadSlot::new(
        storage.clone(),
        Arc::new(FakeAlarm::new()),
        CloudflareWorkloadLimits::default(),
    );
    let caller = owner(1, "caller");
    block_on(async {
        slot.stage(
            &ctx,
            caller.clone(),
            begin(b"data"),
            futures::stream::iter([Ok(WorkloadUpload::Chunk(b"data".to_vec()))]),
            &SandboxLimits::default(),
        )
        .await
        .unwrap();
        let staged = storage.storage.value("workload:receipt").unwrap();
        storage
            .armed
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let outcome = slot
            .claim_for_activation(&ctx, &caller, Duration::from_secs(20), || {
                if storage.cancel.is_canceled() {
                    return Err(SandboxError::StreamLost.into());
                }
                Ok(())
            })
            .await;
        assert!(
            matches!(outcome, Err(error) if matches!(error.current_context(), SandboxError::StreamLost))
        );
        assert_eq!(storage.storage.value("workload:receipt"), Some(staged));
        assert!(matches!(
            slot.claim_for_activation(&ctx, &caller, Duration::from_secs(20), || Ok(()))
                .await
                .unwrap(),
            ClaimedWorkload::Activate { .. },
        ));
    });
}

#[test]
fn late_admission_preserves_execution_budget_and_complete_retention() {
    let (ctx, clock) = simulated_ctx(618);
    let storage = Arc::new(MemoryDoStorage::new());
    let slot = WorkloadSlot::new(
        storage.clone(),
        Arc::new(FakeAlarm::new()),
        CloudflareWorkloadLimits {
            receipt_lifetime: Duration::from_secs(2),
            ..CloudflareWorkloadLimits::default()
        },
    );
    let caller = owner(1, "caller");
    let advance = |seconds| {
        clock.advance(Duration::from_secs(seconds));
        clock.advance_wall(Duration::from_secs(seconds));
    };
    block_on(async {
        slot.stage(
            &ctx,
            caller.clone(),
            begin(b"data"),
            futures::stream::iter([Ok(WorkloadUpload::Chunk(b"data".to_vec()))]),
            &SandboxLimits::default(),
        )
        .await
        .unwrap();
        advance(1);
        let ClaimedWorkload::Activate { bytes, .. } = slot
            .claim_for_activation(&ctx, &caller, Duration::from_secs(10), || Ok(()))
            .await
            .unwrap()
        else {
            panic!("the late valid receipt must still activate once");
        };
        advance(2);
        assert!(slot.expired_activation(&ctx).await.unwrap().is_none());
        assert!(!slot.expire(&ctx).await.unwrap());
        assert_eq!(
            bytes.try_collect::<Vec<_>>().await.unwrap(),
            [b"data".to_vec()]
        );
        advance(9);
        assert!(slot.expired_activation(&ctx).await.unwrap().is_some());

        // A completed selection can still publish its result while it owns the activation lock.
        let result = WorkloadResult {
            id: "1a2b3c4d5e6f".parse().unwrap(),
            service_address: None,
        };
        slot.complete(&ctx, &caller, result.clone()).await.unwrap();
        advance(1);
        assert!(matches!(
            slot.claim_for_activation(&ctx, &caller, Duration::from_secs(10), || panic!("completed readback must not claim"))
                .await
                .unwrap(),
            ClaimedWorkload::Complete(saved) if saved == result,
        ));
        advance(2);
        assert!(!slot.expire(&ctx).await.unwrap());
        assert_eq!(storage.keys(), Vec::<String>::new());
        assert!(slot.claim(&ctx, &caller).await.is_err());
    });
}

#[test]
fn workload_alarm_keeps_the_earlier_deadline_without_rewriting_container_expiry() {
    use foundation_connectrpc::CancelSignal;
    const PENDING_CREATE_KEY: &str = "pending_create_expiry_ms";

    let h = super::support::Harness::new_simulated(619);
    let control = super::support::planner(&h, Some(h.id()));
    block_on(async {
        control
            .arm_create_expiry(CancelSignal::default())
            .await
            .unwrap();
        let stored = h.storage.value(PENDING_CREATE_KEY).unwrap();
        let container_deadline = u64::from_le_bytes(stored.as_slice().try_into().unwrap());
        for receipt_expiry in [container_deadline - 1, container_deadline + 1] {
            control
                .arm_workload_create_expiry(CancelSignal::default(), receipt_expiry)
                .await
                .unwrap();
            assert_eq!(
                h.alarm.value(),
                Some(receipt_expiry.min(container_deadline))
            );
            assert_eq!(h.storage.value(PENDING_CREATE_KEY).as_ref(), Some(&stored));
        }
    });
}

/// See the [Cloudflare activation guide](../../docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-activation-after-the-client-disconnects).
#[test]
fn reopened_slot_rejects_a_second_claim_and_returns_the_saved_result_to_the_owner() {
    use foundation_sandbox::shared::error::SandboxError;

    let (ctx, _) = simulated_ctx(619);
    let storage = Arc::new(MemoryDoStorage::new());
    let open = || {
        WorkloadSlot::new(
            storage.clone(),
            Arc::new(FakeAlarm::new()),
            CloudflareWorkloadLimits::default(),
        )
    };
    let caller = owner(1, "owner");
    let foreign_caller = owner(1, "foreign");
    let foreign_project = owner(2, "owner");
    let result = WorkloadResult {
        id: "1a2b3c4d5e6f".parse().unwrap(),
        service_address: None,
    };

    block_on(async {
        let original = open();
        original
            .stage(
                &ctx,
                caller.clone(),
                begin(b"archive"),
                futures::stream::iter([Ok(WorkloadUpload::Chunk(b"archive".to_vec()))]),
                &SandboxLimits::default(),
            )
            .await
            .unwrap();
        let budget = Duration::from_secs(10);
        let ClaimedWorkload::Activate { bytes, .. } = original
            .claim_for_activation(&ctx, &caller, budget, || Ok(()))
            .await
            .unwrap()
        else {
            panic!("the verified upload must grant its first claim");
        };

        let reopened = open();
        let duplicate = reopened
            .claim_for_activation(&ctx, &caller, budget, || {
                panic!("a second claim must not run")
            })
            .await;
        assert!(
            matches!(duplicate, Err(error) if matches!(error.current_context(), SandboxError::InvalidSpec { .. }))
        );
        assert_eq!(
            bytes.try_collect::<Vec<_>>().await.unwrap(),
            [b"archive".to_vec()]
        );

        original
            .complete(&ctx, &caller, result.clone())
            .await
            .unwrap();
        drop(original);
        drop(reopened);

        let completed = open();
        for foreign in [&foreign_caller, &foreign_project] {
            let replay = completed
                .claim_for_activation(&ctx, foreign, budget, || {
                    panic!("foreign claims must not run")
                })
                .await;
            assert!(
                matches!(replay, Err(error) if matches!(error.current_context(), SandboxError::Unauthorized))
            );
        }
        let ClaimedWorkload::Complete(saved) = completed
            .claim_for_activation(&ctx, &caller, budget, || {
                panic!("readback must not claim again")
            })
            .await
            .unwrap()
        else {
            panic!("the owner must receive the saved result instead of the upload");
        };
        assert_eq!(saved, result);
    });
}

/// See the [Cloudflare activation guide](../../docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-activation-after-the-client-disconnects).
#[test]
fn reopened_slot_rejects_replay_after_activation_aborts() {
    use foundation_sandbox::shared::error::SandboxError;

    let (ctx, _) = simulated_ctx(620);
    let storage = Arc::new(MemoryDoStorage::new());
    let open = || {
        WorkloadSlot::new(
            storage.clone(),
            Arc::new(FakeAlarm::new()),
            CloudflareWorkloadLimits::default(),
        )
    };
    let caller = owner(1, "owner");

    block_on(async {
        let original = open();
        original
            .stage(
                &ctx,
                caller.clone(),
                begin(b"archive"),
                futures::stream::iter([Ok(WorkloadUpload::Chunk(b"archive".to_vec()))]),
                &SandboxLimits::default(),
            )
            .await
            .unwrap();
        let budget = Duration::from_secs(10);
        assert!(matches!(
            original
                .claim_for_activation(&ctx, &caller, budget, || Ok(()))
                .await
                .unwrap(),
            ClaimedWorkload::Activate { .. }
        ));
        original.abort(&caller).await.unwrap();
        drop(original);

        assert_eq!(storage.keys(), Vec::<String>::new());
        let replay = open()
            .claim_for_activation(&ctx, &caller, budget, || {
                panic!("an aborted claim must not run again")
            })
            .await;
        assert!(
            matches!(replay, Err(error) if matches!(error.current_context(), SandboxError::Unauthorized))
        );
    });
}

// See ../../docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#read-a-workload-receipt.
#[test]
fn receipt_history_retains_the_owner_and_result_after_cleanup_and_reopen() {
    use foundation_sandbox::shared::guest_deploy::WorkloadStatus;

    let h = Harness::new_simulated(2578);
    let policy = CloudflareWorkloadLimits {
        receipt_lifetime: Duration::from_secs(2),
        ..CloudflareWorkloadLimits::default()
    };
    let limits = SandboxLimits::default();
    let id = "0123456789ab".parse().unwrap();
    let result = WorkloadResult {
        id: "111111111111".parse().unwrap(),
        service_address: None,
    };
    block_on(async {
        let (first, caller) = paired_workload_slot(&h, policy.clone()).await;
        let (second, _) = paired_workload_slot(&h, policy.clone()).await;
        let issue = async |slot: &WorkloadSlot| {
            slot.stage_receipt(
                &h.ctx,
                &id,
                caller.clone(),
                begin(b"archive"),
                futures::stream::iter([Ok(WorkloadUpload::Chunk(b"archive".to_vec()))]),
                &limits,
            )
            .await
        };
        let (a, b) = futures::join!(issue(&first), issue(&second));
        assert!(
            a.is_ok() ^ b.is_ok(),
            "exactly one storage reservation wins"
        );
        let (reopened, _) = paired_workload_slot(&h, policy.clone()).await;
        assert_eq!(
            reopened.receipt_status(&h.ctx, &id, &caller).await.unwrap(),
            (WorkloadStatus::Pending, Some("web".parse().unwrap()))
        );
        assert!(matches!(
            reopened.receipt_status(&h.ctx, &id, &owner(2, "foreign")).await,
            Err(error) if matches!(error.current_context(), SandboxError::Unauthorized)
        ));
        let wrong_id = "0123456789ac".parse().unwrap();
        assert!(matches!(
            reopened.receipt_status(&h.ctx, &wrong_id, &caller).await,
            Err(error) if matches!(error.current_context(), SandboxError::Io { op, .. } if op == "read workload receipt history")
        ));
        assert!(matches!(
            reopened.claim(&h.ctx, &caller).await.unwrap(),
            ClaimedWorkload::Activate { .. }
        ));
        assert_eq!(
            reopened.receipt_status(&h.ctx, &id, &caller).await.unwrap(),
            (WorkloadStatus::Activating, Some("web".parse().unwrap()))
        );
        assert!(issue(&first).await.is_err());
        reopened
            .complete_receipt(&h.ctx, &id, &caller, result.clone())
            .await
            .unwrap();
        h.clock.advance(Duration::from_secs(3));
        h.clock.advance_wall(Duration::from_secs(3));
        assert!(!reopened.expire(&h.ctx).await.unwrap());
        let (after_expiry, _) = paired_workload_slot(&h, policy).await;
        assert!(issue(&after_expiry).await.is_err());
        assert!(after_expiry.claim(&h.ctx, &caller).await.is_err());
        for _ in 0..2 {
            assert_eq!(
                after_expiry
                    .receipt_status(&h.ctx, &id, &caller)
                    .await
                    .unwrap()
                    .0,
                WorkloadStatus::Ready(result.clone())
            );
        }
        let foreign = owner(2, "foreign");
        assert!(after_expiry
            .receipt_status(&h.ctx, &id, &foreign)
            .await
            .is_err());
        assert!(h
            .storage
            .keys()
            .iter()
            .all(|key| !key.starts_with("workload:part")));
        assert_eq!(
            h.storage
                .keys()
                .iter()
                .filter(|key| key.starts_with("receipt-history:"))
                .count(),
            1
        );
    });
}

// The old upload entry has no verified receipt identifier for a task.
#[test]
fn task_status_rejects_unbound_and_foreign_receipt_names() {
    use foundation_sandbox::shared::guest_deploy::WorkloadStatus;

    let h = Harness::new_simulated(2791);
    let limits = SandboxLimits::default();
    let id = "0123456789ab".parse().unwrap();
    block_on(async {
        let (slot, caller) = paired_workload_slot(&h, CloudflareWorkloadLimits::default()).await;
        slot.stage(
            &h.ctx,
            caller.clone(),
            begin(b"archive"),
            futures::stream::iter([Ok(WorkloadUpload::Chunk(b"archive".to_vec()))]),
            &limits,
        )
        .await
        .unwrap();
        assert_eq!(
            slot.receipt_status(&h.ctx, &id, &caller).await.unwrap(),
            (WorkloadStatus::Pending, None)
        );
        assert!(matches!(
            slot.receipt_status(&h.ctx, &id, &owner(2, "foreign")).await,
            Err(error) if matches!(error.current_context(), SandboxError::Unauthorized)
        ));
    });
}

#[test]
fn failed_transfer_keeps_the_receipt_identifier_reserved() {
    let h = Harness::new_simulated(2579);
    let policy = CloudflareWorkloadLimits::default();
    let limits = SandboxLimits::default();
    let id = "0123456789ab".parse().unwrap();
    block_on(async {
        let (slot, caller) = paired_workload_slot(&h, policy.clone()).await;
        let corrupt = futures::stream::iter([Ok(WorkloadUpload::Chunk(b"invalid".to_vec()))]);
        assert!(slot
            .stage_receipt(
                &h.ctx,
                &id,
                caller.clone(),
                begin(b"archive"),
                corrupt,
                &limits
            )
            .await
            .is_err());
        assert_eq!(
            h.storage
                .keys()
                .iter()
                .filter(|key| key.starts_with("workload:"))
                .count(),
            0
        );
        let (reopened, _) = paired_workload_slot(&h, policy).await;
        let valid = futures::stream::iter([Ok(WorkloadUpload::Chunk(b"archive".to_vec()))]);
        assert!(reopened
            .stage_receipt(&h.ctx, &id, caller, begin(b"archive"), valid, &limits)
            .await
            .is_err());
    });
}

#[test]
fn worker_activation_rejects_mismatched_destination_and_reserved_prefixes() {
    use foundation_sandbox::shared::cloudflare::workload::{
        verify_worker_activation, WorkerCandidate,
    };
    use foundation_sandbox::shared::ids::SandboxId;
    use foundation_sandbox::shared::personal_host::PersonalHostKey;
    use foundation_sandbox::shared::worker_workload::{
        WorkerPublication, WorkerPublicationDestination,
    };

    let host = PersonalHostKey::new(&"a".repeat(32), "owner@example.test", "dev").unwrap();
    let plane = format!("ewe-ph-{}", &host.digest()[..56]);
    let project = HostIdentity::new(
        Sha256::new()
            .chain_update(host.account())
            .chain_update([0])
            .chain_update(&plane)
            .finalize()
            .into(),
    );
    let endpoint = format!("https://{plane}.example.workers.dev");
    let receipt: SandboxId = "0123456789ab".parse().unwrap();

    // Reserved prefixes must be rejected when constructing destinations.
    for reserved in [
        format!("ewe-ph-{}", &host.digest()[..56]),
        "ewe-wl-0123456789abcdef".to_string(),
    ] {
        assert!(
            WorkerPublicationDestination::for_receipt_with_name(
                &host,
                &project,
                &endpoint,
                &receipt,
                Some(&reserved),
            )
            .is_err(),
            "expected reserved script prefix to be rejected: {reserved}"
        );
    }

    let expected_named = WorkerPublicationDestination::for_receipt_with_name(
        &host,
        &project,
        &endpoint,
        &receipt,
        Some("my-app"),
    )
    .unwrap();
    let forged_other_name = WorkerPublicationDestination::for_receipt_with_name(
        &host,
        &project,
        &endpoint,
        &receipt,
        Some("other-app"),
    )
    .unwrap();
    let caller = WorkloadOwner::from_bearer(project.clone(), &Secret::new("caller"));
    let candidate = WorkerCandidate {
        project: project.clone(),
        receipt: receipt.clone(),
        name: "app".parse().unwrap(),
        previous: None,
        script_name: Some("my-app".into()),
        publication: None,
    };
    let matching_pub = WorkerPublication {
        deployment: "dep-1".into(),
        address: expected_named.address.clone(),
    };
    let forged_pub = WorkerPublication {
        deployment: "dep-1".into(),
        address: forged_other_name.address.clone(),
    };

    // Exact match passes.
    verify_worker_activation(
        &candidate,
        &caller,
        &receipt,
        &expected_named,
        Some(&expected_named),
        &matching_pub,
    )
    .expect("matching destination and publication pass");

    // Tampered receipt destination (e.g. swapped script name) is rejected even when
    // publication.address matches the tampered destination.
    assert!(matches!(
        verify_worker_activation(
            &candidate,
            &caller,
            &receipt,
            &expected_named,
            Some(&forged_other_name),
            &forged_pub,
        ),
        Err(error) if matches!(error.current_context(), SandboxError::Unauthorized)
    ));

    // Missing destination is rejected.
    assert!(matches!(
        verify_worker_activation(
            &candidate,
            &caller,
            &receipt,
            &expected_named,
            None,
            &matching_pub,
        ),
        Err(error) if matches!(error.current_context(), SandboxError::Unauthorized)
    ));
}

#[test]
fn in_place_name_redeploy_retires_superseded_row_without_deleting_live_script() {
    use foundation_sandbox::shared::cloudflare::workload::{
        classify_worker_cleanup_reservation, WorkerCleanupDisposition,
    };
    use foundation_sandbox::shared::ids::SandboxId;
    use foundation_sandbox::shared::personal_host::PersonalHostKey;
    use foundation_sandbox::shared::worker_workload::WorkerPublicationDestination;
    use std::collections::BTreeSet;

    let active_scripts = BTreeSet::from(["my-app".to_string()]);

    // Selected generation is skipped.
    assert_eq!(
        classify_worker_cleanup_reservation(true, false, "my-app", &active_scripts),
        WorkerCleanupDisposition::SkipSelected
    );
    // Superseded generation sharing the live NAME script must retire only its DO row.
    assert_eq!(
        classify_worker_cleanup_reservation(false, true, "my-app", &active_scripts),
        WorkerCleanupDisposition::RetireSupersededInPlace
    );
    // Retired generation with a different script is a Cloudflare deletion candidate.
    assert_eq!(
        classify_worker_cleanup_reservation(false, true, "old-app", &active_scripts),
        WorkerCleanupDisposition::Candidate
    );
    assert_eq!(
        classify_worker_cleanup_reservation(false, true, "ewe-wl-abcdef", &active_scripts),
        WorkerCleanupDisposition::Candidate
    );
    // Unretired generation stays pending.
    assert_eq!(
        classify_worker_cleanup_reservation(false, false, "my-app", &active_scripts),
        WorkerCleanupDisposition::Pending
    );

    // Verify NAME-based address & cleanup destination helpers accept same-plane NAME workers
    // and reject foreign planes or reserved prefixes.
    let host = PersonalHostKey::new(&"a".repeat(32), "owner@example.test", "dev").unwrap();
    let plane = format!("ewe-ph-{}", &host.digest()[..56]);
    let project = HostIdentity::new(
        Sha256::new()
            .chain_update(host.account())
            .chain_update([0])
            .chain_update(&plane)
            .finalize()
            .into(),
    );
    let endpoint = format!("https://{plane}.example.workers.dev");
    let receipt: SandboxId = "0123456789ab".parse().unwrap();

    let named_dest = WorkerPublicationDestination::for_receipt_with_name(
        &host,
        &project,
        &endpoint,
        &receipt,
        Some("my-app"),
    )
    .unwrap();
    assert_eq!(
        WorkerPublicationDestination::script_name_for_address(
            &host,
            &project,
            &endpoint,
            &receipt,
            &named_dest.address,
        )
        .unwrap(),
        Some("my-app".to_string())
    );
    assert_eq!(
        WorkerPublicationDestination::verify_cleanup_destination(
            &host,
            &project,
            &endpoint,
            &receipt,
            &named_dest,
            Some("my-app"),
        )
        .unwrap(),
        Some("my-app".to_string())
    );
    // Reserved control-plane address is rejected.
    assert!(WorkerPublicationDestination::script_name_for_address(
        &host,
        &project,
        &endpoint,
        &receipt,
        &endpoint,
    )
    .is_err());
    // Foreign plane receipt-derived destination is rejected.
    let foreign_host = PersonalHostKey::new(&"a".repeat(32), "other@example.test", "dev").unwrap();
    let foreign_plane = format!("ewe-ph-{}", &foreign_host.digest()[..56]);
    let foreign_project = HostIdentity::new(
        Sha256::new()
            .chain_update(foreign_host.account())
            .chain_update([0])
            .chain_update(&foreign_plane)
            .finalize()
            .into(),
    );
    let foreign_endpoint = format!("https://{foreign_plane}.example.workers.dev");
    let foreign_dest = WorkerPublicationDestination::for_receipt(
        &foreign_host,
        &foreign_project,
        &foreign_endpoint,
        &receipt,
    )
    .unwrap();
    assert!(WorkerPublicationDestination::verify_cleanup_destination(
        &host,
        &project,
        &endpoint,
        &receipt,
        &foreign_dest,
        None,
    )
    .is_err());
}
