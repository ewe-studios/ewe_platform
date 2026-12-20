use foundation_context::Ctx;
use foundation_tasks::{
    Cancellation, OutputStream, ProcessCommand, TaskContext, TaskEnv, TaskError, TaskOutput,
    TaskProcess, TaskResult, TaskRunner,
};
use foundation_ui_native::tasks::{self, NativeBuildEnv};
use futures_util::future::BoxFuture;
use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::{
    ffi::OsString,
    io,
    path::Path,
    sync::{Arc, Mutex},
};

#[derive(Default)]
struct DeviceCommands {
    commands: Mutex<Vec<ProcessCommand>>,
    fail_on: Mutex<Option<OsString>>,
}

impl TaskProcess for DeviceCommands {
    fn run(
        &self,
        command: ProcessCommand,
        _: Arc<dyn TaskOutput>,
        _: Cancellation,
    ) -> BoxFuture<'_, TaskResult> {
        Box::pin(async move {
            self.commands.lock().unwrap().push(command.clone());
            if self
                .fail_on
                .lock()
                .unwrap()
                .as_ref()
                .is_some_and(|argument| command.args.contains(argument))
            {
                return Err(TaskError::Exit {
                    program: command.program,
                    code: 1,
                });
            }
            Ok(())
        })
    }
}

fn device_context(process: Arc<DeviceCommands>) -> TaskContext {
    let root = Ctx::host();
    root.store(TaskEnv {
        process,
        output: Arc::new(Capture::default()),
        cancellation: Cancellation::new(),
    });
    TaskContext::new(root)
}

#[test]
fn android_package_scope_uninstalls_after_work_failure() {
    let process = Arc::new(DeviceCommands::default());
    let ctx = device_context(process.clone());
    let result = futures_lite::future::block_on(
        foundation_ui_native::tasks::device::android::with_installed_package(
            &ctx,
            ProcessCommand::new("adb"),
            Path::new("app.apk"),
            "example.app",
            || async { Err(TaskError::operation("fixture work failed")) },
        ),
    );
    assert!(result.is_err());
    let commands = process.commands.lock().unwrap();
    assert_eq!(commands.len(), 2);
    assert_eq!(commands[0].args[0], "install");
    assert_eq!(commands[1].args, ["uninstall", "example.app"]);
}

#[test]
fn android_package_scope_uninstalls_after_partial_install_failure() {
    let process = Arc::new(DeviceCommands::default());
    *process.fail_on.lock().unwrap() = Some("install".into());
    let ctx = device_context(process.clone());
    let result = futures_lite::future::block_on(
        foundation_ui_native::tasks::device::android::with_installed_package(
            &ctx,
            ProcessCommand::new("adb"),
            Path::new("app.apk"),
            "example.app",
            || async { Ok(()) },
        ),
    );
    assert!(result.is_err());
    let commands = process.commands.lock().unwrap();
    assert_eq!(commands.len(), 2);
    assert_eq!(commands[0].args[0], "install");
    assert_eq!(commands[1].args, ["uninstall", "example.app"]);
}

#[test]
fn android_package_session_stays_installed_until_close() {
    let process = Arc::new(DeviceCommands::default());
    let ctx = device_context(process.clone());
    let installed = futures_lite::future::block_on(
        foundation_ui_native::tasks::device::android::InstalledPackage::open(
            &ctx,
            ProcessCommand::new("adb"),
            Path::new("app.apk"),
            "example.app",
        ),
    )
    .unwrap();
    assert_eq!(process.commands.lock().unwrap().len(), 1);
    futures_lite::future::block_on(installed.close()).unwrap();
    let commands = process.commands.lock().unwrap();
    assert_eq!(commands.len(), 2);
    assert_eq!(commands[1].args, ["uninstall", "example.app"]);
}

#[test]
fn android_reverse_scope_removes_mapping_after_work_failure() {
    let process = Arc::new(DeviceCommands::default());
    let ctx = device_context(process.clone());
    let result =
        futures_lite::future::block_on(foundation_ui_native::tasks::device::android::with_reverse(
            &ctx,
            ProcessCommand::new("adb"),
            "http://127.0.0.1:4567".into(),
            |_| async { Err(TaskError::operation("fixture work failed")) },
        ));
    assert!(result.is_err());
    let commands = process.commands.lock().unwrap();
    assert_eq!(commands.len(), 2);
    assert_eq!(commands[0].args, ["reverse", "tcp:4567", "tcp:4567"]);
    assert_eq!(commands[1].args, ["reverse", "--remove", "tcp:4567"]);
}

#[test]
fn android_reverse_session_keeps_mapping_until_close() {
    let process = Arc::new(DeviceCommands::default());
    let ctx = device_context(process.clone());
    let forward = futures_lite::future::block_on(
        foundation_ui_native::tasks::device::android::ReverseForward::open(
            &ctx,
            ProcessCommand::new("adb"),
            "http://127.0.0.1:4567",
        ),
    )
    .unwrap();
    assert_eq!(process.commands.lock().unwrap().len(), 1);
    futures_lite::future::block_on(forward.close()).unwrap();
    let commands = process.commands.lock().unwrap();
    assert_eq!(commands.len(), 2);
    assert_eq!(commands[1].args, ["reverse", "--remove", "tcp:4567"]);
}

#[test]
fn android_reverse_open_cleans_a_failed_partial_mapping() {
    let process = Arc::new(DeviceCommands::default());
    *process.fail_on.lock().unwrap() = Some("reverse".into());
    let ctx = device_context(process.clone());
    let result = futures_lite::future::block_on(
        foundation_ui_native::tasks::device::android::ReverseForward::open(
            &ctx,
            ProcessCommand::new("adb"),
            "http://127.0.0.1:4567",
        ),
    );
    assert!(matches!(result, Err(TaskError::Cleanup { .. })));
    let commands = process.commands.lock().unwrap();
    assert_eq!(commands.len(), 2);
    assert_eq!(commands[1].args, ["reverse", "--remove", "tcp:4567"]);
}

#[derive(Default)]
struct Capture(Mutex<Vec<u8>>);

