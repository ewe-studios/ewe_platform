use super::{HelloObservation, HelloProtocol, RemoteHelloProtocol, RemoteObservation};

pub(super) struct DesktopDriver;

impl DesktopDriver {
    pub(super) fn new() -> Self {
        Self
    }
}

impl HelloProtocol for DesktopDriver {
    async fn open_and_observe(&mut self, frames: &[u8]) -> HelloObservation {
        #[cfg(target_os = "macos")]
        {
            let frames = frames.to_vec();
            blocking::unblock(move || macos::open_and_observe(frames)).await
        }

        #[cfg(not(target_os = "macos"))]
        {
            let _ = frames;
            panic!("The native Hello observation driver requires macOS accessibility");
        }
    }
}

#[cfg(target_os = "macos")]
#[path = "../runners/desktop_process.rs"]
mod desktop_process;

#[cfg(target_os = "macos")]
mod macos {
    use std::{
        io::{self, Read, Seek},
        path::Path,
    };

    use foundation_ui_native::desktop::{DesktopNode, DesktopView};
    use foundation_ui_wire::{OwnedFrame, WireLimits};

    use super::{desktop_process, HelloObservation};

    #[derive(serde::Deserialize)]
    struct Observation {
        text: String,
        window: u32,
    }

    fn find_named<'a>(node: &'a DesktopNode, name: &str) -> Option<&'a DesktopNode> {
        if node.name() == Some(name) {
            return Some(node);
        }
        node.children()
            .iter()
            .find_map(|child| find_named(child, name))
    }

    pub(super) fn open_and_observe(bytes: Vec<u8>) -> HelloObservation {
        let limits = WireLimits::default();
        let frame = OwnedFrame::new(bytes, &limits).expect("Read the shared view frame");
        let view = DesktopView::from_frame(&frame, &limits).expect("Decode the desktop view");
        let frame_text = find_named(view.root(), "shared-hello")
            .and_then(DesktopNode::text)
            .expect("The shared view is a text element");

        // Open the same registered action in the real host. The prior frame is only a Given check.
        let app = desktop_process::Application::launch([]);
        let artefacts =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.artefacts/hello/desktop");
        std::fs::create_dir_all(&artefacts).expect("Create the desktop run output directory");
        let local = tempfile::NamedTempFile::with_suffix_in(".png", artefacts)
            .expect("Create a temporary window screenshot");
        let observation: Observation = app.observe(&[local.path().as_os_str()]);
        assert_ne!(
            observation.window, 0,
            "The desktop window has a native identifier"
        );
        assert_eq!(
            observation.text, frame_text,
            "The window shows the shared Foundation view"
        );

        let mut png = std::fs::File::open(local.path()).expect("Read native window screenshot");
        let mut signature = [0; 8];
        png.read_exact(&mut signature)
            .expect("Read the window screenshot header");
        assert_eq!(
            &signature, b"\x89PNG\r\n\x1a\n",
            "Capture must contain a PNG"
        );

        if let Some(output) = std::env::var_os("EWE_DESKTOP_HELLO_SCREENSHOT") {
            let mut output = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(output)
                .expect("Create the requested window screenshot without overwriting a file");
            png.rewind().expect("Rewind the native window screenshot");
            io::copy(&mut png, &mut output).expect("Save the native window screenshot");
        }

        HelloObservation {
            text: observation.text,
            native_window: true,
        }
    }
}

#[derive(Default)]
pub(crate) struct RemoteDesktopDriver {
    #[cfg(target_os = "macos")]
    app: Option<desktop_process::Application>,
    #[cfg(target_os = "macos")]
    previous_text: String,
    #[cfg(target_os = "macos")]
    window: String,
    #[cfg(target_os = "macos")]
    release: Option<Box<dyn FnOnce() + Send + Sync>>,
}

#[cfg(target_os = "macos")]
impl RemoteDesktopDriver {
    #[allow(dead_code, reason = "The integration test programs the first reply")]
    pub(super) fn with_release(release: impl FnOnce() + Send + Sync + 'static) -> Self {
        Self {
            release: Some(Box::new(release)),
            ..Self::default()
        }
    }
}

