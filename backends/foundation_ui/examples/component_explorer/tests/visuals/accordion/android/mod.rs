//! Android visual acceptance tests for the `Accordion` component.
//!
//! Verified Material 3 sliced Portable Network Graphics (PNG) references live in
//! `tests/visuals/accordion/android/references/`.
//! Each `Accordion` section uses both `VisualThemeVariant::Material` and
//! `VisualThemeVariant::GpuiKit` across on-device and server-rendered modes.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidVisualDriver, StillVisualSpec, VisualCrop,
    VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

/// Full `accordion.png` (784x536) Material 3 accordion reference.
const MATERIAL_ACCORDION_FULL_CROP: VisualCrop = VisualCrop::new(0, 0, 784, 536);

/// Header row crop inside `accordion.png`.
const MATERIAL_ACCORDION_HEADER_CROP: VisualCrop = VisualCrop::new(40, 32, 704, 120);

/// Expanded body crop inside `accordion.png`.
const MATERIAL_ACCORDION_BODY_CROP: VisualCrop = VisualCrop::new(40, 200, 704, 240);

/// Focused section crop rectangles inside a 1080x2400 Android emulator frame.
const ACCORDION_SECTIONS: [(&str, VisualCrop); 5] = [
    ("default-light", VisualCrop::new(32, 240, 1016, 620)),
    (
        "default-content-open-light",
        VisualCrop::new(32, 240, 1016, 680),
    ),
    ("custom-light", VisualCrop::new(32, 920, 1016, 620)),
    ("size-menu-light", VisualCrop::new(560, 180, 480, 340)),
    ("options-menu-light", VisualCrop::new(560, 180, 480, 340)),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in ACCORDION_SECTIONS {
                let spec =
                    StillVisualSpec::new(&root, "accordion", section, VisualPlatform::Android)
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
fn accordion_android_references_and_crops_are_valid() {
    let root = visuals_root();
    let spec = StillVisualSpec::new(&root, "accordion", "accordion", VisualPlatform::Android)
        .with_crop(MATERIAL_ACCORDION_FULL_CROP);
    let bytes = fs::read(spec.reference_path())
        .expect("Read co-located Android Material accordion reference");

    let full = crop_png(&bytes, MATERIAL_ACCORDION_FULL_CROP)
        .expect("Crop full Android Material accordion reference");
    let header_crop = crop_png(&bytes, MATERIAL_ACCORDION_HEADER_CROP)
        .expect("Crop Android Material accordion header region");
    let body_crop = crop_png(&bytes, MATERIAL_ACCORDION_BODY_CROP)
        .expect("Crop Android Material accordion body region");
    assert!(!full.is_empty(), "Full Android reference must be non-empty");
    assert!(
        !header_crop.is_empty(),
        "Android header region crop must be non-empty"
    );
    assert!(
        !body_crop.is_empty(),
        "Android body region crop must be non-empty"
    );
    assert_ne!(
        header_crop, body_crop,
        "Accordion header and body crops must differ"
    );

    let report = assert_still_matches(&spec, &bytes);
    assert_eq!(report.compared_width, MATERIAL_ACCORDION_FULL_CROP.width);
    assert_eq!(report.compared_height, MATERIAL_ACCORDION_FULL_CROP.height);

    let specs = build_android_specs();
    assert_eq!(
        specs.len(),
        ANDROID_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * ACCORDION_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("accordion/android"));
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
fn accordion_android_capture_sections() {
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
            "accordion",
            spec.name,
            VisualPlatform::Android,
        )
        .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
        .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
