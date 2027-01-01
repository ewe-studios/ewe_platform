//! The container image source tests (feature 13, section 7).
//!
//! The pure rows (`config_to_manifest`, `key_is_stable`) need no sandbox. The
//! simulation rows use the fake Docker Engine of the Docker driver tests, the
//! simulated driver and the scripted slave, so no daemon and no virtual
//! machine runs.
//!
//! The end-to-end rows of section 7 (`e2e_import_*`) need a Linux host with
//! KVM and Docker; they belong to `tests/e2e_images.rs`. This module covers the
//! simulation and the fault table, which run everywhere.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use futures::FutureExt as _;

use foundation_deployment_docker::generated::json::ImageConfig;
use foundation_sandbox::native::images::import::{
    config_to_manifest as manifest_from_config, export_unpack_options, image_key, ImageImporter,
    ImageSource, ImportEvent, ImportOptions, ImportProgress,
};
use foundation_sandbox::native::images::ImageStore;
use foundation_sandbox::shared::control::testing::{
    in_memory_connector, FakeProcessSpawner, ScriptedSlave, SimDriver,
};
#[cfg(feature = "cli")]
use foundation_sandbox::shared::control::SandboxProvider;
use foundation_sandbox::shared::control::{MemoryRecordStore, SandboxManager};
use foundation_sandbox::shared::driver::SandboxDriver;
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::host::{HostConfig, SandboxHost};
use foundation_sandbox::shared::ids::DriverId;
use foundation_sandbox::shared::limits::{ArtifactLimits, ImageLimits};
use foundation_sandbox::shared::spec::{GuestArch, ImageRef};
use serde_json::json;

use crate::docker::support::{
    Call, CountedTar, ExportBody, ExportGate, Failure, FakeDockerApi, Op,
};

/// The image that the fake daemon has.
const IMAGE: &str = "python:3.12-slim";

/// One import harness: a fake host, a fake Engine and a simulated control plane.
struct Harness {
    /// The importer under test.
    importer: ImageImporter,
    /// The fake Engine.
    docker: FakeDockerApi,
    /// The simulated driver.
    driver: Arc<SimDriver>,
    /// The disposable host filesystem root.
    directory: super::support::TempDir,
    /// The image store.
    store: ImageStore,
    /// The importer context.
    import_ctx: foundation_context::Ctx,
    #[cfg(feature = "cli")]
    ctx: foundation_context::Ctx,
}

impl Harness {
    /// A harness with the fake daemon that has `IMAGE`.
    fn new(seed: u64) -> Self {
        Self::build(
            seed,
            Arc::new(SimDriver::new(DriverId::Firecracker)),
            &Arc::new(ScriptedSlave::new()),
            FakeDockerApi::new(),
            Some("/bin/mkfs.ext4"),
            true,
        )
    }

    /// A harness over the given parts.
    fn build(
        seed: u64,
        driver: Arc<SimDriver>,
        slave: &Arc<ScriptedSlave>,
        docker: FakeDockerApi,
        mkfs: Option<&str>,
        shutdown_exits: bool,
    ) -> Self {
        Self::build_with_limits(
            seed,
            driver,
            slave,
            docker,
            mkfs,
            shutdown_exits,
            ImageLimits::default(),
        )
    }

    fn with_image_limits(seed: u64, limits: ImageLimits) -> Self {
        Self::build_with_limits(
            seed,
            Arc::new(SimDriver::new(DriverId::Firecracker)),
            &Arc::new(ScriptedSlave::new()),
            FakeDockerApi::new(),
            Some("/bin/mkfs.ext4"),
            true,
            limits,
        )
    }

    fn build_with_limits(
        seed: u64,
        driver: Arc<SimDriver>,
        slave: &Arc<ScriptedSlave>,
        docker: FakeDockerApi,
        mkfs: Option<&str>,
        shutdown_exits: bool,
        limits: ImageLimits,
    ) -> Self {
        let (ctx, _clock) = crate::control::support::ctx(seed);
        if shutdown_exits {
            slave.with_shutdown_exit(driver.substrate());
        }
        let directory = super::support::TempDir::new("image-import");
        super::support::inject_files(&ctx, &directory);
        let slave_path = directory.path().join("agent_sandbox");
        std::fs::write(&slave_path, b"slave").expect("the guest helper");
        let mkfs_path = mkfs.map(|path| {
            let name = std::path::Path::new(path)
                .file_name()
                .expect("the formatter file name");
            let path = directory.path().join(name);
            std::fs::write(&path, b"mkfs").expect("the formatter fixture");
            path
        });
        let spawner = Arc::new(FakeProcessSpawner::new());
        spawner.with_native_probe_output("mkfs.ext4", |_| Ok(()));
        let config = HostConfig {
            state_dir: directory.path().join("state"),
            cache_dir: directory.path().join("cache"),
            registry_dir: directory.path().join("registry"),
            slave_path: Some(slave_path),
            firecracker_path: None,
            firecracker_net_path: None,
            krun_runner_path: None,
            libkrun_path: None,
            libkrun_probe_timeout: HostConfig::default().libkrun_probe_timeout,
            terminate_grace: foundation_sandbox::shared::host::HostConfig::default()
                .terminate_grace,
            mkfs_ext4_path: mkfs_path.or_else(|| Some(directory.path().join("missing-mkfs"))),
            driver_order: vec![DriverId::Firecracker],
            artifact_limits: ArtifactLimits::default(),
            image_limits: limits,
        };
        let host = SandboxHost {
            processes: spawner,
            connector: Arc::new(super::support::NoConnector),
            config: Arc::new(config),
        };
        let store = ImageStore::new(ctx.clone(), host.clone());
        let manager = SandboxManager::new(
            ctx.clone(),
            vec![Arc::clone(&driver) as Arc<dyn SandboxDriver>],
            in_memory_connector(Arc::clone(slave)),
            Arc::new(MemoryRecordStore::new()),
            foundation_sandbox::shared::control::ManagerConfig::default(),
        );
        #[cfg(feature = "cli")]
        let manager = manager.with_image_resolver(Arc::new(store.clone()));
        let manager = Arc::new(manager);
        #[cfg(feature = "cli")]
        let command_ctx = {
            let command_ctx = ctx.fork();
            command_ctx.store(host.clone());
            command_ctx.store(foundation_sandbox::cli::sandbox::LocalSandboxCommandEnv(
                Arc::new(cli_flow::ScriptedCommands {
                    provider: Arc::clone(&manager) as Arc<dyn SandboxProvider>,
                    docker: Some(docker.api()),
                }),
            ));
            command_ctx
        };
        let importer = ImageImporter::new(
            ctx.clone(),
            host,
            store.clone(),
            manager,
            Some(docker.api()),
        );
        // The fake daemon answers for this host, so the arch check passes
        // unless a test changes the answer.
        docker.set_arch(match GuestArch::host() {
            GuestArch::X86_64 => "amd64",
            GuestArch::Aarch64 => "arm64",
        });
        Self {
            importer,
            docker,
            driver,
            directory,
            store,
            import_ctx: ctx,
            #[cfg(feature = "cli")]
            ctx: command_ctx,
        }
    }

