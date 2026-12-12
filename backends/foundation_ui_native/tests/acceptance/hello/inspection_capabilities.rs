//! Exercise independent inspection capabilities against the running desktop demo.

use std::process::Command;

use ewe_specs::{scenario, specification, Fixture};
use foundation_ui_native::test_infrastructure::desktop::{
    DesktopApplication, DesktopError, ElementBounds, ElementRole, ElementSelector, PixelSample,
    WindowObservation, WindowRequest,
};

use super::valtron;

const STARTUP_MILLIS: u64 = 60_000;
const SAMPLE_MILLIS: u64 = 2_000;

trait CapabilityDriver {
    async fn open(&mut self) -> Result<(), DesktopError>;
    async fn greeting_window(&mut self) -> Result<u64, DesktopError>;
    async fn select_window(&mut self, window: u64) -> Result<u64, DesktopError>;
    async fn read_named_text(&mut self, name: &str) -> Result<String, DesktopError>;
    async fn measure_named_text(&mut self, name: &str) -> Result<ElementBounds, DesktopError>;
    async fn capture_png(&mut self) -> Result<(u32, u32), DesktopError>;
    async fn reference_pixel(&mut self) -> Result<(u64, [u8; 3]), DesktopError>;
    async fn matches_sample(&mut self, window: u64, color: [u8; 3]) -> Result<bool, DesktopError>;
}

struct LinuxDriver {
    app: Option<DesktopApplication>,
    captures: tempfile::TempDir,
}

impl LinuxDriver {
    async fn observe(&mut self, request: WindowRequest) -> Result<WindowObservation, DesktopError> {
        self.app
            .as_mut()
            .expect("Open the desktop fixture before inspecting it")
            .observe(request)
            .await
    }

    async fn capture_greeting(&mut self) -> Result<(u64, image::RgbImage), DesktopError> {
        let capture = self.captures.path().join("window.png");
        let observation = self
            .observe(WindowRequest {
                required: vec![text("shared-hello", false)],
                capture: Some(capture.clone()),
                timeout_millis: STARTUP_MILLIS,
                ..WindowRequest::default()
            })
            .await?;
        let image = image::open(capture)
            .map_err(|error| DesktopError::Io(std::io::Error::other(error)))?
            .to_rgb8();
        Ok((observation.window, image))
    }
}

impl CapabilityDriver for LinuxDriver {
    async fn open(&mut self) -> Result<(), DesktopError> {
        let app = DesktopApplication::launch(Command::new(env!(
            "CARGO_BIN_EXE_foundation-desktop-hello"
        )))
        .await?;
        self.app = Some(app);
        Ok(())
    }

    async fn greeting_window(&mut self) -> Result<u64, DesktopError> {
        let window = self
            .observe(WindowRequest {
                required: vec![text("shared-hello", false)],
                timeout_millis: STARTUP_MILLIS,
                ..WindowRequest::default()
            })
            .await?;
        Ok(window.window)
    }

    async fn select_window(&mut self, window: u64) -> Result<u64, DesktopError> {
        let selected = self
            .observe(WindowRequest {
                window: Some(window),
                ..WindowRequest::default()
            })
            .await?;
        Ok(selected.window)
    }

    async fn read_named_text(&mut self, name: &str) -> Result<String, DesktopError> {
        let mut window = self
            .observe(WindowRequest {
                required: vec![text(name, false)],
                absent: ["foundation-splash", name]
                    .into_iter()
                    .map(|id| ElementSelector {
                        id: id.into(),
                        role: ElementRole::Image,
                        require_bounds: false,
                        border: None,
                    })
                    .collect(),
                timeout_millis: STARTUP_MILLIS,
                ..WindowRequest::default()
            })
            .await?;
        Ok(window
            .elements
            .remove(name)
            .expect("Report the named text")
            .text)
    }

    async fn measure_named_text(&mut self, name: &str) -> Result<ElementBounds, DesktopError> {
        let window = self
            .observe(WindowRequest {
                required: vec![text(name, true)],
                timeout_millis: STARTUP_MILLIS,
                ..WindowRequest::default()
            })
            .await?;
        Ok(window.elements[name]
            .bounds
            .expect("Report the named text bounds"))
    }

