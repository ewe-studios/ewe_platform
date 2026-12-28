//! Android visual acceptance tests for the `Menu` component.
//!
//! Co-located Material 3 sliced reference images live in
//! `tests/visuals/menu/android/references/`. Each `Menu` section uses both
//! `VisualThemeVariant::Material` and `VisualThemeVariant::GpuiKit` across
//! `VisualRenderMode::ALL`.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidVisualDriver, StillVisualSpec, VisualCrop,
    VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

/// Standard menu surface crop inside `standard.png` (576x640).
const MATERIAL_STANDARD_SURFACE_CROP: VisualCrop = VisualCrop::new(36, 36, 504, 568);

/// Highlighted row crop inside `standard.png` (576x640).
const MATERIAL_STANDARD_SELECTED_ROW_CROP: VisualCrop = VisualCrop::new(56, 136, 464, 96);

/// Grouped menu surface crop inside `grouped.png` (576x660).
const MATERIAL_GROUPED_SURFACE_CROP: VisualCrop = VisualCrop::new(36, 36, 504, 588);

/// Group separation crop inside `grouped.png` (576x660).
const MATERIAL_GROUPED_DIVIDER_CROP: VisualCrop = VisualCrop::new(56, 370, 464, 120);

/// Full bounds of each 528x152 Material 3 menu item reference.
const MATERIAL_ITEM_FULL_CROP: VisualCrop = VisualCrop::new(0, 0, 528, 152);

/// Inner row bounds of each 528x152 Material 3 menu item reference.
const MATERIAL_ITEM_INNER_CROP: VisualCrop = VisualCrop::new(24, 24, 480, 104);

const MENU_SECTIONS: [(&str, VisualCrop); 11] = [
    ("popup-section-light", VisualCrop::new(32, 220, 1016, 260)),
    ("context-section-light", VisualCrop::new(32, 500, 1016, 620)),
    (
        "scrollable-section-light",
        VisualCrop::new(32, 1140, 1016, 260),
    ),
    ("popup-edit-light", VisualCrop::new(64, 340, 560, 1040)),
    (
        "popup-edit-check-left-light",
        VisualCrop::new(64, 340, 560, 1040),
    ),
    (
        "popup-edit-check-right-light",
        VisualCrop::new(64, 340, 560, 1040),
    ),
    ("submenu-links-light", VisualCrop::new(420, 960, 480, 320)),
    (
        "popup-destructive-light",
        VisualCrop::new(220, 340, 560, 560),
    ),
    ("popup-context-1-light", VisualCrop::new(120, 580, 560, 720)),
    (
        "popup-scrollable-long-light",
        VisualCrop::new(64, 540, 560, 720),
    ),
    (
        "popup-scrollable-short-light",
        VisualCrop::new(360, 540, 560, 420),
    ),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in MENU_SECTIONS {
                let spec = StillVisualSpec::new(&root, "menu", section, VisualPlatform::Android)
                    .with_theme_variant(theme)
                    .with_render_mode(mode)
                    .with_actual_crop(crop);
                specs.push((spec, crop));
            }
        }
    }
    specs
}

