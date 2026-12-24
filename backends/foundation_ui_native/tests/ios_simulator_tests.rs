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

struct AttachmentExportProcess {
    attachments: Vec<(&'static str, &'static str, Vec<u8>)>,
    filters: Arc<std::sync::Mutex<Vec<String>>>,
}

impl TaskProcess for AttachmentExportProcess {
    fn run(
        &self,
        command: ProcessCommand,
        _output: Arc<dyn TaskOutput>,
        _cancellation: Cancellation,
    ) -> BoxFuture<'_, TaskResult> {
        let attachments = self.attachments.clone();
        let filters = Arc::clone(&self.filters);
        Box::pin(async move {
            let output_dir = command
                .args
                .windows(2)
                .find_map(|pair| {
                    (pair[0] == "--output-path").then(|| std::path::PathBuf::from(&pair[1]))
                })
                .ok_or_else(|| TaskError::operation("Missing --output-path argument"))?;
            let filter = command
                .args
                .windows(2)
                .find_map(|pair| {
                    (pair[0] == "--filter").then(|| pair[1].to_string_lossy().into_owned())
                })
                .ok_or_else(|| TaskError::operation("Missing --filter argument"))?;
            filters.lock().unwrap().push(filter.clone());
            std::fs::write(output_dir.join("manifest.json"), b"{}")
                .map_err(TaskError::operation)?;
            for (expected_filter, file_name, bytes) in attachments {
                if filter == expected_filter {
                    std::fs::write(output_dir.join(file_name), bytes)
                        .map_err(TaskError::operation)?;
                }
            }
            Ok(())
        })
    }
}

fn minimal_png_bytes(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    let image = image::RgbaImage::new(width, height);
    image
        .write_to(
            &mut std::io::Cursor::new(&mut bytes),
            image::ImageFormat::Png,
        )
        .expect("Encode test PNG capture");
    bytes
}

