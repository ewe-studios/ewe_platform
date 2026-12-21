//! The executor rows of feature 14, section 7: I4, I5, I6, I11, the cache
//! scenarios, the network row, the fault table and I12.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use foundation_nativeapis::native::vfs::NativeFs;
use foundation_sandbox::native::images::build::cache::StepCache;
use foundation_sandbox::native::images::build::executor::{
    BuildEvent, BuildProgress, BuildStepLine,
};
use foundation_sandbox::native::images::build::keys::step_key;
use foundation_sandbox::native::images::build::BuildOptions;
use foundation_sandbox::native::images::sandboxfile::Sandboxfile;
use foundation_sandbox::shared::control::testing::{SlaveCall, SubstrateOp};
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::limits::BuildLimits;
use foundation_sandbox::shared::rpc::messages::ExecEventKind;
use foundation_sandbox::shared::spec::FirecrackerLaunch;

use super::support::key_of;
use super::support::{base_name, one_step, write_file, Harness, TempDir};

/// Counts the `CacheHit` values of one progress list.
fn cache_hits(progress: &[BuildProgress]) -> usize {
    progress
        .iter()
        .filter(|value| matches!(value, BuildProgress::CacheHit { .. }))
        .count()
}

/// The number of images in the store.
fn image_count(harness: &Harness) -> usize {
    crate::pool::block_on(harness.store.list())
        .expect("the store lists")
        .len()
}

/// The work directory is empty after a failed step.
fn work_is_empty(harness: &Harness) {
    let work = harness.host.config.cache_dir.join("images/work");
    let entries = std::fs::read_dir(work).map_or(0, Iterator::count);
    assert_eq!(entries, 0, "no work file stays");
}

#[test]
fn build_sim_cache() {
    let _serial = crate::control::support::serial();
    let harness = Harness::new("cache");
    harness.base(&base_name());
    let steps = "RUN one\nRUN two\nRUN three\nRUN four\nRUN five\n";
    let text = Harness::file(&base_name(), steps);

    let (first, progress) = harness.build_with_progress(&text);
    let first = first.expect("the first build succeeds");
    assert_eq!(
        harness.driver.launch_calls(),
        5,
        "one sandbox for each step"
    );
    assert_eq!(cache_hits(&progress), 1, "only FROM is cached");

    // Invariant I4: an unchanged build starts no sandbox and gives one key.
    let (second, progress) = harness.build_with_progress(&text);
    let second = second.expect("the second build succeeds");
    assert_eq!(key_of(&first), key_of(&second), "the image key is the same");
    assert_eq!(
        harness.driver.launch_calls(),
        5,
        "the second build starts nothing"
    );
    assert_eq!(cache_hits(&progress), 6, "every step is a cache hit");

    // Invariant I5: only the changed step and the later ones run.
    let changed = Harness::file(
        &base_name(),
        "RUN one\nRUN two\nRUN three\nRUN four changed\nRUN five\n",
    );
    let (third, progress) = harness.build_with_progress(&changed);
    let third = third.expect("the changed build succeeds");
    assert_eq!(harness.driver.launch_calls(), 7, "steps 4 and 5 run");
    assert_eq!(cache_hits(&progress), 4, "FROM and steps 1 to 3 are cached");
    assert_ne!(key_of(&first), key_of(&third));

    // A touched file is not a change, and one changed byte is.
    let context = harness.cache.parent().expect("the context");
    write_file(context, "app/main.sh", b"echo one\n");
    let add_text = Harness::file(&base_name(), "ADD ./app /opt/app\nRUN later\n");
    harness.build(&add_text).expect("the ADD build succeeds");
    let launches = harness.driver.launch_calls();
    let file = context.join("app/main.sh");
    let opened = std::fs::OpenOptions::new()
        .write(true)
        .open(&file)
        .expect("the file opens");
    opened
        .set_times(
            std::fs::FileTimes::new().set_modified(
                std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(9),
            ),
        )
        .expect("the time changes");
    harness
        .build(&add_text)
        .expect("the touched build succeeds");
    assert_eq!(
        harness.driver.launch_calls(),
        launches,
        "a touched file is cached"
    );
    write_file(context, "app/main.sh", b"echo two\n");
    harness
        .build(&add_text)
        .expect("the changed build succeeds");
    assert_eq!(
        harness.driver.launch_calls(),
        launches + 2,
        "the ADD and later run"
    );

    // `no_cache` runs every step after FROM and still stores the results.
    let before = harness.driver.launch_calls();
    let options = BuildOptions {
        no_cache: true,
        ..BuildOptions::default()
    };
    harness
        .build_options(&text, options)
        .expect("the no-cache build succeeds");
    assert_eq!(harness.driver.launch_calls(), before + 5);
}

