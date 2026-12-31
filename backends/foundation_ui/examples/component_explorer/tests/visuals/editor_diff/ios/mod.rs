//! Apple iOS visual acceptance tests for `EditorDiff`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, IosVisualDriver, StillVisualSpec, VisualPlatform, VisualRenderMode,
    VisualThemeVariant,
};

use crate::harness::visuals_root;

#[test]
fn editor_diff_ios_capture_sections() {
    let driver = IosVisualDriver::default();
    assert!(
        driver.is_simulator_booted(),
        "Boot an iOS Simulator before running iOS visual capture"
    );
    let png = driver
        .capture_screen_png()
        .expect("Capture iOS screen for EditorDiff");
    let spec = StillVisualSpec::new(
        visuals_root(),
        "editor_diff",
        "center-light",
        VisualPlatform::Ios,
    )
    .with_theme_variant(VisualThemeVariant::AppleIos)
    .with_render_mode(VisualRenderMode::ServerRendered);
    let _ = assert_still_matches(&spec, &png);
}
