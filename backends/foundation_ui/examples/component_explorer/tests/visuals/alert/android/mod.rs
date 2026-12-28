//! Android visual acceptance tests for the Alert component.
//!
//! Each Alert section uses both Material 3 and GPUI Kit theme variants across
//! on-device and server-rendered frame modes.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, AndroidVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

const ALERT_SECTIONS: [(&str, VisualCrop); 7] = [
    ("default-light", VisualCrop::new(32, 240, 1016, 360)),
    ("variants-light", VisualCrop::new(32, 620, 1016, 980)),
    ("banner-light", VisualCrop::new(32, 240, 1016, 860)),
    ("custom-icon-light", VisualCrop::new(32, 1120, 1016, 420)),
    ("banner-dismissed-light", VisualCrop::new(32, 240, 1016, 720)),
    ("size-menu-light", VisualCrop::new(620, 180, 420, 360)),
    ("density-large-light", VisualCrop::new(32, 240, 1016, 440)),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in ALERT_SECTIONS {
                let spec = StillVisualSpec::new(&root, "alert", section, VisualPlatform::Android)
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
fn alert_android_visual_specs_cover_themes_modes_and_sections() {
    let specs = build_android_specs();
    assert_eq!(
        specs.len(),
        ANDROID_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * ALERT_SECTIONS.len()
    );

    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("alert/android"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("material-on-device-")
                || name.starts_with("material-server-")
                || name.starts_with("gpuikit-on-device-")
                || name.starts_with("gpuikit-server-"),
            "Unexpected Android artifact name: {name}"
        );
    }
}

#[test]
#[ignore = "requires booted Android emulator"]
fn alert_android_capture_sections() {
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
            "alert",
            spec.name,
            VisualPlatform::Android,
        )
        .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
        .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