#[test]
fn add_build_guest_receives_firecracker_launch_choice() {
    let _serial = crate::control::support::serial();
    let harness = Harness::new("add-launch-choice");
    harness.base(&base_name());
    let context = harness.cache.parent().expect("the context");
    write_file(context, "program", b"#!/bin/sh\nexit 0\n");
    let recipe = Harness::file(
        &base_name(),
        "ADD --mode 0755 program /usr/local/bin/program\n",
    );

    for firecracker_launch in [FirecrackerLaunch::HostDefault, FirecrackerLaunch::Unjailed] {
        let options = BuildOptions {
            firecracker_launch,
            no_cache: true,
            ..BuildOptions::default()
        };
        harness
            .build_options(&recipe, options)
            .expect("the build simulator starts the ADD guest");
        let spec = harness
            .driver
            .launch_spec()
            .expect("the driver received a guest");
        assert_eq!(spec.firecracker_launch, firecracker_launch);
    }
    assert_eq!(harness.driver.launch_calls(), 2);
}

#[test]
fn build_sim_run_fails() {
    let _serial = crate::control::support::serial();
    let harness = Harness::new("run-fails");
    harness.base(&base_name());
    harness.slave.with_exec_events(vec![
        ExecEventKind::Started { pid: 7 },
        ExecEventKind::Stderr {
            data: b"oops\n".to_vec(),
        },
        ExecEventKind::Exit {
            code: Some(3),
            signal: None,
        },
    ]);
    let (result, progress) = harness.build_with_progress(&one_step("RUN fail"));
    let error = result.expect_err("the step fails");
    match error.current_context() {
        SandboxError::BuildStepFailed { line, exit, signal } => {
            assert_eq!(*line, 2);
            assert_eq!(*exit, Some(3));
            assert_eq!(*signal, None);
        }
        other => panic!("the error is not BuildStepFailed: {other:?}"),
    }
    let stderr: Vec<u8> = progress
        .iter()
        .filter_map(|value| match value {
            BuildProgress::Output {
                stderr: true, data, ..
            } => Some(data.clone()),
            _ => None,
        })
        .flatten()
        .collect();
    assert_eq!(stderr, b"oops\n");
    assert_eq!(
        image_count(&harness),
        1,
        "only the base image is in the store"
    );
    work_is_empty(&harness);
}

#[test]
fn metadata_build_uses_a_local_image_without_a_guest_driver() {
    let _serial = crate::control::support::serial();
    let harness = Harness::unusable("metadata-no-driver");
    harness.base(&base_name());

    let image = harness
        .build(&one_step("KERNEL packet-capture"))
        .expect("the local base needs no guest driver");
    let (_, manifest) =
        crate::pool::block_on(harness.store.resolve(&image)).expect("the built image resolves");
    assert_eq!(manifest.kernel.as_deref(), Some("packet-capture"));
    assert_eq!(harness.driver.launch_calls(), 0);
    work_is_empty(&harness);
}

#[test]
fn build_network_needs_driver() {
    let _serial = crate::control::support::serial();
    let harness = Harness::without_network("network");
    harness.base(&base_name());
    let (result, progress) = harness.build_with_progress(&one_step("RUN --network host echo hi"));
    let error = result.expect_err("no driver gives a guest network");
    assert!(matches!(
        error.current_context(),
        SandboxError::UnsupportedNetwork
    ));
    assert_eq!(
        error.downcast_ref::<BuildStepLine>().map(|line| line.0),
        Some(2),
        "the error names the step line"
    );
    assert!(format!("{error:#}").contains("Attachment: line 2"));
    assert_eq!(harness.driver.launch_calls(), 0, "no sandbox started");
    assert!(!progress
        .iter()
        .any(|value| matches!(value, BuildProgress::StepDone { index: 2, .. })));
}

