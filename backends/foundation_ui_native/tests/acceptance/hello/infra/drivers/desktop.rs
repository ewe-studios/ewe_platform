#![cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
use std::{
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};

use foundation_ui_native::{
    desktop::{DesktopNode, DesktopView},
    infrastructure::testing::{
        desktop::{
            ElementRole, ElementSelector, PixelSample, TextChange, WindowInspector,
            WindowObservation, WindowRequest,
        },
        IndexRepresentation, RemoteApplication, ServerStub,
    },
    NativePlatform,
};
use foundation_ui_wire::{OwnedFrame, WireLimits};

use crate::app::application::IndexView;
use crate::hosts::PrepareHello;
use crate::protocol::{HelloObservation, HelloProtocol, RemoteObservation};
use crate::shared;

const LOCAL_GREETING: &str = "local-hello";
const SHARED_GREETING: &str = "shared-hello";
const STARTUP_ARTWORK: &str = "foundation-splash";

pub(crate) struct DesktopDriver;

impl DesktopDriver {
    pub(crate) fn new() -> Self {
        Self
    }
}

impl HelloProtocol for DesktopDriver {
    async fn open_and_observe(&mut self) -> HelloObservation {
        let frame_text = embedded_frame_greeting().await;
        let mut app = launch([]).await;
        let local = capture_directory();
        let capture = local.path().join("window.png");
        let observation = app
            .observe(WindowRequest {
                required: vec![greeting(SHARED_GREETING)],
                capture: Some(capture.clone()),
                timeout_millis: 60_000,
                ..WindowRequest::default()
            })
            .await
            .expect("Observe the embedded desktop greeting");
        let measured = &observation.elements[SHARED_GREETING];
        assert_eq!(
            measured.text, frame_text,
            "The window shows the shared Foundation view"
        );
        if let Some(output) = std::env::var_os("EWE_DESKTOP_HELLO_SCREENSHOT") {
            let mut output = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(output)
                .expect("Create the requested window screenshot");
            let mut source = fs::File::open(capture).expect("Open the native window screenshot");
            io::copy(&mut source, &mut output).expect("Save the native window screenshot");
        }
        app.shutdown().await.expect("Stop the embedded desktop app");
        HelloObservation {
            text: measured.text.clone(),
            native_window: true,
        }
    }
}

async fn embedded_frame_greeting() -> String {
    let frames = shared::embedded_frame(NativePlatform::Desktop).await;
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(frames, &limits).expect("Read the shared view frame");
    let view = DesktopView::from_frame(&frame, &limits).expect("Decode the desktop view");
    find_named(view.root(), SHARED_GREETING)
        .and_then(DesktopNode::text)
        .expect("The shared view is a text element")
        .to_owned()
}

fn find_named<'a>(node: &'a DesktopNode, name: &str) -> Option<&'a DesktopNode> {
    if node.name() == Some(name) {
        return Some(node);
    }
    node.children()
        .iter()
        .find_map(|child| find_named(child, name))
}

async fn launch<const N: usize>(args: [&OsStr; N]) -> WindowInspector {
    let mut command = Command::new(env!("CARGO_BIN_EXE_foundation-desktop-hello"));
    command.args(args);
    WindowInspector::launch(command)
        .await
        .expect("Launch the Foundation desktop process")
}

fn greeting(id: &str) -> ElementSelector {
    ElementSelector {
        id: id.into(),
        role: ElementRole::Text,
        require_bounds: true,
        border: None,
    }
}

fn capture_directory() -> tempfile::TempDir {
    let artefacts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.artefacts/hello/desktop");
    fs::create_dir_all(&artefacts).expect("Create the desktop run output directory");
    tempfile::tempdir_in(artefacts).expect("Create a desktop capture directory")
}

fn retain_server_capture(capture: &Path) {
    if let Some(output) = std::env::var_os("EWE_HELLO_SERVER_CAPTURES") {
        let filename = capture
            .file_name()
            .expect("Read the desktop capture filename");
        fs::copy(capture, PathBuf::from(output).join(filename))
            .expect("Save the native window screenshot");
    }
}

