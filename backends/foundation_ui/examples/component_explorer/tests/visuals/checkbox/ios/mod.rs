//! Apple iOS visual acceptance tests for the `Checkbox` component.
//!
//! Co-located Apple Human Interface Guidelines (HIG) reference images live in
//! `tests/visuals/checkbox/ios/references/`. Each `Checkbox` section uses both
//! `VisualThemeVariant::AppleIos` and `VisualThemeVariant::GpuiKit` across
//! `VisualRenderMode::ALL`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

const CHECKBOX_SECTIONS: [(&str, VisualCrop); 7] = [
    ("default-light", VisualCrop::new(36, 260, 1107, 280)),
    ("unlabelled-light", VisualCrop::new(36, 560, 1107, 240)),
    ("indeterminate-light", VisualCrop::new(36, 820, 1107, 500)),
    ("disabled-light", VisualCrop::new(36, 1340, 1107, 280)),
    ("labels-light", VisualCrop::new(36, 1640, 1107, 600)),
    ("size-menu-light", VisualCrop::new(660, 200, 460, 380)),
    ("size-large-light", VisualCrop::new(36, 260, 1107, 320)),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in CHECKBOX_SECTIONS {
                let spec = StillVisualSpec::new(&root, "checkbox", section, VisualPlatform::Ios)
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
fn checkbox_ios_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "checkbox", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
