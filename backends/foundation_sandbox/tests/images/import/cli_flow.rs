//! Exercises the [operator image commands](../../../docs/guides/how-to-import-a-sandbox-image.md#import-and-run-a-local-docker-image).

use std::sync::Arc;

use clap::Parser as _;
use foundation_context::Ctx;
use foundation_sandbox::cli::sandbox::{
    self, LocalSandboxCommandEnv, LocalSandboxCommands, SandboxCli,
};
use foundation_sandbox::native::docker::api::DockerApi;
use foundation_sandbox::shared::{
    control::{
        testing::{ScriptedSlave, SimDriver, SlaveCall},
        SandboxProvider,
    },
    error::{SandboxError, SandboxResult},
    ids::DriverId,
    rpc::messages::ExecEventKind,
    spec::{ImageRef, RootFs},
};

use super::{archive_bytes, ExportBody, FakeDockerApi, Harness, IMAGE};

pub(super) struct ScriptedCommands {
    pub(super) provider: Arc<dyn SandboxProvider>,
    pub(super) docker: Option<Arc<dyn DockerApi>>,
}

#[async_trait::async_trait]
impl LocalSandboxCommands for ScriptedCommands {
    async fn provider(&self, _ctx: &Ctx) -> SandboxResult<Arc<dyn SandboxProvider>> {
        Ok(Arc::clone(&self.provider))
    }

    fn docker(&self) -> SandboxResult<Arc<dyn DockerApi>> {
        self.docker.clone().ok_or_else(|| {
            SandboxError::DriverUnavailable {
                driver: DriverId::Docker,
                reason: "the fixture has no Docker Engine".into(),
            }
            .into()
        })
    }
}

async fn invoke(ctx: &Ctx, args: &[&str]) -> i32 {
    let cli =
        SandboxCli::try_parse_from(std::iter::once("ewe_sandbox").chain(args.iter().copied()))
            .expect("parse the operator command");
    sandbox::run(ctx.clone(), cli).await
}

#[test]
fn cli_image_flow() {
    assert!(
        std::env::var_os("EWE_SANDBOX_CONNECT").is_none(),
        "the local CLI fixture must have no remote endpoint"
    );
    let _serial = crate::control::support::serial();
    let slave = Arc::new(ScriptedSlave::new());
    slave.with_exec_events(vec![
        ExecEventKind::Started { pid: 42 },
        ExecEventKind::Exit {
            code: Some(7),
            signal: None,
        },
    ]);
    let harness = Harness::build(
        997,
        Arc::new(SimDriver::new(DriverId::Firecracker)),
        &slave,
        FakeDockerApi::new(),
        Some("/bin/mkfs.ext4"),
        true,
    );
    harness.docker.add_image(IMAGE);
    harness
        .docker
        .set_export(ExportBody::Bytes(archive_bytes()));
    const TAG: &str = "cli-image-flow";
    const COMMAND: &[&str] = &["/bin/echo", "fixture"];

    crate::pool::block_on(async {
        assert_eq!(
            invoke(&harness.ctx, &["image", "import", "invalid"]).await,
            64
        );
        assert_eq!(harness.create_calls(), 0);

        let source = format!("docker:{IMAGE}");
        assert_eq!(
            invoke(
                &harness.ctx,
                &["image", "import", &source, "--tag", TAG, "--size-mib", "64"],
            )
            .await,
            0
        );
        assert_eq!(harness.create_calls(), 1);
        assert_eq!(harness.export_calls(), 1);

        let tag = ImageRef::Tag(TAG.into());
        let (disk, manifest) = harness
            .store
            .resolve(&tag)
            .await
            .expect("resolve the imported tag");
        assert!(manifest.source.starts_with(&format!("{source}@")));
        assert_eq!(invoke(&harness.ctx, &["image", "list"]).await, 0);
        assert_eq!(harness.store.list().await.unwrap(), vec![manifest]);

        assert_eq!(
            invoke(
                &harness.ctx,
                &[
                    "run",
                    "--image",
                    TAG,
                    "--network",
                    "none",
                    "--",
                    COMMAND[0],
                    COMMAND[1]
                ],
            )
            .await,
            7
        );
        assert_eq!(
            harness
                .driver
                .launch_spec()
                .expect("the sandbox launches")
                .rootfs,
            RootFs::Ext4Image(disk)
        );
        assert!(slave
            .calls()
            .iter()
            .any(|call| { matches!(call, SlaveCall::Exec { argv, .. } if argv == COMMAND) }));
        assert_eq!(slave.call_count("shutdown"), 1);

        assert_eq!(invoke(&harness.ctx, &["image", "rm", TAG]).await, 0);
        assert!(harness.store.resolve(&tag).await.is_err());
        assert!(harness.store.list().await.unwrap().is_empty());
    });
}

#[test]
fn cli_tar_does_not_require_a_docker_client() {
    let _serial = crate::control::support::serial();
    let harness = Harness::new(1572);
    let archive = harness.directory.path().join("fixture.tar");
    std::fs::write(&archive, archive_bytes()).expect("write the local archive");
    let source = format!("tar:{}", archive.display());

    crate::pool::block_on(async {
        let current = harness.ctx.get::<LocalSandboxCommandEnv>().unwrap();
        let provider = current.0.provider(&harness.ctx).await.unwrap();
        harness
            .ctx
            .store(LocalSandboxCommandEnv(Arc::new(ScriptedCommands {
                provider,
                docker: None,
            })));
        assert_eq!(
            invoke(&harness.ctx, &["image", "import", "docker:fixture"]).await,
            125
        );
        assert!(harness.store.list().await.unwrap().is_empty());

        assert_eq!(
            invoke(
                &harness.ctx,
                &[
                    "image",
                    "import",
                    &source,
                    "--tag",
                    "tar-fixture",
                    "--size-mib",
                    "64"
                ]
            )
            .await,
            0
        );
        assert!(harness
            .store
            .resolve(&ImageRef::Tag("tar-fixture".into()))
            .await
            .is_ok());
        assert_eq!(harness.create_calls(), 0);
        assert_eq!(
            invoke(&harness.ctx, &["image", "rm", "tar-fixture"]).await,
            0
        );
    });
}
