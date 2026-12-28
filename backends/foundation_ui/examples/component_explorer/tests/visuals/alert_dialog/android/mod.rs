//! Android visual acceptance tests for the `AlertDialog` component.
//!
//! Co-located reference captures live in
//! `tests/visuals/alert_dialog/android/references/`.
//! Material 3 and `GPUIKit` theme variants share per-section crop definitions
//! across on-device and server-rendered frame modes.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidVisualDriver, StillVisualSpec, VisualCrop,
    VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

/// Dialog card crop inside `material-basic.png` (720x576).
const MATERIAL_BASIC_CARD_CROP: VisualCrop = VisualCrop::new(40, 40, 640, 496);

/// Action row crop inside `material-basic.png` (720x576).
const MATERIAL_BASIC_ACTIONS_CROP: VisualCrop = VisualCrop::new(340, 390, 320, 120);

/// Dialog card crop inside `material-with-icon.png` (720x656).
const MATERIAL_WITH_ICON_CARD_CROP: VisualCrop = VisualCrop::new(40, 40, 640, 576);

/// Icon and title header crop inside `material-with-icon.png` (720x656).
const MATERIAL_WITH_ICON_HEADER_CROP: VisualCrop = VisualCrop::new(140, 80, 440, 180);

const ALERT_DIALOG_SECTIONS: [(&str, VisualCrop); 12] = [
    ("section-default-light", VisualCrop::new(32, 240, 1016, 280)),
    (
        "section-imperative-api-light",
        VisualCrop::new(32, 540, 1016, 280),
    ),
    ("section-icon-light", VisualCrop::new(32, 840, 1016, 280)),
    (
        "section-destructive-light",
        VisualCrop::new(32, 1140, 1016, 280),
    ),
    (
        "section-without-title-light",
        VisualCrop::new(32, 1440, 1016, 280),
    ),
    (
        "section-custom-footer-light",
        VisualCrop::new(32, 240, 1016, 280),
    ),
    (
        "section-custom-content-light",
        VisualCrop::new(32, 540, 1016, 280),
    ),
    (
        "section-keyboard-light",
        VisualCrop::new(32, 840, 1016, 280),
    ),
    (
        "section-confirm-mode-light",
        VisualCrop::new(32, 1140, 1016, 280),
    ),
    (
        "section-prevent-close-light",
        VisualCrop::new(32, 1440, 1016, 280),
    ),
    ("modal-default-light", VisualCrop::new(80, 760, 920, 680)),
    (
        "modal-prevent-close-light",
        VisualCrop::new(80, 760, 920, 720),
    ),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in ALERT_DIALOG_SECTIONS {
                let spec =
                    StillVisualSpec::new(&root, "alert_dialog", section, VisualPlatform::Android)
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
fn alert_dialog_android_references_and_crops_are_valid() {
    let root = visuals_root();

    let basic_spec = StillVisualSpec::new(&root, "alert_dialog", "basic", VisualPlatform::Android)
        .with_theme_variant(VisualThemeVariant::Material)
        .with_crop(MATERIAL_BASIC_CARD_CROP);
    let basic_bytes =
        fs::read(basic_spec.reference_path()).expect("Read Android Material basic reference");
    let basic_card =
        crop_png(&basic_bytes, MATERIAL_BASIC_CARD_CROP).expect("Crop Android Material basic card");
    let basic_actions = crop_png(&basic_bytes, MATERIAL_BASIC_ACTIONS_CROP)
        .expect("Crop Android Material basic actions");
    assert!(!basic_card.is_empty(), "Basic card crop must contain bytes");
    assert!(
        !basic_actions.is_empty(),
        "Basic actions crop must contain bytes"
    );
    let basic_report = assert_still_matches(&basic_spec, &basic_bytes);
    assert_eq!(basic_report.compared_width, MATERIAL_BASIC_CARD_CROP.width);
    assert_eq!(
        basic_report.compared_height,
        MATERIAL_BASIC_CARD_CROP.height
    );

    let icon_spec =
        StillVisualSpec::new(&root, "alert_dialog", "with-icon", VisualPlatform::Android)
            .with_theme_variant(VisualThemeVariant::Material)
            .with_crop(MATERIAL_WITH_ICON_CARD_CROP);
    let icon_bytes =
        fs::read(icon_spec.reference_path()).expect("Read Android Material icon reference");
    let icon_card = crop_png(&icon_bytes, MATERIAL_WITH_ICON_CARD_CROP)
        .expect("Crop Android Material icon card");
    let icon_header = crop_png(&icon_bytes, MATERIAL_WITH_ICON_HEADER_CROP)
        .expect("Crop Android Material icon header");
    assert!(!icon_card.is_empty(), "Icon card crop must contain bytes");
    assert!(
        !icon_header.is_empty(),
        "Icon header crop must contain bytes"
    );
    let icon_report = assert_still_matches(&icon_spec, &icon_bytes);
    assert_eq!(
        icon_report.compared_width,
        MATERIAL_WITH_ICON_CARD_CROP.width
    );
    assert_eq!(
        icon_report.compared_height,
        MATERIAL_WITH_ICON_CARD_CROP.height
    );
    assert_ne!(
        basic_card, icon_card,
        "Basic and icon Android Material references must differ"
    );

    let specs = build_android_specs();
    assert_eq!(
        specs.len(),
        ANDROID_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * ALERT_DIALOG_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("alert_dialog/android"));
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
fn alert_dialog_android_capture_sections() {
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
            "alert_dialog",
            spec.name,
            VisualPlatform::Android,
        )
        .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
        .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
