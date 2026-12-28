//! Apple iOS visual acceptance tests for the `Form` component.
//!
//! Co-located Apple Human Interface Guidelines (HIG) sliced references live in
//! `tests/visuals/form/ios/references/`.
//! Apple iOS and GPUI Kit tests verify all `Form` sections across on-device
//! and server-rendered frame modes.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Supported iOS theme variants for `Form` visual tests.
const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Full `grouped-event-form.png` (512x308) Apple HIG grouped form reference.
const APPLE_HIG_FORM_FULL_CROP: VisualCrop = VisualCrop::new(0, 0, 512, 308);

/// Upper rows crop inside `grouped-event-form.png` (512x308).
const APPLE_HIG_FORM_UPPER_CROP: VisualCrop = VisualCrop::new(0, 0, 512, 154);

/// Lower rows crop inside `grouped-event-form.png` (512x308).
const APPLE_HIG_FORM_LOWER_CROP: VisualCrop = VisualCrop::new(0, 154, 512, 154);

/// Focused section crops inside a `1179x2556` iOS Simulator viewport capture.
const FORM_SECTIONS: [(&str, VisualCrop); 14] = [
    (
        "default-vertical-light",
        VisualCrop::new(36, 260, 1107, 1640),
    ),
    ("name-field-light", VisualCrop::new(36, 260, 1107, 190)),
    ("email-field-light", VisualCrop::new(36, 460, 1107, 190)),
    ("bio-field-light", VisualCrop::new(36, 660, 1107, 380)),
    (
        "full-width-field-light",
        VisualCrop::new(36, 1050, 1107, 110),
    ),
    ("birthday-field-light", VisualCrop::new(36, 1170, 1107, 210)),
    (
        "newsletter-field-light",
        VisualCrop::new(36, 1390, 1107, 130),
    ),
    ("color-field-light", VisualCrop::new(36, 1530, 1107, 190)),
    (
        "future-events-field-light",
        VisualCrop::new(36, 1730, 1107, 130),
    ),
    ("horizontal-light", VisualCrop::new(36, 260, 1107, 1540)),
    ("multicolumn-light", VisualCrop::new(36, 260, 1107, 1180)),
    ("options-menu-light", VisualCrop::new(720, 190, 410, 240)),
    ("size-xsmall-light", VisualCrop::new(36, 260, 1107, 1480)),
    ("size-large-light", VisualCrop::new(36, 260, 1107, 1800)),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in FORM_SECTIONS {
                let spec = StillVisualSpec::new(&root, "form", section, VisualPlatform::Ios)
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
fn form_ios_references_and_crops_are_valid() {
    let root = visuals_root();
    let spec = StillVisualSpec::new(&root, "form", "grouped-event-form", VisualPlatform::Ios)
        .with_crop(APPLE_HIG_FORM_FULL_CROP);
    let bytes =
        fs::read(spec.reference_path()).expect("Read Apple HIG grouped-event-form reference");
    let upper = crop_png(&bytes, APPLE_HIG_FORM_UPPER_CROP)
        .expect("Crop Apple HIG grouped-event-form upper half");
    let lower = crop_png(&bytes, APPLE_HIG_FORM_LOWER_CROP)
        .expect("Crop Apple HIG grouped-event-form lower half");
    assert!(
        !upper.is_empty(),
        "Upper Apple HIG grouped-event-form crop must contain PNG bytes"
    );
    assert!(
        !lower.is_empty(),
        "Lower Apple HIG grouped-event-form crop must contain PNG bytes"
    );
    assert_ne!(
        upper, lower,
        "Upper and lower Apple HIG grouped-event-form crops must differ"
    );
    let report = assert_still_matches(&spec, &bytes);
    assert_eq!(report.compared_width, APPLE_HIG_FORM_FULL_CROP.width);
    assert_eq!(report.compared_height, APPLE_HIG_FORM_FULL_CROP.height);

    let specs = build_ios_specs();
    assert_eq!(
        specs.len(),
        IOS_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * FORM_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("form/ios"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("ios-on-device-")
                || name.starts_with("ios-server-")
                || name.starts_with("gpuikit-on-device-")
                || name.starts_with("gpuikit-server-"),
            "Unexpected iOS artifact name: {name}"
        );
    }
}

#[test]
#[ignore = "requires booted iOS Simulator"]
fn form_ios_capture_sections() {
    let driver = IosVisualDriver::default();
    assert!(
        driver.is_simulator_booted(),
        "Boot an iOS Simulator before running iOS visual capture"
    );

    for (spec, crop) in build_ios_specs() {
        let cropped_png = driver
            .capture_cropped_png(crop)
            .unwrap_or_else(|error| panic!("Capture iOS {}: {error}", spec.artifact_name()));
        let spec_without_double_crop =
            StillVisualSpec::new(visuals_root(), "form", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
