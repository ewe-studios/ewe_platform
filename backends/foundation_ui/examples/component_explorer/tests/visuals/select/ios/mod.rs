//! Apple iOS visual acceptance tests for the `Select` component.
//!
//! Co-located reference captures live in `tests/visuals/select/ios/references/`.
//! Apple Human Interface Guidelines (HIG) and GPUI Kit tests verify all `Select`
//! sections across on-device and server-rendered frame modes.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Section crop rectangles inside a 1179x2556 iOS Simulator capture.
const SELECT_SECTIONS: [(&str, VisualCrop); 13] = [
    (
        "search-and-clear-light",
        VisualCrop::new(36, 260, 1107, 240),
    ),
    ("menu-width-light", VisualCrop::new(36, 520, 1107, 240)),
    ("disabled-light", VisualCrop::new(36, 780, 1107, 240)),
    ("title-prefix-light", VisualCrop::new(36, 1040, 1107, 240)),
    ("menu-height-light", VisualCrop::new(36, 1300, 1107, 240)),
    (
        "variable-height-light",
        VisualCrop::new(36, 1560, 1107, 240),
    ),
    (
        "variable-long-text-light",
        VisualCrop::new(36, 1820, 1107, 240),
    ),
    ("search-light", VisualCrop::new(36, 2080, 1107, 240)),
    ("empty-light", VisualCrop::new(36, 260, 1107, 240)),
    (
        "custom-appearance-light",
        VisualCrop::new(36, 520, 1107, 260),
    ),
    ("values-light", VisualCrop::new(36, 800, 1107, 320)),
    ("dropdown-open-light", VisualCrop::new(36, 520, 1107, 720)),
    ("size-large-light", VisualCrop::new(36, 260, 1107, 260)),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in SELECT_SECTIONS {
                let spec = StillVisualSpec::new(&root, "select", section, VisualPlatform::Ios)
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
fn select_ios_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "select", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
