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

/// Full closed select field bounds inside `closed_outlined.png` and `closed_filled.png` (640x192).
const ANDROID_REFERENCE_CLOSED_CROP: VisualCrop = VisualCrop::new(0, 0, 640, 192);

/// Full open select dropdown bounds inside `open_outlined.png` (640x672).
const ANDROID_REFERENCE_OPEN_FULL_CROP: VisualCrop = VisualCrop::new(0, 0, 640, 672);

/// Upper trigger crop inside `open_outlined.png` (640x672).
const ANDROID_REFERENCE_OPEN_TRIGGER_CROP: VisualCrop = VisualCrop::new(24, 24, 592, 144);

/// Lower menu list crop inside `open_outlined.png` (640x672).
const ANDROID_REFERENCE_OPEN_MENU_CROP: VisualCrop = VisualCrop::new(24, 200, 592, 440);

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
    let outlined_spec = StillVisualSpec::new(
        visuals_root(),
        "select",
        "closed_outlined",
        VisualPlatform::Android,
    )
    .with_crop(ANDROID_REFERENCE_CLOSED_CROP);
    let outlined_bytes = fs::read(outlined_spec.reference_path())
        .expect("Read co-located Android Material closed_outlined reference");
    let cropped_outlined = crop_png(&outlined_bytes, ANDROID_REFERENCE_CLOSED_CROP)
        .expect("Crop Android Material closed_outlined reference");
    assert!(
        !cropped_outlined.is_empty(),
        "Cropped Android Material closed_outlined must contain PNG bytes"
    );
    let outlined_report = assert_still_matches(&outlined_spec, &outlined_bytes);
    assert_eq!(
        outlined_report.compared_width,
        ANDROID_REFERENCE_CLOSED_CROP.width
    );
    assert_eq!(
        outlined_report.compared_height,
        ANDROID_REFERENCE_CLOSED_CROP.height
    );

    let filled_spec = StillVisualSpec::new(
        visuals_root(),
        "select",
        "closed_filled",
        VisualPlatform::Android,
    )
    .with_crop(ANDROID_REFERENCE_CLOSED_CROP);
    let filled_bytes = fs::read(filled_spec.reference_path())
        .expect("Read co-located Android Material closed_filled reference");
    let cropped_filled = crop_png(&filled_bytes, ANDROID_REFERENCE_CLOSED_CROP)
        .expect("Crop Android Material closed_filled reference");
    assert!(
        !cropped_filled.is_empty(),
        "Cropped Android Material closed_filled must contain PNG bytes"
    );
    let filled_report = assert_still_matches(&filled_spec, &filled_bytes);
    assert_eq!(
        filled_report.compared_width,
        ANDROID_REFERENCE_CLOSED_CROP.width
    );
    assert_eq!(
        filled_report.compared_height,
        ANDROID_REFERENCE_CLOSED_CROP.height
    );
    assert_ne!(
        cropped_outlined, cropped_filled,
        "Android Material closed_outlined and closed_filled references must differ"
    );

    let open_spec = StillVisualSpec::new(
        visuals_root(),
        "select",
        "open_outlined",
        VisualPlatform::Android,
    )
    .with_crop(ANDROID_REFERENCE_OPEN_FULL_CROP);
    let open_bytes = fs::read(open_spec.reference_path())
        .expect("Read co-located Android Material open_outlined reference");
    let open_trigger = crop_png(&open_bytes, ANDROID_REFERENCE_OPEN_TRIGGER_CROP)
        .expect("Crop Android Material open_outlined trigger");
    let open_menu = crop_png(&open_bytes, ANDROID_REFERENCE_OPEN_MENU_CROP)
        .expect("Crop Android Material open_outlined menu");
    assert!(
        !open_trigger.is_empty(),
        "Cropped Android Material open_outlined trigger must contain PNG bytes"
    );
    assert!(
        !open_menu.is_empty(),
        "Cropped Android Material open_outlined menu must contain PNG bytes"
    );
    assert_ne!(
        open_trigger, open_menu,
        "Android Material open_outlined trigger and menu crops must differ"
    );
    let open_report = assert_still_matches(&open_spec, &open_bytes);
    assert_eq!(
        open_report.compared_width,
        ANDROID_REFERENCE_OPEN_FULL_CROP.width
    );
    assert_eq!(
        open_report.compared_height,
        ANDROID_REFERENCE_OPEN_FULL_CROP.height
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
