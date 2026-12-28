//! Apple iOS visual acceptance tests for the `Button` component.
//!
//! Verified Apple Human Interface Guidelines (HIG) sliced Portable Network
//! Graphics (PNG) references live in `tests/visuals/button/ios/references/`.
//! Each `Button` section uses both `VisualThemeVariant::AppleIos` and
//! `VisualThemeVariant::GpuiKit` across on-device and server-rendered modes.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Co-located Apple HIG sliced references and their exact pixel dimensions.
const APPLE_HIG_SLICED_REFERENCES: [(&str, VisualCrop); 2] = [
    ("button", VisualCrop::new(0, 0, 444, 200)),
    ("button-glass-ios27", VisualCrop::new(0, 0, 214, 164)),
];

/// Focused section crop rectangles inside a 1206x2622 iOS Simulator frame.
const BUTTON_SECTIONS: [(&str, VisualCrop); 12] = [
    ("pressed-light", VisualCrop::new(36, 260, 1134, 280)),
    ("variants-light", VisualCrop::new(36, 560, 1134, 460)),
    ("icons-light", VisualCrop::new(36, 1040, 1134, 380)),
    ("progress-light", VisualCrop::new(36, 1440, 1134, 320)),
    ("outline-light", VisualCrop::new(36, 260, 1134, 500)),
    ("dropdown-light", VisualCrop::new(36, 780, 1134, 420)),
    (
        "horizontal-group-light",
        VisualCrop::new(36, 1220, 1134, 280),
    ),
    ("vertical-group-light", VisualCrop::new(36, 1520, 1134, 420)),
    ("selection-group-light", VisualCrop::new(36, 260, 1134, 300)),
    ("icon-only-light", VisualCrop::new(36, 580, 1134, 280)),
    ("custom-size-light", VisualCrop::new(36, 880, 1134, 280)),
    ("custom-color-light", VisualCrop::new(36, 1180, 1134, 300)),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in BUTTON_SECTIONS {
                let spec = StillVisualSpec::new(&root, "button", section, VisualPlatform::Ios)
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
fn button_ios_references_and_crops_are_valid() {
    let root = visuals_root();
    let mut captured_crops = Vec::with_capacity(APPLE_HIG_SLICED_REFERENCES.len());

    for (name, crop) in APPLE_HIG_SLICED_REFERENCES {
        let spec = StillVisualSpec::new(&root, "button", name, VisualPlatform::Ios).with_crop(crop);
        let bytes = fs::read(spec.reference_path())
            .unwrap_or_else(|error| panic!("Read Apple HIG reference `{name}`: {error}"));
        let cropped = crop_png(&bytes, crop)
            .unwrap_or_else(|error| panic!("Crop Apple HIG reference `{name}`: {error}"));
        assert!(
            !cropped.is_empty(),
            "Cropped Apple HIG reference `{name}` must contain PNG bytes"
        );
        let report = assert_still_matches(&spec, &bytes);
        assert_eq!(report.compared_width, crop.width);
        assert_eq!(report.compared_height, crop.height);
        captured_crops.push((name, cropped));
    }

    assert_ne!(
        captured_crops[0].1, captured_crops[1].1,
        "Standard and glass iOS button references must differ"
    );

    let specs = build_ios_specs();
    assert_eq!(
        specs.len(),
        IOS_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * BUTTON_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("button/ios"));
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
fn button_ios_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "button", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