impl TaskOutput for Capture {
    fn write<'a>(&'a self, _: OutputStream, bytes: &'a [u8]) -> BoxFuture<'a, io::Result<()>> {
        Box::pin(async move {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(())
        })
    }

    fn flush(&self) -> BoxFuture<'_, io::Result<()>> {
        Box::pin(async { Ok(()) })
    }
}

#[derive(Clone, Copy, Default)]
enum Fixture {
    #[default]
    Silent,
    Artifacts,
    MissingArtifact,
    InvalidMetadata,
    FailedMetadata,
    OversizedArtifact,
    PublicTags {
        native: &'static str,
        swift: &'static str,
        apple_project: Option<&'static str>,
    },
}

#[derive(Default)]
struct FakeProcess(Mutex<Vec<ProcessCommand>>, Fixture);

async fn respond_to_public_tags(
    fixture: Fixture,
    command: &ProcessCommand,
    output: &dyn TaskOutput,
) -> TaskResult {
    if let Fixture::PublicTags {
        native,
        swift,
        apple_project,
    } = fixture
    {
        if command.program == "git" && command.args.first().is_some_and(|arg| arg == "ls-remote") {
            for tag in command.args.iter().skip(3).map(|arg| arg.to_string_lossy()) {
                if !tag.ends_with("^{}") {
                    continue;
                }
                let revision = if tag.starts_with("refs/tags/native-ui-v") {
                    native
                } else {
                    swift
                };
                output
                    .write(
                        OutputStream::Stdout,
                        format!("{revision}\t{tag}\n").as_bytes(),
                    )
                    .await
                    .map_err(TaskError::operation)?;
            }
        }
        if let Some(project) = apple_project {
            if command.program == "tar" {
                let root = Path::new(command.args.last().unwrap());
                let file = root.join("fixtures/consumer/ios/Starter.xcodeproj/project.pbxproj");
                std::fs::create_dir_all(file.parent().unwrap()).map_err(TaskError::operation)?;
                std::fs::write(file, project).map_err(TaskError::operation)?;
            } else if command.program == "xcodebuild" {
                let directory = Path::new(command.args.get(1).expect("starter project path"));
                let contents = std::fs::read_to_string(directory.join("project.pbxproj"))
                    .map_err(TaskError::operation)?;
                assert_eq!(
                    contents,
                    project.replacen("version = 0.1.2;", "version = 0.1.5;", 1)
                );
            }
        }
    }
    Ok(())
}

