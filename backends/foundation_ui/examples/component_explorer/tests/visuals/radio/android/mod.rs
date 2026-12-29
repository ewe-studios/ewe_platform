//! Android visual acceptance tests for the `Radio` component.
//!
//! Co-located Material 3 sliced reference images live in
//! `tests/visuals/radio/android/references/`. Each `Radio` section uses both
//! `VisualThemeVariant::Material` and `VisualThemeVariant::GpuiKit` across
//! `VisualRenderMode::ALL`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, AndroidVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

const RADIO_SECTIONS: [(&str, VisualCrop); 4] = [
    ("delivery-light", VisualCrop::new(32, 240, 1016, 480)),
    ("billing-light", VisualCrop::new(32, 740, 1016, 260)),
    ("size-menu-light", VisualCrop::new(620, 180, 420, 360)),
    ("size-large-light", VisualCrop::new(32, 240, 1016, 520)),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in RADIO_SECTIONS {
                let spec = StillVisualSpec::new(&root, "radio", section, VisualPlatform::Android)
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
fn radio_android_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "radio", spec.name, VisualPlatform::Android)
                .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
                .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