    async fn capture_png(&mut self) -> Result<(u32, u32), DesktopError> {
        let (_, image) = self.capture_greeting().await?;
        Ok(image.dimensions())
    }

    async fn reference_pixel(&mut self) -> Result<(u64, [u8; 3]), DesktopError> {
        let (window, image) = self.capture_greeting().await?;
        let reference = image.get_pixel(image.width() / 10, image.height() / 10).0;
        Ok((window, reference))
    }

    async fn matches_sample(&mut self, window: u64, color: [u8; 3]) -> Result<bool, DesktopError> {
        let observation = self
            .observe(WindowRequest {
                window: Some(window),
                pixels: vec![PixelSample {
                    x_percent: 10,
                    y_percent: 10,
                    colors: vec![color],
                    tolerance: 0,
                }],
                timeout_millis: SAMPLE_MILLIS,
                ..WindowRequest::default()
            })
            .await;
        match observation {
            Ok(_) => Ok(true),
            Err(error) if error.to_string().contains("does not match sample") => Ok(false),
            Err(error) => Err(error),
        }
    }
}

struct LinuxFixture(LinuxDriver);

impl Fixture for LinuxFixture {
    type ProtocolDriver = LinuxDriver;

    fn setup() -> Self {
        let captures = tempfile::tempdir().expect("Create the window capture directory");
        Self(LinuxDriver {
            app: None,
            captures,
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.0
    }

    fn shutdown(self) {
        drop(self.0.app);
        drop(self.0.captures);
    }
}

fn text(name: &str, bounds: bool) -> ElementSelector {
    ElementSelector {
        id: name.into(),
        role: ElementRole::Text,
        require_bounds: bounds,
        border: None,
    }
}

async fn given_i_open_the_embedded_demo(driver: &mut impl CapabilityDriver) {
    driver.open().await.expect("Open the embedded desktop demo");
}

async fn when_i_find_its_greeting_window(driver: &mut impl CapabilityDriver) -> u64 {
    driver
        .greeting_window()
        .await
        .expect("Discover the window that displays the greeting")
}

async fn when_i_select_window(driver: &mut impl CapabilityDriver, id: u64) -> u64 {
    driver
        .select_window(id)
        .await
        .expect("Select the visible window by its native identifier")
}

fn then_i_see_the_original_window(original: u64, selected: u64) {
    assert_ne!(original, 0);
    assert_eq!(selected, original);
}

struct WindowSelection<'a, F>(&'a mut F);

#[specification(tests = window_selection_tests, fixture)]
impl<'a, F: Fixture<ProtocolDriver: CapabilityDriver>> WindowSelection<'a, F> {
    fn new(fixture: &'a mut F) -> Self {
        Self(fixture)
    }

    #[scenario]
    #[valtron::test]
    async fn select_the_same_window_by_native_identifier(&mut self) {
        let driver = self.0.protocol_driver();
        given_i_open_the_embedded_demo(driver).await;
        let original = when_i_find_its_greeting_window(driver).await;
        let selected = when_i_select_window(driver, original).await;
        then_i_see_the_original_window(original, selected);
    }
}

async fn when_i_read_the_named_greeting(driver: &mut impl CapabilityDriver, name: &str) -> String {
    driver
        .read_named_text(name)
        .await
        .expect("Find the named text after the splash disappears")
}

fn then_the_greeting_says(observed: &str, expected: &str) {
    assert_eq!(observed, expected);
}

struct NamedText<'a, F>(&'a mut F);

#[specification(tests = named_text_tests, fixture)]
impl<'a, F: Fixture<ProtocolDriver: CapabilityDriver>> NamedText<'a, F> {
    fn new(fixture: &'a mut F) -> Self {
        Self(fixture)
    }

