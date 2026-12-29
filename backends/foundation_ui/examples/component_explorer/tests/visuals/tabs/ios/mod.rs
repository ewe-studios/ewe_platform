//! Apple iOS visual acceptance tests for the `Tabs` component.
//!
//! Verified Apple Human Interface Guidelines (HIG) sliced Portable Network
//! Graphics (PNG) references live in `tests/visuals/tabs/ios/references/`.
//! Each `Tabs` section uses both `VisualThemeVariant::AppleIos` and
//! `VisualThemeVariant::GpuiKit` across on-device and server-rendered modes.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Focused section crop rectangles inside a 1206x2622 iOS Simulator frame.
const TABS_SECTIONS: [(&str, VisualCrop); 8] = [
    ("standard-light", VisualCrop::new(36, 260, 1134, 240)),
    ("underline-light", VisualCrop::new(36, 520, 1134, 240)),
    ("pill-light", VisualCrop::new(36, 780, 1134, 240)),
    ("outline-light", VisualCrop::new(36, 1040, 1134, 240)),
    ("segmented-light", VisualCrop::new(36, 1300, 1134, 240)),
    ("folder-light", VisualCrop::new(36, 1560, 1134, 380)),
    ("dynamic-light", VisualCrop::new(36, 260, 1134, 340)),
    ("fill-light", VisualCrop::new(36, 620, 1134, 240)),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in TABS_SECTIONS {
                let spec = StillVisualSpec::new(&root, "tabs", section, VisualPlatform::Ios)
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
fn tabs_ios_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "tabs", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
