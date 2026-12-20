#![cfg(all(target_os = "linux", feature = "desktop-hello"))]

//! Exercise independent inspection capabilities against the running desktop demo.

use std::{process::Command, time::Duration};

use ewe_specs::{scenario, specification, Fixture};
use foundation_ui::gpui::inspection::{
    DesktopError, ElementBounds, ElementRole, ElementSelector, PixelSample, WindowInspector,
};

mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

const STARTUP_TIMEOUT: Duration = Duration::from_secs(60);
const SAMPLE_TIMEOUT: Duration = Duration::from_secs(2);
const SHARED_GREETING: &str = "shared-hello";
const STARTUP_ARTWORK: &str = "foundation-splash";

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
    inspector: Option<WindowInspector>,
}

impl LinuxDriver {
    fn inspector(&mut self) -> &mut WindowInspector {
        self.inspector
            .as_mut()
            .expect("Open the desktop fixture before inspecting it")
    }
}

impl CapabilityDriver for LinuxDriver {
    async fn open(&mut self) -> Result<(), DesktopError> {
        self.inspector = Some(
            WindowInspector::launch(Command::new(env!("CARGO_BIN_EXE_foundation-desktop-hello")))
                .await?,
        );
        Ok(())
    }

    async fn greeting_window(&mut self) -> Result<u64, DesktopError> {
        self.inspector()
            .find_window(vec![text(SHARED_GREETING, false)], STARTUP_TIMEOUT)
            .await
    }

    async fn select_window(&mut self, window: u64) -> Result<u64, DesktopError> {
        self.inspector().select_window(window).await
    }

    async fn read_named_text(&mut self, name: &str) -> Result<String, DesktopError> {
        let absent = [STARTUP_ARTWORK, name].into_iter().map(image).collect();
        self.inspector()
            .read_text(text(name, false), absent, STARTUP_TIMEOUT)
            .await
    }

    async fn measure_named_text(&mut self, name: &str) -> Result<ElementBounds, DesktopError> {
        self.inspector()
            .measure(text(name, true), STARTUP_TIMEOUT)
            .await
    }

    async fn capture_png(&mut self) -> Result<(u32, u32), DesktopError> {
        let capture = self
            .inspector()
            .capture_png(
                None,
                vec![text(SHARED_GREETING, false)],
                None,
                STARTUP_TIMEOUT,
            )
            .await?;
        Ok((capture.width, capture.height))
    }

    async fn reference_pixel(&mut self) -> Result<(u64, [u8; 3]), DesktopError> {
        let capture = self
            .inspector()
            .capture_png(
                None,
                vec![text(SHARED_GREETING, false)],
                None,
                STARTUP_TIMEOUT,
            )
            .await?;
        let color = WindowInspector::sample_capture_pixel(&capture.path, 10, 10)?;
        Ok((capture.window, color))
    }

    async fn matches_sample(&mut self, window: u64, color: [u8; 3]) -> Result<bool, DesktopError> {
        self.inspector()
            .sample_window_pixel(
                window,
                PixelSample {
                    x_percent: 10,
                    y_percent: 10,
                    colors: vec![color],
                    tolerance: 0,
                },
                SAMPLE_TIMEOUT,
            )
            .await
    }
}

struct LinuxFixture(LinuxDriver);

impl Fixture for LinuxFixture {
    type ProtocolDriver = LinuxDriver;

    fn setup() -> Self {
        Self(LinuxDriver { inspector: None })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.0
    }

    fn shutdown(self) {
        drop(self.0.inspector);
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

fn image(id: &str) -> ElementSelector {
    ElementSelector {
        id: id.into(),
        role: ElementRole::Image,
        require_bounds: false,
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
        let observed = when_i_read_the_named_greeting(driver, SHARED_GREETING).await;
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
        let observed = when_i_measure_the_greeting(driver, SHARED_GREETING).await;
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

#[valtron::test]
async fn reject_a_missing_control_and_a_different_window() {
    use foundation_ui::gpui::inspection::{linux::LinuxInspectionError, WindowRequest};

    let mut fixture = LinuxFixture::setup();
    let driver = fixture.protocol_driver();
    given_i_open_the_embedded_demo(driver).await;
    let original = when_i_find_its_greeting_window(driver).await;
    let other = if original == 1 { 2 } else { 1 };
    let missing = "missing-greeting";
    let timeout_millis = u64::try_from(SAMPLE_TIMEOUT.as_millis()).unwrap();

    for (window, required, reason) in [
        (
            original,
            vec![text(SHARED_GREETING, false), text(missing, false)],
            missing,
        ),
        (
            other,
            vec![text(SHARED_GREETING, false)],
            "no matching visible window",
        ),
    ] {
        let error = driver
            .inspector()
            .observe(WindowRequest {
                window: Some(window),
                required,
                timeout_millis,
                ..WindowRequest::default()
            })
            .await
            .expect_err("Reject a partial match or a different window");
        let DesktopError::Linux(LinuxInspectionError::TimedOut { detail }) = error else {
            panic!("Unexpected observation error: {error}");
        };
        assert!(detail.contains(reason), "Unexpected failure: {detail}");
    }

    let selected = when_i_select_window(driver, original).await;
    then_i_see_the_original_window(original, selected);
    fixture.shutdown();
}
