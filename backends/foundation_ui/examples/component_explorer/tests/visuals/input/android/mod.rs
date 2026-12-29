//! Android visual acceptance tests for the `Input` component.
//!
//! Co-located Material 3 sliced references live in `tests/visuals/input/android/references/`.
//! Material 3 and GPUI Kit tests verify all `Input` sections across on-device
//! and server-rendered frame modes.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, AndroidVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Supported Android theme variants for `Input` visual tests.
const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

/// Focused section crops inside a `1080x2400` Android viewport capture.
const INPUT_SECTIONS: [(&str, VisualCrop); 21] = [
    ("default-light", VisualCrop::new(32, 240, 1016, 360)),
    ("states-light", VisualCrop::new(32, 620, 1016, 460)),
    ("content-type-light", VisualCrop::new(32, 240, 1016, 1280)),
    ("alignment-light", VisualCrop::new(32, 240, 1016, 260)),
    ("prefix-suffix-light", VisualCrop::new(32, 520, 1016, 460)),
    (
        "composed-states-light",
        VisualCrop::new(32, 1000, 1016, 360),
    ),
    ("currency-light", VisualCrop::new(32, 1380, 1016, 280)),
    ("phone-mask-light", VisualCrop::new(32, 1680, 1016, 300)),
    ("mask-pattern-light", VisualCrop::new(32, 240, 1016, 300)),
    ("validation-light", VisualCrop::new(32, 560, 1016, 240)),
    ("clear-on-escape-light", VisualCrop::new(32, 820, 1016, 260)),
    ("focused-value-light", VisualCrop::new(32, 1100, 1016, 220)),
    (
        "custom-appearance-light",
        VisualCrop::new(32, 1340, 1016, 260),
    ),
    ("context-menu-light", VisualCrop::new(32, 1620, 1016, 260)),
    ("text-color-light", VisualCrop::new(32, 1900, 1016, 240)),
    (
        "atomic-inline-tokens-light",
        VisualCrop::new(32, 240, 1016, 540),
    ),
    ("list-light", VisualCrop::new(32, 800, 1016, 280)),
    ("completion-light", VisualCrop::new(32, 1100, 1016, 300)),
    ("default-cleared-light", VisualCrop::new(32, 240, 1016, 360)),
    ("default-typed-light", VisualCrop::new(32, 240, 1016, 360)),
    ("size-large-light", VisualCrop::new(32, 240, 1016, 380)),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in INPUT_SECTIONS {
                let spec = StillVisualSpec::new(&root, "input", section, VisualPlatform::Android)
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
fn input_android_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "input", spec.name, VisualPlatform::Android)
                .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
                .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
