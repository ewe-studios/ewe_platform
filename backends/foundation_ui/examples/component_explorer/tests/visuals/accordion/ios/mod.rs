//! Apple iOS visual acceptance tests for the `Accordion` component.
//!
//! Verified Apple Human Interface Guidelines (HIG) sliced Portable Network
//! Graphics (PNG) references live in `tests/visuals/accordion/ios/references/`.
//! Each `Accordion` section uses both `VisualThemeVariant::AppleIos` and
//! `VisualThemeVariant::GpuiKit` across on-device and server-rendered modes.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Full `accordion-ios.png` (760x580) Apple HIG collapsible reference.
const IOS_ACCORDION_FULL_CROP: VisualCrop = VisualCrop::new(0, 0, 760, 580);

/// Header row crop inside `accordion-ios.png`.
const IOS_ACCORDION_HEADER_CROP: VisualCrop = VisualCrop::new(36, 36, 688, 120);

/// Expanded body text crop inside `accordion-ios.png`.
const IOS_ACCORDION_BODY_CROP: VisualCrop = VisualCrop::new(36, 200, 688, 280);

/// Focused section crop rectangles inside a 1206x2622 iOS Simulator frame.
const ACCORDION_SECTIONS: [(&str, VisualCrop); 5] = [
    ("default-light", VisualCrop::new(36, 260, 1134, 660)),
    (
        "default-content-open-light",
        VisualCrop::new(36, 260, 1134, 720),
    ),
    ("custom-light", VisualCrop::new(36, 980, 1134, 660)),
    ("size-menu-light", VisualCrop::new(620, 200, 540, 380)),
    ("options-menu-light", VisualCrop::new(620, 200, 540, 380)),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in ACCORDION_SECTIONS {
                let spec = StillVisualSpec::new(&root, "accordion", section, VisualPlatform::Ios)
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
fn accordion_ios_references_and_crops_are_valid() {
    let root = visuals_root();
    let spec = StillVisualSpec::new(&root, "accordion", "accordion-ios", VisualPlatform::Ios)
        .with_crop(IOS_ACCORDION_FULL_CROP);
    let bytes =
        fs::read(spec.reference_path()).expect("Read co-located Apple HIG accordion reference");

    let full =
        crop_png(&bytes, IOS_ACCORDION_FULL_CROP).expect("Crop full Apple HIG accordion reference");
    let header =
        crop_png(&bytes, IOS_ACCORDION_HEADER_CROP).expect("Crop Apple HIG accordion header");
    let body = crop_png(&bytes, IOS_ACCORDION_BODY_CROP).expect("Crop Apple HIG accordion body");
    assert!(!full.is_empty(), "Full iOS reference must be non-empty");
    assert!(!header.is_empty(), "iOS header crop must be non-empty");
    assert!(!body.is_empty(), "iOS body crop must be non-empty");
    assert_ne!(
        header, body,
        "Accordion header and expanded body crops must differ"
    );

    let report = assert_still_matches(&spec, &bytes);
    assert_eq!(report.compared_width, IOS_ACCORDION_FULL_CROP.width);
    assert_eq!(report.compared_height, IOS_ACCORDION_FULL_CROP.height);

    let specs = build_ios_specs();
    assert_eq!(
        specs.len(),
        IOS_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * ACCORDION_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("accordion/ios"));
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
fn accordion_ios_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "accordion", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
