use std::{
    env, fs,
    io::{self, BufRead, BufReader, Write},
    path::PathBuf,
    process::{Child, Command, Stdio},
};

use ewe_specs::{scenario, specification, Fixture};
use foundation_core::valtron::block_on_future_scoped;
use foundation_gpui::inspection::{
    DesktopApplication, ElementRole, ElementSelector, TextChange, WindowRequest,
};
use foundation_inspect::{
    shared::{evaluate, RuleSettings, Status},
    window::{CaptureScope, CoordinateSpace, Fact, Unavailable, WindowFacts, WindowSource},
};
use foundation_mobile::inspection::Device;

struct Example {
    element: &'static str,
    before: &'static str,
    after: &'static str,
    source: WindowSource,
    scope: CaptureScope,
}

trait WindowEvidence {
    fn example(&self) -> Example;
    fn read_before_and_after(&mut self, example: &Example) -> [WindowFacts; 2];
}

struct WindowInspection<'a, F> {
    fixture: &'a mut F,
}

#[specification(tests = window_tests, fixture)]
impl<'a, F> WindowInspection<'a, F>
where
    F: Fixture,
    F::ProtocolDriver: WindowEvidence,
{
    fn new(fixture: &'a mut F) -> Self {
        Self { fixture }
    }

    #[scenario]
    fn reports_named_text_and_bounds_from_one_selected_window(&mut self) {
        let example = self.given_an_application_with_named_text();
        let observations = self.when_i_read_the_window_before_and_after_the_edit(&example);
        self.then_the_same_window_reports_expected_text_and_bounds(&example, observations);
    }

    #[scenario]
    fn records_capture_scope_and_unknown_heading_levels(&mut self) {
        let example = self.given_an_application_with_named_text();
        let observations = self.when_i_read_the_window_before_and_after_the_edit(&example);
        self.then_the_capture_origin_and_rule_limit_are_explicit(&example, observations);
    }

    fn given_an_application_with_named_text(&mut self) -> Example {
        self.fixture.protocol_driver().example()
    }

    fn when_i_read_the_window_before_and_after_the_edit(
        &mut self,
        example: &Example,
    ) -> [WindowFacts; 2] {
        self.fixture
            .protocol_driver()
            .read_before_and_after(example)
    }

    fn then_the_same_window_reports_expected_text_and_bounds(
        &self,
        example: &Example,
        [before, after]: [WindowFacts; 2],
    ) {
        assert!(!before.window.is_empty());
        assert_eq!(before.window, after.window);
        for (facts, text) in [(before, example.before), (after, example.after)] {
            assert_eq!(facts.source, example.source);
            let element = &facts.elements[example.element];
            assert_eq!(element.text, Fact::Measured(text.into()));
            let Fact::Measured(bounds) = element.bounds else {
                panic!("The accessibility service did not measure bounds");
            };
            assert!(bounds.width > 0. && bounds.height > 0.);
            assert!(bounds.x.is_finite() && bounds.y.is_finite());
            let coordinates = match example.source {
                WindowSource::Android => CoordinateSpace::ScreenPixels,
                WindowSource::Ios => CoordinateSpace::ScreenPoints,
                WindowSource::Gpui if cfg!(target_os = "macos") => CoordinateSpace::ScreenPoints,
                WindowSource::Gpui => CoordinateSpace::ScreenPixels,
            };
            assert_eq!(facts.coordinates, coordinates);
        }
    }

    fn then_the_capture_origin_and_rule_limit_are_explicit(
        &self,
        example: &Example,
        observations: [WindowFacts; 2],
    ) {
        for facts in observations {
            let Fact::Measured(capture) = facts.capture else {
                panic!("The observer did not provide the requested capture");
            };
            assert_eq!(capture.scope, example.scope);
            assert!(capture.width > 0 && capture.height > 0);
            assert_eq!(
                facts.headings,
                Fact::Unknown(Unavailable::HeadingLevelsNotReported)
            );
            let snapshot = facts.rule_snapshot();
            let settings = RuleSettings::default();
            let result = evaluate("skipped-heading", &snapshot, &settings);
            assert_eq!(result.status, Status::Unknown);
            assert!(result.findings.is_empty());
            assert_eq!(evaluate("skipped-heading", &snapshot, &settings), result);
        }
    }
}

struct Desktop;
struct Android;
struct Ios;

macro_rules! fixture {
    ($driver:ident) => {
        impl Fixture for $driver {
            type ProtocolDriver = Self;

            fn setup() -> Self {
                Self
            }

            fn protocol_driver(&mut self) -> &mut Self {
                self
            }

            fn shutdown(self) {}
        }
    };
}

fixture!(Desktop);
fixture!(Android);
fixture!(Ios);

impl WindowEvidence for Desktop {
    fn example(&self) -> Example {
        Example {
            element: "shared-hello",
            before: "hello from the server",
            after: "hello from the live stream",
            source: WindowSource::Gpui,
            scope: CaptureScope::SelectedWindow,
        }
    }