async fn report_metadata(fixture: Fixture, root: &Path, output: &dyn TaskOutput) -> TaskResult {
    let root = root.join("fixture-cargo-artifacts");
    if matches!(fixture, Fixture::Artifacts) {
        // Workspace metadata can exceed the limit for a single compiler message.
        output
            .write(OutputStream::Stdout, br#"{"packages":["#)
            .await
            .map_err(TaskError::operation)?;
        let chunk = format!(r#"{{"name":"{}"}},"#, "x".repeat(8192));
        for _ in 0..128 {
            output
                .write(OutputStream::Stdout, chunk.as_bytes())
                .await
                .map_err(TaskError::operation)?;
        }
        output
            .write(OutputStream::Stdout, br#"{}],"target_dir"#)
            .await
            .map_err(TaskError::operation)?;
        let end = format!(r#"ectory":{}}}"#, serde_json::to_string(&root).unwrap());
        return output
            .write(OutputStream::Stdout, end.as_bytes())
            .await
            .map_err(TaskError::operation);
    }
    let report = serde_json::json!({"target_directory":root});
    output
        .write(OutputStream::Stdout, report.to_string().as_bytes())
        .await
        .map_err(TaskError::operation)?;
    match fixture {
        Fixture::InvalidMetadata => output
            .write(OutputStream::Stdout, b"extra")
            .await
            .map_err(TaskError::operation),
        Fixture::FailedMetadata => Err(TaskError::operation("Cargo metadata failed")),
        _ => Ok(()),
    }
}

impl TaskProcess for FakeProcess {
    fn run(
        &self,
        command: ProcessCommand,
        output: Arc<dyn TaskOutput>,
        _: Cancellation,
    ) -> BoxFuture<'_, TaskResult> {
        Box::pin(async move {
            respond_to_public_tags(self.1, &command, output.as_ref()).await?;
            if !matches!(self.1, Fixture::Silent) {
                if command.program == "mise" && command.args.first().is_some_and(|arg| arg == "env")
                {
                    output.write(OutputStream::Stdout, br#"{"PATH":"/tools","ANDROID_HOME":"/android home","ANDROID_NDK":"123"}"#)
                        .await.map_err(TaskError::operation)?;
                }
                if command.program == "cargo"
                    && command.args.first().is_some_and(|arg| arg == "metadata")
                {
                    report_metadata(self.1, command.cwd.as_ref().unwrap(), output.as_ref()).await?;
                } else if command.program == "cargo"
                    && command.args.first().is_some_and(|arg| arg == "ndk-env")
                {
                    output
                        .write(
                            OutputStream::Stdout,
                            br#"{
                    "CARGO_NDK_SYSROOT_TARGET":"fixture","CLANG_PATH":"fixture-clang",
                    "CFLAGS_armv7-linux-androideabi":"--target=fixture",
                    "CFLAGS_aarch64-linux-android":"--target=fixture",
                    "CFLAGS_i686-linux-android":"--target=fixture",
                    "CFLAGS_x86_64-linux-android":"--target=fixture"
                }"#,
                        )
                        .await
                        .map_err(TaskError::operation)?;
                } else if command.program == "cargo" {
                    if matches!(self.1, Fixture::OversizedArtifact) {
                        return output
                            .write(OutputStream::Stdout, &vec![b' '; 1024 * 1024 + 1])
                            .await
                            .map_err(TaskError::operation);
                    }
                    let after = |flag| {
                        command
                            .args
                            .iter()
                            .skip_while(|arg| *arg != flag)
                            .nth(1)
                            .expect("Cargo argument")
                    };
                    let abi = match after("--target").to_str().unwrap() {
                        "aarch64-linux-android" => "arm64-v8a",
                        "x86_64-linux-android" => "x86_64",
                        _ => panic!("unexpected Android architecture"),
                    };
                    let directory = command
                        .cwd
                        .as_ref()
                        .unwrap()
                        .join("fixture-reported")
                        .join(abi);
                    let package = after("-p").to_string_lossy();
                    let library = directory.join(format!("lib{package}.so"));
                    if matches!(self.1, Fixture::Artifacts) {
                        std::fs::create_dir_all(&directory).map_err(TaskError::operation)?;
                        std::fs::write(&library, package.as_bytes())
                            .map_err(TaskError::operation)?;
                        std::fs::write(directory.join("libdependency.so"), b"dependency")
                            .map_err(TaskError::operation)?;
                    }
                    let report = serde_json::json!({
                        "reason": "compiler-artifact", "target": {"name": package},
                        "filenames": [library]
                    });
                    output
                        .write(OutputStream::Stdout, format!("{report}\n").as_bytes())
                        .await
                        .map_err(TaskError::operation)?;
                }
            }
            self.0.lock().unwrap().push(command);
            Ok(())
        })
    }
}

fn command(
    root: &Path,
    argv: &[&str],
    process: Arc<FakeProcess>,
    output: Arc<Capture>,
) -> TaskResult {
    let ctx = Ctx::host();
    let temporary = root.join("temporary files");
    std::fs::create_dir_all(&temporary).map_err(TaskError::operation)?;
    ctx.store(
        NativeBuildEnv::new(root.into())
            .with_host_directories(root.as_os_str().to_owned(), temporary),
    );
    ctx.store(TaskEnv {
        process,
        output,
        cancellation: Cancellation::new(),
    });
    let mut runner = TaskRunner::new(ctx, argv.iter().map(Into::into).collect());
    runner.register(tasks::set()?)?;
    futures_lite::future::block_on(runner.run())
}

fn android_root() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir(root.path().join("release")).unwrap();
    std::fs::write(root.path().join("release/native-ui.toml"), "").unwrap();
    std::fs::write(root.path().join("Cargo.toml"), "").unwrap();
    root
}

#[test]
fn android_build_stages_only_the_requested_library_for_each_abi() {
    let root = android_root();
    let process = Arc::new(FakeProcess(Mutex::default(), Fixture::Artifacts));
    command(
        root.path(),
        &["native-task", "task", "run", "native:build-android"],
        process.clone(),
        Arc::new(Capture::default()),
    )
    .unwrap();
    let calls = process.0.lock().unwrap();
    let build = calls
        .iter()
        .find(|call| call.program == "cargo" && call.args.first().is_some_and(|arg| arg == "build"))
        .expect("Cargo invocation");
    let args = build
        .args
        .iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    assert!(!args.iter().any(|arg| arg == "-o"));
    assert!(!args.iter().any(|arg| arg == "--target-dir"));
    assert!(build
        .env
        .iter()
        .any(|(key, value)| key == "CARGO_NDK_OUTPUT_PATH" && value.is_none()));
    drop(calls);
    for abi in ["arm64-v8a", "x86_64"] {
        let directory = root
            .path()
            .join("mobile/android/binding/src/main/jniLibs")
            .join(abi);
        assert_eq!(directory.read_dir().unwrap().count(), 1);
        assert_eq!(
            std::fs::read(directory.join("libfoundation_ui_native.so")).unwrap(),
            b"foundation_ui_native"
        );
        assert!(!directory.join("libdependency.so").exists());
    }
}

#[test]
fn android_build_rejects_invalid_metadata_before_compilation() {
    for (fixture, expected) in [
        (Fixture::InvalidMetadata, "trailing characters"),
        (Fixture::FailedMetadata, "Cargo metadata failed"),
    ] {
        let root = android_root();
        let process = Arc::new(FakeProcess(Mutex::default(), fixture));
        let error = command(
            root.path(),
            &["native-task", "task", "run", "native:build-android"],
            process.clone(),
            Arc::new(Capture::default()),
        )
        .unwrap_err();
        assert!(error.to_string().contains(expected), "{error}");
        assert!(!root.path().join("fixture-cargo-artifacts").exists());
        assert!(!process
            .0
            .lock()
            .unwrap()
            .iter()
            .any(|cmd| cmd.args.first().is_some_and(|arg| arg == "ndk-env")));
    }
}

#[test]
fn android_build_still_limits_each_compiler_message() {
    let root = android_root();
    let process = Arc::new(FakeProcess(Mutex::default(), Fixture::OversizedArtifact));
    let error = command(
        root.path(),
        &["native-task", "task", "run", "native:build-android"],
        process,
        Arc::new(Capture::default()),
    )
    .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("A Cargo message exceeds the configured limit"),
        "{error}"
    );
}

#[test]
fn android_emulator_audio_is_enabled_by_default_and_can_be_muted() {
    let enabled = foundation_ui_native::tasks::device::with_android_audio(
        ProcessCommand::new("emulator"),
        true,
    );
    assert!(!enabled.args.iter().any(|arg| arg == "-no-audio"));
    let muted = foundation_ui_native::tasks::device::with_android_audio(
        ProcessCommand::new("emulator"),
        false,
    );
    assert!(muted.args.iter().any(|arg| arg == "-no-audio"));
}

#[test]
fn android_build_reports_the_missing_artifact() {
    let root = android_root();
    let process = Arc::new(FakeProcess(Mutex::default(), Fixture::MissingArtifact));
    let error = command(
        root.path(),
        &["native-task", "task", "run", "native:build-android"],
        process,
        Arc::new(Capture::default()),
    )
    .unwrap_err();
    let expected = std::path::Path::new("arm64-v8a").join("libfoundation_ui_native.so");
    assert!(
        error.to_string().contains(&expected.display().to_string()),
        "{error}"
    );
}

#[test]
fn list_and_help_do_not_find_release_inputs_or_start_tools() {
    let root = tempfile::tempdir().unwrap();
    let process = Arc::new(FakeProcess::default());
    let output = Arc::new(Capture::default());
    command(
        root.path(),
        &["native-task", "task", "ls"],
        process.clone(),
        output.clone(),
    )
    .unwrap();
    let bytes = output.0.lock().unwrap();
    let listing = String::from_utf8_lossy(&bytes);
    let names = listing
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .collect::<Vec<_>>();
    assert!(names.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(names.contains(&"native:release:publish"));
    drop(bytes);
    command(
        root.path(),
        &[
            "native-task",
            "task",
            "run",
            "native:release:publish",
            "--help",
        ],
        process.clone(),
        output,
    )
    .unwrap();
    assert!(process.0.lock().unwrap().is_empty());
}

#[test]
fn verify_checks_the_candidate_before_starting_tools() {
    let root = release_verification_fixture();
    let candidate = root.path().join("candidate with spaces");
    let process = Arc::new(FakeProcess::default());
    let output = Arc::new(Capture::default());
    let verify = [
        "native-task",
        "task",
        "run",
        "native:release:verify",
        "--candidate",
        "candidate with spaces",
        "--templates",
        "android",
    ];
    command(root.path(), &verify, process.clone(), output.clone()).unwrap();
    let mut commands = process.0.lock().unwrap();
    let names = commands
        .iter()
        .map(|command| command.program.to_string_lossy())
        .collect::<Vec<_>>();
    assert_eq!(names, ["git", "tar", "unzip", "mise"]);
    assert!(commands.iter().any(|cmd| {
        cmd.args
            .iter()
            .any(|arg| arg.to_string_lossy().contains("candidate with spaces"))
    }));
    assert!(commands[3]
        .args
        .iter()
        .any(|arg| arg == "-PeweVersion=0.1.5"));
    commands.clear();
    drop(commands);

    verify_public_release_checks(root.path(), &candidate, &verify);

    std::fs::write(candidate.join("android-publication.zip"), b"corrupt").unwrap();
    let error = command(root.path(), &verify, process.clone(), output).unwrap_err();
    assert!(error.to_string().contains("Artifact digest mismatch"));
    assert!(process.0.lock().unwrap().is_empty());
}

fn release_verification_fixture() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join("release")).unwrap();
    std::fs::write(
        root.path().join("release/native-ui.toml"),
        r#"
version = "0.1.2"
candidate_version = "0.1.5"
repository = "ewe-studios/ewe_platform"
apple_archive = "EweCoreFFI.xcframework.zip"
maven_group = "io.github.ewe-studios"
maven_modules = []
android_targets = []
swift_product = "EweUI"

[consumers]
apple_directory = "fixtures/consumer/ios"
apple_project = "Starter.xcodeproj"
apple_scheme = "Starter"
android_directory = "fixtures/consumer/android"
android_task = ":app:assembleDebug"
"#,
    )
    .unwrap();
    std::fs::write(root.path().join("Cargo.toml"), "").unwrap();
    write_signed_release_fixture(&root.path().join("candidate with spaces"));
    root
}

