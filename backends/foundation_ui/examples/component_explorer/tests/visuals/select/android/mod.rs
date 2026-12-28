//! Android visual acceptance tests for the `Select` component.
//!
//! Co-located reference captures live in `tests/visuals/select/android/references/`.
//! Material 3 and GPUI Kit tests verify all `Select` sections across on-device
//! and server-rendered frame modes.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidVisualDriver, StillVisualSpec, VisualCrop,
    VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

/// Full menu surface crop inside the 576x640 Material 3 `menu.png` reference.
const ANDROID_REFERENCE_MENU_SURFACE_CROP: VisualCrop = VisualCrop::new(40, 40, 496, 560);

/// Selected row crop inside the 576x640 Material 3 `menu.png` reference.
const ANDROID_REFERENCE_MENU_SELECTED_ROW_CROP: VisualCrop = VisualCrop::new(56, 144, 464, 92);

/// Unselected row crop inside the 576x640 Material 3 `menu.png` reference.
const ANDROID_REFERENCE_MENU_UNSELECTED_ROW_CROP: VisualCrop = VisualCrop::new(56, 240, 464, 92);

/// Selected item pill crop inside the 528x152 Material 3 `item_selected.png` reference.
const ANDROID_REFERENCE_SELECTED_ITEM_CROP: VisualCrop = VisualCrop::new(28, 28, 472, 96);

/// Section crop rectangles inside a 1080x2400 Android capture.
const SELECT_SECTIONS: [(&str, VisualCrop); 13] = [
    (
        "search-and-clear-light",
        VisualCrop::new(32, 240, 1016, 220),
    ),
    ("menu-width-light", VisualCrop::new(32, 480, 1016, 220)),
    ("disabled-light", VisualCrop::new(32, 720, 1016, 220)),
    ("title-prefix-light", VisualCrop::new(32, 960, 1016, 220)),
    ("menu-height-light", VisualCrop::new(32, 1200, 1016, 220)),
    (
        "variable-height-light",
        VisualCrop::new(32, 1440, 1016, 220),
    ),
    (
        "variable-long-text-light",
        VisualCrop::new(32, 1680, 1016, 220),
    ),
    ("search-light", VisualCrop::new(32, 1920, 1016, 220)),
    ("empty-light", VisualCrop::new(32, 240, 1016, 220)),
    (
        "custom-appearance-light",
        VisualCrop::new(32, 480, 1016, 240),
    ),
    ("values-light", VisualCrop::new(32, 740, 1016, 300)),
    ("dropdown-open-light", VisualCrop::new(32, 480, 1016, 680)),
    ("size-large-light", VisualCrop::new(32, 240, 1016, 240)),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in SELECT_SECTIONS {
                let spec = StillVisualSpec::new(&root, "select", section, VisualPlatform::Android)
                    .with_theme_variant(theme)
                    .with_render_mode(mode)
                    .with_actual_crop(crop);
                specs.push((spec, crop));
            }
        }
    }
    specs
}

#[test]
fn select_android_references_and_crops_are_valid() {
    let menu_spec = StillVisualSpec::new(visuals_root(), "select", "menu", VisualPlatform::Android)
        .with_crop(ANDROID_REFERENCE_MENU_SURFACE_CROP);
    let menu_bytes = fs::read(menu_spec.reference_path())
        .expect("Read co-located Android Material menu reference");
    let cropped_menu = crop_png(&menu_bytes, ANDROID_REFERENCE_MENU_SURFACE_CROP)
        .expect("Crop Android Material menu surface");
    assert!(
        !cropped_menu.is_empty(),
        "Cropped Android Material menu surface must contain PNG bytes"
    );
    let menu_report = assert_still_matches(&menu_spec, &menu_bytes);
    assert_eq!(
        menu_report.compared_width,
        ANDROID_REFERENCE_MENU_SURFACE_CROP.width
    );
    assert_eq!(
        menu_report.compared_height,
        ANDROID_REFERENCE_MENU_SURFACE_CROP.height
    );

    let selected_row_spec =
        StillVisualSpec::new(visuals_root(), "select", "menu", VisualPlatform::Android)
            .with_crop(ANDROID_REFERENCE_MENU_SELECTED_ROW_CROP);
    let cropped_selected_row = crop_png(&menu_bytes, ANDROID_REFERENCE_MENU_SELECTED_ROW_CROP)
        .expect("Crop Android Material selected menu row");
    assert_still_matches(&selected_row_spec, &menu_bytes);

    let unselected_row_spec =
        StillVisualSpec::new(visuals_root(), "select", "menu", VisualPlatform::Android)
            .with_crop(ANDROID_REFERENCE_MENU_UNSELECTED_ROW_CROP);
    let cropped_unselected_row = crop_png(&menu_bytes, ANDROID_REFERENCE_MENU_UNSELECTED_ROW_CROP)
        .expect("Crop Android Material unselected menu row");
    assert_still_matches(&unselected_row_spec, &menu_bytes);

    assert_ne!(
        cropped_selected_row, cropped_unselected_row,
        "Android Material selected and unselected menu row crops must differ"
    );

    let item_spec = StillVisualSpec::new(
        visuals_root(),
        "select",
        "item_selected",
        VisualPlatform::Android,
    )
    .with_crop(ANDROID_REFERENCE_SELECTED_ITEM_CROP);
    let item_bytes = fs::read(item_spec.reference_path())
        .expect("Read co-located Android Material item_selected reference");
    let cropped_item = crop_png(&item_bytes, ANDROID_REFERENCE_SELECTED_ITEM_CROP)
        .expect("Crop Android Material selected item pill");
    assert!(
        !cropped_item.is_empty(),
        "Cropped Android Material selected item pill must contain PNG bytes"
    );
    let item_report = assert_still_matches(&item_spec, &item_bytes);
    assert_eq!(
        item_report.compared_width,
        ANDROID_REFERENCE_SELECTED_ITEM_CROP.width
    );
    assert_eq!(
        item_report.compared_height,
        ANDROID_REFERENCE_SELECTED_ITEM_CROP.height
    );

    let specs = build_android_specs();
    assert_eq!(
        specs.len(),
        ANDROID_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * SELECT_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("select/android"));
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
#[ignore = "requires booted Android emulator"]
fn select_android_capture_sections() {
    let driver = AndroidVisualDriver::default();
    assert!(
        driver.is_device_ready(),
        "Boot an Android emulator or attach a device before running Android visual capture"
    );

    for (spec, crop) in build_android_specs() {
        let cropped_png = driver
            .capture_cropped_png(crop)
            .unwrap_or_else(|error| panic!("Capture Android {}: {error}", spec.artifact_name()));
        let spec_without_double_crop =
            StillVisualSpec::new(visuals_root(), "select", spec.name, VisualPlatform::Android)
                .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
                .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
