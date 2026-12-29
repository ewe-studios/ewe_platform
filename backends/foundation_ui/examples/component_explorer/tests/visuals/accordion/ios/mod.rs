//! Apple iOS visual acceptance tests for the `Accordion` component.
//!
//! Verified Apple Human Interface Guidelines (HIG) sliced Portable Network
//! Graphics (PNG) references live in `tests/visuals/accordion/ios/references/`.
//! Each `Accordion` section uses both `VisualThemeVariant::AppleIos` and
//! `VisualThemeVariant::GpuiKit` across on-device and server-rendered modes.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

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
