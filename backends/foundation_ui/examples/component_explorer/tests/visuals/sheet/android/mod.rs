//! Android visual acceptance tests for the `Sheet` component.
//!
//! Co-located Material 3 sliced reference images live in
//! `tests/visuals/sheet/android/references/`. Each `Sheet` section and open
//! placement uses both `VisualThemeVariant::Material` and
//! `VisualThemeVariant::GpuiKit` across `VisualRenderMode::ALL`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, AndroidVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

const SHEET_SECTIONS: [(&str, VisualCrop); 9] = [
    (
        "section-placement-light",
        VisualCrop::new(32, 220, 1016, 280),
    ),
    (
        "section-scrollable-light",
        VisualCrop::new(32, 520, 1016, 240),
    ),
    (
        "section-focus-back-light",
        VisualCrop::new(32, 780, 1016, 300),
    ),
    ("sheet-left-light", VisualCrop::new(0, 160, 760, 1920)),
    ("sheet-right-light", VisualCrop::new(320, 160, 760, 1920)),
    ("sheet-top-light", VisualCrop::new(0, 160, 1080, 960)),
    ("sheet-bottom-light", VisualCrop::new(0, 1120, 1080, 960)),
    (
        "sheet-no-overlay-light",
        VisualCrop::new(320, 160, 760, 1920),
    ),
    (
        "sheet-scrollable-custom-size-light",
        VisualCrop::new(380, 160, 700, 1920),
    ),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in SHEET_SECTIONS {
                let spec = StillVisualSpec::new(&root, "sheet", section, VisualPlatform::Android)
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
fn sheet_android_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "sheet", spec.name, VisualPlatform::Android)
                .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
                .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
