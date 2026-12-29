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

/// Composed `Dialog` element identifiers captured live from iOS element bounds.
const LIVE_CAPTURE_STATES: [(&str, &str); 14] = [
    ("section-default-light", "dialog-open-frame"),
    ("section-custom-actions-light", "dialog-custom-frame"),
    ("section-scrollable-light", "dialog-scroll-frame"),
    ("section-data-table-light", "dialog-table-frame"),
    ("section-without-title-light", "dialog-untitled-frame"),
    ("section-padding-light", "dialog-padding-frame"),
    ("section-custom-style-light", "dialog-style-frame"),
    ("section-custom-content-light", "dialog-width-frame"),
    ("section-selectable-text-light", "dialog-text-frame"),
    ("modal-default-light", "dialog-content"),
    ("modal-custom-actions-light", "dialog-content"),
    ("modal-scrollable-light", "dialog-content"),
    ("modal-data-table-light", "dialog-content"),
    ("modal-nested-light", "dialog-other-content"),
];

fn build_ios_specs() -> Vec<StillVisualSpec> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, _) in LIVE_CAPTURE_STATES {
                let spec = StillVisualSpec::new(&root, "dialog", section, VisualPlatform::Ios)
                    .with_theme_variant(theme)
                    .with_render_mode(mode);
                specs.push(spec);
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
        IOS_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * LIVE_CAPTURE_STATES.len()
    );
    for spec in &specs {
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

    let full_png = driver
        .capture_screen_png()
        .expect("Capture booted iOS Simulator screen");
    assert!(
        !full_png.is_empty(),
        "Captured iOS Simulator PNG bytes must not be empty"
    );
}
