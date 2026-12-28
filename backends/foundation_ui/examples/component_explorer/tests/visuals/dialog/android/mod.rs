//! Android visual acceptance tests for the `Dialog` component.
//!
//! Co-located Material 3 sliced reference images live in
//! `tests/visuals/dialog/android/references/`. Each `Dialog` section and modal
//! variant uses both `VisualThemeVariant::Material` and
//! `VisualThemeVariant::GpuiKit` across `VisualRenderMode::ALL`.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidVisualDriver, StillVisualSpec, VisualCrop,
    VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

/// Basic dialog card crop inside `basic.png` (720x576).
const MATERIAL_BASIC_CARD_CROP: VisualCrop = VisualCrop::new(40, 40, 640, 496);

/// Action row crop inside `basic.png` (720x576).
const MATERIAL_BASIC_ACTIONS_CROP: VisualCrop = VisualCrop::new(340, 390, 320, 120);

/// Full-screen dialog surface crop inside `fullscreen.png` (784x1344).
const MATERIAL_FULLSCREEN_SURFACE_CROP: VisualCrop = VisualCrop::new(24, 24, 736, 1296);

/// Top action bar crop inside `fullscreen.png` (784x1344).
const MATERIAL_FULLSCREEN_HEADER_CROP: VisualCrop = VisualCrop::new(24, 24, 736, 160);

/// List dialog card crop inside `with_list.png` (720x896).
const MATERIAL_WITH_LIST_CARD_CROP: VisualCrop = VisualCrop::new(40, 40, 640, 816);

/// Scrollable list rows crop inside `with_list.png` (720x896).
const MATERIAL_WITH_LIST_ROWS_CROP: VisualCrop = VisualCrop::new(64, 240, 592, 460);

const DIALOG_SECTIONS: [(&str, VisualCrop); 17] = [
    ("section-default-light", VisualCrop::new(32, 240, 1016, 260)),
    (
        "section-custom-actions-light",
        VisualCrop::new(32, 520, 1016, 260),
    ),
    (
        "section-scrollable-light",
        VisualCrop::new(32, 800, 1016, 260),
    ),
    (
        "section-data-table-light",
        VisualCrop::new(32, 1080, 1016, 260),
    ),
    (
        "section-without-title-light",
        VisualCrop::new(32, 1360, 1016, 260),
    ),
    ("section-padding-light", VisualCrop::new(32, 240, 1016, 260)),
    (
        "section-custom-style-light",
        VisualCrop::new(32, 520, 1016, 260),
    ),
    (
        "section-custom-content-light",
        VisualCrop::new(32, 800, 1016, 260),
    ),
    (
        "section-selectable-text-light",
        VisualCrop::new(32, 1080, 1016, 260),
    ),
    (
        "section-focus-return-light",
        VisualCrop::new(32, 1360, 1016, 320),
    ),
    ("modal-default-light", VisualCrop::new(72, 620, 936, 920)),
    (
        "modal-scrollable-light",
        VisualCrop::new(72, 520, 936, 1120),
    ),
    (
        "modal-data-table-light",
        VisualCrop::new(72, 520, 936, 1120),
    ),
    (
        "modal-custom-style-light",
        VisualCrop::new(72, 760, 936, 620),
    ),
    ("modal-nested-light", VisualCrop::new(112, 780, 856, 560)),
    (
        "modal-non-dismissible-light",
        VisualCrop::new(72, 620, 936, 920),
    ),
    ("modal-share-form-light", VisualCrop::new(72, 560, 936, 980)),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in DIALOG_SECTIONS {
                let spec = StillVisualSpec::new(&root, "dialog", section, VisualPlatform::Android)
                    .with_theme_variant(theme)
                    .with_render_mode(mode)
                    .with_actual_crop(crop);
                specs.push((spec, crop));
            }
        }
    }
    specs
}