#[cfg(target_os = "macos")]
#[test]
fn public_apple_verifier_selects_the_signed_version_in_its_copy() {
    const STARTER_PROJECT: &str = r#"
       repositoryURL = "https://github.com/ewe-studios/ewe_platform.git";
       requirement = { kind = exactVersion; version = 0.1.2; };
       LM_SKIP_METADATA_EXTRACTION = YES;
       unrelated = { version = 0.1.2; };
    "#;
    let root = release_verification_fixture();
    let process = Arc::new(FakeProcess(
        Mutex::default(),
        Fixture::PublicTags {
            native: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            swift: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            apple_project: Some(STARTER_PROJECT),
        },
    ));
    command(
        root.path(),
        &[
            "native-task",
            "task",
            "run",
            "native:release:verify",
            "--public",
            "--candidate",
            "candidate with spaces",
            "--templates",
            "ios",
        ],
        process.clone(),
        Arc::new(Capture::default()),
    )
    .unwrap();
    let commands = process.0.lock().unwrap();
    assert_eq!(
        commands
            .iter()
            .filter(|command| command.program == "xcodebuild")
            .count(),
        2
    );
}

fn write_signed_release_fixture(candidate: &Path) {
    std::fs::create_dir(candidate).unwrap();
    let checksum = hex::encode(Sha256::digest(b"complete"));
    std::fs::write(
        candidate.join("native-ui.json"),
        serde_json::json!({
            "version": "0.1.5",
            "repositories": {"repository": "ewe-studios/ewe_platform"},
            "source_revision": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "swift_tag_revision": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            "central_signed": true,
            "sha256": {"android-publication.zip": checksum, "EweCoreFFI.xcframework.zip": checksum }
        })
        .to_string(),
    )
    .unwrap();
    for name in ["EweCoreFFI.xcframework.zip", "android-publication.zip"] {
        std::fs::write(candidate.join(name), b"complete").unwrap();
    }
}

fn verify_public_release_checks(root: &Path, candidate: &Path, verify: &[&str]) {
    let mut argv = verify.to_vec();
    argv.push("--public");
    let process = Arc::new(FakeProcess::default());
    let output = Arc::new(Capture::default());
    let stale_tag = Arc::new(FakeProcess::default());
    let error = command(root, &argv, stale_tag.clone(), output.clone()).unwrap_err();
    assert!(error.to_string().contains("published tag source differs"));
    assert_eq!(stale_tag.0.lock().unwrap().len(), 1);

    let public_tag = Arc::new(FakeProcess(
        Mutex::new(Vec::new()),
        Fixture::PublicTags {
            native: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            swift: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            apple_project: None,
        },
    ));
    command(root, &argv, public_tag.clone(), output.clone()).unwrap();
    let commands = public_tag.0.lock().unwrap();
    assert_eq!(commands[0].args[3], "refs/tags/native-ui-v0.1.5");
    assert!(commands[3]
        .args
        .iter()
        .any(|arg| arg == "-PeweVersion=0.1.5"));
    assert!(!commands.iter().any(|command| command.program == "unzip"));
    drop(commands);

    let stale_swift_tag = Arc::new(FakeProcess(
        Mutex::new(Vec::new()),
        Fixture::PublicTags {
            native: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            swift: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            apple_project: None,
        },
    ));
    let error = command(root, &argv, stale_swift_tag.clone(), output.clone()).unwrap_err();
    assert!(error.to_string().contains("refs/tags/0.1.5"));
    assert_eq!(stale_swift_tag.0.lock().unwrap().len(), 1);

    let record_path = candidate.join("native-ui.json");
    let mut record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&record_path).unwrap()).unwrap();
    record["central_signed"] = false.into();
    std::fs::write(record_path, record.to_string()).unwrap();
    let error = command(root, &argv, process.clone(), output.clone()).unwrap_err();
    assert!(error.to_string().contains("requires signatures"));
    assert!(process.0.lock().unwrap().is_empty());
}

