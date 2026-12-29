//! Apple iOS visual acceptance tests for the `Sheet` component.
//!
//! Co-located Apple Human Interface Guidelines (HIG) reference images live in
//! `tests/visuals/sheet/ios/references/`. Each `Sheet` section and open
//! placement uses both `VisualThemeVariant::AppleIos` and
//! `VisualThemeVariant::GpuiKit` across `VisualRenderMode::ALL`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

const SHEET_SECTIONS: [(&str, VisualCrop); 9] = [
    (
        "section-placement-light",
        VisualCrop::new(36, 240, 1107, 300),
    ),
    (
        "section-scrollable-light",
        VisualCrop::new(36, 560, 1107, 260),
    ),
    (
        "section-focus-back-light",
        VisualCrop::new(36, 840, 1107, 320),
    ),
    ("sheet-left-light", VisualCrop::new(0, 180, 820, 2140)),
    ("sheet-right-light", VisualCrop::new(359, 180, 820, 2140)),
    ("sheet-top-light", VisualCrop::new(0, 180, 1179, 1080)),
    ("sheet-bottom-light", VisualCrop::new(0, 1240, 1179, 1080)),
    (
        "sheet-no-overlay-light",
        VisualCrop::new(359, 180, 820, 2140),
    ),
    (
        "sheet-scrollable-custom-size-light",
        VisualCrop::new(419, 180, 760, 2140),
    ),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in SHEET_SECTIONS {
                let spec = StillVisualSpec::new(&root, "sheet", section, VisualPlatform::Ios)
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
fn sheet_ios_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "sheet", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