#[cfg(target_os = "macos")]
#[derive(serde::Deserialize)]
struct Observation {
    text: String,
    window: u32,
    local_text: String,
    local_top: f64,
    server_top: f64,
}

#[cfg(target_os = "macos")]
#[derive(serde::Deserialize)]
struct Splash {
    text: String,
    window: u32,
}

#[cfg(target_os = "macos")]
fn observe(
    app: &desktop_process::Application,
    previous: Option<&str>,
    window: Option<&str>,
) -> RemoteObservation {
    use std::{ffi::OsStr, path::PathBuf};

    let mut arguments = Vec::new();
    if let Some(window) = window {
        arguments.extend([OsStr::new("--window-id"), OsStr::new(window)]);
    }
    if let Some(text) = previous {
        arguments.extend([OsStr::new("--update"), OsStr::new(text)]);
    } else {
        arguments.push(OsStr::new("--combined"));
    }
    let capture = std::env::var_os("EWE_HELLO_SERVER_CAPTURES").map(|path| {
        PathBuf::from(path).join(if previous.is_some() {
            "server-desktop-updated.png"
        } else {
            "server-desktop-initial.png"
        })
    });
    if let Some(path) = &capture {
        arguments.push(path.as_os_str());
    }
    let observation: Observation = app.observe(&arguments);
    assert_ne!(observation.window, 0, "Observe a real native window");
    RemoteObservation {
        local_text: observation.local_text,
        server_text: observation.text,
        local_top: observation.local_top,
        server_top: observation.server_top,
        session: observation.window.to_string(),
    }
}

impl RemoteHelloProtocol for RemoteDesktopDriver {
    async fn open(&mut self, endpoint: &str) -> RemoteObservation {
        #[cfg(target_os = "macos")]
        {
            use std::ffi::OsStr;

            let endpoint = endpoint.to_owned();
            let release = self.release.take();
            let (app, observation) = blocking::unblock(move || {
                let app = desktop_process::Application::launch([
                    OsStr::new("--server"),
                    OsStr::new(&endpoint),
                ]);
                let splash = release.map(|release| {
                    let capture = std::env::var_os("EWE_HELLO_SERVER_CAPTURES").map(|path| {
                        std::path::PathBuf::from(path).join("server-desktop-splash.png")
                    });
                    let splash: Splash = if let Some(path) = &capture {
                        app.observe(&[OsStr::new("--splash"), path.as_os_str()])
                    } else {
                        app.observe(&[OsStr::new("--splash")])
                    };
                    assert_eq!(splash.text, "Hello startup artwork");
                    release();
                    splash
                });
                let window = splash.as_ref().map(|splash| splash.window.to_string());
                let observation = observe(&app, None, window.as_deref());
                if let Some(splash) = splash {
                    assert_eq!(
                        observation.session,
                        splash.window.to_string(),
                        "Keep the splash window"
                    );
                }
                (app, observation)
            })
            .await;
            self.previous_text.clone_from(&observation.server_text);
            self.window.clone_from(&observation.session);
            self.app = Some(app);
            observation
        }

        #[cfg(not(target_os = "macos"))]
        {
            let _ = endpoint;
            panic!("The remote desktop driver requires macOS Accessibility");
        }
    }

    async fn observe_update(&mut self) -> RemoteObservation {
        #[cfg(target_os = "macos")]
        {
            let app = self.app.take().expect("Open the remote desktop window");
            let previous = self.previous_text.clone();
            let window = self.window.clone();
            let (app, observation) = blocking::unblock(move || {
                let observation = observe(&app, Some(&previous), Some(&window));
                (app, observation)
            })
            .await;
            self.previous_text.clone_from(&observation.server_text);
            self.app = Some(app);
            observation
        }

        #[cfg(not(target_os = "macos"))]
        panic!("The remote desktop driver requires macOS Accessibility");
    }

    async fn finish(&mut self) {
        #[cfg(target_os = "macos")]
        if let Some(app) = self.app.take() {
            blocking::unblock(move || drop(app)).await;
        }
    }
}