    /// The default import options with a tag.
    fn options() -> ImportOptions {
        ImportOptions {
            tag: Some("python".to_string()),
            size_mib: 64,
            ..ImportOptions::default()
        }
    }

    /// Imports the Docker image.
    fn import(
        &self,
    ) -> foundation_sandbox::shared::error::SandboxResult<
        foundation_sandbox::native::images::import::ImportReport,
    > {
        crate::pool::block_on(
            self.importer
                .import(ImageSource::Docker(IMAGE.to_string()), Self::options()),
        )
    }

    /// The number of export chunks that the fake Engine served.
    fn export_calls(&self) -> usize {
        self.docker.count(|call| matches!(call, Call::Export(_)))
    }

    /// The number of temporary containers that the fake Engine made.
    fn create_calls(&self) -> usize {
        self.docker
            .count(|call| matches!(call, Call::Create { .. }))
    }
}

fn archive_bytes() -> Vec<u8> {
    let mut builder = tar::Builder::new(Vec::new());
    let data = b"sandbox image import fixture\n";
    let mut header = tar::Header::new_gnu();
    header.set_size(data.len() as u64);
    header.set_mode(0o644);
    header.set_uid(0);
    header.set_gid(0);
    header.set_mtime(0);
    header.set_cksum();
    builder
        .append_data(&mut header, "etc/import-marker", &data[..])
        .expect("the fixture entry is written");
    builder.finish().expect("the fixture archive ends");
    builder
        .into_inner()
        .expect("the fixture archive is returned")
}

fn archive_with_modified_time(time: &[u8]) -> Vec<u8> {
    let mut builder = tar::Builder::new(Vec::new());
    builder
        .append_pax_extensions([("mtime", time)])
        .expect("the fractional time is added");
    let data = b"timestamp fixture\n";
    let mut header = tar::Header::new_gnu();
    header.set_size(data.len() as u64);
    header.set_mode(0o644);
    header.set_uid(0);
    header.set_gid(0);
    header.set_mtime(0);
    header.set_cksum();
    builder
        .append_data(&mut header, "etc/timestamp", &data[..])
        .expect("the timestamp fixture is written");
    builder.finish().expect("the timestamp fixture ends");
    builder.into_inner().expect("the timestamp archive returns")
}

fn archive_with_corrupt_nested_header() -> Vec<u8> {
    let mut archive = archive_bytes();
    archive[0] ^= 0xff;
    archive
}

// ── configuration to manifest (invariant I7, section 6.3) ──────────────────

#[test]
fn unsupported_alpine_names_the_accepted_versions() {
    let harness = Harness::new(163);
    let error = crate::pool::block_on(harness.importer.import(
        ImageSource::Alpine("3.20".to_string()),
        ImportOptions::default(),
    ))
    .expect_err("the unsupported Alpine version is rejected");
    let SandboxError::InvalidSpec { field, reason } = error.current_context() else {
        panic!("the error names an invalid field: {error}");
    };
    assert_eq!(field, "version");
    assert!(reason.contains("Use 3.22.8 or 3.22."), "{reason}");
    assert_eq!(harness.driver.launch_calls(), 0);
}

#[test]
fn config_to_manifest() {
    let options = ImportOptions::default();
    let config = ImageConfig {
        entrypoint: Some(vec!["/app".to_string()]),
        cmd: Some(vec!["--serve".to_string()]),
        env: Some(vec!["A=1".to_string()]),
        working_dir: Some("/srv".to_string()),
        user: Some("1000".to_string()),
        exposed_ports: Some(json!({"8080/tcp": {}})),
        volumes: Some(json!({"/data": {}})),
        ..ImageConfig::default()
    };
    let (manifest, dropped) =
        manifest_from_config(&config, &options, GuestArch::host(), "docker:x@y");
    assert_eq!(
        manifest.cmd,
        Some(vec!["/app".to_string(), "--serve".to_string()])
    );
    assert_eq!(manifest.env, vec![("A".to_string(), "1".to_string())]);
    assert_eq!(manifest.workdir.as_deref(), Some("/srv"));
    assert_eq!(manifest.user.as_deref(), Some("1000"));
    assert_eq!(manifest.source, "docker:x@y");
    assert_eq!(dropped, vec!["ExposedPorts", "Volumes"]);
    assert_eq!(manifest.arch, GuestArch::host());

    // Empty values give an empty manifest, and no field is dropped.
    let (empty, dropped_empty) =
        manifest_from_config(&ImageConfig::default(), &options, GuestArch::host(), "s");
    assert_eq!(empty.cmd, None);
    assert_eq!(empty.env, Vec::new());
    assert_eq!(empty.workdir, None);
    assert_eq!(empty.user, None);
    assert_eq!(dropped_empty, Vec::<String>::new());

    // An environment entry splits at the first `=`.
    let config = ImageConfig {
        env: Some(vec!["B=x=y".to_string()]),
        ..ImageConfig::default()
    };
    let (manifest, _) = manifest_from_config(&config, &options, GuestArch::host(), "s");
    assert_eq!(manifest.env, vec![("B".to_string(), "x=y".to_string())]);

    // The options replace the command and add environment entries.
    let options = ImportOptions {
        cmd: Some(vec!["/bin/sh".to_string()]),
        env: vec![("C".to_string(), "3".to_string())],
        ..ImportOptions::default()
    };
    let config = ImageConfig {
        entrypoint: Some(vec!["/app".to_string()]),
        cmd: Some(vec!["--serve".to_string()]),
        env: Some(vec!["A=1".to_string()]),
        ..ImageConfig::default()
    };
    let (manifest, _) = manifest_from_config(&config, &options, GuestArch::host(), "s");
    assert_eq!(manifest.cmd, Some(vec!["/bin/sh".to_string()]));
    assert_eq!(
        manifest.env,
        vec![
            ("A".to_string(), "1".to_string()),
            ("C".to_string(), "3".to_string())
        ]
    );
}

// ── the export entries (section 6.4) ───────────────────────────────────────

#[test]
fn export_unpack_entries() {
    let options = export_unpack_options();
    // A container export is a flat tree, so it has no whiteouts.
    assert!(!options.oci_whiteouts);
    // `/.dockerenv` is the one entry that a sandbox root does not need. The
    // `/etc` runtime files and `/dev` entries stay.
    assert_eq!(options.skip, vec![".dockerenv".to_string()]);
}

