use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

use foundation_context::Ctx;
use foundation_tasks::{
    Cancellation, ProcessCommand, TaskContext, TaskEnv, TaskError, TaskOutput, TaskProcess,
    TaskResult,
};
use foundation_ui_native::tasks::{
    device::ios::{destination_id, Simulator},
    NativeBuildEnv,
};
use futures_util::future::BoxFuture;

struct SimulatorProcess {
    stopped: Arc<AtomicBool>,
}

impl TaskProcess for SimulatorProcess {
    fn run(
        &self,
        _command: ProcessCommand,
        _output: Arc<dyn TaskOutput>,
        cancellation: Cancellation,
    ) -> BoxFuture<'_, TaskResult> {
        let stopped = Arc::clone(&self.stopped);
        Box::pin(async move {
            cancellation.cancelled().await;
            stopped.store(true, Ordering::Release);
            Err(TaskError::Cancelled)
        })
    }
}

#[test]
fn simulator_destination_requires_a_nonempty_identifier() {
    assert!(matches!(
        destination_id("platform=iOS Simulator,id=SIM-123,name=iPhone"),
        Ok("SIM-123")
    ));
    assert!(destination_id("platform=iOS Simulator,name=iPhone").is_err());
    assert!(destination_id("platform=iOS Simulator,id=").is_err());
}

#[foundation_core::valtron::valtron_test]
async fn observation_failure_stops_the_simulator_process() {
    let host = Ctx::host();
    foundation_core::env::install(&host, foundation_core::env::system).unwrap();
    host.store(NativeBuildEnv::new(".".into()));
    let stopped = Arc::new(AtomicBool::new(false));
    let output = TaskEnv::native(&host).output;
    host.store(TaskEnv {
        process: Arc::new(SimulatorProcess {
            stopped: Arc::clone(&stopped),
        }),
        output,
        cancellation: Cancellation::new(),
    });
    let simulator = Simulator::new(TaskContext::new(host), "platform=iOS Simulator,id=SIM-123");
    let result = simulator
        .supervise(ProcessCommand::new("xcodebuild"), async {
            Err(TaskError::operation("observation failed"))
        })
        .await;
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("observation failed"));
    assert!(stopped.load(Ordering::Acquire));
}

#[cfg(all(feature = "test-infrastructure", target_os = "macos"))]
#[foundation_core::valtron::valtron_test]
async fn simulator_mailbox_reports_invalid_observations_and_returns_typed_values() {
    use foundation_netio::{default_http_client, PreparedRequestBuilder};
    use foundation_ui_native::infrastructure::testing::ios::Mailbox;

    let host = Ctx::host();
    foundation_core::env::install(&host, foundation_core::env::system).unwrap();
    let stopped = Arc::new(AtomicBool::new(false));
    host.store(TaskEnv {
        process: Arc::new(SimulatorProcess { stopped }),
        output: TaskEnv::native(&host).output,
        cancellation: Cancellation::new(),
    });
    let simulator = Simulator::new(TaskContext::new(host), "platform=iOS Simulator,id=test");
    let mailbox = Mailbox::<String>::default();
    let address = mailbox.address();
    let mut session = mailbox.start(simulator, ProcessCommand::new("simulator-test"));
    let result = futures_lite::future::zip(session.request("measure"), async {
        let client = default_http_client();
        for (path, expected) in [
            ("/unknown", 404),
            ("/observed-invalid", 400),
            ("/observed-test/zz", 400),
            ("/next", 200),
            ("/observed-test/226f6b22", 200),
            ("/finished", 200),
        ] {
            let request = PreparedRequestBuilder::get(&format!("{address}{path}"))
                .unwrap()
                .build();
            let reply = client.send_async(request).await.unwrap();
            assert_eq!(reply.get_status().into_usize(), expected);
        }
    })
    .await;
    assert_eq!(result.0.unwrap(), "ok");
}

#[cfg(all(feature = "test-infrastructure", target_os = "macos"))]
#[foundation_core::valtron::valtron_test]
async fn simulator_finish_exports_only_requested_captures_after_success() {
    use std::{path::Path, sync::Mutex};

    use foundation_ui_native::infrastructure::testing::ios::{AttachmentExport, Mailbox};

    struct XcodeProcess {
        commands: Arc<Mutex<Vec<ProcessCommand>>>,
        fail: Option<&'static str>,
    }

    impl TaskProcess for XcodeProcess {
        fn run(
            &self,
            command: ProcessCommand,
            _output: Arc<dyn TaskOutput>,
            _cancellation: Cancellation,
        ) -> BoxFuture<'_, TaskResult> {
            Box::pin(async move {
                let fails = self.fail.is_some_and(|program| command.program == program);
                self.commands.lock().unwrap().push(command);
                futures_lite::future::yield_now().await;
                if fails {
                    return Err(TaskError::operation("Xcode command failed"));
                }
                Ok(())
            })
        }
    }

    let scratch = tempfile::tempdir_in(".").unwrap();
    let bundle = scratch.path().join("Render.xcresult");
    for (case, request_export, fail, expected_commands) in [
        ("no-export", false, None, 1),
        ("success", true, None, 2),
        ("test-error", true, Some("xcodebuild"), 1),
        ("export-error", true, Some("xcrun"), 2),
    ] {
        let host = Ctx::host();
        foundation_core::env::install(&host, foundation_core::env::system).unwrap();
        host.store(NativeBuildEnv::from_workspace());
        let commands = Arc::new(Mutex::new(Vec::new()));
        host.store(TaskEnv {
            process: Arc::new(XcodeProcess {
                commands: Arc::clone(&commands),
                fail,
            }),
            output: TaskEnv::native(&host).output,
            cancellation: Cancellation::new(),
        });
        let simulator = Simulator::new(TaskContext::new(host), "platform=iOS Simulator,id=test");
        let command = simulator
            .test_command(
                Path::new("Fixture.xcodeproj"),
                "Fixture",
                "UITests/testFixture",
                scratch.path(),
                &bundle,
            )
            .unwrap();
        let directory = scratch.path().join(case);
        let session = Mailbox::<String>::default().start(simulator, command);
        let outcome = if request_export {
            session
                .finish_with_attachments(Some(AttachmentExport {
                    result_bundle: &bundle,
                    directory: &directory,
                    filter: "FixtureScreen*",
                }))
                .await
        } else {
            session.finish().await
        };
        if fail.is_some() {
            assert!(outcome
                .unwrap_err()
                .to_string()
                .contains("Xcode command failed"));
        } else {
            outcome.unwrap();
        }
        let commands = commands.lock().unwrap();
        assert_eq!(commands.len(), expected_commands, "{case}");
        assert_eq!(commands[0].program, "xcodebuild");
        assert_eq!(directory.is_dir(), expected_commands == 2, "{case}");
        if let [test, export] = commands.as_slice() {
            assert_eq!(export.program, "xcrun");
            assert_eq!(export.env, test.env);
            assert!(export.env.iter().any(|(key, _)| key == "DEVELOPER_DIR"));
            assert!(export.args.contains(&bundle.as_os_str().to_owned()));
            assert!(export.args.contains(&"FixtureScreen*".into()));
        }
    }
}
