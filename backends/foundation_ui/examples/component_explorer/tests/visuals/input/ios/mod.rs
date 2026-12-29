//! Apple iOS visual acceptance tests for the `Input` component.
//!
//! Co-located Apple Human Interface Guidelines (HIG) sliced references live in
//! `tests/visuals/input/ios/references/`.
//! Apple iOS and GPUI Kit tests verify all `Input` sections across on-device
//! and server-rendered frame modes.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Supported iOS theme variants for `Input` visual tests.
const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Focused section crops inside a `1179x2556` iOS Simulator viewport capture.
const INPUT_SECTIONS: [(&str, VisualCrop); 21] = [
    ("default-light", VisualCrop::new(36, 260, 1107, 380)),
    ("states-light", VisualCrop::new(36, 660, 1107, 480)),
    ("content-type-light", VisualCrop::new(36, 260, 1107, 1320)),
    ("alignment-light", VisualCrop::new(36, 260, 1107, 280)),
    ("prefix-suffix-light", VisualCrop::new(36, 560, 1107, 480)),
    (
        "composed-states-light",
        VisualCrop::new(36, 1060, 1107, 380),
    ),
    ("currency-light", VisualCrop::new(36, 1460, 1107, 300)),
    ("phone-mask-light", VisualCrop::new(36, 1780, 1107, 320)),
    ("mask-pattern-light", VisualCrop::new(36, 260, 1107, 320)),
    ("validation-light", VisualCrop::new(36, 600, 1107, 260)),
    ("clear-on-escape-light", VisualCrop::new(36, 880, 1107, 280)),
    ("focused-value-light", VisualCrop::new(36, 1180, 1107, 240)),
    (
        "custom-appearance-light",
        VisualCrop::new(36, 1440, 1107, 280),
    ),
    ("context-menu-light", VisualCrop::new(36, 1740, 1107, 280)),
    ("text-color-light", VisualCrop::new(36, 2040, 1107, 260)),
    (
        "atomic-inline-tokens-light",
        VisualCrop::new(36, 260, 1107, 560),
    ),
    ("list-light", VisualCrop::new(36, 840, 1107, 300)),
    ("completion-light", VisualCrop::new(36, 1160, 1107, 320)),
    ("default-cleared-light", VisualCrop::new(36, 260, 1107, 380)),
    ("default-typed-light", VisualCrop::new(36, 260, 1107, 380)),
    ("size-large-light", VisualCrop::new(36, 260, 1107, 400)),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in INPUT_SECTIONS {
                let spec = StillVisualSpec::new(&root, "input", section, VisualPlatform::Ios)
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
fn input_ios_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "input", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
