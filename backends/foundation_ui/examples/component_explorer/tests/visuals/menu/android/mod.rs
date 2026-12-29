//! Android visual acceptance tests for the `Menu` component.
//!
//! Co-located Material 3 sliced reference images live in
//! `tests/visuals/menu/android/references/`. Each `Menu` section uses both
//! `VisualThemeVariant::Material` and `VisualThemeVariant::GpuiKit` across
//! `VisualRenderMode::ALL`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, AndroidVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

const MENU_SECTIONS: [(&str, VisualCrop); 11] = [
    ("popup-section-light", VisualCrop::new(32, 220, 1016, 260)),
    ("context-section-light", VisualCrop::new(32, 500, 1016, 620)),
    (
        "scrollable-section-light",
        VisualCrop::new(32, 1140, 1016, 260),
    ),
    ("popup-edit-light", VisualCrop::new(64, 340, 560, 1040)),
    (
        "popup-edit-check-left-light",
        VisualCrop::new(64, 340, 560, 1040),
    ),
    (
        "popup-edit-check-right-light",
        VisualCrop::new(64, 340, 560, 1040),
    ),
    ("submenu-links-light", VisualCrop::new(420, 960, 480, 320)),
    (
        "popup-destructive-light",
        VisualCrop::new(220, 340, 560, 560),
    ),
    ("popup-context-1-light", VisualCrop::new(120, 580, 560, 720)),
    (
        "popup-scrollable-long-light",
        VisualCrop::new(64, 540, 560, 720),
    ),
    (
        "popup-scrollable-short-light",
        VisualCrop::new(360, 540, 560, 420),
    ),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in MENU_SECTIONS {
                let spec = StillVisualSpec::new(&root, "menu", section, VisualPlatform::Android)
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
fn menu_android_capture_sections() {
    let driver = AndroidVisualDriver::default();
    assert!(
        driver.is_device_ready(),
        "Boot an Android emulator or attach a device before running Android visual capture"
    );

    for (spec, crop) in build_android_specs() {
        let cropped_png = driver
            .capture_cropped_png(crop)
            .unwrap_or_else(|error| panic!("Capture Android {}: {error}", spec.artifact_name()));
        let spec_without_double_crop =
            StillVisualSpec::new(visuals_root(), "menu", spec.name, VisualPlatform::Android)
                .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
                .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
