use foundation_context::Ctx;
use foundation_tasks::{
    Cancellation, OutputStream, ProcessCommand, TaskEnv, TaskError, TaskOutput, TaskProcess,
    TaskResult, TaskRunner,
};
use foundation_ui_native::tasks::{self, NativeBuildEnv};
use futures_util::future::BoxFuture;
use std::{
    io,
    path::Path,
    sync::{Arc, Mutex},
};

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

#[derive(Default)]
struct FakeProcess(Mutex<Vec<ProcessCommand>>, bool);

impl TaskProcess for FakeProcess {
    fn run(
        &self,
        command: ProcessCommand,
        output: Arc<dyn TaskOutput>,
        _: Cancellation,
    ) -> BoxFuture<'_, TaskResult> {
        Box::pin(async move {
            if self.1 {
                if command.program == "mise" && command.args.first().is_some_and(|arg| arg == "env")
                {
                    output.write(OutputStream::Stdout, br#"{"PATH":"/tools","ANDROID_HOME":"/android home","ANDROID_NDK":"123"}"#)
                        .await.map_err(TaskError::operation)?;
                }
                if command.program == "cargo" {
                    assert!(!command.args.iter().any(|flag| flag == "-o"));
                    let first = command
                        .args
                        .first()
                        .map(|arg| arg.to_string_lossy().into_owned());
                    if first.as_deref() == Some("metadata") {
                        let root = command.cwd.as_ref().expect("Cargo directory");
                        let event = serde_json::json!({"target_directory": root});
                        output
                            .write(OutputStream::Stdout, event.to_string().as_bytes())
                            .await
                            .map_err(TaskError::operation)?;
                    } else if first.as_deref() == Some("ndk-env") {
                        // Cargo NDK reports the toolchain environment that the
                        // direct Cargo build uses.
                        output
                            .write(
                                OutputStream::Stdout,
                                br#"{
                                    "PATH": "/tools",
                                    "CLANG_PATH": "/ndk/llvm/bin/clang",
                                    "CFLAGS_aarch64-linux-android": "--target=aarch64-linux-android26",
                                    "CFLAGS_x86_64-linux-android": "--target=x86_64-linux-android26"
                                }"#,
                            )
                            .await
                            .map_err(TaskError::operation)?;
                    } else {
                        let after = |flag| {
                            command
                                .args
                                .iter()
                                .skip_while(|arg| *arg != flag)
                                .nth(1)
                                .expect("Cargo argument")
                        };
                        assert!(!command.args.iter().any(|flag| flag == "--target-dir"));
                        let directory = command.cwd.as_ref().expect("Cargo directory");
                        let package = after("-p").to_string_lossy().into_owned();
                        let triple = after("--target").to_string_lossy().into_owned();
                        let release = directory.join(&triple).join("release");
                        std::fs::create_dir_all(&release).map_err(TaskError::operation)?;
                        let artifact = release.join(format!("lib{package}.so"));
                        std::fs::write(&artifact, package.as_bytes())
                            .map_err(TaskError::operation)?;
                        // Cargo names each artifact in its JSON messages.
                        let event = serde_json::json!({
                            "reason": "compiler-artifact",
                            "target": { "name": package },
                            "filenames": [artifact],
                        });
                        output
                            .write(OutputStream::Stdout, format!("{event}\n").as_bytes())
                            .await
                            .map_err(TaskError::operation)?;
                    }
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
    ctx.store(
        NativeBuildEnv::new(root.into())
            .with_host_directories(root.as_os_str().to_owned(), root.join("temporary files")),
    );
    ctx.store(TaskEnv {
        process,
        output,
        cancellation: Cancellation::new(),
    });
    let mut runner = TaskRunner::new(ctx, argv.iter().map(Into::into).collect());
    let mut set = tasks::release_set()?;
    ui_todo_tasks::compatibility(&mut set)?;
    runner.register(set)?;
    futures_lite::future::block_on(runner.run())
}

#[test]
fn android_build_installs_two_abis_for_the_binding_and_todo() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("workspace with spaces");
    std::fs::create_dir_all(root.join("release")).unwrap();
    std::fs::create_dir_all(root.join("temporary files")).unwrap();
    std::fs::write(root.join("release/native-ui.toml"), "").unwrap();
    std::fs::write(root.join("Cargo.toml"), "").unwrap();
    let process = Arc::new(FakeProcess(Mutex::default(), true));
    command(
        &root,
        &[
            "native-task",
            "task",
            "run",
            "native:build-android",
            "--with-todo",
        ],
        process.clone(),
        Arc::new(Capture::default()),
    )
    .unwrap();
    let calls = process.0.lock().unwrap();
    let builds = calls
        .iter()
        .filter(|call| {
            call.program == "cargo"
                && call
                    .args
                    .first()
                    .is_some_and(|arg| arg.to_string_lossy() == "build")
        })
        .collect::<Vec<_>>();
    assert_eq!(builds.len(), 4, "two libraries for two architectures");
    let ndk = Path::new("/android home").join("ndk/123");
    for call in &builds {
        assert_eq!(call.args.iter().filter(|arg| *arg == "--lib").count(), 1);
        assert!(call.env.iter().any(|(key, value)| {
            key == "ANDROID_NDK_HOME"
                && value
                    .as_ref()
                    .is_some_and(|value| Path::new(value).components().eq(ndk.components()))
        }));
    }
    let todo = builds
        .iter()
        .filter(|call| call.args.iter().any(|arg| arg == "--no-default-features"))
        .count();
    assert_eq!(todo, 2, "the Todo library for two architectures");
    for abi in ["arm64-v8a", "x86_64"] {
        assert_eq!(
            std::fs::read(
                root.join("mobile/android/binding/src/main/jniLibs")
                    .join(abi)
                    .join("libfoundation_ui_native.so")
            )
            .unwrap(),
            b"foundation_ui_native"
        );
        for app in ["todo_server", "todo_on_device"] {
            assert_eq!(
                std::fs::read(
                    root.join("backends/foundation_ui_native/examples/ui_todo/android")
                        .join(app)
                        .join("app/src/main/jniLibs")
                        .join(abi)
                        .join("libui_todo.so")
                )
                .unwrap(),
                b"ui_todo"
            );
        }
    }
}

#[test]
fn todo_runner_preserves_both_starter_aliases() {
    let mut runner = TaskRunner::new(Ctx::host(), vec!["ui_todo_tasks".into()]);
    runner.register(ui_todo_tasks::set().unwrap()).unwrap();
    let command = runner.root_command();
    let commands = command
        .find_subcommand("task")
        .unwrap()
        .find_subcommand("run")
        .unwrap();
    for (name, option) in [
        ("todo:test-ios-starter", "local-package"),
        ("todo:test-android-starter", "maven"),
    ] {
        let mut found = commands
            .get_subcommands()
            .filter(|task| task.get_name() == name);
        let task = found.next().expect("starter alias");
        assert!(found.next().is_none());
        assert!(task
            .get_arguments()
            .any(|argument| argument.get_long() == Some(option)));
    }
}
