//! Android visual acceptance tests for the `DropdownButton` component.
//!
//! Co-located Material 3 sliced reference images live in
//! `tests/visuals/dropdown_button/android/references/`. Each `DropdownButton`
//! section uses both `VisualThemeVariant::Material` and
//! `VisualThemeVariant::GpuiKit` across `VisualRenderMode::ALL`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, AndroidVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

const DROPDOWN_BUTTON_SECTIONS: [(&str, VisualCrop); 8] = [
    (
        "toolbar-size-menu-light",
        VisualCrop::new(520, 240, 260, 320),
    ),
    (
        "toolbar-options-menu-light",
        VisualCrop::new(720, 240, 280, 380),
    ),
    ("basic-split-light", VisualCrop::new(32, 340, 1016, 220)),
    (
        "inner-button-options-light",
        VisualCrop::new(32, 600, 1016, 220),
    ),
    (
        "inherited-styling-light",
        VisualCrop::new(32, 860, 1016, 220),
    ),
    (
        "basic-split-menu-light",
        VisualCrop::new(420, 480, 460, 220),
    ),
    (
        "inner-button-options-menu-light",
        VisualCrop::new(420, 740, 460, 220),
    ),
    (
        "inherited-styling-menu-light",
        VisualCrop::new(420, 1000, 460, 220),
    ),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in DROPDOWN_BUTTON_SECTIONS {
                let spec = StillVisualSpec::new(
                    &root,
                    "dropdown_button",
                    section,
                    VisualPlatform::Android,
                )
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
fn dropdown_button_android_capture_sections() {
    let driver = AndroidVisualDriver::default();
    assert!(
        driver.is_device_ready(),
        "Boot an Android emulator or attach a device before running Android visual capture"
    );

    for (spec, crop) in build_android_specs() {
        let cropped_png = driver
            .capture_cropped_png(crop)
            .unwrap_or_else(|error| panic!("Capture Android {}: {error}", spec.artifact_name()));
        let spec_without_double_crop = StillVisualSpec::new(
            visuals_root(),
            "dropdown_button",
            spec.name,
            VisualPlatform::Android,
        )
        .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
        .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
