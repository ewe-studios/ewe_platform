//! Android visual acceptance tests for the `Button` component.
//!
//! Verified Material 3 sliced Portable Network Graphics (PNG) references live in
//! `tests/visuals/button/android/references/`.
//! Each `Button` section uses both `VisualThemeVariant::Material` and
//! `VisualThemeVariant::GpuiKit` across on-device and server-rendered modes.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, AndroidVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

/// Focused section crop rectangles inside a 1080x2400 Android emulator frame.
const BUTTON_SECTIONS: [(&str, VisualCrop); 12] = [
    ("pressed-light", VisualCrop::new(32, 240, 1016, 260)),
    ("variants-light", VisualCrop::new(32, 520, 1016, 420)),
    ("icons-light", VisualCrop::new(32, 960, 1016, 360)),
    ("progress-light", VisualCrop::new(32, 1340, 1016, 300)),
    ("outline-light", VisualCrop::new(32, 240, 1016, 460)),
    ("dropdown-light", VisualCrop::new(32, 720, 1016, 400)),
    (
        "horizontal-group-light",
        VisualCrop::new(32, 1140, 1016, 260),
    ),
    ("vertical-group-light", VisualCrop::new(32, 1420, 1016, 380)),
    ("selection-group-light", VisualCrop::new(32, 240, 1016, 280)),
    ("icon-only-light", VisualCrop::new(32, 540, 1016, 260)),
    ("custom-size-light", VisualCrop::new(32, 820, 1016, 260)),
    ("custom-color-light", VisualCrop::new(32, 1100, 1016, 280)),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in BUTTON_SECTIONS {
                let spec = StillVisualSpec::new(&root, "button", section, VisualPlatform::Android)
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
fn button_android_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "button", spec.name, VisualPlatform::Android)
                .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
                .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