#[foundation_core::valtron::valtron_test]
async fn simulator_export_named_attachments_retains_json_reports_and_images() {
    let scratch = tempfile::tempdir_in(".").unwrap();
    let staging = scratch.path().join("staging");
    let output = scratch.path().join("output");
    let bundle = scratch.path().join("Render.xcresult");

    let initial_report = br#"{"elements":{"local-hello":{"bounds":{"height":24.0,"width":80.0,"x":16.0,"y":80.0},"text":"hello"},"shared-hello":{"bounds":{"height":24.0,"width":220.0,"x":16.0,"y":120.0},"text":"hello from the server"}},"window":"FrameHost:0"}"#.to_vec();
    let updated_report = br#"{"elements":{"local-hello":{"bounds":{"height":24.0,"width":80.0,"x":16.0,"y":80.0},"text":"hello"},"shared-hello":{"bounds":{"height":24.0,"width":240.0,"x":16.0,"y":120.0},"text":"hello from the live stream"}},"window":"FrameHost:0"}"#.to_vec();
    let png = minimal_png_bytes(4, 6);

    let filters = Arc::new(std::sync::Mutex::new(Vec::new()));
    let host = Ctx::host();
    foundation_core::env::install(&host, foundation_core::env::system).unwrap();
    host.store(NativeBuildEnv::from_workspace());
    host.store(TaskEnv {
        process: Arc::new(AttachmentExportProcess {
            attachments: vec![
                (
                    "EweServerInitialScreen_*.png",
                    "EweServerInitialScreen_1_ABC.png",
                    png.clone(),
                ),
                (
                    "EweInspectionEweServerInitial*",
                    "EweInspectionEweServerInitial_1_DEF.json",
                    initial_report.clone(),
                ),
                (
                    "EweServerUpdatedScreen_*.png",
                    "EweServerUpdatedScreen_1_GHI.png",
                    png.clone(),
                ),
                (
                    "EweInspectionEweServerUpdated*",
                    "EweInspectionEweServerUpdated_1_JKL.json",
                    updated_report.clone(),
                ),
            ],
            filters: Arc::clone(&filters),
        }),
        output: TaskEnv::native(&host).output,
        cancellation: Cancellation::new(),
    });

    let simulator = Simulator::new(TaskContext::new(host), "platform=iOS Simulator,id=test");
    let retained = simulator
        .export_named_attachments(
            &staging,
            &bundle,
            &output,
            &[
                ("server-ios-initial.png", "EweServerInitialScreen_*.png"),
                ("server-ios-initial.json", "EweInspectionEweServerInitial*"),
                ("server-ios-updated.png", "EweServerUpdatedScreen_*.png"),
                ("server-ios-updated.json", "EweInspectionEweServerUpdated*"),
            ],
        )
        .await
        .expect("Export all selected-window screenshots and reports");

    assert_eq!(retained.len(), 4);
    assert_eq!(
        *filters.lock().unwrap(),
        vec![
            "EweServerInitialScreen_*.png",
            "EweInspectionEweServerInitial*",
            "EweServerUpdatedScreen_*.png",
            "EweInspectionEweServerUpdated*",
        ]
    );
    assert_eq!(
        std::fs::read(output.join("server-ios-initial.png")).unwrap(),
        png
    );
    assert_eq!(
        std::fs::read(output.join("server-ios-initial.json")).unwrap(),
        initial_report
    );
    assert_eq!(
        std::fs::read(output.join("server-ios-updated.png")).unwrap(),
        png
    );
    assert_eq!(
        std::fs::read(output.join("server-ios-updated.json")).unwrap(),
        updated_report
    );

    #[cfg(feature = "window-inspection-tests")]
    {
        use foundation_inspect::window::{CaptureScope, CoordinateSpace, Fact, WindowSource};
        use foundation_mobile::inspection::Device;

        let read_phase = |phase: &str| {
            let report = std::fs::File::open(output.join(format!("{phase}.json"))).unwrap();
            let mut capture = std::fs::File::open(output.join(format!("{phase}.png"))).unwrap();
            Device::Ios
                .read_window(
                    "hello",
                    &["shared-hello"],
                    std::io::BufReader::new(report),
                    Some(&mut capture),
                )
                .unwrap()
        };
        let before = read_phase("server-ios-initial");
        let after = read_phase("server-ios-updated");
        assert_eq!(before.window, "FrameHost:0");
        assert_eq!(before.window, after.window);
        assert_eq!(before.source, WindowSource::Ios);
        assert_eq!(before.coordinates, CoordinateSpace::ScreenPoints);
        assert_eq!(
            before.elements["shared-hello"].text,
            Fact::Measured("hello from the server".into())
        );
        assert_eq!(
            after.elements["shared-hello"].text,
            Fact::Measured("hello from the live stream".into())
        );
        let Fact::Measured(capture) = before.capture else {
            panic!("Expected measured capture metadata");
        };
        assert_eq!(capture.scope, CaptureScope::SelectedWindow);
        assert_eq!((capture.width, capture.height), (4, 6));
    }
}

#[foundation_core::valtron::valtron_test]
async fn simulator_export_named_attachments_fails_when_required_report_is_missing() {
    let scratch = tempfile::tempdir_in(".").unwrap();
    let staging = scratch.path().join("staging");
    let output = scratch.path().join("output");
    let bundle = scratch.path().join("Render.xcresult");

    let filters = Arc::new(std::sync::Mutex::new(Vec::new()));
    let host = Ctx::host();
    foundation_core::env::install(&host, foundation_core::env::system).unwrap();
    host.store(NativeBuildEnv::from_workspace());
    host.store(TaskEnv {
        process: Arc::new(AttachmentExportProcess {
            attachments: vec![(
                "EweServerInitialScreen_*.png",
                "EweServerInitialScreen_1_ABC.png",
                minimal_png_bytes(4, 6),
            )],
            filters: Arc::clone(&filters),
        }),
        output: TaskEnv::native(&host).output,
        cancellation: Cancellation::new(),
    });

    let simulator = Simulator::new(TaskContext::new(host), "platform=iOS Simulator,id=test");
    let error = simulator
        .export_named_attachments(
            &staging,
            &bundle,
            &output,
            &[
                ("server-ios-initial.png", "EweServerInitialScreen_*.png"),
                ("server-ios-initial.json", "EweInspectionEweServerInitial*"),
            ],
        )
        .await
        .expect_err("Fail when a required inspection report attachment is absent");

    let message = error.to_string();
    assert!(
        message.contains("EweInspectionEweServerInitial*"),
        "unexpected error: {message}"
    );
    assert!(!output.join("server-ios-initial.json").exists());
}
