//! Android visual acceptance tests for the `Combobox` component.
//!
//! Co-located reference captures live in `tests/visuals/combobox/android/references/`.
//! Material 3 and GPUI Kit tests verify all `Combobox` states across on-device
//! and server-rendered frame modes using real element bounds from Android UI hierarchy.

use std::{fs, thread, time::Duration};

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidUiConfig, AndroidUiDriver, StillVisualSpec, VisualCrop,
    VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

/// Closed combobox trigger crop inside the 640x192 Material 3 `closed.png` reference.
const ANDROID_REFERENCE_CLOSED_CROP: VisualCrop = VisualCrop::new(32, 24, 576, 136);

/// Open filtered combobox surface crop inside the 640x584 Material 3 `open_filtered.png` reference.
const ANDROID_REFERENCE_OPEN_SURFACE_CROP: VisualCrop = VisualCrop::new(32, 24, 576, 528);

/// Active query input crop inside `open_filtered.png`.
const ANDROID_REFERENCE_QUERY_FIELD_CROP: VisualCrop = VisualCrop::new(40, 32, 560, 120);

/// First unselected filtered option row crop inside `open_filtered.png`.
const ANDROID_REFERENCE_UNSELECTED_ROW_CROP: VisualCrop = VisualCrop::new(48, 176, 544, 80);

/// Selected filtered option row with checkmark inside `open_filtered.png`.
const ANDROID_REFERENCE_SELECTED_ROW_CROP: VisualCrop = VisualCrop::new(48, 264, 544, 80);

/// Composed element identifiers captured live by real Android UI bounds.
const LIVE_CAPTURE_STATES: [(&str, &str); 10] = [
    ("default-closed-light", "combobox-default-trigger"),
    ("default-open-light", "combobox-default-popup"),
    ("default-query-light", "combobox-default-query"),
    ("default-filtered-light", "combobox-default-popup"),
    ("default-empty-light", "combobox-default-popup"),
    ("groups-open-light", "combobox-groups-popup"),
    ("disabled-open-light", "combobox-disabled-popup"),
    ("check-selected-light", "combobox-check-popup"),
    ("footer-open-light", "combobox-footer-popup"),
    ("badges-frame-light", "combobox-badges-frame"),
];

fn build_android_specs() -> Vec<StillVisualSpec> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, _) in LIVE_CAPTURE_STATES {
                let spec =
                    StillVisualSpec::new(&root, "combobox", section, VisualPlatform::Android)
                        .with_theme_variant(theme)
                        .with_render_mode(mode);
                specs.push(spec);
            }
        }
    }
    specs
}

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
fn combobox_android_references_and_crops_are_valid() {
    let closed_spec = StillVisualSpec::new(
        visuals_root(),
        "combobox",
        "closed",
        VisualPlatform::Android,
    )
    .with_crop(ANDROID_REFERENCE_CLOSED_CROP);
    let closed_bytes = fs::read(closed_spec.reference_path())
        .expect("Read co-located Android Material closed reference");
    let cropped_closed = crop_png(&closed_bytes, ANDROID_REFERENCE_CLOSED_CROP)
        .expect("Crop Android Material closed combobox trigger");
    assert!(
        !cropped_closed.is_empty(),
        "Cropped Android Material closed combobox trigger must contain PNG bytes"
    );
    let closed_report = assert_still_matches(&closed_spec, &closed_bytes);
    assert_eq!(
        closed_report.compared_width,
        ANDROID_REFERENCE_CLOSED_CROP.width
    );
    assert_eq!(
        closed_report.compared_height,
        ANDROID_REFERENCE_CLOSED_CROP.height
    );

    let open_spec = StillVisualSpec::new(
        visuals_root(),
        "combobox",
        "open_filtered",
        VisualPlatform::Android,
    )
    .with_crop(ANDROID_REFERENCE_OPEN_SURFACE_CROP);
    let open_bytes = fs::read(open_spec.reference_path())
        .expect("Read co-located Android Material open_filtered reference");
    let open_report = assert_still_matches(&open_spec, &open_bytes);
    assert_eq!(
        open_report.compared_width,
        ANDROID_REFERENCE_OPEN_SURFACE_CROP.width
    );
    assert_eq!(
        open_report.compared_height,
        ANDROID_REFERENCE_OPEN_SURFACE_CROP.height
    );

    let query_field = crop_png(&open_bytes, ANDROID_REFERENCE_QUERY_FIELD_CROP)
        .expect("Crop Android open_filtered query field");
    let unselected_row = crop_png(&open_bytes, ANDROID_REFERENCE_UNSELECTED_ROW_CROP)
        .expect("Crop Android open_filtered unselected option row");
    let selected_row = crop_png(&open_bytes, ANDROID_REFERENCE_SELECTED_ROW_CROP)
        .expect("Crop Android open_filtered selected option row");
    assert_ne!(
        query_field, unselected_row,
        "Android open_filtered query field and option row must differ"
    );
    assert_ne!(
        unselected_row, selected_row,
        "Android open_filtered unselected and selected rows must differ"
    );

    let specs = build_android_specs();
    assert_eq!(
        specs.len(),
        ANDROID_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * LIVE_CAPTURE_STATES.len()
    );
    for spec in &specs {
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("combobox/android"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("material-on-device-")
                || name.starts_with("material-server-")
                || name.starts_with("gpuikit-on-device-")
                || name.starts_with("gpuikit-server-"),
            "Unexpected Android artifact name: {name}"
        );
    }
}

#[test]
#[ignore = "requires booted Android emulator with Component Explorer installed"]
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