fn assert_material_dialog_references() {
    let root = visuals_root();

    let basic_spec = StillVisualSpec::new(&root, "dialog", "basic", VisualPlatform::Android)
        .with_crop(MATERIAL_BASIC_CARD_CROP);
    let basic_bytes = fs::read(basic_spec.reference_path())
        .expect("Read Android Material basic dialog reference");
    let basic_card = crop_png(&basic_bytes, MATERIAL_BASIC_CARD_CROP)
        .expect("Crop Android Material basic dialog card");
    let basic_actions = crop_png(&basic_bytes, MATERIAL_BASIC_ACTIONS_CROP)
        .expect("Crop Android Material basic dialog actions");
    assert!(
        !basic_card.is_empty(),
        "Basic dialog card crop must contain Portable Network Graphics bytes"
    );
    assert!(
        !basic_actions.is_empty(),
        "Basic dialog actions crop must contain Portable Network Graphics bytes"
    );
    let basic_report = assert_still_matches(&basic_spec, &basic_bytes);
    assert_eq!(basic_report.compared_width, MATERIAL_BASIC_CARD_CROP.width);
    assert_eq!(
        basic_report.compared_height,
        MATERIAL_BASIC_CARD_CROP.height
    );

    let fullscreen_spec =
        StillVisualSpec::new(&root, "dialog", "fullscreen", VisualPlatform::Android)
            .with_crop(MATERIAL_FULLSCREEN_SURFACE_CROP);
    let fullscreen_bytes = fs::read(fullscreen_spec.reference_path())
        .expect("Read Android Material full-screen dialog reference");
    let fullscreen_surface = crop_png(&fullscreen_bytes, MATERIAL_FULLSCREEN_SURFACE_CROP)
        .expect("Crop Android Material full-screen dialog surface");
    let fullscreen_header = crop_png(&fullscreen_bytes, MATERIAL_FULLSCREEN_HEADER_CROP)
        .expect("Crop Android Material full-screen dialog header");
    assert!(
        !fullscreen_surface.is_empty(),
        "Full-screen dialog surface crop must contain Portable Network Graphics bytes"
    );
    assert!(
        !fullscreen_header.is_empty(),
        "Full-screen dialog header crop must contain Portable Network Graphics bytes"
    );
    let fullscreen_report = assert_still_matches(&fullscreen_spec, &fullscreen_bytes);
    assert_eq!(
        fullscreen_report.compared_width,
        MATERIAL_FULLSCREEN_SURFACE_CROP.width
    );
    assert_eq!(
        fullscreen_report.compared_height,
        MATERIAL_FULLSCREEN_SURFACE_CROP.height
    );

    let list_spec = StillVisualSpec::new(&root, "dialog", "with_list", VisualPlatform::Android)
        .with_crop(MATERIAL_WITH_LIST_CARD_CROP);
    let list_bytes =
        fs::read(list_spec.reference_path()).expect("Read Android Material list dialog reference");
    let list_card = crop_png(&list_bytes, MATERIAL_WITH_LIST_CARD_CROP)
        .expect("Crop Android Material list dialog card");
    let list_rows = crop_png(&list_bytes, MATERIAL_WITH_LIST_ROWS_CROP)
        .expect("Crop Android Material list dialog rows");
    assert!(
        !list_card.is_empty(),
        "List dialog card crop must contain Portable Network Graphics bytes"
    );
    assert!(
        !list_rows.is_empty(),
        "List dialog rows crop must contain Portable Network Graphics bytes"
    );
    let list_report = assert_still_matches(&list_spec, &list_bytes);
    assert_eq!(
        list_report.compared_width,
        MATERIAL_WITH_LIST_CARD_CROP.width
    );
    assert_eq!(
        list_report.compared_height,
        MATERIAL_WITH_LIST_CARD_CROP.height
    );

    assert_ne!(
        basic_card, list_card,
        "Basic and list Android Material dialog references must differ"
    );
    assert_ne!(
        basic_card, fullscreen_surface,
        "Basic and full-screen Android Material dialog references must differ"
    );
}

#[test]
fn dialog_android_references_crops_and_specs_are_valid() {
    assert_material_dialog_references();

    let specs = build_android_specs();
    assert_eq!(
        specs.len(),
        ANDROID_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * DIALOG_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("dialog/android"));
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
fn dialog_android_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "dialog", spec.name, VisualPlatform::Android)
                .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
                .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