#[test]
fn release_candidate_version_keeps_published_installers_pinned() {
    let root = tempfile::tempdir().unwrap();
    let release_path = root.path().join("release/native-ui.toml");
    std::fs::create_dir(release_path.parent().unwrap()).unwrap();
    std::fs::write(root.path().join("Cargo.toml"), "").unwrap();
    let settings = r#"
version = "0.1.2"
candidate_version = "0.1.5"
repository = "ewe-studios/ewe_platform"
apple_archive = "EweCoreFFI.xcframework.zip"
maven_group = "io.github.ewe-studios"
maven_modules = []
android_targets = []
swift_product = "EweUI"

"#;
    std::fs::write(&release_path, settings).unwrap();
    let process = Arc::new(FakeProcess::default());
    let output = Arc::new(Capture::default());
    let run = |args: &[&str]| {
        let mut argv = vec!["native-task", "task", "run"];
        argv.extend(args);
        command(root.path(), &argv, process.clone(), output.clone())
    };
    run(&["native:release:check-version", "--tag", "native-ui-v0.1.5"]).unwrap();
    assert!(run(&["native:release:check-version", "--tag", "native-ui-v0.1.2"]).is_err());
    run(&["native:release:maven-local", "--repository", "local maven"]).unwrap();
    let mut commands = process.0.lock().unwrap();
    assert_eq!(commands.len(), 1);
    assert!(commands[0]
        .args
        .iter()
        .any(|arg| arg == "-PpackageVersion=0.1.2"));
    commands.clear();
    drop(commands);

    let native = root.path().join("backends/foundation_ui_native");
    std::fs::create_dir_all(&native).unwrap();
    std::fs::write(native.join("Cargo.toml"), "[package]\nversion = \"0.1.4\"").unwrap();
    let error = run(&["native:release:prepare"]).unwrap_err();
    assert!(error
        .to_string()
        .contains("The native crate and candidate versions differ"));
    assert!(process.0.lock().unwrap().is_empty());

    std::fs::write(
        &release_path,
        settings.replace("candidate_version = \"0.1.5\"\n", ""),
    )
    .unwrap();
    run(&["native:release:check-version", "--tag", "native-ui-v0.1.2"]).unwrap();
    assert!(run(&["native:release:check-version", "--tag", "native-ui-v0.1.5"]).is_err());
}

#[test]
fn archive_checks_platform_slices_and_reproduces_the_same_bytes() {
    use std::io::Read as _;
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    std::fs::create_dir(root.join("release")).unwrap();
    std::fs::write(root.join("release/native-ui.toml"), "").unwrap();
    std::fs::write(root.join("Cargo.toml"), "").unwrap();
    let bundle = root.join("EweCoreFFI.xcframework");
    std::fs::create_dir(&bundle).unwrap();
    let mut slices = Vec::new();
    for (id, platform, variant, architectures) in [
        ("ios-arm64", "ios", None, vec!["arm64"]),
        (
            "ios-arm64_x86_64-simulator",
            "ios",
            Some("simulator"),
            vec!["arm64", "x86_64"],
        ),
        ("macos-arm64_x86_64", "macos", None, vec!["arm64", "x86_64"]),
    ] {
        let mut lib = serde_json::json!({"LibraryIdentifier":id,"LibraryPath":"libEweCoreFFI.a","SupportedPlatform":platform,"SupportedArchitectures":architectures});
        if let Some(variant) = variant {
            lib["SupportedPlatformVariant"] = serde_json::json!(variant);
        }
        slices.push(lib);
        std::fs::create_dir(bundle.join(id)).unwrap();
        std::fs::write(bundle.join(id).join("libEweCoreFFI.a"), id).unwrap();
    }
    let info = bundle.join("Info.plist");
    let plist = |v: &Vec<serde_json::Value>| {
        plist::to_file_xml(&info, &serde_json::json!({"AvailableLibraries":v})).unwrap();
    };
    plist(&slices);
    let invoke = || {
        command(
            root,
            &[
                "native-task",
                "task",
                "run",
                "native:release:archive-ios",
                "--stage",
                ".",
            ],
            Arc::new(FakeProcess::default()),
            Arc::new(Capture::default()),
        )
    };
    invoke().unwrap();
    let path = root.join("EweCoreFFI.xcframework.zip");
    let original = std::fs::read(&path).unwrap();
    invoke().unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), original);
    let mut archive = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
    for lib in &slices {
        let id = lib["LibraryIdentifier"].as_str().unwrap();
        let mut text = String::new();
        archive
            .by_name(&format!("EweCoreFFI.xcframework/{id}/libEweCoreFFI.a"))
            .unwrap()
            .read_to_string(&mut text)
            .unwrap();
        assert_eq!(text, id);
    }
    slices.pop();
    plist(&slices);
    assert!(invoke()
        .unwrap_err()
        .to_string()
        .contains("Unexpected XCFramework slices"));
}

#[derive(clap::Args)]
struct SwiftFixture {
    #[arg(long)]
    source: std::path::PathBuf,
    #[arg(long)]
    base: String,
}

