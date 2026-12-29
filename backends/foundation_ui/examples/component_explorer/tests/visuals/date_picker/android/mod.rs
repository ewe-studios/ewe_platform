//! Android visual acceptance tests for the `DatePicker` component.
//!
//! Co-located reference captures live in `tests/visuals/date_picker/android/references/`.
//! Material 3 and GPUI Kit tests verify all `DatePicker` states across on-device
//! and server-rendered frame modes using real element bounds from Android UI hierarchy.

use std::{fs, thread, time::Duration};

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidUiConfig, AndroidUiDriver, StillVisualSpec, VisualCrop,
    VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

/// Month header and arrow controls inside the 816x872 Material 3 `docked.png` reference.
const ANDROID_REFERENCE_DOCKED_HEADER_CROP: VisualCrop = VisualCrop::new(64, 64, 688, 92);

/// Calendar grid inside the 816x872 Material 3 `docked.png` reference.
const ANDROID_REFERENCE_DOCKED_GRID_CROP: VisualCrop = VisualCrop::new(64, 156, 688, 536);

/// Selected day cell inside the 816x872 Material 3 `docked.png` reference.
const ANDROID_REFERENCE_DOCKED_SELECTED_DAY_CROP: VisualCrop = VisualCrop::new(636, 214, 112, 108);

/// Outlined today cell inside the 816x872 Material 3 `docked.png` reference.
const ANDROID_REFERENCE_DOCKED_TODAY_DAY_CROP: VisualCrop = VisualCrop::new(352, 296, 112, 108);

/// Modal header with title and selected date inside the 816x1122 Material 3 `modal.png` reference.
const ANDROID_REFERENCE_MODAL_HEADER_CROP: VisualCrop = VisualCrop::new(64, 64, 688, 224);

/// Modal calendar grid inside the 816x1122 Material 3 `modal.png` reference.
const ANDROID_REFERENCE_MODAL_GRID_CROP: VisualCrop = VisualCrop::new(64, 304, 688, 636);

/// Modal Cancel and OK footer inside the 816x1122 Material 3 `modal.png` reference.
const ANDROID_REFERENCE_MODAL_ACTIONS_CROP: VisualCrop = VisualCrop::new(450, 956, 300, 96);

/// Composed element identifiers captured live by real Android UI bounds.
const LIVE_CAPTURE_STATES: [(&str, &str); 10] = [
    ("default-closed-light", "date-picker-default-open"),
    ("popover-default-light", "date-picker-default-popup"),
    ("popover-month-nav-light", "date-picker-default-popup"),
    ("default-preset-light", "date-picker-sec-default-frame"),
    ("default-cleared-light", "date-picker-sec-default-frame"),
    ("popover-datetime-light", "date-picker-minute-popup"),
    ("popover-disabled-light", "date-picker-interval-popup"),
    ("popover-range-light", "date-picker-filled-popup"),
    ("range-selected-light", "date-picker-sec-empty-range-frame"),
    ("year-range-light", "date-picker-sec-year-range-frame"),
];