#[test]
fn build_fault_matrix() {
    let _serial = crate::control::support::serial();

    // Probe: no usable driver. Nothing starts.
    let harness = Harness::unusable("fault-nodriver");
    harness.base(&base_name());
    let error = harness
        .build(&one_step("RUN one"))
        .expect_err("no driver is usable");
    assert!(matches!(
        error.current_context(),
        SandboxError::NoDriver { .. }
    ));

    // The base fails: a Docker source with no Engine.
    let harness = Harness::new("fault-base");
    let error = harness
        .build("FROM docker:missing:1\nRUN one\n")
        .expect_err("the Docker source needs an Engine");
    assert!(matches!(
        error.current_context(),
        SandboxError::DriverUnavailable { .. }
    ));
    assert_eq!(harness.driver.launch_calls(), 0);

    // The ADD source leaves the context: no sandbox for that step.
    let harness = Harness::new("fault-add-path");
    harness.base(&base_name());
    let error = harness
        .build(&Harness::file(&base_name(), "ADD ../secret /x\n"))
        .expect_err("the source leaves the context");
    match error.current_context() {
        SandboxError::InvalidSpec { field, reason } => {
            assert_eq!(field, "sandboxfile");
            assert!(
                reason.starts_with("line 2: "),
                "the reason names the line: {reason}"
            );
        }
        other => panic!("the error is not InvalidSpec: {other:?}"),
    }
    assert_eq!(harness.driver.launch_calls(), 0);
    work_is_empty(&harness);

    // The ADD entry limit fails with the line.
    let harness = Harness::new("fault-add-limit");
    harness.base(&base_name());
    write_file(
        harness.cache.parent().expect("the context"),
        "app/one",
        b"1",
    );
    write_file(
        harness.cache.parent().expect("the context"),
        "app/two",
        b"2",
    );
    let options = BuildOptions {
        limits: BuildLimits::default().with_max_context_entries(2),
        ..BuildOptions::default()
    };
    let error = harness
        .build_options(
            &Harness::file(&base_name(), "ADD ./app /opt/app\n"),
            options,
        )
        .expect_err("the entry limit stops the ADD");
    assert!(matches!(
        error.current_context(),
        SandboxError::ArtifactTooLarge { .. }
    ));
    assert_eq!(
        error.downcast_ref::<BuildStepLine>().map(|line| line.0),
        Some(2)
    );

    // The build sandbox does not start: the work file is removed.
    let harness = Harness::new("fault-launch");
    harness.base(&base_name());
    harness.driver.set_launch_error(SandboxError::Io {
        op: "launch".to_string(),
        message: "the test driver cannot start".to_string(),
    });
    let error = harness
        .build(&one_step("RUN one"))
        .expect_err("the launch fails");
    assert!(matches!(error.current_context(), SandboxError::Io { .. }));
    work_is_empty(&harness);
    assert_eq!(image_count(&harness), 1);
}

#[test]
fn build_concurrent_same_key() {
    let _serial = crate::control::support::serial();
    let directory = TempDir::new("concurrent");
    let first = Harness::shared(&directory);
    let second = Harness::shared(&directory);
    first.base(&base_name());
    let text = Harness::file(&base_name(), "RUN one\n");
    let file = Sandboxfile::parse(&text).expect("the file parses");
    let context = first.cache.parent().expect("the context").to_path_buf();
    let options = BuildOptions::default();
    let size_mib = options.size_mib;
    let one = first.builder.build(&file, &context, options.clone());
    let two = second.builder.build(&file, &context, options);
    let (first_result, second_result) =
        crate::pool::block_on(async { futures::future::join(one, two).await });
    let first_image = first_result.expect("the first build succeeds");
    let second_image = second_result.expect("the second build succeeds");
    assert_eq!(
        key_of(&first_image),
        key_of(&second_image),
        "one content gives one key"
    );

    // The snapshot of the step is one complete file, not two mixed files.
    let previous = foundation_sandbox::native::images::build::keys::base_key(
        &"a".repeat(32),
        foundation_sandbox::shared::spec::GuestArch::host(),
        size_mib,
    );
    let step = step_key(&previous, "RUN one", None);
    let snapshot = directory
        .path()
        .join("cache/images/steps")
        .join(format!("{step}.ext4"));
    let bytes = std::fs::read(&snapshot).expect("the step snapshot exists");
    assert_eq!(bytes, b"base-rootfs", "the snapshot is one complete copy");
    let images = crate::pool::block_on(first.store.list()).expect("the store lists");
    assert_eq!(images.len(), 2, "the base and the built image");
}