async fn check_swift_revision(
    ctx: foundation_tasks::TaskContext,
    args: SwiftFixture,
) -> TaskResult {
    let url = "https://example.invalid/release.zip";
    let original = "1".repeat(64);
    let archive = tempfile::NamedTempFile::new().unwrap();
    let bytes = b"archive fixture\r\n\x00raw bytes";
    std::fs::write(archive.path(), bytes).unwrap();
    let updated = tasks::stage::digest(archive.path()).await?;
    assert_eq!(updated, hex::encode(Sha256::digest(bytes)));
    let path = args.source.join("Package.swift");
    let before = std::fs::read_to_string(&path).unwrap();
    let (same, manifest) =
        tasks::swift_release_manifest(&ctx, &args.source, &args.base, url, &original).await?;
    assert_eq!(same, args.base);
    assert_eq!(manifest, before);
    let revision =
        tasks::swift_release_manifest(&ctx, &args.source, &args.base, url, &updated).await?;
    assert_ne!(revision.0, args.base);
    assert_eq!(revision.1, before.replace(&original, &updated));
    for autocrlf in ["false", "true"] {
        let temp = tempfile::tempdir().unwrap();
        ctx.exec(
            ProcessCommand::new("git")
                .args(["clone", "--quiet", "--config"])
                .arg(format!("core.autocrlf={autocrlf}"))
                .arg(&args.source)
                .arg(temp.path()),
        )
        .await?;
        let checkout = std::fs::read_to_string(temp.path().join("Package.swift")).unwrap();
        let expected = if autocrlf == "true" {
            before.replace('\n', "\r\n")
        } else {
            before.clone()
        };
        assert_eq!(checkout, expected);
        assert_eq!(
            tasks::swift_release_manifest(&ctx, temp.path(), &args.base, url, &original).await?,
            (args.base.clone(), before.clone())
        );
        assert_eq!(
            tasks::swift_release_manifest(&ctx, temp.path(), &args.base, url, &updated).await?,
            revision
        );
    }
    assert_eq!(std::fs::read_to_string(path).unwrap(), before);
    Ok(())
}

#[test]
fn swift_release_reproduces_the_checksum_commit_in_an_independent_clone() {
    use foundation_tasks::TaskSet;
    let marker = "EWE_NATIVE_SWIFT_FIXTURE";
    if std::env::var_os(marker).is_none() {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "tasks::swift_release_reproduces_the_checksum_commit_in_an_independent_clone",
            ])
            .env(marker, "1")
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let git = |args: &[&str]| {
        let output = std::process::Command::new("git")
            .current_dir(root)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "--quiet"]);
    git(&["config", "core.autocrlf", "false"]);
    let checksum = "1".repeat(64);
    std::fs::write(root.join("Package.swift"),format!(".binaryTarget(name: \"Archive\", url: \"https://example.invalid/release.zip\", checksum: \"{checksum}\")\n")).unwrap();
    git(&["add", "Package.swift"]);
    git(&[
        "-c",
        "user.name=Test",
        "-c",
        "user.email=test@example.invalid",
        "-c",
        "commit.gpgsign=false",
        "commit",
        "-qm",
        "fixture",
    ]);
    let base = git(&["rev-parse", "HEAD"]);
    let args = [
        "test",
        "task",
        "run",
        "swift",
        "--source",
        root.to_str().unwrap(),
        "--base",
        &base,
    ]
    .into_iter()
    .map(Into::into)
    .collect();
    let start = root.to_path_buf();
    let exit = foundation_tasks::run_entry("test", move |host| {
        Box::pin(async move {
            let ctx = host.context().clone();
            ctx.store(NativeBuildEnv::new(start));
            let mut runner = TaskRunner::new(ctx, args);
            let mut set = TaskSet::new("swift-fixture");
            set.add(
                "swift",
                "Check the Swift release revision",
                check_swift_revision,
            )?;
            runner.register(set)?;
            runner.run().await
        })
    });
    assert_eq!(exit, std::process::ExitCode::SUCCESS);
    assert_eq!(git(&["status", "--porcelain"]), "");
}

#[test]
fn sync_checks_nested_files_and_replaces_the_owned_tree() {
    #[derive(clap::Args)]
    struct Check {
        #[arg(long)]
        check: bool,
    }
    let tmp = tempfile::tempdir().unwrap();
    let run = |check| {
        let root = tmp.path().to_owned();
        let ctx = Ctx::host();
        ctx.store(
            NativeBuildEnv::new(root.clone())
                .with_host_directories(root.as_os_str().into(), root.join("locks")),
        );
        let mut args = vec!["sync", "task", "run", "copy"];
        if check {
            args.push("--check");
        }
        let mut runner = TaskRunner::new(ctx, args.into_iter().map(Into::into).collect());
        let mut set = foundation_tasks::TaskSet::new("sync");
        set.add("copy", "Sync fixture files", move |ctx, args: Check| {
            let dir = root.clone();
            async move {
                tasks::sync::sync(
                    &ctx,
                    &dir,
                    Path::new("source"),
                    Path::new("destination"),
                    args.check,
                )
                .await
            }
        })
        .unwrap();
        runner.register(set).unwrap();
        futures_lite::future::block_on(runner.run())
    };
    let source = tmp.path().join("source");
    let destination = tmp.path().join("destination");
    std::fs::create_dir_all(source.join("nested")).unwrap();
    std::fs::write(source.join("nested/one"), "first").unwrap();
    run(false).unwrap();
    run(true).unwrap();
    std::fs::write(destination.join("extra"), "old").unwrap();
    std::fs::write(source.join("nested/one"), "second").unwrap();
    assert!(run(true).is_err());
    assert_eq!(
        std::fs::read_to_string(destination.join("nested/one")).unwrap(),
        "first"
    );
    run(false).unwrap();
    run(true).unwrap();
    assert!(!destination.join("extra").exists());
    assert_eq!(
        std::fs::read_to_string(destination.join("nested/one")).unwrap(),
        "second"
    );
}

struct WindowTimer(Arc<foundation_core::valtron::SimulatedClock>);

impl foundation_context::env::Timer for WindowTimer {
    fn sleep_until(
        &self,
        ctx: Ctx,
        deadline: foundation_context::Instant,
    ) -> foundation_context::env::TimerFuture {
        self.0
            .advance(deadline.saturating_duration_since(ctx.clock().now()));
        Box::pin(async {})
    }
}

struct LaunchReport {
    status: &'static str,
    focus: &'static str,
    pending: std::sync::atomic::AtomicBool,
}

