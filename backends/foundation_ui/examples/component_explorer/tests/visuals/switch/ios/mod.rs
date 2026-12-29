//! Apple iOS visual acceptance tests for the `Switch` component.
//!
//! Co-located reference captures live in `tests/visuals/switch/ios/references/`.
//! Apple Human Interface Guidelines (HIG) and GPUI Kit tests verify all `Switch`
//! sections across on-device and server-rendered frame modes.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Section crop rectangles inside a 1179x2556 iOS Simulator capture.
const SWITCH_SECTIONS: [(&str, VisualCrop); 6] = [
    ("default-light", VisualCrop::new(36, 260, 1107, 440)),
    ("long-labels-light", VisualCrop::new(36, 720, 1107, 440)),
    ("disabled-light", VisualCrop::new(36, 1180, 1107, 280)),
    ("color-light", VisualCrop::new(36, 1480, 1107, 280)),
    ("default-toggled-light", VisualCrop::new(36, 260, 1107, 440)),
    ("size-large-light", VisualCrop::new(36, 260, 1107, 460)),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in SWITCH_SECTIONS {
                let spec = StillVisualSpec::new(&root, "switch", section, VisualPlatform::Ios)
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
fn switch_ios_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "switch", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
