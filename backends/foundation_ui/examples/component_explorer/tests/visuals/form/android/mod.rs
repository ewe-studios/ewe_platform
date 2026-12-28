//! Android visual acceptance tests for the `Form` component.
//!
//! Co-located Material 3 sliced references live in `tests/visuals/form/android/references/`.
//! Material 3 and GPUI Kit tests verify all `Form` sections across on-device
//! and server-rendered frame modes.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidVisualDriver, StillVisualSpec, VisualCrop,
    VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Supported Android theme variants for `Form` visual tests.
const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

/// Full `vertical_form.png` (744x620) Material 3 vertical form reference.
const MATERIAL_FORM_FULL_CROP: VisualCrop = VisualCrop::new(0, 0, 744, 620);

/// Upper fields crop inside `vertical_form.png` (744x620).
const MATERIAL_FORM_UPPER_CROP: VisualCrop = VisualCrop::new(0, 0, 744, 310);

/// Lower fields crop inside `vertical_form.png` (744x620).
const MATERIAL_FORM_LOWER_CROP: VisualCrop = VisualCrop::new(0, 310, 744, 310);

/// Focused section crops inside a `1080x2400` Android viewport capture.
const FORM_SECTIONS: [(&str, VisualCrop); 14] = [
    (
        "default-vertical-light",
        VisualCrop::new(32, 240, 1016, 1560),
    ),
    ("name-field-light", VisualCrop::new(32, 240, 1016, 180)),
    ("email-field-light", VisualCrop::new(32, 430, 1016, 180)),
    ("bio-field-light", VisualCrop::new(32, 620, 1016, 360)),
    (
        "full-width-field-light",
        VisualCrop::new(32, 990, 1016, 100),
    ),
    ("birthday-field-light", VisualCrop::new(32, 1100, 1016, 200)),
    (
        "newsletter-field-light",
        VisualCrop::new(32, 1310, 1016, 120),
    ),
    ("color-field-light", VisualCrop::new(32, 1440, 1016, 180)),
    (
        "future-events-field-light",
        VisualCrop::new(32, 1630, 1016, 120),
    ),
    ("horizontal-light", VisualCrop::new(32, 240, 1016, 1480)),
    ("multicolumn-light", VisualCrop::new(32, 240, 1016, 1120)),
    ("options-menu-light", VisualCrop::new(660, 180, 380, 220)),
    ("size-xsmall-light", VisualCrop::new(32, 240, 1016, 1420)),
    ("size-large-light", VisualCrop::new(32, 240, 1016, 1720)),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in FORM_SECTIONS {
                let spec = StillVisualSpec::new(&root, "form", section, VisualPlatform::Android)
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
fn form_android_references_and_crops_are_valid() {
    let root = visuals_root();
    let spec = StillVisualSpec::new(&root, "form", "vertical_form", VisualPlatform::Android)
        .with_crop(MATERIAL_FORM_FULL_CROP);
    let bytes =
        fs::read(spec.reference_path()).expect("Read Android Material vertical_form reference");
    let upper = crop_png(&bytes, MATERIAL_FORM_UPPER_CROP)
        .expect("Crop Android Material vertical_form upper half");
    let lower = crop_png(&bytes, MATERIAL_FORM_LOWER_CROP)
        .expect("Crop Android Material vertical_form lower half");
    assert!(
        !upper.is_empty(),
        "Upper Android Material vertical_form crop must contain PNG bytes"
    );
    assert!(
        !lower.is_empty(),
        "Lower Android Material vertical_form crop must contain PNG bytes"
    );
    assert_ne!(
        upper, lower,
        "Upper and lower Android Material vertical_form crops must differ"
    );
    let report = assert_still_matches(&spec, &bytes);
    assert_eq!(report.compared_width, MATERIAL_FORM_FULL_CROP.width);
    assert_eq!(report.compared_height, MATERIAL_FORM_FULL_CROP.height);

    let specs = build_android_specs();
    assert_eq!(
        specs.len(),
        ANDROID_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * FORM_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("form/android"));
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
fn form_android_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "form", spec.name, VisualPlatform::Android)
                .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
                .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
