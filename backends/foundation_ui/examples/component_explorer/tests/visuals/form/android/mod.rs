//! Android visual acceptance tests for the `Form` component.
//!
//! Co-located Material 3 sliced references live in `tests/visuals/form/android/references/`.
//! Material 3 and GPUI Kit tests verify all `Form` sections and interactive states
//! across on-device and server-rendered frame modes using real element bounds from
//! Android UI hierarchy.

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

fn tap_element(driver: &AndroidUiDriver, package: &str, element_id: &str) {
    let node = driver
        .scroll_to_id(Some(package), element_id)
        .unwrap_or_else(|error| panic!("Locate Android element {element_id}: {error}"));
    let (x, y) = node.bounds.center();
    driver
        .tap_point(x, y)
        .unwrap_or_else(|error| panic!("Tap Android element {element_id}: {error}"));
    thread::sleep(Duration::from_millis(400));
}

#[test]
fn form_android_capture_sections() {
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
        StillVisualSpec::new(visuals_root(), "form", slug, VisualPlatform::Android)
            .with_theme_variant(theme)
            .with_render_mode(mode)
    };

    let default_crop = capture_element_by_bounds(&driver, &package, "form-sample");
    assert_still_matches(&spec_for("default-vertical-light"), &default_crop);

    for (slug, id) in [
        ("name-field-light", "form-name-field"),
        ("email-field-light", "form-email-field"),
        ("bio-field-light", "form-bio-field"),
        ("full-width-field-light", "form-full-width-field"),
        ("birthday-field-light", "form-birthday-field"),
        ("newsletter-field-light", "form-newsletter-field"),
        ("color-field-light", "form-color-field"),
        ("future-events-field-light", "form-future-events-field"),
    ] {
        let _ = driver.scroll_to_id(Some(&package), id);
        let crop = capture_element_by_bounds(&driver, &package, id);
        assert_still_matches(&spec_for(slug), &crop);
    }

    tap_element(&driver, &package, "form-options");
    let options_crop = capture_element_by_bounds(&driver, &package, "form-options-menu");
    assert_still_matches(&spec_for("options-menu-light"), &options_crop);

    tap_element(&driver, &package, "form-option-horizontal");
    let horizontal_crop = capture_element_by_bounds(&driver, &package, "form-sample");
    assert_still_matches(&spec_for("horizontal-light"), &horizontal_crop);
    assert_ne!(
        default_crop, horizontal_crop,
        "Horizontal layout must differ visually from default vertical layout"
    );

    tap_element(&driver, &package, "form-options");
    tap_element(&driver, &package, "form-option-columns");
    let multi_crop = capture_element_by_bounds(&driver, &package, "form-sample");
    assert_still_matches(&spec_for("multicolumn-light"), &multi_crop);

    tap_element(&driver, &package, "form-size");
    tap_element(&driver, &package, "form-size-xsmall");
    let xsmall_crop = capture_element_by_bounds(&driver, &package, "form-sample");
    assert_still_matches(&spec_for("size-xsmall-light"), &xsmall_crop);

    tap_element(&driver, &package, "form-size");
    tap_element(&driver, &package, "form-size-large");
    let large_crop = capture_element_by_bounds(&driver, &package, "form-sample");
    assert_still_matches(&spec_for("size-large-light"), &large_crop);
    assert_ne!(
        xsmall_crop, large_crop,
        "XSmall and Large form layouts must differ visually"
    );
}
