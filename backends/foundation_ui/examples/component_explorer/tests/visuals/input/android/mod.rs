//! Android visual acceptance tests for the `Input` component.
//!
//! Co-located Material 3 sliced references live in `tests/visuals/input/android/references/`.
//! Material 3 and GPUI Kit tests verify all `Input` sections across on-device
//! and server-rendered frame modes.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidVisualDriver, StillVisualSpec, VisualCrop,
    VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Supported Android theme variants for `Input` visual tests.
const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

/// Full bounds of the sliced Material 3 text-field references (`624x216`).
const MATERIAL_INPUT_REFERENCE_CROP: VisualCrop = VisualCrop::new(0, 0, 624, 216);

/// Co-located Material 3 sliced reference names for `Input`.
const MATERIAL_REFERENCE_NAMES: [&str; 5] = [
    "filled_enabled",
    "filled_error",
    "outlined_enabled",
    "outlined_error",
    "outlined_focused",
];

/// Focused section crops inside a `1080x2400` Android viewport capture.
const INPUT_SECTIONS: [(&str, VisualCrop); 21] = [
    ("default-light", VisualCrop::new(32, 240, 1016, 360)),
    ("states-light", VisualCrop::new(32, 620, 1016, 460)),
    ("content-type-light", VisualCrop::new(32, 240, 1016, 1280)),
    ("alignment-light", VisualCrop::new(32, 240, 1016, 260)),
    ("prefix-suffix-light", VisualCrop::new(32, 520, 1016, 460)),
    (
        "composed-states-light",
        VisualCrop::new(32, 1000, 1016, 360),
    ),
    ("currency-light", VisualCrop::new(32, 1380, 1016, 280)),
    ("phone-mask-light", VisualCrop::new(32, 1680, 1016, 300)),
    ("mask-pattern-light", VisualCrop::new(32, 240, 1016, 300)),
    ("validation-light", VisualCrop::new(32, 560, 1016, 240)),
    ("clear-on-escape-light", VisualCrop::new(32, 820, 1016, 260)),
    ("focused-value-light", VisualCrop::new(32, 1100, 1016, 220)),
    (
        "custom-appearance-light",
        VisualCrop::new(32, 1340, 1016, 260),
    ),
    ("context-menu-light", VisualCrop::new(32, 1620, 1016, 260)),
    ("text-color-light", VisualCrop::new(32, 1900, 1016, 240)),
    (
        "atomic-inline-tokens-light",
        VisualCrop::new(32, 240, 1016, 540),
    ),
    ("list-light", VisualCrop::new(32, 800, 1016, 280)),
    ("completion-light", VisualCrop::new(32, 1100, 1016, 300)),
    ("default-cleared-light", VisualCrop::new(32, 240, 1016, 360)),
    ("default-typed-light", VisualCrop::new(32, 240, 1016, 360)),
    ("size-large-light", VisualCrop::new(32, 240, 1016, 380)),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in INPUT_SECTIONS {
                let spec = StillVisualSpec::new(&root, "input", section, VisualPlatform::Android)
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
fn input_android_references_and_crops_are_valid() {
    let root = visuals_root();
    let mut reference_crops = Vec::with_capacity(MATERIAL_REFERENCE_NAMES.len());

    for name in MATERIAL_REFERENCE_NAMES {
        let spec = StillVisualSpec::new(&root, "input", name, VisualPlatform::Android)
            .with_crop(MATERIAL_INPUT_REFERENCE_CROP);
        let bytes = fs::read(spec.reference_path())
            .unwrap_or_else(|error| panic!("Read Android Material {name} reference: {error}"));
        let cropped = crop_png(&bytes, MATERIAL_INPUT_REFERENCE_CROP)
            .unwrap_or_else(|error| panic!("Crop Android Material {name} reference: {error}"));
        assert!(
            !cropped.is_empty(),
            "Cropped Android Material {name} reference must contain PNG bytes"
        );
        let report = assert_still_matches(&spec, &bytes);
        assert_eq!(report.compared_width, MATERIAL_INPUT_REFERENCE_CROP.width);
        assert_eq!(report.compared_height, MATERIAL_INPUT_REFERENCE_CROP.height);
        reference_crops.push((name, cropped));
    }

    assert_ne!(
        reference_crops[0].1, reference_crops[1].1,
        "Android Material filled_enabled and filled_error references must differ"
    );
    assert_ne!(
        reference_crops[2].1, reference_crops[3].1,
        "Android Material outlined_enabled and outlined_error references must differ"
    );
    assert_ne!(
        reference_crops[2].1, reference_crops[4].1,
        "Android Material outlined_enabled and outlined_focused references must differ"
    );
    assert_ne!(
        reference_crops[0].1, reference_crops[2].1,
        "Android Material filled_enabled and outlined_enabled references must differ"
    );

    let specs = build_android_specs();
    assert_eq!(
        specs.len(),
        ANDROID_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * INPUT_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("input/android"));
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
fn input_android_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "input", spec.name, VisualPlatform::Android)
                .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
                .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
