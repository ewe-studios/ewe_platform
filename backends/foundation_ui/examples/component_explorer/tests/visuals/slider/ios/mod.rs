//! Apple iOS visual acceptance tests for the `Slider` component.
//!
//! Co-located Apple Human Interface Guidelines (HIG) sliced references live in
//! `tests/visuals/slider/ios/references/`.
//! Each `Slider` section uses both Apple iOS and GPUI Kit theme variants across
//! on-device and server-rendered frame modes.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Supported iOS theme variants for `Slider` visual tests.
const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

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
