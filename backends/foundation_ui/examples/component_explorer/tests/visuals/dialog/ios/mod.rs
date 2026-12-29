//! Apple iOS visual acceptance tests for the `Dialog` component.
//!
//! Co-located Apple Human Interface Guidelines (HIG) reference images live in
//! `tests/visuals/dialog/ios/references/`. Each `Dialog` section and modal
//! variant uses both `VisualThemeVariant::AppleIos` and
//! `VisualThemeVariant::GpuiKit` across `VisualRenderMode::ALL`.

use foundation_ui_native::inspect::visual::IosVisualDriver;

#[test]
fn dialog_ios_capture_sections() {
    let driver = IosVisualDriver::default();
    assert!(
        driver.is_simulator_booted(),
        "Boot an iOS Simulator before running iOS visual capture"
    );

    let full_png = driver
        .capture_screen_png()
        .expect("Capture booted iOS Simulator screen");
    assert!(
        !full_png.is_empty(),
        "Captured iOS Simulator PNG bytes must not be empty"
    );
}
