//! Apple iOS visual acceptance tests for the `Sheet` component.
//!
//! Co-located Apple Human Interface Guidelines (HIG) reference images live in
//! `tests/visuals/sheet/ios/references/`. Each `Sheet` section and open
//! placement uses both `VisualThemeVariant::AppleIos` and
//! `VisualThemeVariant::GpuiKit` across `VisualRenderMode::ALL`.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Action sheet surface crop inside `action-sheet.png` (326x166).
const IOS_ACTION_SHEET_SURFACE_CROP: VisualCrop = VisualCrop::new(8, 8, 310, 150);

/// Destructive button crop inside `action-sheet.png` (326x166).
const IOS_ACTION_SHEET_DESTRUCTIVE_CROP: VisualCrop = VisualCrop::new(16, 14, 294, 64);

/// Secondary button crop inside `action-sheet.png` (326x166).
const IOS_ACTION_SHEET_ACTION_CROP: VisualCrop = VisualCrop::new(16, 86, 294, 64);

/// Populated event sheet surface crop inside `sheet-populated-event.png` (520x502).
const IOS_POPULATED_SHEET_SURFACE_CROP: VisualCrop = VisualCrop::new(8, 8, 504, 486);

/// Grabber and header crop inside `sheet-populated-event.png` (520x502).
const IOS_POPULATED_SHEET_HEADER_CROP: VisualCrop = VisualCrop::new(12, 8, 496, 88);

const SHEET_SECTIONS: [(&str, VisualCrop); 9] = [
    (
        "section-placement-light",
        VisualCrop::new(36, 240, 1107, 300),
    ),
    (
        "section-scrollable-light",
        VisualCrop::new(36, 560, 1107, 260),
    ),
    (
        "section-focus-back-light",
        VisualCrop::new(36, 840, 1107, 320),
    ),
    ("sheet-left-light", VisualCrop::new(0, 180, 820, 2140)),
    ("sheet-right-light", VisualCrop::new(359, 180, 820, 2140)),
    ("sheet-top-light", VisualCrop::new(0, 180, 1179, 1080)),
    ("sheet-bottom-light", VisualCrop::new(0, 1240, 1179, 1080)),
    (
        "sheet-no-overlay-light",
        VisualCrop::new(359, 180, 820, 2140),
    ),
    (
        "sheet-scrollable-custom-size-light",
        VisualCrop::new(419, 180, 760, 2140),
    ),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in SHEET_SECTIONS {
                let spec = StillVisualSpec::new(&root, "sheet", section, VisualPlatform::Ios)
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
fn sheet_ios_references_crops_and_specs_are_valid() {
    let root = visuals_root();

    let action_spec = StillVisualSpec::new(&root, "sheet", "action-sheet", VisualPlatform::Ios)
        .with_crop(IOS_ACTION_SHEET_SURFACE_CROP);
    let action_bytes = fs::read(action_spec.reference_path())
        .expect("Read co-located Apple HIG action sheet reference");
    let action_destructive = crop_png(&action_bytes, IOS_ACTION_SHEET_DESTRUCTIVE_CROP)
        .expect("Crop Apple HIG action sheet destructive row");
    let action_secondary = crop_png(&action_bytes, IOS_ACTION_SHEET_ACTION_CROP)
        .expect("Crop Apple HIG action sheet secondary row");
    assert!(
        !action_destructive.is_empty(),
        "Action sheet destructive crop must contain Portable Network Graphics bytes"
    );
    assert!(
        !action_secondary.is_empty(),
        "Action sheet secondary crop must contain Portable Network Graphics bytes"
    );
    assert_ne!(
        action_destructive, action_secondary,
        "Action sheet destructive and secondary button crops must differ"
    );
    let action_report = assert_still_matches(&action_spec, &action_bytes);
    assert_eq!(
        action_report.compared_width,
        IOS_ACTION_SHEET_SURFACE_CROP.width
    );
    assert_eq!(
        action_report.compared_height,
        IOS_ACTION_SHEET_SURFACE_CROP.height
    );

    let sheet_spec =
        StillVisualSpec::new(&root, "sheet", "sheet-populated-event", VisualPlatform::Ios)
            .with_crop(IOS_POPULATED_SHEET_SURFACE_CROP);
    let sheet_bytes = fs::read(sheet_spec.reference_path())
        .expect("Read co-located Apple HIG populated event sheet reference");
    let sheet_header = crop_png(&sheet_bytes, IOS_POPULATED_SHEET_HEADER_CROP)
        .expect("Crop Apple HIG populated event sheet header");
    assert!(
        !sheet_header.is_empty(),
        "Populated event sheet header crop must contain Portable Network Graphics bytes"
    );
    let sheet_report = assert_still_matches(&sheet_spec, &sheet_bytes);
    assert_eq!(
        sheet_report.compared_width,
        IOS_POPULATED_SHEET_SURFACE_CROP.width
    );
    assert_eq!(
        sheet_report.compared_height,
        IOS_POPULATED_SHEET_SURFACE_CROP.height
    );

    let specs = build_ios_specs();
    assert_eq!(
        specs.len(),
        IOS_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * SHEET_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("sheet/ios"));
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
fn sheet_ios_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "sheet", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
