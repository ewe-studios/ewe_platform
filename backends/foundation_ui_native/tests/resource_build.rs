//! Check resource preparation before native packaging.

use foundation_context::Ctx;
use foundation_tasks::{
    Cancellation, OutputStream, ProcessCommand, TaskEnv, TaskOutput, TaskProcess, TaskResult,
    TaskRunner, TaskSet,
};
use foundation_ui_native::tasks::{project, NativeBuildEnv};
use foundation_ui_project::application::{Application, Host, Target};
use futures_util::future::BoxFuture;
use std::{ffi::OsStr, fs, io, path::PathBuf, sync::Arc};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Preparation {
    Prepared,
    Legacy,
    MissingReceipt,
}

struct Tools {
    ios: PathBuf,
    resolved: PathBuf,
    preparation: Preparation,
}

impl TaskOutput for Tools {
    fn write<'a>(&'a self, _: OutputStream, _: &'a [u8]) -> BoxFuture<'a, io::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn flush(&self) -> BoxFuture<'_, io::Result<()>> {
        Box::pin(async { Ok(()) })
    }
}

impl TaskProcess for Tools {
    fn run(
        &self,
        cmd: ProcessCommand,
        _: Arc<dyn TaskOutput>,
        _: Cancellation,
    ) -> BoxFuture<'_, TaskResult> {
        Box::pin(async move {
            let env = |name: &str| {
                cmd.env
                    .iter()
                    .find(|(key, _)| key == name)
                    .and_then(|(_, value)| value.as_deref())
            };
            if cmd.program == "cargo" {
                assert!(self.preparation != Preparation::Legacy);
                assert!(!self.resolved.exists());
                assert_eq!(env("EWE_RESOURCE_TARGET").unwrap(), "apple");
                assert_eq!(env("EWE_RESOURCE_PAYLOAD").unwrap(), "EweResources");
                let receipt = PathBuf::from(env("EWE_RESOURCE_RECEIPT").unwrap());
                fs::create_dir_all(&self.resolved).unwrap();
                fs::write(self.resolved.join("sample.txt"), b"prepared bytes").unwrap();
                if self.preparation == Preparation::Prepared {
                    fs::write(receipt, self.resolved.to_str().unwrap()).unwrap();
                }
            } else {
                assert_eq!(cmd.program, "xcodebuild");
                assert!(cmd
                    .args
                    .windows(2)
                    .any(|args| args == ["-scmProvider", "system"]));
                assert_eq!(env("GIT_CONFIG_COUNT"), Some(OsStr::new("4")));
                assert_eq!(
                    env("GIT_CONFIG_KEY_0"),
                    Some(OsStr::new("submodule.tools/emsdk.update"))
                );
                assert_eq!(env("GIT_CONFIG_VALUE_0"), Some(OsStr::new("none")));
                let path = env("EWE_PREPARED_RESOURCE_DIRECTORY");
                match self.preparation {
                    Preparation::Prepared => {
                        assert_eq!(PathBuf::from(path.unwrap()), self.resolved);
                    }
                    Preparation::Legacy => assert!(path.is_none()),
                    Preparation::MissingReceipt => panic!("Started Xcode without a receipt"),
                }
                let output = self
                    .ios
                    .join("build/Build/Products/Debug-iphonesimulator/Grove.app");
                fs::create_dir_all(&output).unwrap();
                fs::write(output.join("Info.plist"), b"plist").unwrap();
                if self.preparation == Preparation::Prepared {
                    fs::copy(self.resolved.join("sample.txt"), output.join("sample.txt")).unwrap();
                }
            }
            Ok(())
        })
    }
}

fn build(preparation: Preparation) -> TaskResult {
    let root = tempfile::tempdir().unwrap();
    let app = Application::new(
        "Grove".into(),
        [Target::Ios].into(),
        Some("example.grove".into()),
        Host::Server,
    )
    .unwrap();
    let path = app.generate(root.path()).unwrap();
    if preparation == Preparation::Legacy {
        let manifest = path.join("ewe-ui.toml");
        let data = fs::read_to_string(&manifest).unwrap();
        fs::write(
            manifest,
            data.replace("native_resource_handoff = true\n", ""),
        )
        .unwrap();
    }
    let tools = Arc::new(Tools {
        ios: path.join("ios"),
        resolved: path.join("custom placement"),
        preparation,
    });

    let ctx = Ctx::host();
    ctx.store(NativeBuildEnv::new(path.clone()));
    ctx.store(TaskEnv {
        process: tools.clone(),
        output: tools,
        cancellation: Cancellation::new(),
    });
    let mut tasks = TaskSet::new("test");
    tasks
        .add_command(
            "build",
            "Build the application",
            clap::Command::new("build"),
            move |ctx, _| {
                let root = path.clone();
                async move {
                    let app = Application::load(&root).unwrap();
                    let output =
                        project::build(&ctx, &root, &app, Target::Ios, false, None).await?;
                    assert!(output.join("Info.plist").is_file());
                    if preparation == Preparation::Prepared {
                        assert_eq!(
                            fs::read(output.join("sample.txt")).unwrap(),
                            b"prepared bytes"
                        );
                    }
                    Ok(())
                }
            },
        )
        .unwrap();
    let mut runner = TaskRunner::new(ctx, ["test", "task", "run", "build"].map(Into::into).into());
    runner.register(tasks).unwrap();
    futures_lite::future::block_on(runner.run())
}

#[test]
fn apple_build_prepares_resources_and_passes_the_resolved_directory() {
    build(Preparation::Prepared).unwrap();
}

#[test]
fn previous_project_leaves_resource_preparation_to_xcode() {
    build(Preparation::Legacy).unwrap();
}

#[test]
fn current_project_fails_before_xcode_if_the_receipt_is_missing() {
    let error = build(Preparation::MissingReceipt).unwrap_err();
    assert!(error.to_string().contains("payload-path"), "{error}");
}
