//! Android visual acceptance tests for the `Switch` component.
//!
//! Co-located reference captures live in `tests/visuals/switch/android/references/`.
//! Material 3 and GPUI Kit tests verify all `Switch` sections across on-device
//! and server-rendered frame modes.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidVisualDriver, StillVisualSpec, VisualCrop,
    VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

/// Switch pill crop inside the 168x128 Material 3 `off.png` and `on.png` references.
const ANDROID_REFERENCE_SWITCH_CROP: VisualCrop = VisualCrop::new(24, 24, 120, 80);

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
fn switch_android_references_and_crops_are_valid() {
    let off_spec = StillVisualSpec::new(visuals_root(), "switch", "off", VisualPlatform::Android)
        .with_crop(ANDROID_REFERENCE_SWITCH_CROP);
    let off_bytes = fs::read(off_spec.reference_path())
        .expect("Read co-located Android Material Off reference");
    let cropped_off = crop_png(&off_bytes, ANDROID_REFERENCE_SWITCH_CROP)
        .expect("Crop Android Material Off switch");
    assert!(
        !cropped_off.is_empty(),
        "Cropped Android Material Off switch must contain PNG bytes"
    );
    let off_report = assert_still_matches(&off_spec, &off_bytes);
    assert_eq!(
        off_report.compared_width,
        ANDROID_REFERENCE_SWITCH_CROP.width
    );
    assert_eq!(
        off_report.compared_height,
        ANDROID_REFERENCE_SWITCH_CROP.height
    );

    let on_spec = StillVisualSpec::new(visuals_root(), "switch", "on", VisualPlatform::Android)
        .with_crop(ANDROID_REFERENCE_SWITCH_CROP);
    let on_bytes =
        fs::read(on_spec.reference_path()).expect("Read co-located Android Material On reference");
    let cropped_on = crop_png(&on_bytes, ANDROID_REFERENCE_SWITCH_CROP)
        .expect("Crop Android Material On switch");
    assert!(
        !cropped_on.is_empty(),
        "Cropped Android Material On switch must contain PNG bytes"
    );
    let on_report = assert_still_matches(&on_spec, &on_bytes);
    assert_eq!(
        on_report.compared_width,
        ANDROID_REFERENCE_SWITCH_CROP.width
    );
    assert_eq!(
        on_report.compared_height,
        ANDROID_REFERENCE_SWITCH_CROP.height
    );

    assert_ne!(
        cropped_off, cropped_on,
        "Android Material Off and On switch crops must differ"
    );

    let specs = build_android_specs();
    assert_eq!(
        specs.len(),
        ANDROID_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * SWITCH_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("switch/android"));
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