#[test]
fn cache_evicts_oldest() {
    let directory = TempDir::new("evict");
    let (ctx, _clock) = crate::control::support::ctx(9);
    let fs = Arc::new(NativeFs::for_host(directory.path()).expect("the native file scope"));
    let cache = crate::pool::block_on(StepCache::new(
        ctx,
        fs,
        &directory.path().join("cache"),
        BuildLimits::default().with_cache_max_bytes(25),
    ))
    .expect("the cache opens");
    for (key, used) in [("a", 1_u64), ("b", 2_u64), ("c", 3_u64)] {
        std::fs::write(cache.snapshot_path(key), vec![0_u8; 10]).expect("the snapshot is written");
        std::fs::write(
            cache.steps_dir().join(format!("{key}.used")),
            used.to_string(),
        )
        .expect("the use time is written");
    }
    crate::pool::block_on(cache.evict(&HashSet::new()));
    assert!(
        !cache.snapshot_path("a").exists(),
        "the oldest snapshot goes"
    );
    assert!(cache.snapshot_path("b").exists());
    assert!(cache.snapshot_path("c").exists());
}

#[test]
fn cache_evicts_equal_access_times_by_key() {
    let directory = TempDir::new("evict-tied");
    let (ctx, _clock) = crate::control::support::ctx(19);
    let fs = Arc::new(NativeFs::for_host(directory.path()).expect("the native file scope"));
    let cache = crate::pool::block_on(StepCache::new(
        ctx,
        fs,
        &directory.path().join("cache"),
        BuildLimits::default().with_cache_max_bytes(10),
    ))
    .expect("the cache opens");
    for key in ["z", "a"] {
        std::fs::write(cache.snapshot_path(key), b"snapshot!").expect("write the snapshot");
        crate::pool::block_on(cache.touch(key));
    }
    assert_eq!(
        std::fs::read(cache.steps_dir().join("a.used")).expect("read the access time"),
        std::fs::read(cache.steps_dir().join("z.used")).expect("read the access time"),
    );

    crate::pool::block_on(cache.evict(&HashSet::new()));
    assert!(!cache.snapshot_path("a").exists());
    assert!(cache.snapshot_path("z").exists());
}

#[test]
fn cache_keeps_running_build() {
    let directory = TempDir::new("evict-protected");
    let (ctx, _clock) = crate::control::support::ctx(10);
    let fs = Arc::new(NativeFs::for_host(directory.path()).expect("the native file scope"));
    let cache = crate::pool::block_on(StepCache::new(
        ctx,
        fs,
        &directory.path().join("cache"),
        BuildLimits::default().with_cache_max_bytes(25),
    ))
    .expect("the cache opens");
    for (key, used) in [("a", 1_u64), ("b", 2_u64), ("c", 3_u64)] {
        std::fs::write(cache.snapshot_path(key), vec![0_u8; 10]).expect("the snapshot is written");
        std::fs::write(
            cache.steps_dir().join(format!("{key}.used")),
            used.to_string(),
        )
        .expect("the use time is written");
    }
    let protected: HashSet<String> = ["a".to_string()].into_iter().collect();
    crate::pool::block_on(cache.evict(&protected));
    assert!(
        cache.snapshot_path("a").exists(),
        "the running build keeps its snapshot"
    );
    assert!(!cache.snapshot_path("b").exists(), "the next oldest goes");
    assert!(cache.snapshot_path("c").exists());
}

