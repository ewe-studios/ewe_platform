//! Apple iOS visual acceptance tests for the `AlertDialog` component.
//!
//! Co-located reference captures live in
//! `tests/visuals/alert_dialog/ios/references/`.
//! Apple iOS and `GPUIKit` theme variants share per-section crop definitions
//! across on-device and server-rendered frame modes.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Alert sheet crop inside `ios-alert-dialog.png` (452x286).
const IOS_REFERENCE_SHEET_CROP: VisualCrop = VisualCrop::new(20, 16, 412, 240);

/// Action button row crop inside `ios-alert-dialog.png` (452x286).
const IOS_REFERENCE_ACTIONS_CROP: VisualCrop = VisualCrop::new(36, 140, 380, 96);

const ALERT_DIALOG_SECTIONS: [(&str, VisualCrop); 12] = [
    ("section-default-light", VisualCrop::new(36, 260, 1107, 300)),
    (
        "section-imperative-api-light",
        VisualCrop::new(36, 580, 1107, 300),
    ),
    ("section-icon-light", VisualCrop::new(36, 900, 1107, 300)),
    (
        "section-destructive-light",
        VisualCrop::new(36, 1220, 1107, 300),
    ),
    (
        "section-without-title-light",
        VisualCrop::new(36, 1540, 1107, 300),
    ),
    (
        "section-custom-footer-light",
        VisualCrop::new(36, 260, 1107, 300),
    ),
    (
        "section-custom-content-light",
        VisualCrop::new(36, 580, 1107, 300),
    ),
    (
        "section-keyboard-light",
        VisualCrop::new(36, 900, 1107, 300),
    ),
    (
        "section-confirm-mode-light",
        VisualCrop::new(36, 1220, 1107, 300),
    ),
    (
        "section-prevent-close-light",
        VisualCrop::new(36, 1540, 1107, 300),
    ),
    ("modal-default-light", VisualCrop::new(96, 860, 1014, 720)),
    (
        "modal-prevent-close-light",
        VisualCrop::new(96, 860, 1014, 760),
    ),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in ALERT_DIALOG_SECTIONS {
                let spec =
                    StillVisualSpec::new(&root, "alert_dialog", section, VisualPlatform::Ios)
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
fn alert_dialog_ios_references_and_crops_are_valid() {
    let root = visuals_root();

    let sheet_spec =
        StillVisualSpec::new(&root, "alert_dialog", "alert-dialog", VisualPlatform::Ios)
            .with_theme_variant(VisualThemeVariant::AppleIos)
            .with_crop(IOS_REFERENCE_SHEET_CROP);
    let sheet_bytes = fs::read(sheet_spec.reference_path()).expect("Read iOS alert reference");
    let sheet_crop =
        crop_png(&sheet_bytes, IOS_REFERENCE_SHEET_CROP).expect("Crop iOS alert sheet");
    let actions_crop =
        crop_png(&sheet_bytes, IOS_REFERENCE_ACTIONS_CROP).expect("Crop iOS alert actions");
    assert!(!sheet_crop.is_empty(), "Sheet crop must contain PNG bytes");
    assert!(
        !actions_crop.is_empty(),
        "Actions crop must contain PNG bytes"
    );
    assert_ne!(
        sheet_crop, actions_crop,
        "Full sheet and actions row crops must differ"
    );

    let report = assert_still_matches(&sheet_spec, &sheet_bytes);
    assert_eq!(report.compared_width, IOS_REFERENCE_SHEET_CROP.width);
    assert_eq!(report.compared_height, IOS_REFERENCE_SHEET_CROP.height);

    let specs = build_ios_specs();
    assert_eq!(
        specs.len(),
        IOS_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * ALERT_DIALOG_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("alert_dialog/ios"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("ios-on-device-")
                || name.starts_with("ios-server-")
                || name.starts_with("gpuikit-on-device-")
                || name.starts_with("gpuikit-server-"),
            "Unexpected iOS artifact name: {name}"
        );
    }
}

#[test]
#[ignore = "requires booted iOS Simulator"]
fn alert_dialog_ios_capture_sections() {
    let driver = IosVisualDriver::default();
    assert!(
        driver.is_simulator_booted(),
        "Boot an iOS Simulator before running iOS visual capture"
    );

    for (spec, crop) in build_ios_specs() {
        let cropped_png = driver
            .capture_cropped_png(crop)
            .unwrap_or_else(|error| panic!("Capture iOS {}: {error}", spec.artifact_name()));
        let spec_without_double_crop = StillVisualSpec::new(
            visuals_root(),
            "alert_dialog",
            spec.name,
            VisualPlatform::Ios,
        )
        .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
        .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
