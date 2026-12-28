//! Android visual acceptance tests for the `DropdownButton` component.
//!
//! Co-located Material 3 sliced reference images live in
//! `tests/visuals/dropdown_button/android/references/`. Each `DropdownButton`
//! section uses both `VisualThemeVariant::Material` and
//! `VisualThemeVariant::GpuiKit` across `VisualRenderMode::ALL`.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidVisualDriver, StillVisualSpec, VisualCrop,
    VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

/// Full split button bounds inside `split_closed.png` (354x144).
const MATERIAL_SPLIT_FULL_CROP: VisualCrop = VisualCrop::new(24, 24, 306, 96);

/// Trailing dropdown chevron bounds inside `split_closed.png` (354x144).
const MATERIAL_SPLIT_CHEVRON_CROP: VisualCrop = VisualCrop::new(220, 24, 110, 96);

/// Full open split button and menu bounds inside `split_open_with_menu.png` (576x732).
const MATERIAL_SPLIT_OPEN_FULL_CROP: VisualCrop = VisualCrop::new(0, 0, 576, 732);

/// Dropdown menu surface crop inside `menu.png` (576x640).
const MATERIAL_MENU_SURFACE_CROP: VisualCrop = VisualCrop::new(36, 36, 504, 568);

/// Highlighted row crop inside `menu.png` (576x640).
const MATERIAL_MENU_SELECTED_ROW_CROP: VisualCrop = VisualCrop::new(56, 136, 464, 96);

const DROPDOWN_BUTTON_SECTIONS: [(&str, VisualCrop); 8] = [
    (
        "toolbar-size-menu-light",
        VisualCrop::new(520, 240, 260, 320),
    ),
    (
        "toolbar-options-menu-light",
        VisualCrop::new(720, 240, 280, 380),
    ),
    ("basic-split-light", VisualCrop::new(32, 340, 1016, 220)),
    (
        "inner-button-options-light",
        VisualCrop::new(32, 600, 1016, 220),
    ),
    (
        "inherited-styling-light",
        VisualCrop::new(32, 860, 1016, 220),
    ),
    (
        "basic-split-menu-light",
        VisualCrop::new(420, 480, 460, 220),
    ),
    (
        "inner-button-options-menu-light",
        VisualCrop::new(420, 740, 460, 220),
    ),
    (
        "inherited-styling-menu-light",
        VisualCrop::new(420, 1000, 460, 220),
    ),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in DROPDOWN_BUTTON_SECTIONS {
                let spec = StillVisualSpec::new(
                    &root,
                    "dropdown_button",
                    section,
                    VisualPlatform::Android,
                )
                .with_theme_variant(theme)
                .with_render_mode(mode)
                .with_actual_crop(crop);
                specs.push((spec, crop));
            }
        }
    }
    specs
}

fn assert_material_split_buttons() {
    let root = visuals_root();

    let closed_spec = StillVisualSpec::new(
        &root,
        "dropdown_button",
        "split_closed",
        VisualPlatform::Android,
    )
    .with_crop(MATERIAL_SPLIT_FULL_CROP);
    let closed_bytes = fs::read(closed_spec.reference_path())
        .expect("Read Android Material closed split button reference");
    let closed_chevron = crop_png(&closed_bytes, MATERIAL_SPLIT_CHEVRON_CROP)
        .expect("Crop Android Material closed split chevron");
    assert!(
        !closed_chevron.is_empty(),
        "Closed split chevron crop must contain Portable Network Graphics bytes"
    );
    let closed_report = assert_still_matches(&closed_spec, &closed_bytes);
    assert_eq!(closed_report.compared_width, MATERIAL_SPLIT_FULL_CROP.width);
    assert_eq!(
        closed_report.compared_height,
        MATERIAL_SPLIT_FULL_CROP.height
    );

    let open_spec = StillVisualSpec::new(
        &root,
        "dropdown_button",
        "split_open_with_menu",
        VisualPlatform::Android,
    )
    .with_crop(MATERIAL_SPLIT_OPEN_FULL_CROP);
    let open_bytes = fs::read(open_spec.reference_path())
        .expect("Read Android Material open split button with menu reference");
    let open_chevron = crop_png(&open_bytes, MATERIAL_SPLIT_CHEVRON_CROP)
        .expect("Crop Android Material open split chevron");
    assert!(
        !open_chevron.is_empty(),
        "Open split chevron crop must contain Portable Network Graphics bytes"
    );
    let open_report = assert_still_matches(&open_spec, &open_bytes);
    assert_eq!(
        open_report.compared_width,
        MATERIAL_SPLIT_OPEN_FULL_CROP.width
    );
    assert_eq!(
        open_report.compared_height,
        MATERIAL_SPLIT_OPEN_FULL_CROP.height
    );

    assert_ne!(
        closed_chevron, open_chevron,
        "Closed and open Android Material split button chevrons must differ"
    );
}

fn assert_material_dropdown_menu() {
    let root = visuals_root();

    let menu_spec = StillVisualSpec::new(&root, "dropdown_button", "menu", VisualPlatform::Android)
        .with_crop(MATERIAL_MENU_SURFACE_CROP);
    let menu_bytes = fs::read(menu_spec.reference_path())
        .expect("Read Android Material dropdown menu reference");
    let menu_surface = crop_png(&menu_bytes, MATERIAL_MENU_SURFACE_CROP)
        .expect("Crop Android Material dropdown menu surface");
    let selected_row = crop_png(&menu_bytes, MATERIAL_MENU_SELECTED_ROW_CROP)
        .expect("Crop Android Material dropdown menu selected row");
    assert!(
        !menu_surface.is_empty(),
        "Dropdown menu surface crop must contain Portable Network Graphics bytes"
    );
    assert!(
        !selected_row.is_empty(),
        "Dropdown menu selected row crop must contain Portable Network Graphics bytes"
    );
    let report = assert_still_matches(&menu_spec, &menu_bytes);
    assert_eq!(report.compared_width, MATERIAL_MENU_SURFACE_CROP.width);
    assert_eq!(report.compared_height, MATERIAL_MENU_SURFACE_CROP.height);
}

#[test]
fn dropdown_button_android_references_crops_and_specs_are_valid() {
    assert_material_split_buttons();
    assert_material_dropdown_menu();

    let specs = build_android_specs();
    assert_eq!(
        specs.len(),
        ANDROID_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * DROPDOWN_BUTTON_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("dropdown_button/android"));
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
fn dropdown_button_android_capture_sections() {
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
            "dropdown_button",
            spec.name,
            VisualPlatform::Android,
        )
        .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
        .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
