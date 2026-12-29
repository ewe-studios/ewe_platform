//! Android visual acceptance tests for the `Slider` component.
//!
//! Co-located Material 3 sliced references live in `tests/visuals/slider/android/references/`.
//! Each `Slider` section uses both Material 3 and GPUI Kit theme variants across
//! on-device and server-rendered frame modes.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, AndroidVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Supported Android theme variants for `Slider` visual tests.
const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

/// Focused section crops for a `1080x2400` Android viewport capture.
const SLIDER_SECTIONS: [(&str, VisualCrop); 9] = [
    ("default-light", VisualCrop::new(32, 240, 1016, 320)),
    ("range-light", VisualCrop::new(32, 580, 1016, 320)),
    ("reverse-light", VisualCrop::new(32, 920, 1016, 280)),
    ("duration-ticks-light", VisualCrop::new(32, 1220, 1016, 340)),
    (
        "color-temperature-light",
        VisualCrop::new(32, 1580, 1016, 340),
    ),
    (
        "vertical-color-picker-light",
        VisualCrop::new(32, 240, 1016, 560),
    ),
    ("playback-speed-light", VisualCrop::new(32, 820, 1016, 280)),
    ("output-level-light", VisualCrop::new(32, 1120, 1016, 280)),
    (
        "disabled-default-light",
        VisualCrop::new(32, 240, 1016, 320),
    ),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in SLIDER_SECTIONS {
                let spec = StillVisualSpec::new(&root, "slider", section, VisualPlatform::Android)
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
fn slider_android_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "slider", spec.name, VisualPlatform::Android)
                .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
                .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
