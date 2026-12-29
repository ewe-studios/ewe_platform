//! Apple iOS visual acceptance tests for the `Combobox` component.
//!
//! Co-located reference captures live in `tests/visuals/combobox/ios/references/`.
//! Apple Human Interface Guidelines (HIG) and GPUI Kit tests verify all `Combobox`
//! sections across on-device and server-rendered frame modes.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Section crop rectangles inside a 1179x2556 iOS Simulator capture.
const COMBOBOX_SECTIONS: [(&str, VisualCrop); 15] = [
    ("default-light", VisualCrop::new(36, 260, 1107, 240)),
    ("multiple-light", VisualCrop::new(36, 520, 1107, 240)),
    ("groups-light", VisualCrop::new(36, 780, 1107, 240)),
    ("disabled-light", VisualCrop::new(36, 1040, 1107, 240)),
    ("icons-light", VisualCrop::new(36, 1300, 1107, 240)),
    ("check-light", VisualCrop::new(36, 1560, 1107, 240)),
    ("footer-light", VisualCrop::new(36, 1820, 1107, 240)),
    ("custom-light", VisualCrop::new(36, 2080, 1107, 240)),
    ("badges-light", VisualCrop::new(36, 260, 1107, 240)),
    ("maximum-light", VisualCrop::new(36, 520, 1107, 240)),
    ("pinned-light", VisualCrop::new(36, 780, 1107, 240)),
    ("rich-light", VisualCrop::new(36, 1040, 1107, 240)),
    ("overflow-light", VisualCrop::new(36, 1300, 1107, 240)),
    ("count-light", VisualCrop::new(36, 1560, 1107, 240)),
    ("values-light", VisualCrop::new(36, 1820, 1107, 320)),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in COMBOBOX_SECTIONS {
                let spec = StillVisualSpec::new(&root, "combobox", section, VisualPlatform::Ios)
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
fn combobox_ios_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "combobox", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
