//! Android visual acceptance tests for the `Sheet` component.
//!
//! Co-located Material 3 sliced reference images live in
//! `tests/visuals/sheet/android/references/`. Each `Sheet` section and open
//! placement uses both `VisualThemeVariant::Material` and
//! `VisualThemeVariant::GpuiKit` across `VisualRenderMode::ALL`.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidVisualDriver, StillVisualSpec, VisualCrop,
    VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

/// Modal bottom sheet surface crop inside `bottom_modal.png` (816x616).
const MATERIAL_BOTTOM_MODAL_SURFACE_CROP: VisualCrop = VisualCrop::new(40, 40, 736, 536);

/// Drag handle crop inside `bottom_modal.png` (816x616).
const MATERIAL_BOTTOM_MODAL_HANDLE_CROP: VisualCrop = VisualCrop::new(300, 56, 216, 64);

/// Standard bottom sheet surface crop inside `bottom_standard.png` (800x600).
const MATERIAL_BOTTOM_STANDARD_SURFACE_CROP: VisualCrop = VisualCrop::new(32, 32, 736, 536);

/// Modal side sheet surface crop inside `side_modal.png` (800x1520).
const MATERIAL_SIDE_MODAL_SURFACE_CROP: VisualCrop = VisualCrop::new(32, 32, 736, 1456);

/// Header bar crop inside `side_modal.png` (800x1520).
const MATERIAL_SIDE_MODAL_HEADER_CROP: VisualCrop = VisualCrop::new(48, 56, 704, 120);

/// Footer action bar crop inside `side_modal.png` (800x1520).
const MATERIAL_SIDE_MODAL_FOOTER_CROP: VisualCrop = VisualCrop::new(48, 1320, 704, 152);

const SHEET_SECTIONS: [(&str, VisualCrop); 9] = [
    (
        "section-placement-light",
        VisualCrop::new(32, 220, 1016, 280),
    ),
    (
        "section-scrollable-light",
        VisualCrop::new(32, 520, 1016, 240),
    ),
    (
        "section-focus-back-light",
        VisualCrop::new(32, 780, 1016, 300),
    ),
    ("sheet-left-light", VisualCrop::new(0, 160, 760, 1920)),
    ("sheet-right-light", VisualCrop::new(320, 160, 760, 1920)),
    ("sheet-top-light", VisualCrop::new(0, 160, 1080, 960)),
    ("sheet-bottom-light", VisualCrop::new(0, 1120, 1080, 960)),
    (
        "sheet-no-overlay-light",
        VisualCrop::new(320, 160, 760, 1920),
    ),
    (
        "sheet-scrollable-custom-size-light",
        VisualCrop::new(380, 160, 700, 1920),
    ),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in SHEET_SECTIONS {
                let spec = StillVisualSpec::new(&root, "sheet", section, VisualPlatform::Android)
                    .with_theme_variant(theme)
                    .with_render_mode(mode)
                    .with_actual_crop(crop);
                specs.push((spec, crop));
            }
        }
    }
    specs
}

fn assert_material_bottom_sheets() {
    let root = visuals_root();

    let modal_spec = StillVisualSpec::new(&root, "sheet", "bottom_modal", VisualPlatform::Android)
        .with_crop(MATERIAL_BOTTOM_MODAL_SURFACE_CROP);
    let modal_bytes = fs::read(modal_spec.reference_path())
        .expect("Read Android Material modal bottom sheet reference");
    let modal_surface = crop_png(&modal_bytes, MATERIAL_BOTTOM_MODAL_SURFACE_CROP)
        .expect("Crop Android Material modal bottom sheet surface");
    let modal_handle = crop_png(&modal_bytes, MATERIAL_BOTTOM_MODAL_HANDLE_CROP)
        .expect("Crop Android Material modal bottom sheet drag handle");
    assert!(
        !modal_surface.is_empty(),
        "Modal bottom sheet surface crop must contain Portable Network Graphics bytes"
    );
    assert!(
        !modal_handle.is_empty(),
        "Modal bottom sheet drag handle crop must contain Portable Network Graphics bytes"
    );
    let modal_report = assert_still_matches(&modal_spec, &modal_bytes);
    assert_eq!(
        modal_report.compared_width,
        MATERIAL_BOTTOM_MODAL_SURFACE_CROP.width
    );
    assert_eq!(
        modal_report.compared_height,
        MATERIAL_BOTTOM_MODAL_SURFACE_CROP.height
    );

    let standard_spec =
        StillVisualSpec::new(&root, "sheet", "bottom_standard", VisualPlatform::Android)
            .with_crop(MATERIAL_BOTTOM_STANDARD_SURFACE_CROP);
    let standard_bytes = fs::read(standard_spec.reference_path())
        .expect("Read Android Material standard bottom sheet reference");
    let standard_surface = crop_png(&standard_bytes, MATERIAL_BOTTOM_STANDARD_SURFACE_CROP)
        .expect("Crop Android Material standard bottom sheet surface");
    assert!(
        !standard_surface.is_empty(),
        "Standard bottom sheet surface crop must contain Portable Network Graphics bytes"
    );
    let standard_report = assert_still_matches(&standard_spec, &standard_bytes);
    assert_eq!(
        standard_report.compared_width,
        MATERIAL_BOTTOM_STANDARD_SURFACE_CROP.width
    );
    assert_eq!(
        standard_report.compared_height,
        MATERIAL_BOTTOM_STANDARD_SURFACE_CROP.height
    );
    assert_ne!(
        modal_surface, standard_surface,
        "Modal and standard Android Material bottom sheet references must differ"
    );
}

fn assert_material_side_sheet() {
    let root = visuals_root();

    let side_spec = StillVisualSpec::new(&root, "sheet", "side_modal", VisualPlatform::Android)
        .with_crop(MATERIAL_SIDE_MODAL_SURFACE_CROP);
    let side_bytes = fs::read(side_spec.reference_path())
        .expect("Read Android Material modal side sheet reference");
    let side_header = crop_png(&side_bytes, MATERIAL_SIDE_MODAL_HEADER_CROP)
        .expect("Crop Android Material modal side sheet header");
    let side_footer = crop_png(&side_bytes, MATERIAL_SIDE_MODAL_FOOTER_CROP)
        .expect("Crop Android Material modal side sheet footer");
    assert!(
        !side_header.is_empty(),
        "Side sheet header crop must contain Portable Network Graphics bytes"
    );
    assert!(
        !side_footer.is_empty(),
        "Side sheet footer crop must contain Portable Network Graphics bytes"
    );
    assert_ne!(
        side_header, side_footer,
        "Side sheet header and footer crops must differ"
    );

    let side_report = assert_still_matches(&side_spec, &side_bytes);
    assert_eq!(
        side_report.compared_width,
        MATERIAL_SIDE_MODAL_SURFACE_CROP.width
    );
    assert_eq!(
        side_report.compared_height,
        MATERIAL_SIDE_MODAL_SURFACE_CROP.height
    );
}

#[test]
fn sheet_android_references_crops_and_specs_are_valid() {
    assert_material_bottom_sheets();
    assert_material_side_sheet();

    let specs = build_android_specs();
    assert_eq!(
        specs.len(),
        ANDROID_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * SHEET_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("sheet/android"));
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
fn sheet_android_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "sheet", spec.name, VisualPlatform::Android)
                .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
                .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
