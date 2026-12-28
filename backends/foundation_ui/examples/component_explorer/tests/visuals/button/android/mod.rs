//! Android visual acceptance tests for the `Button` component.
//!
//! Verified Material 3 sliced Portable Network Graphics (PNG) references live in
//! `tests/visuals/button/android/references/`.
//! Each `Button` section uses both `VisualThemeVariant::Material` and
//! `VisualThemeVariant::GpuiKit` across on-device and server-rendered modes.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidVisualDriver, StillVisualSpec, VisualCrop,
    VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

/// Co-located Material 3 sliced references and their exact pixel dimensions.
const MATERIAL_SLICED_REFERENCES: [(&str, VisualCrop); 10] = [
    ("elevated", VisualCrop::new(0, 0, 270, 160)),
    ("extended_fab", VisualCrop::new(0, 0, 348, 192)),
    ("fab", VisualCrop::new(0, 0, 192, 192)),
    ("filled", VisualCrop::new(0, 0, 254, 144)),
    ("icon_button", VisualCrop::new(0, 0, 144, 144)),
    ("outlined", VisualCrop::new(0, 0, 258, 144)),
    ("text", VisualCrop::new(0, 0, 254, 144)),
    ("toggle_selected", VisualCrop::new(0, 0, 270, 160)),
    ("toggle_unselected", VisualCrop::new(0, 0, 270, 160)),
    ("tonal", VisualCrop::new(0, 0, 254, 144)),
];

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
fn button_android_references_and_crops_are_valid() {
    let root = visuals_root();
    let mut captured_crops = Vec::with_capacity(MATERIAL_SLICED_REFERENCES.len());

    for (name, crop) in MATERIAL_SLICED_REFERENCES {
        let spec =
            StillVisualSpec::new(&root, "button", name, VisualPlatform::Android).with_crop(crop);
        let bytes = fs::read(spec.reference_path())
            .unwrap_or_else(|error| panic!("Read Android Material reference `{name}`: {error}"));
        let cropped = crop_png(&bytes, crop)
            .unwrap_or_else(|error| panic!("Crop Android Material reference `{name}`: {error}"));
        assert!(
            !cropped.is_empty(),
            "Cropped Android reference `{name}` must contain PNG bytes"
        );
        let report = assert_still_matches(&spec, &bytes);
        assert_eq!(report.compared_width, crop.width);
        assert_eq!(report.compared_height, crop.height);
        captured_crops.push((name, cropped));
    }

    let filled = captured_crops
        .iter()
        .find(|(name, _)| *name == "filled")
        .expect("Find filled Android reference");
    let outlined = captured_crops
        .iter()
        .find(|(name, _)| *name == "outlined")
        .expect("Find outlined Android reference");
    assert_ne!(
        filled.1, outlined.1,
        "Filled and outlined Android references must differ"
    );

    let specs = build_android_specs();
    assert_eq!(
        specs.len(),
        ANDROID_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * BUTTON_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("button/android"));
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
