//! Apple iOS visual acceptance tests for the `Chart` component.
//!
//! Verified Apple Human Interface Guidelines (HIG) sliced Portable Network
//! Graphics (PNG) references live in `tests/visuals/chart/ios/references/`.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Co-located Apple HIG sliced references and their exact pixel dimensions.
const APPLE_HIG_SLICED_REFERENCES: [(&str, VisualCrop); 1] =
    [("chart-steps-bar", VisualCrop::new(0, 0, 564, 602))];

/// Focused section crop rectangles inside a 1206x2622 iOS Simulator frame.
const CHART_SECTIONS: [(&str, VisualCrop); 6] = [
    ("area-light", VisualCrop::new(36, 260, 1134, 500)),
    ("bar-light", VisualCrop::new(36, 780, 1134, 500)),
    ("pie-light", VisualCrop::new(36, 1300, 1134, 500)),
    ("radar-light", VisualCrop::new(36, 260, 1134, 500)),
    ("candlestick-light", VisualCrop::new(36, 780, 1134, 500)),
    ("sankey-light", VisualCrop::new(36, 1300, 1134, 560)),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in CHART_SECTIONS {
                let spec = StillVisualSpec::new(&root, "chart", section, VisualPlatform::Ios)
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
fn chart_ios_references_and_crops_are_valid() {
    let root = visuals_root();
    for (name, crop) in APPLE_HIG_SLICED_REFERENCES {
        let spec = StillVisualSpec::new(&root, "chart", name, VisualPlatform::Ios).with_crop(crop);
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
    }

    let specs = build_ios_specs();
    assert_eq!(
        specs.len(),
        IOS_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * CHART_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("chart/ios"));
    }
}

#[test]
#[ignore = "requires booted iOS Simulator"]
fn chart_ios_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "chart", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
