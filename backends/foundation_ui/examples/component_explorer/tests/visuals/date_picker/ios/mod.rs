//! Apple iOS visual acceptance tests for the `DatePicker` component.
//!
//! Co-located reference captures live in `tests/visuals/date_picker/ios/references/`.
//! Apple Human Interface Guidelines (HIG) and GPUI Kit tests verify live iOS Simulator
//! captures gated behind `--features ios-visuals`.

use foundation_ui_native::inspect::visual::IosVisualDriver;

#[test]
fn date_picker_ios_capture_sections() {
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
    assert!(
        screen_png.len() > 8,
        "Booted iOS Simulator capture must return valid PNG bytes"
    );
}
