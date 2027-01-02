//! Exercises the [operator image commands](../../../docs/guides/local/how-to-import-a-sandbox-image.md#import-and-run-a-local-docker-image).

use std::sync::Arc;

use clap::Parser as _;
use foundation_context::Ctx;
use foundation_deployment_docker::generated::json::ImageConfig;
use foundation_sandbox::cli::sandbox::{
    self, LocalSandboxCommandEnv, LocalSandboxCommands, SandboxCli,
};
use foundation_sandbox::native::docker::api::DockerApi;
use foundation_sandbox::shared::{
    control::{
        testing::{ScriptedSlave, SimDriver, SlaveCall, SubstrateOp},
        SandboxProvider,
    },
    error::{SandboxError, SandboxResult},
    ids::DriverId,
    images::ImageManifest,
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

const IMAGE_COMMAND: &[&str] = &["/bin/echo", "from the image"];

fn image_harness(seed: u64, exit: i32) -> (Harness, Arc<ScriptedSlave>) {
    image_harness_for_driver(seed, exit, SimDriver::new(DriverId::Firecracker))
}

fn image_harness_for_driver(
    seed: u64,
    exit: i32,
    driver: SimDriver,
) -> (Harness, Arc<ScriptedSlave>) {
    assert!(
        std::env::var_os("EWE_SANDBOX_CONNECT").is_none(),
        "the local CLI fixture must have no remote endpoint"
    );
    let slave = Arc::new(ScriptedSlave::new());
    slave.with_exec_events(vec![
        ExecEventKind::Started { pid: 42 },
        ExecEventKind::Exit {
            code: Some(exit),
            signal: None,
        },
    ]);
    let harness = Harness::build(
        seed,
        Arc::new(driver),
        &slave,
        FakeDockerApi::new(),
        Some("/bin/mkfs.ext4"),
        true,
    );
    #[cfg(feature = "deploy-cloudflare-cli")]
    crate::cli::install_task_registry(&harness.ctx, harness.directory.path());
    harness.docker.add_image(IMAGE);
    harness
        .docker
        .set_export(ExportBody::Bytes(archive_bytes()));
    harness.docker.set_image_config(
        IMAGE,
        ImageConfig {
            entrypoint: Some(
                IMAGE_COMMAND
                    .iter()
                    .map(|value| (*value).to_string())
                    .collect(),
            ),
            ..ImageConfig::default()
        },
    );
    (harness, slave)
}

#[test]
fn cli_image_flow() {
    const TAG: &str = "cli-image-flow";
    const COMMAND: &[&str] = &["/bin/echo", "fixture"];
    let _serial = crate::control::support::serial();
    let (harness, slave) = image_harness(997, 7);
    crate::pool::block_on(async {
        assert_eq!(invoke(&harness.ctx, &["run"]).await, 64);
        let remote = format!(
            "unix:{}",
            harness.directory.path().join("missing.sock").display()
        );
        assert_eq!(
            invoke(&harness.ctx, &["run", "--connect", &remote, "--image", TAG]).await,
            64
        );
        assert_eq!(harness.driver.launch_calls(), 0);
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
        assert_eq!(
            harness.store.list().await.unwrap(),
            [] as [ImageManifest; 0]
        );
    });
}

#[test]
fn cli_run_uses_the_manifest_command() {
    const TAG: &str = "manifest-command";
    let _serial = crate::control::support::serial();
    let (harness, slave) = image_harness(2287, 9);
    let source = format!("docker:{IMAGE}");

    crate::pool::block_on(async {
        assert_eq!(
            invoke(
                &harness.ctx,
                &["image", "import", &source, "--tag", TAG, "--size-mib", "64"],
            )
            .await,
            0
        );
        assert_eq!(
            invoke(&harness.ctx, &["run", "--image", TAG, "--network", "none"]).await,
            9
        );
        assert!(slave
            .calls()
            .iter()
            .any(|call| matches!(call, SlaveCall::Exec { argv, .. } if argv == IMAGE_COMMAND)));
        assert_eq!(slave.call_count("shutdown"), 1);
        assert_eq!(invoke(&harness.ctx, &["image", "rm", TAG]).await, 0);
    });
}

/// [Keep a different default command for each local tag](../../../docs/guides/local/how-to-import-a-sandbox-image.md#keep-a-different-default-command-for-each-local-tag).
#[test]
fn cli_run_dispatches_the_selected_tag_command_and_one_run_override() {
    let _serial = crate::control::support::serial();
    let driver = SimDriver::new(DriverId::Firecracker).with_fresh_substrate();
    let (harness, slave) = image_harness_for_driver(2605, 9, driver);
    slave.with_repeating_shutdown_exit(harness.driver.substrate());
    for _ in 0..3 {
        slave.with_exec_events(vec![
            ExecEventKind::Started { pid: 42 },
            ExecEventKind::Exit {
                code: Some(9),
                signal: None,
            },
        ]);
    }
    let source = format!("docker:{IMAGE}");
    crate::pool::block_on(async {
        for (tag, command) in [
            ("first", r#"["/bin/echo","first"]"#),
            ("second", r#"["/bin/echo","second"]"#),
        ] {
            let arguments = [
                "image",
                "import",
                &source,
                "--tag",
                tag,
                "--guest-disk-size-mib",
                "64",
                "--cmd",
                command,
            ];
            assert_eq!(invoke(&harness.ctx, &arguments).await, 0);
        }

        for (tag, extra) in [
            ("first", &[][..]),
            ("second", &[][..]),
            ("second", &["--", "/bin/echo", "override"][..]),
            ("second", &[][..]),
        ] {
            let mut args = vec!["run", "--image", tag, "--network", "none"];
            args.extend_from_slice(extra);
            assert_eq!(invoke(&harness.ctx, &args).await, 9);
        }

        let commands = slave
            .calls()
            .into_iter()
            .filter_map(|call| match call {
                SlaveCall::Exec { argv, .. } => Some(argv),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(
            commands,
            [
                ["/bin/echo", "first"],
                ["/bin/echo", "second"],
                ["/bin/echo", "override"],
                ["/bin/echo", "second"],
            ]
        );
        assert_eq!(slave.call_count("shutdown"), 4);
        assert_eq!(harness.export_calls(), 1);
        assert_eq!(invoke(&harness.ctx, &["image", "rm", "first"]).await, 0);
    });
}

#[test]
fn cli_tar_does_not_require_a_docker_client() {
    assert!(std::env::var_os("EWE_SANDBOX_CONNECT").is_none());
    let _serial = crate::control::support::serial();
    let harness = Harness::new(1572);
    #[cfg(feature = "deploy-cloudflare-cli")]
    crate::cli::install_task_registry(&harness.ctx, harness.directory.path());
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
        assert_eq!(
            harness.store.list().await.unwrap(),
            [] as [ImageManifest; 0]
        );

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
            invoke(&harness.ctx, &["run", "--image", "tar-fixture"]).await,
            64
        );
        assert_eq!(harness.driver.substrate().op_count(SubstrateOp::Kill), 1);
        assert_eq!(
            invoke(&harness.ctx, &["image", "rm", "tar-fixture"]).await,
            0
        );
    });
}