#[test]
fn run_output_streams() {
    let _serial = crate::control::support::serial();
    let harness = Harness::new("stream");
    harness.base(&base_name());
    let chunk = vec![b'x'; 1024 * 1024 - 1];
    let total_chunks = 100_u64;
    let mut events = vec![ExecEventKind::Started { pid: 3 }];
    for _ in 0..total_chunks {
        events.push(ExecEventKind::Stderr {
            data: chunk.clone(),
        });
    }
    events.push(ExecEventKind::Exit {
        code: Some(0),
        signal: None,
    });
    harness.slave.with_exec_events(events);
    let text = one_step("RUN big");
    let file = Sandboxfile::parse(&text).expect("the file parses");
    let mut stream = harness.builder.build_with_progress(
        file,
        harness.cache.parent().expect("the context").to_path_buf(),
        BuildOptions::default(),
    );
    let (result, total, largest) = crate::pool::block_on(async {
        let mut total = 0_u64;
        let mut largest = 0_usize;
        while let Some(event) = stream.next().await {
            match event {
                foundation_sandbox::native::images::build::executor::BuildEvent::Progress(
                    BuildProgress::Output { data, .. },
                ) => {
                    total = total.saturating_add(data.len() as u64);
                    largest = largest.max(data.len());
                }
                foundation_sandbox::native::images::build::executor::BuildEvent::Progress(_) => {}
                foundation_sandbox::native::images::build::executor::BuildEvent::Done(result) => {
                    return (*result, total, largest);
                }
            }
        }
        panic!("the stream ended without a result");
    });
    result.expect("the build succeeds");
    assert_eq!(total, total_chunks * (1024 * 1024 - 1));
    assert!(
        largest < 1024 * 1024,
        "the builder holds less than 1 MiB of one chunk: {largest}"
    );
}

#[test]
fn build_asks_to_keep_an_existing_directory_mode() {
    let _serial = crate::control::support::serial();
    let harness = Harness::new("add-keep-mode");
    harness.base(&base_name());
    write_file(
        harness.cache.parent().expect("the context"),
        "tool",
        b"tool\n",
    );
    harness
        .build(&Harness::file(&base_name(), "ADD ./tool /tmp/tool\n"))
        .expect("the ADD build succeeds");
    assert!(
        harness.slave.calls().iter().any(|call| matches!(
            call,
            SlaveCall::UnpackBegin {
                keep_existing_dirs: true
            }
        )),
        "the build asks the guest to keep an existing directory's mode"
    );
}

#[test]
fn dropping_build_progress_cancels_the_running_step() {
    let _serial = crate::control::support::serial();
    let harness = Harness::new("drop-running-build");
    harness.base(&base_name());
    harness.slave.with_gated_exec(
        vec![
            ExecEventKind::Started { pid: 7 },
            ExecEventKind::Stdout {
                data: b"running\n".to_vec(),
            },
        ],
        ExecEventKind::Exit {
            code: Some(0),
            signal: None,
        },
    );
    let file = Sandboxfile::parse(&one_step("RUN wait")).expect("the recipe parses");
    let mut stream = harness.builder.build_with_progress(
        file,
        harness.cache.parent().expect("the context").to_path_buf(),
        BuildOptions::default(),
    );
    crate::pool::block_on(async move {
        loop {
            match stream.next().await {
                Some(BuildEvent::Progress(BuildProgress::Output { .. })) => break,
                Some(BuildEvent::Progress(_)) => {}
                other => panic!("the command did not start: {other:?}"),
            }
        }
        drop(stream);
    });

    let work = harness.host.config.cache_dir.join("images/work");
    let substrate = harness.driver.substrate();
    let wait = foundation_context::Ctx::host();
    let cleaned = crate::pool::block_on(async {
        for _ in 0..200 {
            let empty = std::fs::read_dir(&work).is_ok_and(|mut entries| entries.next().is_none());
            if substrate.op_count(SubstrateOp::Kill) == 1 && empty {
                return true;
            }
            foundation_context::timer::sleep_for(Duration::from_millis(10), &wait).await;
        }
        false
    });
    assert!(cleaned, "cancel kills the guest and removes its work disk");
    assert_eq!(image_count(&harness), 1);
}