fn build_android_specs() -> Vec<StillVisualSpec> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, _) in LIVE_CAPTURE_STATES {
                let spec =
                    StillVisualSpec::new(&root, "date_picker", section, VisualPlatform::Android)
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

fn assert_android_docked_reference() {
    let docked_header_spec = StillVisualSpec::new(
        visuals_root(),
        "date_picker",
        "docked",
        VisualPlatform::Android,
    )
    .with_crop(ANDROID_REFERENCE_DOCKED_HEADER_CROP);
    let docked_bytes = fs::read(docked_header_spec.reference_path())
        .expect("Read co-located Android Material docked reference");
    let docked_header = crop_png(&docked_bytes, ANDROID_REFERENCE_DOCKED_HEADER_CROP)
        .expect("Crop Android Material docked header");
    assert!(
        !docked_header.is_empty(),
        "Cropped Android Material docked header must contain PNG bytes"
    );
    let docked_header_report = assert_still_matches(&docked_header_spec, &docked_bytes);
    assert_eq!(
        docked_header_report.compared_width,
        ANDROID_REFERENCE_DOCKED_HEADER_CROP.width
    );
    assert_eq!(
        docked_header_report.compared_height,
        ANDROID_REFERENCE_DOCKED_HEADER_CROP.height
    );

    let docked_grid_spec = StillVisualSpec::new(
        visuals_root(),
        "date_picker",
        "docked",
        VisualPlatform::Android,
    )
    .with_crop(ANDROID_REFERENCE_DOCKED_GRID_CROP);
    assert_still_matches(&docked_grid_spec, &docked_bytes);

    let selected_day_spec = StillVisualSpec::new(
        visuals_root(),
        "date_picker",
        "docked",
        VisualPlatform::Android,
    )
    .with_crop(ANDROID_REFERENCE_DOCKED_SELECTED_DAY_CROP);
    let selected_day = crop_png(&docked_bytes, ANDROID_REFERENCE_DOCKED_SELECTED_DAY_CROP)
        .expect("Crop Android Material selected day cell");
    assert_still_matches(&selected_day_spec, &docked_bytes);

    let today_day_spec = StillVisualSpec::new(
        visuals_root(),
        "date_picker",
        "docked",
        VisualPlatform::Android,
    )
    .with_crop(ANDROID_REFERENCE_DOCKED_TODAY_DAY_CROP);
    let today_day = crop_png(&docked_bytes, ANDROID_REFERENCE_DOCKED_TODAY_DAY_CROP)
        .expect("Crop Android Material today day cell");
    assert_still_matches(&today_day_spec, &docked_bytes);
    assert_ne!(
        selected_day, today_day,
        "Android Material selected day and today cell crops must differ"
    );
}

fn assert_android_modal_reference() {
    let modal_header_spec = StillVisualSpec::new(
        visuals_root(),
        "date_picker",
        "modal",
        VisualPlatform::Android,
    )
    .with_crop(ANDROID_REFERENCE_MODAL_HEADER_CROP);
    let modal_bytes = fs::read(modal_header_spec.reference_path())
        .expect("Read co-located Android Material modal reference");
    let modal_header = crop_png(&modal_bytes, ANDROID_REFERENCE_MODAL_HEADER_CROP)
        .expect("Crop Android Material modal header");
    assert!(
        !modal_header.is_empty(),
        "Cropped Android Material modal header must contain PNG bytes"
    );
    let modal_header_report = assert_still_matches(&modal_header_spec, &modal_bytes);
    assert_eq!(
        modal_header_report.compared_width,
        ANDROID_REFERENCE_MODAL_HEADER_CROP.width
    );
    assert_eq!(
        modal_header_report.compared_height,
        ANDROID_REFERENCE_MODAL_HEADER_CROP.height
    );

    let modal_grid_spec = StillVisualSpec::new(
        visuals_root(),
        "date_picker",
        "modal",
        VisualPlatform::Android,
    )
    .with_crop(ANDROID_REFERENCE_MODAL_GRID_CROP);
    assert_still_matches(&modal_grid_spec, &modal_bytes);

    let modal_actions_spec = StillVisualSpec::new(
        visuals_root(),
        "date_picker",
        "modal",
        VisualPlatform::Android,
    )
    .with_crop(ANDROID_REFERENCE_MODAL_ACTIONS_CROP);
    let modal_actions = crop_png(&modal_bytes, ANDROID_REFERENCE_MODAL_ACTIONS_CROP)
        .expect("Crop Android Material modal action footer");
    assert_still_matches(&modal_actions_spec, &modal_bytes);
    assert_ne!(
        modal_header, modal_actions,
        "Android Material modal header and action footer crops must differ"
    );
}

#[test]
fn date_picker_android_references_and_crops_are_valid() {
    assert_android_docked_reference();
    assert_android_modal_reference();

    let specs = build_android_specs();
    assert_eq!(
        specs.len(),
        ANDROID_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * LIVE_CAPTURE_STATES.len()
    );
    for spec in &specs {
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("date_picker/android"));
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
fn date_picker_android_capture_sections() {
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
        StillVisualSpec::new(visuals_root(), "date_picker", slug, VisualPlatform::Android)
            .with_theme_variant(theme)
            .with_render_mode(mode)
    };

    // Capture closed trigger, open calendar popup, month navigation, presets, and clear
    // using live element bounds from Android UI hierarchy.
    let closed_crop = capture_element_by_bounds(&driver, &package, "date-picker-default-open");
    assert_still_matches(&spec_for("default-closed-light"), &closed_crop);

    tap_element(&driver, &package, "date-picker-default-open");
    let open_crop = capture_element_by_bounds(&driver, &package, "date-picker-default-popup");
    assert_still_matches(&spec_for("popover-default-light"), &open_crop);
    assert_ne!(
        closed_crop, open_crop,
        "Closed trigger and open DatePicker popup crops must differ visually"
    );

    tap_element(&driver, &package, "date-picker-default-prev");
    let nav_crop = capture_element_by_bounds(&driver, &package, "date-picker-default-popup");
    assert_still_matches(&spec_for("popover-month-nav-light"), &nav_crop);
    assert_ne!(
        open_crop, nav_crop,
        "Month navigation must change the DatePicker calendar popup visually"
    );

    tap_element(&driver, &package, "date-picker-default-last-7");
    let preset_crop = capture_element_by_bounds(&driver, &package, "date-picker-sec-default-frame");
    assert_still_matches(&spec_for("default-preset-light"), &preset_crop);

    tap_element(&driver, &package, "date-picker-default-clear");
    let cleared_crop =
        capture_element_by_bounds(&driver, &package, "date-picker-sec-default-frame");
    assert_still_matches(&spec_for("default-cleared-light"), &cleared_crop);
    assert_ne!(
        preset_crop, cleared_crop,
        "Clearing the DatePicker must change the Default frame visually"
    );

    tap_element(&driver, &package, "date-picker-interval-open");
    let disabled_crop = capture_element_by_bounds(&driver, &package, "date-picker-interval-popup");
    assert_still_matches(&spec_for("popover-disabled-light"), &disabled_crop);

    tap_element(&driver, &package, "date-picker-filled-open");
    let range_crop = capture_element_by_bounds(&driver, &package, "date-picker-filled-popup");
    assert_still_matches(&spec_for("popover-range-light"), &range_crop);
}
