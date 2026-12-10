//! Checks the receipt behind the ordinary named Cloudflare deployment.
//!
//! The [deployment guide](../../docs/guides/how-to-deploy-a-remote-workload.md)
//! describes the operator path.

use std::sync::Arc;
use std::time::Duration;

use foundation_sandbox::host_client::HostIdentity;
use foundation_sandbox::shared::cloudflare::testing::{FakeAlarm, MemoryDoStorage};
use foundation_sandbox::shared::cloudflare::workload::{
    ClaimedWorkload, CloudflareWorkloadLimits, WorkloadOwner, WorkloadSlot,
};
use foundation_sandbox::shared::guest_deploy::{
    ProgramRuntimeRequirements, WorkloadBegin, WorkloadKind, WorkloadManifest,
    WorkloadRequirements, WorkloadResult, WorkloadUpload,
};
use foundation_sandbox::shared::limits::SandboxLimits;
use foundation_sandbox::shared::{Secret, spec::GuestArch};
use futures::{StreamExt as _, TryStreamExt as _};
use sha2::{Digest as _, Sha256};

use super::support::{block_on, simulated_ctx};

const PYTHON_RECIPE: &[u8] = b"FROM oci:docker.io/library/python@sha256:5d6f524024bca435ef0e1202bdc601fa883718491fc0a53bd139d08aeef2d419\nCMD [\"python3\",\"server.py\"]\n";

fn begin(bytes: &[u8]) -> WorkloadBegin {
    WorkloadBegin {
        requirements: WorkloadRequirements {
            firecracker_launch: foundation_sandbox::shared::spec::FirecrackerLaunch::HostDefault,
            name: "web".parse().unwrap(),
            expected_id: None,
            runtime: Some(ProgramRuntimeRequirements::from_recipe(PYTHON_RECIPE).unwrap()),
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
    assert_eq!(target.guest_arch, GuestArch::X86_64);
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
