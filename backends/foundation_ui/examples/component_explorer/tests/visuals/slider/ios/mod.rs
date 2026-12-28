//! Apple iOS visual acceptance tests for the `Slider` component.
//!
//! Co-located Apple Human Interface Guidelines (HIG) sliced references live in
//! `tests/visuals/slider/ios/references/`.
//! Each `Slider` section uses both Apple iOS and GPUI Kit theme variants across
//! on-device and server-rendered frame modes.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Supported iOS theme variants for `Slider` visual tests.
const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Full bounds of the sliced Apple HIG slider reference (`460x88`).
const APPLE_HIG_SLIDER_REFERENCE_CROP: VisualCrop = VisualCrop::new(0, 0, 460, 88);

/// Focused section crops for a `1206x2622` iOS Simulator viewport capture.
const SLIDER_SECTIONS: [(&str, VisualCrop); 9] = [
    ("default-light", VisualCrop::new(36, 260, 1134, 340)),
    ("range-light", VisualCrop::new(36, 620, 1134, 340)),
    ("reverse-light", VisualCrop::new(36, 980, 1134, 300)),
    ("duration-ticks-light", VisualCrop::new(36, 1300, 1134, 360)),
    (
        "color-temperature-light",
        VisualCrop::new(36, 1680, 1134, 360),
    ),
    (
        "vertical-color-picker-light",
        VisualCrop::new(36, 260, 1134, 600),
    ),
    ("playback-speed-light", VisualCrop::new(36, 880, 1134, 300)),
    ("output-level-light", VisualCrop::new(36, 1200, 1134, 300)),
    (
        "disabled-default-light",
        VisualCrop::new(36, 260, 1134, 340),
    ),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in SLIDER_SECTIONS {
                let spec = StillVisualSpec::new(&root, "slider", section, VisualPlatform::Ios)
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
fn slider_ios_references_and_crops_are_valid() {
    let root = visuals_root();

    let hig_spec = StillVisualSpec::new(&root, "slider", "slider", VisualPlatform::Ios)
        .with_crop(APPLE_HIG_SLIDER_REFERENCE_CROP);
    let hig_bytes =
        fs::read(hig_spec.reference_path()).expect("Read co-located Apple HIG slider reference");
    let cropped_hig = crop_png(&hig_bytes, APPLE_HIG_SLIDER_REFERENCE_CROP)
        .expect("Crop Apple HIG slider reference");
    assert!(
        !cropped_hig.is_empty(),
        "Cropped Apple HIG slider reference must contain PNG bytes"
    );
    let hig_report = assert_still_matches(&hig_spec, &hig_bytes);
    assert_eq!(
        hig_report.compared_width,
        APPLE_HIG_SLIDER_REFERENCE_CROP.width
    );
    assert_eq!(
        hig_report.compared_height,
        APPLE_HIG_SLIDER_REFERENCE_CROP.height
    );

    let specs = build_ios_specs();
    assert_eq!(
        specs.len(),
        IOS_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * SLIDER_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("slider/ios"));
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
fn slider_ios_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "slider", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
