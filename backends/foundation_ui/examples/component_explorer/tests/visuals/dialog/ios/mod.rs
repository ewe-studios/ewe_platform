//! Apple iOS visual acceptance tests for the `Dialog` component.
//!
//! Co-located Apple Human Interface Guidelines (HIG) reference images live in
//! `tests/visuals/dialog/ios/references/`. Each `Dialog` section and modal
//! variant uses both `VisualThemeVariant::AppleIos` and
//! `VisualThemeVariant::GpuiKit` across `VisualRenderMode::ALL`.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Full modal dialog crop inside `modal-dialog-ios.png` (760x572).
const IOS_MODAL_DIALOG_FULL_CROP: VisualCrop = VisualCrop::new(0, 0, 760, 572);

/// Header crop inside `modal-dialog-ios.png` (760x572).
const IOS_MODAL_DIALOG_HEADER_CROP: VisualCrop = VisualCrop::new(24, 24, 712, 120);

/// Lower action region crop inside `modal-dialog-ios.png` (760x572).
const IOS_MODAL_DIALOG_ACTIONS_CROP: VisualCrop = VisualCrop::new(24, 380, 712, 160);

const DIALOG_SECTIONS: [(&str, VisualCrop); 17] = [
    ("section-default-light", VisualCrop::new(36, 260, 1107, 280)),
    (
        "section-custom-actions-light",
        VisualCrop::new(36, 560, 1107, 280),
    ),
    (
        "section-scrollable-light",
        VisualCrop::new(36, 860, 1107, 280),
    ),
    (
        "section-data-table-light",
        VisualCrop::new(36, 1160, 1107, 280),
    ),
    (
        "section-without-title-light",
        VisualCrop::new(36, 1460, 1107, 280),
    ),
    ("section-padding-light", VisualCrop::new(36, 260, 1107, 280)),
    (
        "section-custom-style-light",
        VisualCrop::new(36, 560, 1107, 280),
    ),
    (
        "section-custom-content-light",
        VisualCrop::new(36, 860, 1107, 280),
    ),
    (
        "section-selectable-text-light",
        VisualCrop::new(36, 1160, 1107, 280),
    ),
    (
        "section-focus-return-light",
        VisualCrop::new(36, 1460, 1107, 340),
    ),
    ("modal-default-light", VisualCrop::new(84, 680, 1011, 980)),
    (
        "modal-scrollable-light",
        VisualCrop::new(84, 560, 1011, 1180),
    ),
    (
        "modal-data-table-light",
        VisualCrop::new(84, 560, 1011, 1180),
    ),
    (
        "modal-custom-style-light",
        VisualCrop::new(84, 820, 1011, 660),
    ),
    ("modal-nested-light", VisualCrop::new(124, 840, 931, 600)),
    (
        "modal-non-dismissible-light",
        VisualCrop::new(84, 680, 1011, 980),
    ),
    (
        "modal-share-form-light",
        VisualCrop::new(84, 620, 1011, 1040),
    ),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in DIALOG_SECTIONS {
                let spec = StillVisualSpec::new(&root, "dialog", section, VisualPlatform::Ios)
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
fn dialog_ios_references_crops_and_specs_are_valid() {
    let root = visuals_root();

    let dialog_spec =
        StillVisualSpec::new(&root, "dialog", "modal-dialog-ios", VisualPlatform::Ios)
            .with_crop(IOS_MODAL_DIALOG_FULL_CROP);
    let dialog_bytes = fs::read(dialog_spec.reference_path())
        .expect("Read co-located Apple HIG modal dialog reference");
    let dialog_header = crop_png(&dialog_bytes, IOS_MODAL_DIALOG_HEADER_CROP)
        .expect("Crop Apple HIG modal dialog header");
    let dialog_actions = crop_png(&dialog_bytes, IOS_MODAL_DIALOG_ACTIONS_CROP)
        .expect("Crop Apple HIG modal dialog actions");
    assert!(
        !dialog_header.is_empty(),
        "Modal dialog header crop must contain Portable Network Graphics bytes"
    );
    assert!(
        !dialog_actions.is_empty(),
        "Modal dialog actions crop must contain Portable Network Graphics bytes"
    );
    assert_ne!(
        dialog_header, dialog_actions,
        "Modal dialog header and actions crops must differ"
    );
    let dialog_report = assert_still_matches(&dialog_spec, &dialog_bytes);
    assert_eq!(
        dialog_report.compared_width,
        IOS_MODAL_DIALOG_FULL_CROP.width
    );
    assert_eq!(
        dialog_report.compared_height,
        IOS_MODAL_DIALOG_FULL_CROP.height
    );

    let specs = build_ios_specs();
    assert_eq!(
        specs.len(),
        IOS_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * DIALOG_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("dialog/ios"));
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
fn dialog_ios_capture_sections() {
    let driver = IosVisualDriver::default();
    assert!(
        driver.is_simulator_booted(),
        "Boot an iOS Simulator before running iOS visual capture"
    );

    for (spec, crop) in build_ios_specs() {
        let cropped_png = driver
            .capture_cropped_png(crop)
            .unwrap_or_else(|error| panic!("Capture iOS {}: {error}", spec.artifact_name()));
        let spec_without_double_crop =
            StillVisualSpec::new(visuals_root(), "dialog", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
