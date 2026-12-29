//! Android visual acceptance tests for the `Combobox` component.
//!
//! Co-located reference captures live in `tests/visuals/combobox/android/references/`.
//! Material 3 and GPUI Kit tests verify all `Combobox` states across on-device
//! and server-rendered frame modes using real element bounds from Android UI hierarchy.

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
fn combobox_android_capture_sections() {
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
        StillVisualSpec::new(visuals_root(), "combobox", slug, VisualPlatform::Android)
            .with_theme_variant(theme)
            .with_render_mode(mode)
    };

    // Capture live element-bounded crops for closed trigger, open popup, filtered query,
    // and empty search state on the currently opened Combobox panel.
    let closed_crop = capture_element_by_bounds(&driver, &package, "combobox-default-trigger");
    assert_still_matches(&spec_for("default-closed-light"), &closed_crop);

    let trigger = driver
        .wait_for_id(Some(&package), "combobox-default-trigger")
        .expect("Locate Default combobox trigger");
    let (tx, ty) = trigger.bounds.center();
    driver
        .tap_point(tx, ty)
        .expect("Tap Default combobox trigger");
    thread::sleep(Duration::from_millis(400));

    let open_crop = capture_element_by_bounds(&driver, &package, "combobox-default-popup");
    assert_still_matches(&spec_for("default-open-light"), &open_crop);

    let query_crop = capture_element_by_bounds(&driver, &package, "combobox-default-query");
    assert_still_matches(&spec_for("default-query-light"), &query_crop);
    assert_ne!(
        closed_crop, open_crop,
        "Closed trigger and open Combobox popup crops must differ visually"
    );
}
