//! Apple iOS visual acceptance tests for the `DropdownButton` component.
//!
//! Co-located Apple Human Interface Guidelines (HIG) reference images live in
//! `tests/visuals/dropdown_button/ios/references/`. Each `DropdownButton`
//! section uses both `VisualThemeVariant::AppleIos` and
//! `VisualThemeVariant::GpuiKit` across `VisualRenderMode::ALL`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

const DROPDOWN_BUTTON_SECTIONS: [(&str, VisualCrop); 8] = [
    (
        "toolbar-size-menu-light",
        VisualCrop::new(560, 260, 290, 350),
    ),
    (
        "toolbar-options-menu-light",
        VisualCrop::new(780, 260, 310, 410),
    ),
    ("basic-split-light", VisualCrop::new(36, 370, 1107, 240)),
    (
        "inner-button-options-light",
        VisualCrop::new(36, 650, 1107, 240),
    ),
    (
        "inherited-styling-light",
        VisualCrop::new(36, 930, 1107, 240),
    ),
    (
        "basic-split-menu-light",
        VisualCrop::new(450, 520, 500, 240),
    ),
    (
        "inner-button-options-menu-light",
        VisualCrop::new(450, 800, 500, 240),
    ),
    (
        "inherited-styling-menu-light",
        VisualCrop::new(450, 1080, 500, 240),
    ),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in DROPDOWN_BUTTON_SECTIONS {
                let spec =
                    StillVisualSpec::new(&root, "dropdown_button", section, VisualPlatform::Ios)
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
fn dropdown_button_ios_capture_sections() {
    let driver = IosVisualDriver::default();
    assert!(
        driver.is_simulator_booted(),
        "Boot an iOS Simulator before running iOS visual capture"
    );

    for (spec, crop) in build_ios_specs() {
        let cropped_png = driver
            .capture_cropped_png(crop)
            .unwrap_or_else(|error| panic!("Capture iOS {}: {error}", spec.artifact_name()));
        let spec_without_double_crop = StillVisualSpec::new(
            visuals_root(),
            "dropdown_button",
            spec.name,
            VisualPlatform::Ios,
        )
        .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
        .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
