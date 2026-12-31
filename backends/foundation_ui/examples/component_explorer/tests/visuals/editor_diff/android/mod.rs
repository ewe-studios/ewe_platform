//! Android live element-bounded visual acceptance tests for `EditorDiff`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidUiConfig, AndroidUiDriver, StillVisualSpec,
    VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

fn capture_element_by_bounds(driver: &AndroidUiDriver, package: &str, element_id: &str) -> Vec<u8> {
    let node = driver
        .wait_for_id(Some(package), element_id)
        .unwrap_or_else(|error| panic!("Locate Android element {element_id}: {error}"));
    let crop = node.bounds.to_visual_crop().unwrap_or_else(|| {
        panic!(
            "Element {element_id} has zero-area bounds: {:?}",
            node.bounds
        )
    });
    let full_png = driver
        .visual()
        .capture_screen_png()
        .unwrap_or_else(|error| panic!("Capture Android screen for {element_id}: {error}"));
    crop_png(&full_png, crop)
        .unwrap_or_else(|error| panic!("Crop Android element {element_id} at {crop:?}: {error}"))
}

#[test]
fn editor_diff_android_capture_sections() {
    let driver = AndroidUiDriver::new(AndroidUiConfig::from_env());
    assert!(
        driver.is_device_ready(),
        "Boot an Android emulator or attach a device before running Android visual capture"
    );
    let package = std::env::var("EWE_ANDROID_SERVER_PACKAGE")
        .unwrap_or_else(|_| "io.ewe.examples.componentexplorer".to_string());
    assert!(
        driver
            .is_package_installed(&package)
            .expect("Check Android Component Explorer package"),
        "Install {package} on the emulator before running live visual captures"
    );
    let crop = capture_element_by_bounds(&driver, &package, "editor-diff-sample");
    let spec = StillVisualSpec::new(
        visuals_root(),
        "editor_diff",
        "center-light",
        VisualPlatform::Android,
    )
    .with_theme_variant(VisualThemeVariant::Material)
    .with_render_mode(VisualRenderMode::ServerRendered);
    let _ = assert_still_matches(&spec, &crop);
}
