//! Android visual acceptance tests for the `Slider` component.
//!
//! Co-located Material 3 sliced references live in `tests/visuals/slider/android/references/`.
//! Each `Slider` section uses both Material 3 and GPUI Kit theme variants across
//! on-device and server-rendered frame modes.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidVisualDriver, StillVisualSpec, VisualCrop,
    VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Supported Android theme variants for `Slider` visual tests.
const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

/// Full bounds of the sliced Material 3 standard slider reference (`704x152`).
const MATERIAL_STANDARD_REFERENCE_CROP: VisualCrop = VisualCrop::new(0, 0, 704, 152);

/// Full bounds of the sliced Material 3 range slider reference (`704x152`).
const MATERIAL_RANGE_REFERENCE_CROP: VisualCrop = VisualCrop::new(0, 0, 704, 152);

/// Focused section crops for a `1080x2400` Android viewport capture.
const SLIDER_SECTIONS: [(&str, VisualCrop); 9] = [
    ("default-light", VisualCrop::new(32, 240, 1016, 320)),
    ("range-light", VisualCrop::new(32, 580, 1016, 320)),
    ("reverse-light", VisualCrop::new(32, 920, 1016, 280)),
    ("duration-ticks-light", VisualCrop::new(32, 1220, 1016, 340)),
    (
        "color-temperature-light",
        VisualCrop::new(32, 1580, 1016, 340),
    ),
    (
        "vertical-color-picker-light",
        VisualCrop::new(32, 240, 1016, 560),
    ),
    ("playback-speed-light", VisualCrop::new(32, 820, 1016, 280)),
    ("output-level-light", VisualCrop::new(32, 1120, 1016, 280)),
    (
        "disabled-default-light",
        VisualCrop::new(32, 240, 1016, 320),
    ),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in SLIDER_SECTIONS {
                let spec = StillVisualSpec::new(&root, "slider", section, VisualPlatform::Android)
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
fn slider_android_references_and_crops_are_valid() {
    let root = visuals_root();

    let standard_spec = StillVisualSpec::new(&root, "slider", "standard", VisualPlatform::Android)
        .with_crop(MATERIAL_STANDARD_REFERENCE_CROP);
    let standard_bytes = fs::read(standard_spec.reference_path())
        .expect("Read co-located Android Material standard slider reference");
    let cropped_standard = crop_png(&standard_bytes, MATERIAL_STANDARD_REFERENCE_CROP)
        .expect("Crop Android Material standard slider reference");
    assert!(
        !cropped_standard.is_empty(),
        "Cropped Android Material standard slider reference must contain PNG bytes"
    );
    let standard_report = assert_still_matches(&standard_spec, &standard_bytes);
    assert_eq!(
        standard_report.compared_width,
        MATERIAL_STANDARD_REFERENCE_CROP.width
    );
    assert_eq!(
        standard_report.compared_height,
        MATERIAL_STANDARD_REFERENCE_CROP.height
    );

    let range_spec = StillVisualSpec::new(&root, "slider", "range", VisualPlatform::Android)
        .with_crop(MATERIAL_RANGE_REFERENCE_CROP);
    let range_bytes = fs::read(range_spec.reference_path())
        .expect("Read co-located Android Material range slider reference");
    let cropped_range = crop_png(&range_bytes, MATERIAL_RANGE_REFERENCE_CROP)
        .expect("Crop Android Material range slider reference");
    assert!(
        !cropped_range.is_empty(),
        "Cropped Android Material range slider reference must contain PNG bytes"
    );
    let range_report = assert_still_matches(&range_spec, &range_bytes);
    assert_eq!(
        range_report.compared_width,
        MATERIAL_RANGE_REFERENCE_CROP.width
    );
    assert_eq!(
        range_report.compared_height,
        MATERIAL_RANGE_REFERENCE_CROP.height
    );
    assert_ne!(
        cropped_standard, cropped_range,
        "Android standard and range slider references must differ"
    );

    let specs = build_android_specs();
    assert_eq!(
        specs.len(),
        ANDROID_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * SLIDER_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("slider/android"));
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
fn slider_android_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "slider", spec.name, VisualPlatform::Android)
                .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
                .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