// ── the image key (section 4.1) ────────────────────────────────────────────

#[test]
fn key_is_stable() {
    let arch = GuestArch::host();
    let key = image_key("docker:x@y", arch, 4096);
    assert_eq!(key.len(), 32);
    assert_eq!(key, image_key("docker:x@y", arch, 4096));
    assert_ne!(key, image_key("docker:x@z", arch, 4096));
    assert_ne!(
        key,
        image_key("docker:x@y", super::support::other_arch(), 4096)
    );
    assert_ne!(key, image_key("docker:x@y", arch, 256));
}

// ── the import story (invariants I3 to I6) ────────────────────────────────

#[test]
fn import_sim_ok() {
    let _serial = crate::control::support::serial();
    let harness = Harness::new(301);
    harness.docker.add_image(IMAGE);
    harness.docker.set_image_config(
        IMAGE,
        ImageConfig {
            entrypoint: Some(vec!["/app".to_string()]),
            cmd: Some(vec!["--serve".to_string()]),
            env: Some(vec!["A=1".to_string()]),
            working_dir: Some("/srv".to_string()),
            user: Some("1000".to_string()),
            exposed_ports: Some(json!({"8080/tcp": {}})),
            ..ImageConfig::default()
        },
    );
    harness
        .docker
        .set_export(ExportBody::Bytes(archive_bytes()));

    let report = harness.import().expect("the import succeeds");
    assert!(!report.cached);
    assert_eq!(
        report.manifest.cmd,
        Some(vec!["/app".to_string(), "--serve".to_string()])
    );
    assert_eq!(
        report.manifest.env,
        vec![("A".to_string(), "1".to_string())]
    );
    assert_eq!(report.manifest.workdir.as_deref(), Some("/srv"));
    assert_eq!(report.manifest.user.as_deref(), Some("1000"));
    assert_eq!(report.dropped_config, vec!["ExposedPorts"]);
    assert_eq!(report.image, ImageRef::Tag("python".to_string()));
    assert!(
        report
            .manifest
            .source
            .starts_with("docker:python:3.12-slim@"),
        "the source names the image identifier"
    );
    assert_eq!(report.manifest.rootfs_size, 64 * 1024 * 1024);

    // The tag resolves to the committed image.
    let (rootfs, manifest) =
        crate::pool::block_on(harness.store.resolve(&report.image)).expect("the tag resolves");
    assert!(rootfs.ends_with("rootfs.ext4"));
    assert_eq!(manifest.key, report.manifest.key);
    let image = ext4_view::Ext4::load_from_path(&rootfs).expect("the committed ext4 image loads");
    assert_eq!(
        image
            .read("/etc/import-marker")
            .expect("the nested file reads"),
        b"sandbox image import fixture\n"
    );

    // The temporary container was removed; image preparation starts no guest.
    assert_eq!(harness.create_calls(), 1);
    assert_eq!(harness.export_calls(), 1);
    assert!(
        harness
            .docker
            .count(|call| matches!(call, Call::Remove(_, true)))
            >= 1,
        "the temporary container is removed"
    );
    assert_eq!(harness.driver.launch_calls(), 0, "the host builds the disk");
}

/// See the [commandless Docker import guide](../../docs/guides/local/how-to-import-a-sandbox-image.md#import-a-docker-image-without-a-default-command).
#[test]
fn docker_export_of_an_image_without_a_command_preserves_the_manifest() {
    let _serial = crate::control::support::serial();
    let pairs = [
        (ImageConfig::default(), None),
        (
            ImageConfig {
                entrypoint: Some(Vec::new()),
                cmd: Some(Vec::new()),
                ..ImageConfig::default()
            },
            Some(vec![
                "/usr/bin/service".to_string(),
                "--foreground".to_string(),
            ]),
        ),
    ];
    for (offset, (config, command)) in pairs.into_iter().enumerate() {
        let harness = Harness::new(343 + offset as u64);
        harness.docker.add_image(IMAGE);
        harness.docker.set_image_config(IMAGE, config);
        harness
            .docker
            .set_export(ExportBody::Bytes(archive_bytes()));
        let report = crate::pool::block_on(harness.importer.import(
            ImageSource::Docker(IMAGE.to_string()),
            ImportOptions {
                cmd: command.clone(),
                ..Harness::options()
            },
        ))
        .expect("a stopped export container can be made without an image command");
        assert_eq!(report.manifest.cmd, command);
        let calls = harness.docker.calls();
        let [Call::ImageInspect(_), Call::Create { body, .. }, Call::Export(exported), Call::Remove(removed, true)] =
            calls.as_slice()
        else {
            panic!("expected inspect, create, export and removal without starting: {calls:?}");
        };
        assert_eq!(body["Cmd"], json!(["/bin/false"]));
        assert_eq!(exported, removed);
        assert_eq!(harness.driver.launch_calls(), 0);
    }
}

#[test]
fn cancelled_import_never_publishes_the_work_image() {
    let _serial = crate::control::support::serial();
    let harness = Harness::new(320);
    harness.docker.add_image(IMAGE);
    harness
        .docker
        .set_export(ExportBody::Bytes(archive_bytes()));
    crate::pool::block_on(async {
        let mut stream = harness
            .importer
            .import_with_progress(ImageSource::Docker(IMAGE.to_owned()), Harness::options());
        stream.cancel();
        loop {
            match stream.next().await.expect("the import reports cleanup") {
                ImportEvent::Done(result) => {
                    let error = result.expect_err("cancelled import must fail");
                    assert!(matches!(
                        error.current_context(),
                        SandboxError::Io { message, .. } if message == "the import was cancelled"
                    ));
                    break;
                }
                ImportEvent::Progress(_) => {}
            }
        }
        assert_eq!(harness.store.list().await.expect("store list"), Vec::new());
    });
    assert_eq!(
        harness
            .docker
            .count(|call| matches!(call, Call::Remove(_, true))),
        1
    );
    assert!(
        std::fs::read_dir(harness.directory.path().join("cache/images/work"))
            .expect("work directory")
            .next()
            .is_none()
    );
}

#[test]
fn import_cache_hit() {
    let _serial = crate::control::support::serial();
    let harness = Harness::new(302);
    harness.docker.add_image(IMAGE);
    harness
        .docker
        .set_export(ExportBody::Bytes(archive_bytes()));

    let first = harness.import().expect("the first import");
    let second = harness.import().expect("the second import");
    assert!(!first.cached);
    assert!(second.cached);
    assert_eq!(first.manifest.key, second.manifest.key);
    assert_eq!(first.image, second.image);
    assert_eq!(harness.create_calls(), 1, "a cache hit makes no container");
    assert_eq!(harness.export_calls(), 1, "a cache hit exports nothing");
    assert_eq!(
        harness.driver.launch_calls(),
        0,
        "a cache hit starts nothing"
    );
}

