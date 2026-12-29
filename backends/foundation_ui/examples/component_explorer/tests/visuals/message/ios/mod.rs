//! Apple iOS visual acceptance tests for the `Message` component.
//!
//! Verified Apple Human Interface Guidelines (HIG) sliced Portable Network
//! Graphics (PNG) references live in `tests/visuals/message/ios/references/`.
//! Each `Message` section uses both `VisualThemeVariant::AppleIos` and
//! `VisualThemeVariant::GpuiKit` across on-device and server-rendered modes.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Focused section crop rectangles inside a 1206x2622 iOS Simulator frame.
const MESSAGE_SECTIONS: [(&str, VisualCrop); 11] = [
    ("alignment-light", VisualCrop::new(36, 260, 1134, 480)),
    ("avatar-light", VisualCrop::new(36, 760, 1134, 540)),
    (
        "header-and-footer-light",
        VisualCrop::new(36, 1320, 1134, 480),
    ),
    ("actions-light", VisualCrop::new(36, 1820, 1134, 440)),
    ("attachment-light", VisualCrop::new(36, 260, 1134, 580)),
    (
        "multiple-bubbles-light",
        VisualCrop::new(36, 860, 1134, 560),
    ),
    ("group-light", VisualCrop::new(36, 1440, 1134, 400)),
    ("custom-surface-light", VisualCrop::new(36, 1860, 1134, 360)),
    ("ghost-light", VisualCrop::new(36, 260, 1134, 340)),
    ("imessage-light", VisualCrop::new(36, 620, 1134, 580)),
    (
        "android-messages-light",
        VisualCrop::new(36, 1220, 1134, 580),
    ),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in MESSAGE_SECTIONS {
                let spec = StillVisualSpec::new(&root, "message", section, VisualPlatform::Ios)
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
fn message_ios_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "message", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