fn assert_material_menu_surfaces() {
    let root = visuals_root();

    let standard_spec = StillVisualSpec::new(&root, "menu", "standard", VisualPlatform::Android)
        .with_crop(MATERIAL_STANDARD_SURFACE_CROP);
    let standard_bytes = fs::read(standard_spec.reference_path())
        .expect("Read Android Material standard menu reference");
    let standard_surface = crop_png(&standard_bytes, MATERIAL_STANDARD_SURFACE_CROP)
        .expect("Crop Android Material standard menu surface");
    let standard_selected = crop_png(&standard_bytes, MATERIAL_STANDARD_SELECTED_ROW_CROP)
        .expect("Crop Android Material standard menu selected row");
    assert!(
        !standard_surface.is_empty(),
        "Standard menu surface crop must contain Portable Network Graphics bytes"
    );
    assert!(
        !standard_selected.is_empty(),
        "Standard menu selected row crop must contain Portable Network Graphics bytes"
    );
    let standard_report = assert_still_matches(&standard_spec, &standard_bytes);
    assert_eq!(
        standard_report.compared_width,
        MATERIAL_STANDARD_SURFACE_CROP.width
    );
    assert_eq!(
        standard_report.compared_height,
        MATERIAL_STANDARD_SURFACE_CROP.height
    );

    let grouped_spec = StillVisualSpec::new(&root, "menu", "grouped", VisualPlatform::Android)
        .with_crop(MATERIAL_GROUPED_SURFACE_CROP);
    let grouped_bytes = fs::read(grouped_spec.reference_path())
        .expect("Read Android Material grouped menu reference");
    let grouped_surface = crop_png(&grouped_bytes, MATERIAL_GROUPED_SURFACE_CROP)
        .expect("Crop Android Material grouped menu surface");
    let grouped_divider = crop_png(&grouped_bytes, MATERIAL_GROUPED_DIVIDER_CROP)
        .expect("Crop Android Material grouped menu divider");
    assert!(
        !grouped_surface.is_empty(),
        "Grouped menu surface crop must contain Portable Network Graphics bytes"
    );
    assert!(
        !grouped_divider.is_empty(),
        "Grouped menu divider crop must contain Portable Network Graphics bytes"
    );
    let grouped_report = assert_still_matches(&grouped_spec, &grouped_bytes);
    assert_eq!(
        grouped_report.compared_width,
        MATERIAL_GROUPED_SURFACE_CROP.width
    );
    assert_eq!(
        grouped_report.compared_height,
        MATERIAL_GROUPED_SURFACE_CROP.height
    );
    assert_ne!(
        standard_surface, grouped_surface,
        "Standard and grouped Android Material menu references must differ"
    );
}

fn assert_material_menu_items() {
    let root = visuals_root();

    let enabled_spec = StillVisualSpec::new(&root, "menu", "item_enabled", VisualPlatform::Android)
        .with_crop(MATERIAL_ITEM_FULL_CROP);
    let enabled_bytes = fs::read(enabled_spec.reference_path())
        .expect("Read Android Material enabled menu item reference");
    let enabled_inner = crop_png(&enabled_bytes, MATERIAL_ITEM_INNER_CROP)
        .expect("Crop Android Material enabled menu item");
    let enabled_report = assert_still_matches(&enabled_spec, &enabled_bytes);
    assert_eq!(enabled_report.compared_width, MATERIAL_ITEM_FULL_CROP.width);
    assert_eq!(
        enabled_report.compared_height,
        MATERIAL_ITEM_FULL_CROP.height
    );

    let selected_spec =
        StillVisualSpec::new(&root, "menu", "item_selected", VisualPlatform::Android)
            .with_crop(MATERIAL_ITEM_FULL_CROP);
    let selected_bytes = fs::read(selected_spec.reference_path())
        .expect("Read Android Material selected menu item reference");
    let selected_inner = crop_png(&selected_bytes, MATERIAL_ITEM_INNER_CROP)
        .expect("Crop Android Material selected menu item");
    let selected_report = assert_still_matches(&selected_spec, &selected_bytes);
    assert_eq!(
        selected_report.compared_width,
        MATERIAL_ITEM_FULL_CROP.width
    );
    assert_eq!(
        selected_report.compared_height,
        MATERIAL_ITEM_FULL_CROP.height
    );
    assert_ne!(
        enabled_inner, selected_inner,
        "Enabled and selected Android Material menu items must differ"
    );
}

#[test]
fn menu_android_references_crops_and_specs_are_valid() {
    assert_material_menu_surfaces();
    assert_material_menu_items();

    let specs = build_android_specs();
    assert_eq!(
        specs.len(),
        ANDROID_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * MENU_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("menu/android"));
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
fn menu_android_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "menu", spec.name, VisualPlatform::Android)
                .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
                .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
