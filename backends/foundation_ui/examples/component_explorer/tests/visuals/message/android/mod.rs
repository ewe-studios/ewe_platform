//! Android visual acceptance tests for the `Message` component.
//!
//! Verified Material 3 sliced Portable Network Graphics (PNG) references live in
//! `tests/visuals/message/android/references/`.
//! Each `Message` section uses both `VisualThemeVariant::Material` and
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
const MATERIAL_SLICED_REFERENCES: [(&str, VisualCrop); 2] = [
    ("chat_message", VisualCrop::new(0, 0, 784, 360)),
    ("chat_bubbles", VisualCrop::new(0, 0, 784, 500)),
];

/// Focused section crop rectangles inside a 1080x2400 Android emulator frame.
const MESSAGE_SECTIONS: [(&str, VisualCrop); 11] = [
    ("alignment-light", VisualCrop::new(32, 240, 1016, 460)),
    ("avatar-light", VisualCrop::new(32, 720, 1016, 520)),
    (
        "header-and-footer-light",
        VisualCrop::new(32, 1260, 1016, 460),
    ),
    ("actions-light", VisualCrop::new(32, 1740, 1016, 420)),
    ("attachment-light", VisualCrop::new(32, 240, 1016, 560)),
    (
        "multiple-bubbles-light",
        VisualCrop::new(32, 820, 1016, 540),
    ),
    ("group-light", VisualCrop::new(32, 1380, 1016, 380)),
    ("custom-surface-light", VisualCrop::new(32, 1780, 1016, 340)),
    ("ghost-light", VisualCrop::new(32, 240, 1016, 320)),
    ("imessage-light", VisualCrop::new(32, 580, 1016, 560)),
    (
        "android-messages-light",
        VisualCrop::new(32, 1160, 1016, 560),
    ),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in MESSAGE_SECTIONS {
                let spec = StillVisualSpec::new(&root, "message", section, VisualPlatform::Android)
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
fn message_android_references_and_crops_are_valid() {
    let root = visuals_root();
    let mut captured_crops = Vec::with_capacity(MATERIAL_SLICED_REFERENCES.len());

    for (name, crop) in MATERIAL_SLICED_REFERENCES {
        let spec =
            StillVisualSpec::new(&root, "message", name, VisualPlatform::Android).with_crop(crop);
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

    assert_ne!(
        captured_crops[0].1, captured_crops[1].1,
        "Chat message and chat bubbles Android Message references must differ"
    );

    let specs = build_android_specs();
    assert_eq!(
        specs.len(),
        ANDROID_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * MESSAGE_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("message/android"));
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
fn message_android_capture_sections() {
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
            "message",
            spec.name,
            VisualPlatform::Android,
        )
        .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
        .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