/// [Keep a different default command for each local tag](../../docs/guides/local/how-to-import-a-sandbox-image.md#keep-a-different-default-command-for-each-local-tag).
#[test]
fn cached_import_preserves_independent_commands_for_two_tags() {
    let _serial = crate::control::support::serial();
    let harness = Harness::new(2602);
    harness.docker.add_image(IMAGE);
    harness
        .docker
        .set_export(ExportBody::Bytes(archive_bytes()));
    let first_command = vec!["/bin/echo".to_string(), "first".to_string()];
    let second_command = vec!["/bin/echo".to_string(), "second".to_string()];
    crate::pool::block_on(async {
        let mut options = Harness::options();
        options.tag = Some("first".into());
        options.cmd = Some(first_command.clone());
        let first = harness
            .importer
            .import(ImageSource::Docker(IMAGE.into()), options.clone())
            .await
            .expect("import the first tag");
        options.tag = Some("second".into());
        options.cmd = Some(second_command.clone());
        let second = harness
            .importer
            .import(ImageSource::Docker(IMAGE.into()), options)
            .await
            .expect("reuse the disk for the second tag");
        assert!(!first.cached);
        assert!(second.cached);
        assert_eq!(first.manifest.key, second.manifest.key);
        assert_eq!(harness.create_calls(), 1);
        assert_eq!(harness.export_calls(), 1);
        assert_eq!(harness.driver.launch_calls(), 0);

        let (ctx, _clock) = crate::control::support::ctx(2603);
        super::support::inject_files(&ctx, &harness.directory);
        let reopened = ImageStore::new(
            ctx,
            super::support::host(&harness.directory, ImageLimits::default()),
        );
        let (first_disk, first_saved) = reopened
            .resolve(&first.image)
            .await
            .expect("reopen the first tag");
        let (second_disk, second_saved) = reopened
            .resolve(&second.image)
            .await
            .expect("reopen the second tag");
        assert_eq!(first_disk, second_disk);
        assert_eq!(reopened.list().await.expect("one committed disk").len(), 1);
        assert_eq!(first_saved.cmd, Some(first_command));
        assert_eq!(second_saved.cmd, Some(second_command));
        assert_eq!(second.manifest, second_saved);
        let key = ImageRef::Key(first.manifest.key);
        let (_, canonical) = reopened
            .resolve(&key)
            .await
            .expect("read the canonical manifest");
        assert_eq!(canonical.cmd, first_saved.cmd);

        let mut warm = Harness::options();
        warm.tag = Some("second".into());
        warm.cmd = None;
        let unchanged = harness
            .importer
            .import(ImageSource::Docker(IMAGE.into()), warm.clone())
            .await
            .expect("an omitted command keeps an existing tag default");
        assert_eq!(unchanged.manifest.cmd, second_saved.cmd);
        warm.tag = Some("new-tag".into());
        let inherited = harness
            .importer
            .import(ImageSource::Docker(IMAGE.into()), warm)
            .await
            .expect("a new tag inherits the original disk default");
        assert_eq!(inherited.manifest.cmd, canonical.cmd);

        let mut untagged = Harness::options();
        untagged.tag = None;
        untagged.cmd = Some(vec!["/bin/false".into()]);
        let refused = harness
            .importer
            .import(ImageSource::Docker(IMAGE.into()), untagged)
            .await
            .expect_err("a changed command needs a tag");
        assert!(refused.to_string().contains("requires an explicit tag"));
        assert_eq!(harness.export_calls(), 1);

        reopened
            .remove(&key)
            .await
            .expect("remove the shared disk and both aliases");
        assert!(!harness
            .directory
            .path()
            .join("cache/images/tags/first")
            .exists());
        assert!(!harness
            .directory
            .path()
            .join("cache/images/tags/second")
            .exists());
    });
}

