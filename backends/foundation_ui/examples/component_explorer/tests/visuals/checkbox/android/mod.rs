//! Android visual acceptance tests for the `Checkbox` component.
//!
//! Co-located Material 3 sliced reference images live in
//! `tests/visuals/checkbox/android/references/`. Each `Checkbox` section uses
//! both `VisualThemeVariant::Material` and `VisualThemeVariant::GpuiKit`
//! across `VisualRenderMode::ALL`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, AndroidVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

const CHECKBOX_SECTIONS: [(&str, VisualCrop); 7] = [
    ("default-light", VisualCrop::new(32, 240, 1016, 260)),
    ("unlabelled-light", VisualCrop::new(32, 520, 1016, 220)),
    ("indeterminate-light", VisualCrop::new(32, 760, 1016, 460)),
    ("disabled-light", VisualCrop::new(32, 1240, 1016, 260)),
    ("labels-light", VisualCrop::new(32, 1520, 1016, 560)),
    ("size-menu-light", VisualCrop::new(620, 180, 420, 360)),
    ("size-large-light", VisualCrop::new(32, 240, 1016, 300)),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in CHECKBOX_SECTIONS {
                let spec =
                    StillVisualSpec::new(&root, "checkbox", section, VisualPlatform::Android)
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
fn checkbox_android_capture_sections() {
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
            "checkbox",
            spec.name,
            VisualPlatform::Android,
        )
        .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
        .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