    #[scenario]
    #[valtron::test]
    async fn read_text_with_the_requested_identifier_and_role(&mut self) {
        let driver = self.0.protocol_driver();
        given_i_open_the_embedded_demo(driver).await;
        let observed = when_i_read_the_named_greeting(driver, "shared-hello").await;
        then_the_greeting_says(&observed, "hello");
    }
}

async fn when_i_measure_the_greeting(
    driver: &mut impl CapabilityDriver,
    name: &str,
) -> ElementBounds {
    driver
        .measure_named_text(name)
        .await
        .expect("Measure the greeting")
}

fn then_the_greeting_has_visible_bounds(bounds: ElementBounds) {
    assert!(bounds.x.is_finite() && bounds.y.is_finite());
    assert!(bounds.width > 0.0 && bounds.height > 0.0);
}

struct Bounds<'a, F>(&'a mut F);

#[specification(tests = bounds_tests, fixture)]
impl<'a, F: Fixture<ProtocolDriver: CapabilityDriver>> Bounds<'a, F> {
    fn new(fixture: &'a mut F) -> Self {
        Self(fixture)
    }

    #[scenario]
    #[valtron::test]
    async fn measure_a_named_element_in_the_window(&mut self) {
        let driver = self.0.protocol_driver();
        given_i_open_the_embedded_demo(driver).await;
        let observed = when_i_measure_the_greeting(driver, "shared-hello").await;
        then_the_greeting_has_visible_bounds(observed);
    }
}

async fn when_i_capture_the_greeting_window(driver: &mut impl CapabilityDriver) -> (u32, u32) {
    driver
        .capture_png()
        .await
        .expect("Capture the window as a readable PNG")
}

fn then_the_window_capture_has_dimensions((width, height): (u32, u32)) {
    assert!(width > 0 && height > 0);
}

struct Capture<'a, F>(&'a mut F);

#[specification(tests = capture_tests, fixture)]
impl<'a, F: Fixture<ProtocolDriver: CapabilityDriver>> Capture<'a, F> {
    fn new(fixture: &'a mut F) -> Self {
        Self(fixture)
    }

    #[scenario]
    #[valtron::test]
    async fn capture_the_visible_window_as_a_png(&mut self) {
        let driver = self.0.protocol_driver();
        given_i_open_the_embedded_demo(driver).await;
        let dimensions = when_i_capture_the_greeting_window(driver).await;
        then_the_window_capture_has_dimensions(dimensions);
    }
}

async fn given_i_capture_a_pixel_reference(driver: &mut impl CapabilityDriver) -> (u64, [u8; 3]) {
    driver
        .reference_pixel()
        .await
        .expect("Read the reference pixel from the greeting window")
}

async fn when_i_sample_the_window(
    driver: &mut impl CapabilityDriver,
    window: u64,
    color: [u8; 3],
) -> bool {
    driver
        .matches_sample(window, color)
        .await
        .expect("Inspect the selected window pixel")
}

struct Pixels<'a, F>(&'a mut F);

#[specification(tests = pixel_tests, fixture)]
impl<'a, F: Fixture<ProtocolDriver: CapabilityDriver>> Pixels<'a, F> {
    fn new(fixture: &'a mut F) -> Self {
        Self(fixture)
    }

    #[scenario]
    #[valtron::test]
    async fn accept_and_reject_colors_at_a_selected_window_position(&mut self) {
        let driver = self.0.protocol_driver();
        given_i_open_the_embedded_demo(driver).await;
        let (window, reference) = given_i_capture_a_pixel_reference(driver).await;
        let matched = when_i_sample_the_window(driver, window, reference).await;
        assert!(matched, "Match the known pixel");

        let wrong = reference.map(|channel| channel ^ 0x80);
        let matched = when_i_sample_the_window(driver, window, wrong).await;
        assert!(!matched, "Reject the incorrect pixel color");
    }
}

window_selection_tests!(window_selection, LinuxFixture);
named_text_tests!(named_text, LinuxFixture);
bounds_tests!(bounds, LinuxFixture);
capture_tests!(capture, LinuxFixture);
pixel_tests!(pixel_samples, LinuxFixture);