    fn read_before_and_after(&mut self, example: &Example) -> [WindowFacts; 2] {
        let app = env::var_os("FOUNDATION_INSPECT_GPUI_APP")
            .expect("Set FOUNDATION_INSPECT_GPUI_APP to the built desktop Hello application");
        let (mut server, endpoint) = HelloServer::start();
        let mut command = Command::new(app);
        command.args(["--server", &endpoint]);
        let output = artifact_path("inspect");
        fs::create_dir_all(&output).expect("Create the desktop capture directory");
        let captures = tempfile::tempdir_in(&output).expect("Create the desktop capture directory");
        block_on_future_scoped(async {
            let mut app = DesktopApplication::launch(command)
                .await
                .expect("Launch the desktop Hello application");
            let request = |window, phase, text_change| WindowRequest {
                window,
                required: vec![ElementSelector {
                    id: example.element.into(),
                    role: ElementRole::Text,
                    require_bounds: true,
                    border: None,
                }],
                text_change,
                capture: Some(captures.path().join(format!("gpui-{phase}.png"))),
                timeout_millis: 60_000,
                ..WindowRequest::default()
            };
            let before = app
                .inspect("hello", request(None, "before", None))
                .await
                .expect("Read the first native window report");
            let selected = before
                .window
                .parse()
                .expect("Read the native window identifier");
            server.publish(example.after);
            let change = TextChange {
                id: example.element.into(),
                previous: example.before.into(),
            };
            let after = app
                .inspect("hello", request(Some(selected), "after", Some(change)))
                .await
                .expect("Read the same native window again");
            app.shutdown()
                .await
                .expect("Stop the desktop Hello application");
            let retained = captures.keep();
            println!("Desktop window captures: {}", retained.display());
            [before, after]
        })
    }
}

struct HelloServer(Child);

impl HelloServer {
    fn start() -> (Self, String) {
        let executable = env::var_os("FOUNDATION_INSPECT_HELLO_SERVER")
            .expect("Set FOUNDATION_INSPECT_HELLO_SERVER to the built Hello server");
        let mut server = Self(
            Command::new(executable)
                .args(["127.0.0.1:0", "--interactive"])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .expect("Start the Hello server"),
        );
        let stdout = server.0.stdout.take().expect("Open the server output");
        let mut ready = String::new();
        BufReader::new(stdout)
            .read_line(&mut ready)
            .expect("Read the Hello server address");
        let endpoint = ready
            .trim()
            .strip_prefix("READY ")
            .expect("The Hello server reports its address")
            .to_owned();
        (server, endpoint)
    }

    fn publish(&mut self, greeting: &str) {
        let input = self.0.stdin.as_mut().expect("Open the Hello server input");
        writeln!(input, "{greeting}").expect("Publish the next greeting");
        input.flush().expect("Send the greeting to the server");
    }
}

impl Drop for HelloServer {
    fn drop(&mut self) {
        if let Err(error) = self.0.kill() {
            eprintln!("Stop the Hello server: {error}");
        }
        if let Err(error) = self.0.wait() {
            eprintln!("Wait for the Hello server: {error}");
        }
    }
}

impl WindowEvidence for Android {
    fn example(&self) -> Example {
        Example {
            element: "greeting",
            before: "hello",
            after: "hello after refresh",
            source: WindowSource::Android,
            scope: CaptureScope::FullDisplay,
        }
    }

    fn read_before_and_after(&mut self, example: &Example) -> [WindowFacts; 2] {
        read_device_reports(
            Device::Android,
            "android-inspection/kotlin",
            example.element,
        )
    }
}

impl WindowEvidence for Ios {
    fn example(&self) -> Example {
        Example {
            element: "shared-hello",
            before: "hello from the server",
            after: "hello from the live stream",
            source: WindowSource::Ios,
            scope: CaptureScope::SelectedWindow,
        }
    }

    fn read_before_and_after(&mut self, example: &Example) -> [WindowFacts; 2] {
        read_device_reports(Device::Ios, "ios-inspection", example.element)
    }
}

fn artifact_path(directory: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.artefacts")
        .join(directory)
}

fn read_device_reports(device: Device, directory: &str, element: &str) -> [WindowFacts; 2] {
    let path = artifact_path(directory);
    ["before", "after"].map(|phase| {
        let report = fs::File::open(path.join(format!("{phase}.json")))
            .expect("Collect the device window report before running this specification");
        let mut capture = fs::File::open(path.join(format!("{phase}.png")))
            .expect("Collect the device image before running this specification");
        device
            .read_window(
                "hello",
                &[element],
                io::BufReader::new(report),
                Some(&mut capture),
            )
            .expect("Decode the window report and image")
    })
}

window_tests!(gpui, Desktop);
window_tests!(android, Android);
window_tests!(ios, Ios);
