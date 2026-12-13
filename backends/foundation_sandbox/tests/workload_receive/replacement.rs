use std::path::Path;
use std::sync::Arc;

use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_sandbox::native::workload_receive::NativeWorkloads;
use foundation_sandbox::shared::control::testing::{FakeProcessSpawner, ScriptedSlave, SimDriver};
use foundation_sandbox::shared::control::{
    DropPolicy, ManagerConfig, MemoryRecordStore, SandboxManager, SandboxProvider,
};
use foundation_sandbox::shared::guest_deploy::{GuestBundleTarget, WorkloadBegin, WorkloadKind};
use foundation_sandbox::shared::host::{HostConfig, SandboxHost};
use foundation_sandbox::shared::ids::DriverId;
use foundation_sandbox::shared::limits::{ArtifactLimits, SandboxLimits};
use foundation_sandbox::shared::spec::GuestArch;

use super::{context, decoded, image, make_bundle, member};

fn configure(ctx: &Ctx, root: &Path) {
    let connector = foundation_sandbox::shared::control::testing::in_memory_connector(Arc::new(
        ScriptedSlave::new(),
    ));
    ctx.store(NativeFs::for_host(root).expect("the native test filesystem"));
    ctx.store(SandboxHost {
        processes: Arc::new(FakeProcessSpawner::new()),
        connector,
        config: Arc::new(HostConfig {
            state_dir: root.join("state"),
            cache_dir: root.join("cache"),
            slave_path: None,
            firecracker_path: None,
            firecracker_net_path: None,
            krun_runner_path: None,
            libkrun_path: None,
            terminate_grace: foundation_sandbox::shared::host::HostConfig::default()
                .terminate_grace,
            libkrun_probe_timeout: HostConfig::default().libkrun_probe_timeout,
            mkfs_ext4_path: None,
            driver_order: vec![DriverId::Firecracker],
            artifact_limits: ArtifactLimits::default(),
            image_limits: foundation_sandbox::shared::limits::ImageLimits::default(),
        }),
    });
}

fn new_manager(ctx: &Ctx, policy: DropPolicy) -> SandboxManager {
    let driver = Arc::new(SimDriver::new(DriverId::Firecracker).with_substrate_per_launch());
    let connector = foundation_sandbox::shared::control::testing::in_memory_routed_connector(
        Arc::clone(&driver),
    );
    SandboxManager::new(
        ctx.clone(),
        vec![driver],
        connector,
        Arc::new(MemoryRecordStore::new()),
        ManagerConfig::new().with_on_drop(policy),
    )
}

fn changed_bundle(revision: u8) -> (WorkloadBegin, Vec<u8>) {
    let (mut disk, mut kernel) = image();
    disk[512] = revision;
    let arch = GuestArch::host();
    if arch == GuestArch::Aarch64 {
        kernel[18..20].copy_from_slice(&[183, 0]);
    }
    let (mut begin, bytes) = make_bundle(&disk, &kernel, member(&kernel));
    begin.requirements.kind = WorkloadKind::Guest {
        target: GuestBundleTarget {
            driver: DriverId::Firecracker,
            arch,
        },
    };
    (begin, bytes)
}

#[test]
fn selected_guest_follows_restart_policy_and_explicit_stop() {
    let _serial = crate::control::support::serial();
    let fixture = crate::driver_files::DriverFiles::new();
    fixture.insert_dir("/cache");
    let ctx = context();
    configure(&ctx, fixture.root());
    let cache = fixture.root().join("cache");
    crate::pool::block_on(async move {
        let limits = SandboxLimits::default();
        let open =
            || NativeWorkloads::open(&cache, ArtifactLimits::default()).expect("workload store");
        let workloads = open();
        let manager = new_manager(&ctx, DropPolicy::Detach);
        let (name, selected_id) = deploy_replacement(&workloads, &ctx, &manager, &limits).await;
        drop(manager);

        let workload = open();
        let stopped = new_manager(&ctx, DropPolicy::KillAll);
        workload
            .restore(&ctx, &stopped, &limits)
            .await
            .expect("retain the generation");
        assert_eq!(stopped.list().await.expect("the list"), []);
        drop(stopped);

        let running = new_manager(&ctx, DropPolicy::Detach);
        workload
            .restore(&ctx, &running, &limits)
            .await
            .expect("restore the verified generation");
        let recovered = running
            .get_by_name(name.clone())
            .await
            .expect("the restored guest");
        assert_ne!(recovered.id(), &selected_id);
        recovered.stop().await.expect("explicit stop");
        drop(running);

        let fresh = new_manager(&ctx, DropPolicy::Detach);
        open()
            .restore(&ctx, &fresh, &limits)
            .await
            .expect("restore without revival");
        assert_eq!(fresh.list().await.expect("explicit stop persisted"), []);
        let (mut distinct, bytes) = changed_bundle(3);
        distinct.requirements.name = "Transfer-test".parse().expect("case-distinct name");
        let other = open()
            .deploy(
                &ctx,
                &fresh,
                GuestArch::host(),
                distinct,
                decoded(&bytes),
                &limits,
            )
            .await
            .expect("deploy the case-distinct name");
        assert_eq!(fresh.list().await.expect("the recovered names").len(), 1);
        assert_eq!(
            fresh
                .get(other.id)
                .await
                .expect("the case-distinct guest")
                .info()
                .name()
                .expect("the name")
                .expect("a name")
                .as_str(),
            "Transfer-test"
        );
    });
}

async fn deploy_replacement(
    workloads: &NativeWorkloads,
    ctx: &Ctx,
    manager: &SandboxManager,
    limits: &SandboxLimits,
) -> (
    foundation_sandbox::shared::ids::SlaveName,
    foundation_sandbox::shared::ids::SandboxId,
) {
    let (begin, bytes) = changed_bundle(1);
    let name = begin.requirements.name.clone();
    let first = workloads
        .deploy(
            ctx,
            manager,
            GuestArch::host(),
            begin,
            decoded(&bytes),
            limits,
        )
        .await
        .expect("first guest");

    let (mut next, bytes) = changed_bundle(2);
    next.requirements.expected_id = Some(first.id.clone());
    let partial = workloads
        .deploy(
            ctx,
            manager,
            GuestArch::host(),
            next.clone(),
            decoded(&bytes[..bytes.len() / 2]),
            limits,
        )
        .await;
    assert!(partial.is_err());
    assert_eq!(
        manager
            .get_by_name(name.clone())
            .await
            .expect("interrupted upload preserves guest")
            .id(),
        &first.id
    );
    let second = workloads
        .deploy(
            ctx,
            manager,
            GuestArch::host(),
            next.clone(),
            decoded(&bytes),
            limits,
        )
        .await
        .expect("second guest");
    assert_ne!(first.id, second.id);
    assert_eq!(manager.list().await.expect("one guest").len(), 1);
    let retry = workloads
        .deploy(
            ctx,
            manager,
            GuestArch::host(),
            next,
            decoded(&bytes),
            limits,
        )
        .await
        .expect("retry from the old receipt");
    assert_eq!(retry.id, second.id);
    (name, second.id)
}