async fn observe_splash(app: &mut WindowInspector, captures: &Path) -> WindowObservation {
    let capture = captures.join("server-desktop-splash.png");
    let observation = app
        .observe(WindowRequest {
            required: vec![ElementSelector {
                id: STARTUP_ARTWORK.into(),
                role: ElementRole::Image,
                require_bounds: false,
                border: None,
            }],
            absent: vec![greeting(LOCAL_GREETING), greeting(SHARED_GREETING)],
            capture: Some(capture.clone()),
            timeout_millis: 60_000,
            pixels: vec![
                PixelSample {
                    x_percent: 50,
                    y_percent: 50,
                    colors: vec![[241, 97, 43]],
                    tolerance: 24,
                },
                PixelSample {
                    x_percent: 10,
                    y_percent: 50,
                    colors: vec![[33, 198, 149], [35, 62, 124]],
                    tolerance: 24,
                },
            ],
            ..WindowRequest::default()
        })
        .await
        .expect("Observe the startup artwork before releasing the response");
    retain_server_capture(&capture);
    observation
}

async fn observe_greetings(
    app: &mut WindowInspector,
    captures: &Path,
    window: Option<u64>,
    previous: Option<&str>,
) -> (u64, RemoteObservation) {
    let phase = if previous.is_some() {
        "updated"
    } else {
        "initial"
    };
    let capture = captures.join(format!("server-desktop-{phase}.png"));
    let measured = app
        .observe(WindowRequest {
            window,
            required: vec![greeting(LOCAL_GREETING), greeting(SHARED_GREETING)],
            text_change: previous.map(|text| TextChange {
                id: SHARED_GREETING.into(),
                previous: text.into(),
            }),
            capture: Some(capture.clone()),
            ..WindowRequest::default()
        })
        .await
        .expect("Observe both greetings in the desktop window");
    retain_server_capture(&capture);
    let local = &measured.elements[LOCAL_GREETING];
    let server = &measured.elements[SHARED_GREETING];
    (
        measured.window,
        RemoteObservation {
            local_text: local.text.clone(),
            server_text: server.text.clone(),
            local_top: local.bounds.expect("Measure the local greeting").y,
            server_top: server.bounds.expect("Measure the server greeting").y,
            session: measured.window.to_string(),
        },
    )
}

#[derive(Default)]
pub(crate) struct RemoteDesktopDriver {
    app: Option<WindowInspector>,
    captures: Option<tempfile::TempDir>,
    previous_text: String,
    window: Option<u64>,
}

impl PrepareHello for RemoteDesktopDriver {}

impl RemoteApplication for RemoteDesktopDriver {
    type Index = IndexView;

    async fn configure(server: &ServerStub, index: IndexView) -> IndexRepresentation {
        shared::register_index(server, index, true);
        IndexRepresentation::NativeFrame
    }

    async fn open(&mut self, server: &ServerStub) -> RemoteObservation {
        let endpoint = server.endpoint();
        let mut app = launch([OsStr::new("--server"), OsStr::new(endpoint)]).await;
        let captures = capture_directory();
        let splash = observe_splash(&mut app, captures.path()).await;
        assert_eq!(
            splash.elements[STARTUP_ARTWORK].text,
            "Hello startup artwork"
        );
        server
            .release_initial_response()
            .expect("release the initial response after the splash");
        let (window, observation) =
            observe_greetings(&mut app, captures.path(), Some(splash.window), None).await;
        assert_eq!(window, splash.window, "Keep the splash window");
        self.previous_text.clone_from(&observation.server_text);
        self.window = Some(window);
        self.app = Some(app);
        self.captures = Some(captures);
        observation
    }

    async fn observe_update(&mut self) -> RemoteObservation {
        let app = self.app.as_mut().expect("Open the remote desktop window");
        let captures = self
            .captures
            .as_ref()
            .expect("Create a desktop capture directory");
        let (_, observation) =
            observe_greetings(app, captures.path(), self.window, Some(&self.previous_text)).await;
        self.previous_text.clone_from(&observation.server_text);
        observation
    }

    async fn finish(&mut self) {
        if let Some(app) = self.app.take() {
            app.shutdown().await.expect("Stop the remote desktop app");
        }
    }
}
