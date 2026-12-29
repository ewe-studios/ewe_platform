//! Apple iOS visual acceptance tests for the `Menu` component.
//!
//! Co-located Apple Human Interface Guidelines (HIG) reference images live in
//! `tests/visuals/menu/ios/references/`. Each `Menu` section uses both
//! `VisualThemeVariant::AppleIos` and `VisualThemeVariant::GpuiKit` across
//! `VisualRenderMode::ALL`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

const MENU_SECTIONS: [(&str, VisualCrop); 11] = [
    ("popup-section-light", VisualCrop::new(36, 240, 1107, 280)),
    ("context-section-light", VisualCrop::new(36, 540, 1107, 660)),
    (
        "scrollable-section-light",
        VisualCrop::new(36, 1220, 1107, 280),
    ),
    ("popup-edit-light", VisualCrop::new(72, 360, 620, 1120)),
    (
        "popup-edit-check-left-light",
        VisualCrop::new(72, 360, 620, 1120),
    ),
    (
        "popup-edit-check-right-light",
        VisualCrop::new(72, 360, 620, 1120),
    ),
    ("submenu-links-light", VisualCrop::new(460, 1020, 520, 340)),
    (
        "popup-destructive-light",
        VisualCrop::new(240, 360, 620, 600),
    ),
    ("popup-context-1-light", VisualCrop::new(140, 620, 620, 780)),
    (
        "popup-scrollable-long-light",
        VisualCrop::new(72, 580, 620, 780),
    ),
    (
        "popup-scrollable-short-light",
        VisualCrop::new(400, 580, 620, 440),
    ),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in MENU_SECTIONS {
                let spec = StillVisualSpec::new(&root, "menu", section, VisualPlatform::Ios)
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
fn menu_ios_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "menu", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