impl TaskProcess for LaunchReport {
    fn run(
        &self,
        cmd: ProcessCommand,
        out: Arc<dyn TaskOutput>,
        _: Cancellation,
    ) -> BoxFuture<'_, TaskResult> {
        Box::pin(async move {
            let args: Vec<_> = cmd.args.iter().map(|s| s.to_str().unwrap()).collect();
            let report = match &args[..] {
                ["-s", "phone", "install", "-r", "test.apk"] => "",
                ["-s", "phone", "shell", "am", "start", "-W", "-n", "example.app/.Main"] => {
                    self.status
                }
                ["-s", "phone", "shell", "dumpsys window | grep mCurrentFocus="] => {
                    if self
                        .pending
                        .swap(false, std::sync::atomic::Ordering::Relaxed)
                    {
                        "mCurrentFocus=null"
                    } else {
                        self.focus
                    }
                }
                _ => panic!("unexpected Android command {args:?}"),
            };
            out.write(OutputStream::Stdout, report.as_bytes())
                .await
                .map_err(TaskError::operation)
        })
    }
}

#[test]
fn android_timeout_requires_the_requested_window_to_have_focus() {
    use foundation_tasks::TaskSet;
    use foundation_ui_project::application::Target;
    for (status, focus, success) in [
        (
            "Status: ok",
            "mCurrentFocus=Window{1 u0 example.app/example.app.Main}",
            true,
        ),
        (
            "Status: ok",
            "mCurrentFocus=Window{1 u0 other.app/other.app.Main}",
            false,
        ),
        (
            "Status: timeout",
            "  mCurrentFocus=Window{1 u0 example.app/example.app.Main}",
            true,
        ),
        (
            "Status: timeout",
            "mCurrentFocus=Window{1 u0 example.app/example.app.MainOther}",
            false,
        ),
        ("Status: timeout", "mCurrentFocus=null", false),
        (
            "Error: Activity does not exist",
            "mCurrentFocus=Window{1 u0 example.app/example.app.Main}",
            false,
        ),
    ] {
        let clock = Arc::new(foundation_core::valtron::SimulatedClock::new(
            std::time::Duration::ZERO,
        ));
        let ctx = Ctx::fixed(clock.clone());
        ctx.store(foundation_context::env::Env::new(
            Arc::new(WindowTimer(clock)),
            Arc::new(foundation_context::env::SeededEntropy::new(1)),
            Arc::new(foundation_context::env::CounterSource::new(0)),
        ));
        ctx.store(NativeBuildEnv::new(".".into()).with_window_wait(
            if success {
                std::time::Duration::from_secs(2)
            } else {
                std::time::Duration::ZERO
            },
            std::time::Duration::from_millis(1),
        ));
        ctx.store(TaskEnv {
            process: Arc::new(LaunchReport {
                status,
                focus,
                pending: std::sync::atomic::AtomicBool::new(success),
            }),
            output: Arc::new(Capture::default()),
            cancellation: Cancellation::new(),
        });
        let mut tasks = TaskSet::new("test");
        tasks
            .add_command(
                "launch",
                "Launch the application",
                clap::Command::new("launch"),
                |ctx, _| async move {
                    tasks::project::launch(
                        &ctx,
                        Target::Android,
                        "phone",
                        "example.app",
                        ".Main",
                        Path::new("test.apk"),
                    )
                    .await
                },
            )
            .unwrap();
        let mut runner = TaskRunner::new(
            ctx,
            ["test", "task", "run", "launch"].map(Into::into).into(),
        );
        runner.register(tasks).unwrap();
        let result = futures_lite::future::block_on(runner.run());
        assert_eq!(result.is_ok(), success, "{status} {focus}: {result:?}");
    }
}

#[test]
fn public_starter_tasks_register_once_and_parse_existing_options() {
    let mut runner = TaskRunner::new(Ctx::host(), vec!["native-task".into()]);
    runner.register(tasks::release_set().unwrap()).unwrap();
    let command = runner.root_command();
    let named = command
        .find_subcommand("task")
        .and_then(|task| task.find_subcommand("run"))
        .expect("task run commands");
    for (name, option) in [
        ("native:release:test-ios-starter", "local-package"),
        ("native:release:test-android-starter", "maven"),
    ] {
        let mut found = named
            .get_subcommands()
            .filter(|child| child.get_name() == name);
        let child = found.next().expect("public starter task");
        assert!(found.next().is_none());
        assert!(child
            .get_arguments()
            .any(|arg| arg.get_long() == Some(option)));
        assert!(child
            .get_arguments()
            .any(|arg| arg.get_long() == Some("candidate")));
    }
}

#[test]
fn native_starter_dispatch_checks_hosts_without_the_todo_runner() {
    let root = android_root();
    for (name, expected) in [
        ("native:release:test-android-starter", "Set ANDROID_HOME"),
        (
            "native:release:test-ios-starter",
            if cfg!(target_os = "macos") {
                "starter-check.toml"
            } else {
                "requires macOS and Xcode"
            },
        ),
    ] {
        let process = Arc::new(FakeProcess::default());
        let error = command(
            root.path(),
            &["native-task", "task", "run", name],
            Arc::clone(&process),
            Arc::new(Capture::default()),
        )
        .expect_err("task must report the missing host or fixture");
        assert!(error.to_string().contains(expected), "{error}");
        assert!(process.0.lock().unwrap().is_empty());
    }
}

#[derive(Default)]
struct StarterProcess {
    operations: Mutex<Vec<&'static str>>,
    candidate: bool,
}

