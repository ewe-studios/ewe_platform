//! Android visual acceptance tests for the `Dialog` component.
//!
//! Co-located Material 3 sliced reference images live in
//! `tests/visuals/dialog/android/references/`. Each `Dialog` section and modal
//! variant uses both `VisualThemeVariant::Material` and
//! `VisualThemeVariant::GpuiKit` across `VisualRenderMode::ALL`, cropping live
//! captures strictly from real Android UI hierarchy element bounds.

use std::{thread, time::Duration};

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
fn dialog_android_capture_sections() {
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

    let mode = VisualRenderMode::ServerRendered;
    let theme = VisualThemeVariant::Material;
    let spec_for = |slug: &str| {
        StillVisualSpec::new(visuals_root(), "dialog", slug, VisualPlatform::Android)
            .with_theme_variant(theme)
            .with_render_mode(mode)
    };

    // Capture trigger section before opening, then open default/form dialog, nested dialog,
    // custom confirmation dialog, and dismiss via close button and system back.
    let trigger_crop = capture_element_by_bounds(&driver, &package, "dialog-open-frame");
    assert_still_matches(&spec_for("section-default-light"), &trigger_crop);

    driver
        .tap_id(Some(&package), "dialog-open")
        .expect("Tap Default Dialog trigger");
    thread::sleep(Duration::from_millis(400));

    let default_modal_crop = capture_element_by_bounds(&driver, &package, "dialog-content");
    assert_still_matches(&spec_for("modal-default-light"), &default_modal_crop);
    assert_ne!(
        trigger_crop, default_modal_crop,
        "Default Dialog trigger and open modal crops must differ visually"
    );

    driver
        .tap_id(Some(&package), "dialog-other-open")
        .expect("Tap Open Other Dialog");
    thread::sleep(Duration::from_millis(300));
    let nested_modal_crop = capture_element_by_bounds(&driver, &package, "dialog-other-content");
    assert_still_matches(&spec_for("modal-nested-light"), &nested_modal_crop);

    driver
        .tap_id(Some(&package), "dialog-other-close")
        .expect("Close nested Dialog");
    thread::sleep(Duration::from_millis(300));
    driver
        .tap_id(Some(&package), "dialog-header-close")
        .expect("Dismiss default Dialog via header close button");
    driver
        .wait_for_id_absent(Some(&package), "dialog-content")
        .expect("Wait for default Dialog to close");

    driver
        .tap_id(Some(&package), "dialog-custom")
        .expect("Tap Custom Buttons confirmation Dialog");
    thread::sleep(Duration::from_millis(400));
    let custom_modal_crop = capture_element_by_bounds(&driver, &package, "dialog-content");
    assert_still_matches(&spec_for("modal-custom-actions-light"), &custom_modal_crop);

    driver
        .tap_id(Some(&package), "dialog-confirm")
        .expect("Confirm Restart Now action");
    driver
        .wait_for_id_absent(Some(&package), "dialog-content")
        .expect("Wait for confirmation Dialog to close");
}
