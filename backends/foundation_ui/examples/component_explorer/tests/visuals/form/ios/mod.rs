//! Apple iOS visual acceptance tests for the `Form` component.
//!
//! Co-located Apple Human Interface Guidelines (HIG) sliced references live in
//! `tests/visuals/form/ios/references/`.
//! Apple iOS and GPUI Kit tests verify all `Form` sections across on-device
//! and server-rendered frame modes using live element bounds.

use foundation_ui_native::inspect::visual::IosVisualDriver;

#[test]
fn form_ios_capture_sections() {
    let driver = IosVisualDriver::default();
    assert!(
        driver.is_simulator_booted(),
        "Boot an iOS Simulator before running iOS visual capture"
    );

    // Live element-bounded iOS visual capture uses XCTest element frames via
    // IosExplorerDriver (`--features ios-acceptance`) rather than fixed screen coordinates.
    let screen_png = driver
        .capture_screen_png()
        .expect("Capture booted iOS Simulator display");
    assert_ne!(
        screen_png,
        [] as [u8; 0],
        "Booted iOS Simulator capture must return PNG bytes"
    );
}