/// [Keep a different default command for each local tag](../../docs/guides/local/how-to-import-a-sandbox-image.md#keep-a-different-default-command-for-each-local-tag).
#[test]
fn oversized_tag_record_keeps_the_previous_tag_readable() {
    let _serial = crate::control::support::serial();
    let harness =
        Harness::with_image_limits(2604, ImageLimits::default().with_tag_record_max_bytes(128));
    harness.docker.add_image(IMAGE);
    harness
        .docker
        .set_export(ExportBody::Bytes(archive_bytes()));
    crate::pool::block_on(async {
        let mut options = Harness::options();
        options.tag = Some("bounded".into());
        options.cmd = None;
        let first = harness
            .importer
            .import(ImageSource::Docker(IMAGE.into()), options.clone())
            .await
            .expect("a plain key tag stays supported");
        // This fits as raw input but exceeds the configured limit when escaped as JSON.
        options.cmd = Some(vec![r"\".repeat(64)]);
        let error = harness
            .importer
            .import(ImageSource::Docker(IMAGE.into()), options)
            .await
            .expect_err("an oversized tag must fail without replacement");
        assert!(error.to_string().contains("128 bytes"));
        let (_, saved) = harness
            .store
            .resolve(&first.image)
            .await
            .expect("keep the plain tag");
        assert_eq!(saved, first.manifest);

        // A command published under a larger limit remains intact after a limit reduction.
        let tag = harness.directory.path().join("cache/images/tags/bounded");
        let larger_record = serde_json::to_vec(&serde_json::json!({
            "schema": 1, "key": first.manifest.key, "command": ["x".repeat(128)],
        }))
        .expect("encode a record that fits the default limit");
        std::fs::write(&tag, &larger_record).expect("save the record from the previous limit");
        let mut no_command = Harness::options();
        no_command.cmd = None;
        no_command.tag = Some("bounded".into());
        harness
            .importer
            .import(ImageSource::Docker(IMAGE.into()), no_command)
            .await
            .expect_err("reject the bounded read without clearing the saved command");
        assert_eq!(
            std::fs::read(tag).expect("read the retained tag"),
            larger_record
        );

        assert_eq!(harness.export_calls(), 1);
    });
}

#[test]
fn import_arch_mismatch() {
    let _serial = crate::control::support::serial();
    let harness = Harness::new(303);
    harness.docker.add_image(IMAGE);
    harness
        .docker
        .set_arch(if GuestArch::host() == GuestArch::X86_64 {
            "arm64"
        } else {
            "amd64"
        });
    let error = crate::control::support::expect_error(harness.import(), "another architecture");
    assert!(matches!(error, SandboxError::ImageArchMismatch { .. }));
    assert_eq!(harness.create_calls(), 0, "no container is made");
    assert_eq!(harness.export_calls(), 0, "nothing is exported");
}

/// See [Import a sandbox image](../../docs/guides/local/how-to-import-a-sandbox-image.md).
#[test]
fn import_streams() {
    let _serial = crate::control::support::serial();
    let harness = Harness::new(305);
    let archive_size = 200 * 1024 * 1024;
    let payload_size = archive_size - 3 * 512;
    let work = harness.directory.path().join("cache/images/work");
    let mut header = tar::Header::new_gnu();
    header.set_path("large.bin").expect("a valid file name");
    header.set_mode(0o644);
    header.set_uid(0);
    header.set_gid(0);
    header.set_mtime(0);
    header.set_size(payload_size as u64);
    header.set_cksum();
    let export = Arc::new(CountedTar::new(
        work.clone(),
        header.as_bytes(),
        archive_size,
    ));
    harness.docker.add_image(IMAGE);
    harness
        .docker
        .set_export(ExportBody::CountedTar(Arc::clone(&export)));

    let report = crate::pool::block_on(harness.importer.import(
        ImageSource::Docker(IMAGE.to_string()),
        ImportOptions {
            size_mib: 256,
            ..Harness::options()
        },
    ))
    .expect("the full Docker export is imported");
    let (emitted, persisted, peak) = export.counts();
    assert_eq!(emitted, archive_size);
    assert_eq!(persisted, archive_size);
    assert!(
        peak > 0 && peak < 1024 * 1024,
        "{peak} bytes await spooling"
    );
    println!("Exported {emitted} bytes with at most {peak} bytes awaiting spooling");
    let (rootfs, _) = crate::pool::block_on(harness.store.resolve(&report.image))
        .expect("the committed image resolves");
    let disk = ext4_view::Ext4::load_from_path(&rootfs).expect("the committed disk opens");
    let file = disk
        .metadata("/large.bin")
        .expect("the exported file exists");
    assert_eq!(file.len(), payload_size as u64);
    assert_eq!(harness.export_calls(), 1);
    assert_eq!(
        harness
            .docker
            .count(|call| matches!(call, Call::Remove(_, true))),
        1
    );
    assert!(std::fs::read_dir(&work)
        .expect("the work directory exists")
        .next()
        .is_none());
}

#[test]
fn import_cancels_during_bounded_docker_spool() {
    let _serial = crate::control::support::serial();
    let harness = Harness::new(304);
    harness.docker.add_image(IMAGE);
    let chunk = 64 * 1024;
    harness.docker.set_export(ExportBody::Chunks {
        count: 200 * 1024 * 1024 / chunk,
        size: chunk,
    });

    let mut stream = harness
        .importer
        .import_with_progress(ImageSource::Docker(IMAGE.to_string()), Harness::options());
    crate::pool::block_on(async {
        let mut requested = false;
        loop {
            match stream.next().await.expect("the import reports cleanup") {
                ImportEvent::Progress(ImportProgress::Filling { bytes }) if bytes > 0 => {
                    assert!(!requested, "one transfer progress is enough to cancel");
                    requested = true;
                    stream.cancel();
                }
                ImportEvent::Progress(_) => {}
                ImportEvent::Done(result) => {
                    assert!(requested, "the import received a transfer chunk");
                    let error = result.expect_err("cancelled import must fail");
                    assert!(matches!(
                        error.current_context(),
                        SandboxError::Io { message, .. } if message == "the import was cancelled"
                    ));
                    break;
                }
            }
        }
        assert_eq!(harness.store.list().await.expect("store list"), Vec::new());
    });
    assert_eq!(harness.export_calls(), 1);
    assert_eq!(harness.driver.launch_calls(), 0);
    assert_eq!(
        harness
            .docker
            .count(|call| matches!(call, Call::Remove(_, true))),
        1
    );
    assert!(
        std::fs::read_dir(harness.directory.path().join("cache/images/work"))
            .expect("work directory")
            .next()
            .is_none()
    );
}

#[test]
fn import_cancels_while_docker_body_is_stalled() {
    let _serial = crate::control::support::serial();
    let harness = Harness::new(305);
    harness.docker.add_image(IMAGE);
    let polls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    harness
        .docker
        .set_export(ExportBody::Stalled(Arc::clone(&polls)));
    let mut stream = harness
        .importer
        .import_with_progress(ImageSource::Docker(IMAGE.to_string()), Harness::options());

    let mut attempts = 0;
    while polls.load(std::sync::atomic::Ordering::Relaxed) == 0 && attempts < 100_000 {
        std::thread::yield_now();
        attempts += 1;
    }
    assert!(polls.load(std::sync::atomic::Ordering::Relaxed) > 0);
    stream.cancel();
    crate::pool::block_on(async {
        loop {
            match stream.next().await.expect("the import reports cleanup") {
                ImportEvent::Done(result) => {
                    let error = result.expect_err("cancelled import must fail");
                    assert!(matches!(
                        error.current_context(),
                        SandboxError::Io { message, .. } if message == "the import was cancelled"
                    ));
                    break;
                }
                ImportEvent::Progress(_) => {}
            }
        }
        assert_eq!(harness.store.list().await.expect("store list"), Vec::new());
    });
    assert_eq!(
        harness
            .docker
            .count(|call| matches!(call, Call::Remove(_, true))),
        1
    );
    assert_eq!(harness.driver.launch_calls(), 0);
    assert!(
        std::fs::read_dir(harness.directory.path().join("cache/images/work"))
            .expect("work directory")
            .next()
            .is_none()
    );
}

/// See the [image import guide](../../docs/guides/local/how-to-import-a-sandbox-image.md#observe-an-import).
#[test]
fn import_disconnect_discards_incomplete_docker_input() {
    let _serial = crate::control::support::serial();
    let harness = Harness::new(324);
    let work = harness.directory.path().join("cache/images/work");
    let gate = gate_export(&harness, archive_bytes()[..512].to_vec());
    let stream = harness
        .importer
        .import_with_progress(ImageSource::Docker(IMAGE.to_owned()), Harness::options());
    wait_for_import("the export waits after the first chunk", || gate.waiting());
    let spool = std::fs::read_dir(&work)
        .expect("the work directory")
        .next()
        .expect("the spool directory exists")
        .expect("the spool directory entry")
        .path()
        .join("layer.tar");
    assert_eq!(
        std::fs::metadata(spool).expect("the partial spool").len(),
        512
    );

    drop(stream);
    wait_for_import("the temporary container and spool are removed", || {
        import_cleaned_up(&harness, &work)
    });
    assert_eq!(
        crate::pool::block_on(harness.store.list()).expect("the image store lists"),
        [] as [foundation_sandbox::shared::images::ImageManifest; 0]
    );
    assert_eq!(harness.export_calls(), 1);
}

/// See the [image import guide](../../docs/guides/local/how-to-import-a-sandbox-image.md#observe-an-import).
#[test]
fn import_disconnect_keeps_complete_docker_input() {
    let _serial = crate::control::support::serial();
    let harness = Harness::new(325);
    let work = harness.directory.path().join("cache/images/work");
    let gate = gate_export(&harness, archive_bytes());
    let options = ImportOptions {
        size_mib: 1,
        ..Harness::options()
    };
    let tag = ImageRef::Tag(options.tag.clone().expect("the import tag"));
    let mut stream = harness
        .importer
        .import_with_progress(ImageSource::Docker(IMAGE.to_owned()), options);
    wait_for_import("the export is ready to deliver its end", || gate.waiting());

    // Hold output reservation until the observer drops the stream.
    let rng = harness.import_ctx.rng();
    let build_gate = rng.lock().expect("the output reservation lock");
    gate.finish();
    wait_for_import("the importer receives complete input", || {
        match stream.next().now_or_never() {
            Some(Some(ImportEvent::Progress(ImportProgress::InputComplete))) => true,
            Some(Some(ImportEvent::Done(result))) => panic!("the import ended early: {result:?}"),
            Some(None) => panic!("the import closed early"),
            _ => false,
        }
    });
    let missing = crate::pool::block_on(harness.store.resolve(&tag))
        .expect_err("the image is unpublished when the observer disconnects");
    assert!(matches!(
        missing.current_context(),
        SandboxError::NotFound { .. }
    ));
    drop(stream);
    drop(build_gate);

    wait_for_import("the temporary container and spool are removed", || {
        import_cleaned_up(&harness, &work)
    });
    // The importer removes the temporary container before it publishes the tag.
    wait_for_import(
        "the service publishes the tag after disconnect",
        || match crate::pool::block_on(harness.store.resolve(&tag)) {
            Ok(_) => true,
            Err(error) if matches!(error.current_context(), SandboxError::NotFound { .. }) => false,
            Err(error) => panic!("cannot resolve the imported tag: {error:?}"),
        },
    );
    crate::pool::block_on(harness.store.verify(&tag))
        .expect("the service publishes a verified image after disconnect");
    let (path, _) =
        crate::pool::block_on(harness.store.resolve(&tag)).expect("the published tag resolves");
    let disk = ext4_view::Ext4::load_from_path(path).expect("the published disk opens");
    assert_eq!(
        disk.read("/etc/import-marker").expect("the imported entry"),
        b"sandbox image import fixture\n"
    );
    assert_eq!(harness.export_calls(), 1);
}

fn gate_export(harness: &Harness, bytes: Vec<u8>) -> Arc<ExportGate> {
    harness.docker.add_image(IMAGE);
    let gate = Arc::new(ExportGate::default());
    harness.docker.set_export(ExportBody::Gated {
        bytes,
        gate: Arc::clone(&gate),
    });
    gate
}

fn wait_for_import(description: &str, mut condition: impl FnMut() -> bool) {
    let clock = foundation_context::Ctx::host().clock();
    let deadline = clock.now() + Duration::from_secs(10);
    while !condition() {
        assert!(clock.now() < deadline, "{description}");
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn import_cleaned_up(harness: &Harness, work: &std::path::Path) -> bool {
    harness
        .docker
        .count(|call| matches!(call, Call::Remove(_, true)))
        == 1
        && std::fs::read_dir(work)
            .expect("the work directory")
            .next()
            .is_none()
}

// ── the fault table (section 6.2) ──────────────────────────────────────────

#[test]
fn import_fault_matrix() {
    let _serial = crate::control::support::serial();
    fault_identify_missing();
    fault_identify_missing_tar();
    fault_export();
    import_without_mkfs();
    fault_invalid_archive();
}

/// Identify: the daemon does not have the image, and the pull is off.
fn fault_identify_missing() {
    let harness = Harness::new(311);
    let options = ImportOptions {
        pull: false,
        ..Harness::options()
    };
    let error = crate::control::support::expect_error(
        crate::pool::block_on(
            harness
                .importer
                .import(ImageSource::Docker(IMAGE.to_string()), options),
        ),
        "a missing image",
    );
    assert!(matches!(
        error,
        SandboxError::SubstrateApi { status: 404, .. }
    ));
    assert_eq!(harness.create_calls(), 0);
}

/// Identify: a tar file that does not exist.
fn fault_identify_missing_tar() {
    let harness = Harness::new(312);
    let error = crate::control::support::expect_error(
        crate::pool::block_on(harness.importer.import(
            ImageSource::Tar(PathBuf::from("/missing.tar")),
            Harness::options(),
        )),
        "a missing tar",
    );
    assert!(matches!(error, SandboxError::Io { .. }));
}

/// The export fails: the container is removed and no image is committed.
fn fault_export() {
    let harness = Harness::new(313);
    harness.docker.add_image(IMAGE);
    harness.docker.fail(
        Op::Export,
        Failure::Status(500, "the export failed".to_string()),
    );
    let error = crate::control::support::expect_error(harness.import(), "a failed export");
    assert!(matches!(
        error,
        SandboxError::SubstrateApi { status: 500, .. }
    ));
    assert_eq!(harness.create_calls(), 1);
    assert!(
        harness
            .docker
            .count(|call| matches!(call, Call::Remove(_, true)))
            >= 1,
        "the temporary container is removed"
    );
    assert_eq!(
        crate::pool::block_on(harness.store.list()).expect("the store lists"),
        Vec::new(),
        "no image is committed"
    );
}

/// The native builder does not require a host formatter or a fill guest.
fn import_without_mkfs() {
    let docker = FakeDockerApi::new();
    docker.add_image(IMAGE);
    docker.set_export(ExportBody::Bytes(archive_bytes()));
    let harness = Harness::build(
        314,
        Arc::new(SimDriver::new(DriverId::Firecracker)),
        &Arc::new(ScriptedSlave::new()),
        docker,
        None,
        true,
    );
    let report = harness.import().expect("the host builds the image");
    assert_eq!(report.manifest.rootfs_size, 64 * 1024 * 1024);
    assert_eq!(harness.driver.launch_calls(), 0);
}

/// Invalid archive bytes return a typed error and publish no image.
fn fault_invalid_archive() {
    let harness = Harness::new(316);
    harness.docker.add_image(IMAGE);
    harness
        .docker
        .set_export(ExportBody::Bytes(b"invalid".to_vec()));
    let error = crate::control::support::expect_error(harness.import(), "invalid archive data");
    assert!(
        matches!(error, SandboxError::InvalidSpec { ref field, .. } if field == "image archive")
            || matches!(error, SandboxError::Io { .. }),
        "invalid archives return a typed error: {error:?}"
    );
    assert_eq!(
        crate::pool::block_on(harness.store.list()).expect("the store lists"),
        Vec::new()
    );
    assert!(
        harness
            .docker
            .count(|call| matches!(call, Call::Remove(_, true)))
            >= 1
    );
}

// ── a tar source (simulation) ──────────────────────────────────────────────

#[test]
fn import_tar_source() {
    let _serial = crate::control::support::serial();
    let harness = Harness::new(318);
    // The scripted slave accepts any bytes; the tar reader is feature 12's.
    let tar = harness.directory.path().join("root.tar");
    std::fs::write(&tar, archive_bytes()).expect("the tar file");
    let options = ImportOptions {
        tag: Some("tar-image".to_string()),
        cmd: Some(vec!["/bin/sh".to_string()]),
        size_mib: 64,
        ..ImportOptions::default()
    };
    let report = crate::pool::block_on(harness.importer.import(ImageSource::Tar(tar), options))
        .expect("the tar import succeeds");
    assert!(!report.cached);
    assert_eq!(report.manifest.cmd, Some(vec!["/bin/sh".to_string()]));
    assert!(
        report.manifest.source.starts_with("tar:sha256:"),
        "the source is the tar hash"
    );
    assert_eq!(report.manifest.arch, GuestArch::host());
    // A tar source needs no Docker call.
    assert_eq!(harness.export_calls(), 0);
}

/// See [Import an archive on macOS](../../docs/guides/local/how-to-import-a-sandbox-image.md#import-an-archive-on-macos).
#[test]
fn automatic_import_preserves_reserve_and_separates_cache_keys() {
    use std::io::{Read as _, Seek as _, SeekFrom};

    let _serial = crate::control::support::serial();
    let ceiling = 64;
    let mib = 1024 * 1024;
    let mut keys = Vec::new();
    for (seed, reserve) in [(320, 8 * mib), (321, 12 * mib)] {
        let limits = ImageLimits::default()
            .with_default_size_mib(ceiling)
            .with_auto_reserve_bytes(reserve);
        let harness = Harness::with_image_limits(seed, limits);
        let tar = harness.directory.path().join("root.tar");
        std::fs::write(&tar, archive_bytes()).expect("the source archive");
        let options = ImportOptions {
            cmd: Some(vec!["/bin/sh".into()]),
            ..ImportOptions::default()
        };
        let import = |options| {
            crate::pool::block_on(
                harness
                    .importer
                    .import(ImageSource::Tar(tar.clone()), options),
            )
            .expect("the archive imports")
        };
        let automatic = import(options.clone());
        assert!(!automatic.cached);
        assert!(automatic.manifest.rootfs_size < u64::from(ceiling) * mib);
        let cached = import(options.clone());
        assert!(cached.cached);
        assert_eq!(cached.manifest.key, automatic.manifest.key);
        let (path, _) = crate::pool::block_on(harness.store.resolve(&automatic.image))
            .expect("the image exists");
        let mut disk = std::fs::File::open(&path).expect("the image opens");
        disk.seek(SeekFrom::Start(1024 + 12)).unwrap();
        let mut free_blocks = [0; 4];
        disk.read_exact(&mut free_blocks).unwrap();
        disk.seek(SeekFrom::Start(1024 + 24)).unwrap();
        let mut log_block_size = [0; 4];
        disk.read_exact(&mut log_block_size).unwrap();
        let block_size = 1024_u64 << u32::from_le_bytes(log_block_size);
        assert!(u64::from(u32::from_le_bytes(free_blocks)) * block_size >= reserve);

        let explicit = import(ImportOptions {
            size_mib: ceiling,
            ..options
        });
        assert!(!explicit.cached);
        assert_eq!(explicit.manifest.rootfs_size, u64::from(ceiling) * mib);
        assert_eq!(
            explicit.manifest.key,
            image_key(&explicit.manifest.source, GuestArch::host(), ceiling)
        );
        assert_ne!(explicit.manifest.key, automatic.manifest.key);
        keys.push(automatic.manifest.key);
    }
    assert_ne!(keys[0], keys[1]);
}

/// See [Import an archive on macOS](../../docs/guides/local/how-to-import-a-sandbox-image.md#import-an-archive-on-macos).
#[test]
fn automatic_import_rejects_capacity_over_the_configured_limit() {
    let _serial = crate::control::support::serial();
    let limits = ImageLimits::default()
        .with_default_size_mib(8)
        .with_auto_reserve_bytes(8 * 1024 * 1024);
    let harness = Harness::with_image_limits(322, limits);
    let tar = harness.directory.path().join("too-large.tar");
    std::fs::write(&tar, archive_bytes()).expect("the source archive");
    let result = crate::pool::block_on(harness.importer.import(
        ImageSource::Tar(tar),
        ImportOptions {
            tag: Some("too-large".into()),
            cmd: Some(vec!["/bin/sh".into()]),
            ..ImportOptions::default()
        },
    ));
    assert!(matches!(
        crate::control::support::expect_error(result, "image exceeds the limit"),
        SandboxError::ArtifactTooLarge { limit, .. } if limit == 8 * 1024 * 1024
    ));
    assert!(
        crate::pool::block_on(harness.store.resolve(&ImageRef::Tag("too-large".into()))).is_err()
    );
    assert!(
        std::fs::read_dir(harness.directory.path().join("cache/images/work"))
            .unwrap()
            .next()
            .is_none()
    );
}

#[test]
fn legacy_image_limits_get_the_automatic_reserve_default() {
    let mut value = serde_json::to_value(ImageLimits::default()).unwrap();
    value.as_object_mut().unwrap().remove("auto_reserve_bytes");
    let limits: ImageLimits = serde_json::from_value(value).unwrap();
    assert_eq!(limits.auto_reserve_bytes, 8 * 1024 * 1024);
    let configured = limits.with_auto_reserve_bytes(5 * 1024 * 1024);
    let value = serde_json::to_value(configured).unwrap();
    let restored: ImageLimits = serde_json::from_value(value).unwrap();
    assert_eq!(restored.auto_reserve_bytes, 5 * 1024 * 1024);
}

#[test]
fn importer_preserves_signed_and_epoch_extended_timestamps() {
    for (seed, time, seconds, nanos, encoded) in [
        (
            319,
            b"-1.25".as_slice(),
            -2,
            750_000_000,
            "0xfffffffe:b2d05e00",
        ),
        (
            321,
            b"2147483647.999999999".as_slice(),
            2_147_483_647,
            999_999_999,
            "0x7fffffff:ee6b27fc",
        ),
        (
            322,
            b"2147483648.125".as_slice(),
            2_147_483_648,
            125_000_000,
            "0x80000000:1dcd6501",
        ),
    ] {
        let harness = Harness::new(seed);
        let archive = harness.directory.path().join("timestamp.tar");
        std::fs::write(&archive, archive_with_modified_time(time)).expect("the tar is written");
        let report = crate::pool::block_on(harness.importer.import(
            ImageSource::Tar(archive),
            ImportOptions {
                tag: Some("timestamp".into()),
                size_mib: 1,
                ..ImportOptions::default()
            },
        ))
        .expect("the timestamp image passes full tree verification");
        let (rootfs, _) = crate::pool::block_on(harness.store.resolve(&report.image))
            .expect("the imported tag resolves");
        let disk = ext4_view::Ext4::load_from_path(&rootfs).expect("the committed disk opens");
        let file = "/etc/timestamp";
        assert_eq!(
            disk.read(file).expect("the nested file reads"),
            b"timestamp fixture\n"
        );
        let modified = disk.metadata(file).expect("the inode reads").modified();
        assert_eq!(
            (modified.seconds(), modified.nanoseconds()),
            (seconds, nanos)
        );
        assert_eq!(harness.driver.launch_calls(), 0);
        check_timestamp_with_debugfs(&rootfs, harness.directory.path(), encoded);
    }
}

fn check_timestamp_with_debugfs(
    rootfs: &std::path::Path,
    scratch: &std::path::Path,
    encoded: &str,
) {
    let Some(tools) = std::env::var_os("EWE_TEST_E2FSPROGS_DIR") else {
        return;
    };
    let debugfs = PathBuf::from(tools).join("debugfs");
    let stat = std::process::Command::new(&debugfs)
        .args(["-R", "stat /etc/timestamp"])
        .arg(rootfs)
        .output()
        .expect("debugfs reads the published inode");
    assert!(stat.status.success(), "{stat:?}");
    let text = String::from_utf8_lossy(&stat.stdout);
    assert!(
        text.lines().any(|line| {
            line.trim_start()
                .strip_prefix("mtime:")
                .and_then(|fields| fields.split_whitespace().next())
                == Some(encoded)
        }),
        "{text}"
    );

    // Change only a private copy to prove that the reader still rejects a malformed inode.
    let malformed = scratch.join("invalid-nanoseconds.ext4");
    std::fs::copy(rootfs, &malformed).expect("the published image is copied");
    let changed = std::process::Command::new(&debugfs)
        .args([
            "-w",
            "-R",
            "set_inode_field /etc/timestamp mtime_extra 4000000000",
        ])
        .arg(&malformed)
        .output()
        .expect("debugfs changes the private inode");
    assert!(changed.status.success(), "{changed:?}");
    let disk = ext4_view::Ext4::load_from_path(malformed).expect("the private disk opens");
    let error = disk
        .metadata("/etc/timestamp")
        .expect_err("nanoseconds out of range");
    assert!(error.to_string().contains("timestamp"), "{error:?}");
}

#[test]
fn importer_rejects_invalid_timestamps_before_publication() {
    for time in [b"1.0000000001".as_slice(), b"15032385536".as_slice()] {
        let harness = Harness::new(323);
        let archive = harness.directory.path().join("invalid-timestamp.tar");
        std::fs::write(&archive, archive_with_modified_time(time)).expect("the tar is written");
        let error = crate::pool::block_on(harness.importer.import(
            ImageSource::Tar(archive),
            ImportOptions {
                tag: Some("invalid-timestamp".into()),
                size_mib: 1,
                ..ImportOptions::default()
            },
        ))
        .expect_err("the invalid timestamp is rejected");
        assert!(
            matches!(
                error.current_context(),
                SandboxError::InvalidSpec { field, reason }
                    if field == "image archive" && reason.contains("modification time")
            ),
            "{error:?}"
        );
        assert_eq!(
            crate::pool::block_on(harness.store.list()).expect("the store lists"),
            Vec::<foundation_sandbox::shared::images::ImageManifest>::new()
        );
        assert_eq!(harness.driver.launch_calls(), 0);
    }
}

#[test]
fn corrupt_nested_header_is_rejected_before_publication() {
    let harness = Harness::new(320);
    let archive = harness.directory.path().join("corrupt-nested.tar");
    std::fs::write(&archive, archive_with_corrupt_nested_header())
        .expect("the corrupt tar is written");
    let error = crate::pool::block_on(harness.importer.import(
        ImageSource::Tar(archive),
        ImportOptions {
            tag: Some("corrupt-nested".into()),
            size_mib: 64,
            ..ImportOptions::default()
        },
    ))
    .expect_err("corrupt nested archive data is rejected");
    assert!(
        matches!(error.current_context(), SandboxError::Io { .. })
            || matches!(error.current_context(), SandboxError::InvalidSpec { .. }),
        "corrupt archive data returns a typed error: {error:?}"
    );
    assert_eq!(
        crate::pool::block_on(harness.store.list()).expect("the store lists"),
        Vec::new()
    );
}

// ── the command line (section 6.5) ─────────────────────────────────────────

/// The command line exists only in a build with the `cli` feature.
#[cfg(feature = "cli")]
#[test]
fn cli_image_parse() {
    use clap::Parser as _;
    use foundation_sandbox::cli::sandbox::{SandboxCli, SandboxCommand};

    let cli = SandboxCli::try_parse_from([
        "agent_sandbox",
        "image",
        "import",
        "docker:python:3.12-slim",
        "--tag",
        "python",
        "--size-mib",
        "256",
        "--cmd",
        "[\"/bin/sh\", \"-c\", \"echo ok\"]",
        "--env",
        "A=1",
        "--no-pull",
    ])
    .expect("the image import command parses");
    let SandboxCommand::Image(args) = cli.command else {
        panic!("the command is not image");
    };
    let foundation_sandbox::cli::sandbox::ImageCommand::Import(import) = args.command else {
        panic!("the sub-command is not import");
    };
    assert_eq!(import.source, "docker:python:3.12-slim");
    assert_eq!(import.tag.as_deref(), Some("python"));
    assert_eq!(import.size_mib, Some(256));
    assert!(import.no_pull);
    assert_eq!(import.env, vec!["A=1".to_string()]);

    for command in [
        vec!["agent_sandbox", "image", "list"],
        vec!["agent_sandbox", "image", "rm", "python"],
        vec![
            "agent_sandbox",
            "run",
            "--image",
            "python",
            "--",
            "python3",
            "-c",
            "print(1)",
        ],
    ] {
        SandboxCli::try_parse_from(command).expect("the command parses");
    }
}

#[cfg(feature = "cli")]
mod cli_flow;