impl TaskProcess for StarterProcess {
    fn run(
        &self,
        command: ProcessCommand,
        output: Arc<dyn TaskOutput>,
        cancel: Cancellation,
    ) -> BoxFuture<'_, TaskResult> {
        Box::pin(async move {
            let program = Path::new(&command.program).file_stem().unwrap();
            let args = command
                .args
                .iter()
                .map(|arg| arg.to_str().unwrap())
                .collect::<Vec<_>>();
            if program == "fixture-server" {
                self.operations.lock().unwrap().push("server");
                output
                    .write(OutputStream::Stdout, b"Open http://127.0.0.1:48123/\n")
                    .await
                    .map_err(TaskError::operation)?;
                cancel.cancelled().await;
                self.operations.lock().unwrap().push("server-stop");
                return Err(TaskError::Cancelled);
            }
            let mut reply = String::new();
            {
                let mut operations = self.operations.lock().unwrap();
                match (program.to_str().unwrap(), args.as_slice()) {
                    ("rsync", _) => operations.push("copy"),
                    ("git", ["ls-remote", ..]) => {
                        assert!(self.candidate);
                        operations.push("tags");
                        reply = concat!(
                            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\trefs/tags/native-ui-v0.1.5\n",
                            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\trefs/tags/0.1.5\n",
                        )
                        .into();
                    }
                    ("gradlew", _) => {
                        assert_eq!(
                            args.iter().any(|arg| arg.starts_with("-PeweRepository=")),
                            !self.candidate,
                        );
                        let version = if self.candidate { "0.1.5" } else { "0.1.2" };
                        assert!(args.contains(&format!("-PeweVersion={version}").as_str()));
                        operations.push("gradle");
                    }
                    ("fixture-seed", ["task", "run", "seed", "http://127.0.0.1:48123"]) => {
                        assert!(!operations.contains(&"refresh"));
                        operations.push("seed");
                    }
                    ("adb", ["-s", "test-device", "reverse", "tcp:48123", "tcp:48123"]) => {
                        operations.push("reverse");
                    }
                    ("adb", ["-s", "test-device", "reverse", "--remove", "tcp:48123"]) => {
                        operations.push("reverse-remove");
                    }
                    ("adb", ["-s", "test-device", "install", "-r", _]) => {
                        operations.push("install");
                    }
                    (
                        "adb",
                        ["-s", "test-device", "shell", "am", "start", "-n", "ewe.starter/.MainActivity", "--es", "server", "http://127.0.0.1:48123"],
                    ) => operations.push("launch"),
                    (
                        "adb",
                        ["-s", "test-device", "shell", "uiautomator", "dump", "/sdcard/ewe-screen.xml"],
                    ) => {
                        operations.push("report-dump");
                        reply = "/sdcard/ewe-screen.xml".into();
                    }
                    (
                        "adb",
                        ["-s", "test-device", "shell", "rm", "-f", "/sdcard/ewe-screen.xml"],
                    ) => {
                        operations.push("report-remove");
                    }
                    ("adb", ["-s", "test-device", "shell", "input", "tap", "5", "5"]) => {
                        assert!(operations.contains(&"seed"));
                        operations.push("refresh");
                    }
                    ("adb", ["-s", "test-device", "shell", "cat", "/sdcard/ewe-screen.xml"]) => {
                        let refreshed = operations.contains(&"refresh");
                        let count = if refreshed { "1" } else { "0" };
                        operations.push(if refreshed { "one" } else { "zero" });
                        for label in [count, "Open todos", "Refresh"] {
                            write!(
                                reply,
                                r#"<node package="ewe.starter" class="android.widget.TextView" text="{label}" bounds="[0,0][10,10]"/>"#
                            )
                            .unwrap();
                        }
                    }
                    _ => panic!(
                        "unexpected starter command: {} {args:?}",
                        program.to_string_lossy()
                    ),
                }
            };
            if !reply.is_empty() {
                output
                    .write(OutputStream::Stdout, reply.as_bytes())
                    .await
                    .map_err(TaskError::operation)?;
            }
            Ok(())
        })
    }
}

#[test]
fn android_starter_uses_the_server_seed_and_device_without_todo_tasks() {
    run_android_starter(false);
}

#[test]
fn android_public_starter_uses_the_signed_release_version() {
    run_android_starter(true);
}

fn run_android_starter(candidate: bool) {
    let root = android_root();
    let fixture = root
        .path()
        .join("backends/foundation_ui_native/examples/mobile_starter");
    std::fs::create_dir_all(&fixture).unwrap();
    std::fs::write(
        fixture.join("starter-check.toml"),
        include_str!("../examples/mobile_starter/starter-check.toml"),
    )
    .unwrap();
    std::fs::write(
        root.path().join("release/native-ui.toml"),
        include_str!("../../../release/native-ui.toml"),
    )
    .unwrap();
    std::fs::create_dir(root.path().join("maven")).unwrap();
    write_signed_release_fixture(&root.path().join("signed"));
    let clock = foundation_core::valtron::SimulatedClock::new(std::time::Duration::ZERO);
    let ctx = Ctx::fixed(Arc::new(clock));
    foundation_core::env::install(&ctx, |ctx| foundation_core::env::simulated(ctx, 0))
        .expect("install simulated effects");
    let mut env = NativeBuildEnv::new(root.path().into());
    env.devices = env
        .devices
        .with_value("ANDROID_HOME", root.path().join("sdk"))
        .with_value("EWE_ANDROID_SERIAL", "test-device")
        .with_value("EWE_TODO_BIN", "fixture-server")
        .with_value("EWE_TODO_SEED_BIN", "fixture-seed");
    ctx.store(env);
    let process = Arc::new(StarterProcess {
        candidate,
        ..StarterProcess::default()
    });
    ctx.store(TaskEnv {
        process: process.clone(),
        output: Arc::new(Capture::default()),
        cancellation: Cancellation::new(),
    });
    let argv = [
        "native-task",
        "task",
        "run",
        "native:release:test-android-starter",
        if candidate { "--candidate" } else { "--maven" },
        if candidate { "signed" } else { "maven" },
    ];
    let mut runner = TaskRunner::new(ctx, argv.iter().map(Into::into).collect());
    runner.register(tasks::release_set().unwrap()).unwrap();
    futures_lite::future::block_on(runner.run()).unwrap();
    let seen = process.operations.lock().unwrap();
    let actions = if candidate {
        assert_eq!(seen.first(), Some(&"tags"));
        &seen[1..]
    } else {
        &seen[..]
    };
    assert_eq!(
        actions,
        [
            "copy",
            "gradle",
            "server",
            "reverse",
            "install",
            "launch",
            "report-dump",
            "zero",
            "report-remove",
            "seed",
            "report-dump",
            "zero",
            "report-remove",
            "refresh",
            "report-dump",
            "one",
            "report-remove",
            "reverse-remove",
            "server-stop",
        ]
    );
}