#[test]
fn progress_queue_bounds_a_paused_consumer() {
    let _serial = crate::control::support::serial();
    let harness = Harness::new("progress-queue");
    harness.base(&base_name());
    harness.slave.with_exec_events(vec![
        ExecEventKind::Started { pid: 5 },
        ExecEventKind::Stdout {
            data: b"one\n".to_vec(),
        },
        ExecEventKind::Exit {
            code: Some(0),
            signal: None,
        },
    ]);
    let text = one_step("RUN one");
    let file = Sandboxfile::parse(&text).expect("the file parses");
    let options = BuildOptions {
        limits: BuildLimits::default().with_progress_queue(1),
        ..BuildOptions::default()
    };
    let mut stream = harness.builder.build_with_progress(
        file,
        harness.cache.parent().expect("the context").to_path_buf(),
        options,
    );
    // Read one value and then pause. The queue holds one value, so the build
    // waits for room and cannot commit the image.
    let first = crate::pool::block_on(stream.next());
    assert!(matches!(first, Some(BuildEvent::Progress(_))));
    std::thread::sleep(std::time::Duration::from_millis(250));
    assert_eq!(
        image_count(&harness),
        1,
        "the build waits for the paused consumer and commits nothing"
    );

    // Drain the stream: the build continues and commits the image.
    let result = crate::pool::block_on(async {
        while let Some(event) = stream.next().await {
            if let BuildEvent::Done(result) = event {
                return *result;
            }
        }
        Err(foundation_sandbox::shared::error::SandboxError::StreamLost.into())
    });
    result.expect("the build succeeds after the consumer returns");
    assert_eq!(image_count(&harness), 2, "the image is committed");
}

// ── FROM oci: (feature 15, section 7) ─────────────────────────────────────

#[test]
fn build_from_oci() {
    use crate::images::registry_server::{
        config_body, descriptor, manifest_body, tar_with, FakeRegistry, OCI_CONFIG, OCI_MANIFEST,
    };
    use foundation_sandbox::shared::spec::{GuestArch, ImageRef};

    let registry = FakeRegistry::start();
    let architecture = match GuestArch::host() {
        GuestArch::X86_64 => "amd64",
        GuestArch::Aarch64 => "arm64",
    };
    let config = config_body(architecture, &serde_json::json!({"Cmd": ["/bin/sh"]}));
    let config_digest = registry.add_blob(config.clone());
    let layer = tar_with("app", b"a registry layer");
    let layer_digest = registry.add_blob(layer.clone());
    let body = manifest_body(
        &descriptor(
            OCI_CONFIG,
            &config_digest,
            u64::try_from(config.len()).unwrap(),
        ),
        &[descriptor(
            "application/vnd.oci.image.layer.v1.tar",
            &layer_digest,
            u64::try_from(layer.len()).unwrap(),
        )],
    );
    registry.add_manifest("1", OCI_MANIFEST, body);

    let harness = Harness::new("build-from-oci").with_registry(&registry.address().to_string());
    let text = format!(
        "FROM oci:{}/test/image:1\nCMD [\"/bin/sh\"]\nEXPOSE 8080\n",
        registry.address()
    );
    let options = BuildOptions {
        tag: Some("built".to_string()),
        size_mib: 64,
        ..BuildOptions::default()
    };
    let image = harness
        .build_options(&text, options)
        .expect("the OCI base builds");
    assert_eq!(image, ImageRef::Tag("built".to_string()));
    let (rootfs, manifest) =
        crate::pool::block_on(harness.store.resolve(&ImageRef::Tag("built".to_string())))
            .expect("the built image resolves");
    assert!(rootfs.ends_with("rootfs.ext4"));
    assert_eq!(manifest.cmd, Some(vec!["/bin/sh".to_string()]));
    assert_eq!(
        manifest.ports,
        vec![std::num::NonZeroU16::new(8080).unwrap()]
    );
    assert!(
        manifest.source.starts_with("sandboxfile:"),
        "the built image names the build: {}",
        manifest.source
    );
}
