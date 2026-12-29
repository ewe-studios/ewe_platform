//! Apple iOS visual acceptance tests for the `Button` component.
//!
//! Verified Apple Human Interface Guidelines (HIG) sliced Portable Network
//! Graphics (PNG) references live in `tests/visuals/button/ios/references/`.
//! Each `Button` section uses both `VisualThemeVariant::AppleIos` and
//! `VisualThemeVariant::GpuiKit` across on-device and server-rendered modes.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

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
