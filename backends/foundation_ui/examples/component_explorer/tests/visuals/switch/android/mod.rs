//! Android visual acceptance tests for the `Switch` component.
//!
//! Co-located reference captures live in `tests/visuals/switch/android/references/`.
//! Material 3 and GPUI Kit tests verify all `Switch` sections across on-device
//! and server-rendered frame modes.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, AndroidVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

/// Section crop rectangles inside a 1080x2400 Android capture.
const SWITCH_SECTIONS: [(&str, VisualCrop); 6] = [
    ("default-light", VisualCrop::new(32, 240, 1016, 420)),
    ("long-labels-light", VisualCrop::new(32, 680, 1016, 420)),
    ("disabled-light", VisualCrop::new(32, 1120, 1016, 260)),
    ("color-light", VisualCrop::new(32, 1400, 1016, 260)),
    ("default-toggled-light", VisualCrop::new(32, 240, 1016, 420)),
    ("size-large-light", VisualCrop::new(32, 240, 1016, 440)),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in SWITCH_SECTIONS {
                let spec = StillVisualSpec::new(&root, "switch", section, VisualPlatform::Android)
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
fn switch_android_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "switch", spec.name, VisualPlatform::Android)
                .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
                .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
