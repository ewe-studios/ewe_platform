//! Android visual acceptance tests for the `Select` component.
//!
//! Co-located reference captures live in `tests/visuals/select/android/references/`.
//! Material 3 and GPUI Kit tests verify all `Select` sections across on-device
//! and server-rendered frame modes.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, AndroidVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

/// Section crop rectangles inside a 1080x2400 Android capture.
const SELECT_SECTIONS: [(&str, VisualCrop); 13] = [
    (
        "search-and-clear-light",
        VisualCrop::new(32, 240, 1016, 220),
    ),
    ("menu-width-light", VisualCrop::new(32, 480, 1016, 220)),
    ("disabled-light", VisualCrop::new(32, 720, 1016, 220)),
    ("title-prefix-light", VisualCrop::new(32, 960, 1016, 220)),
    ("menu-height-light", VisualCrop::new(32, 1200, 1016, 220)),
    (
        "variable-height-light",
        VisualCrop::new(32, 1440, 1016, 220),
    ),
    (
        "variable-long-text-light",
        VisualCrop::new(32, 1680, 1016, 220),
    ),
    ("search-light", VisualCrop::new(32, 1920, 1016, 220)),
    ("empty-light", VisualCrop::new(32, 240, 1016, 220)),
    (
        "custom-appearance-light",
        VisualCrop::new(32, 480, 1016, 240),
    ),
    ("values-light", VisualCrop::new(32, 740, 1016, 300)),
    ("dropdown-open-light", VisualCrop::new(32, 480, 1016, 680)),
    ("size-large-light", VisualCrop::new(32, 240, 1016, 240)),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in SELECT_SECTIONS {
                let spec = StillVisualSpec::new(&root, "select", section, VisualPlatform::Android)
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
fn select_android_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "select", spec.name, VisualPlatform::Android)
                .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
                .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
