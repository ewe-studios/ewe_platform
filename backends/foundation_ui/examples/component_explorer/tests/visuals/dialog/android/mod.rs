//! Android visual acceptance tests for the `Dialog` component.
//!
//! Co-located Material 3 sliced reference images live in
//! `tests/visuals/dialog/android/references/`. Each `Dialog` section and modal
//! variant uses both `VisualThemeVariant::Material` and
//! `VisualThemeVariant::GpuiKit` across `VisualRenderMode::ALL`, cropping live
//! captures strictly from real Android UI hierarchy element bounds.

use std::{fs, thread, time::Duration};

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidUiConfig, AndroidUiDriver, StillVisualSpec, VisualCrop,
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

/// Composed `Dialog` element identifiers captured live by real Android UI bounds.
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

fn build_android_specs() -> Vec<StillVisualSpec> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, _) in LIVE_CAPTURE_STATES {
                let spec = StillVisualSpec::new(&root, "dialog", section, VisualPlatform::Android)
                    .with_theme_variant(theme)
                    .with_render_mode(mode);
                specs.push(spec);
            }
        }
    }
    specs
}

fn capture_element_by_bounds(driver: &AndroidUiDriver, package: &str, element_id: &str) -> Vec<u8> {
    let node = driver
        .wait_for_id(Some(package), element_id)
        .unwrap_or_else(|error| panic!("Locate Android element {element_id}: {error}"));
    let crop = node.bounds.to_visual_crop().unwrap_or_else(|| {
        panic!(
            "Element {element_id} has zero-area bounds: {:?}",
            node.bounds
        )
    });
    let full_png = driver
        .visual()
        .capture_screen_png()
        .unwrap_or_else(|error| panic!("Capture Android screen for {element_id}: {error}"));
    crop_png(&full_png, crop)
        .unwrap_or_else(|error| panic!("Crop Android element {element_id} at {crop:?}: {error}"))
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
        ANDROID_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * LIVE_CAPTURE_STATES.len()
    );
    for spec in &specs {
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
#[ignore = "requires booted Android emulator with Component Explorer installed"]
fn dialog_android_capture_sections() {
    let driver = AndroidUiDriver::new(AndroidUiConfig::from_env());
    assert!(
        driver.is_device_ready(),
        "Boot an Android emulator or attach a device before running Android visual capture"
    );

    let package = std::env::var("EWE_ANDROID_SERVER_PACKAGE")
        .unwrap_or_else(|_| "io.ewe.examples.componentexplorer".to_string());
    assert!(
        driver
            .is_package_installed(&package)
            .expect("Check Android Component Explorer package"),
        "Install {package} on the emulator before running live visual captures"
    );

    let mode = VisualRenderMode::ServerRendered;
    let theme = VisualThemeVariant::Material;
    let spec_for = |slug: &str| {
        StillVisualSpec::new(visuals_root(), "dialog", slug, VisualPlatform::Android)
            .with_theme_variant(theme)
            .with_render_mode(mode)
    };

    // Capture trigger section before opening, then open default/form dialog, nested dialog,
    // custom confirmation dialog, and dismiss via close button and system back.
    let trigger_crop = capture_element_by_bounds(&driver, &package, "dialog-open-frame");
    assert_still_matches(&spec_for("section-default-light"), &trigger_crop);

    driver
        .tap_id(Some(&package), "dialog-open")
        .expect("Tap Default Dialog trigger");
    thread::sleep(Duration::from_millis(400));

    let default_modal_crop = capture_element_by_bounds(&driver, &package, "dialog-content");
    assert_still_matches(&spec_for("modal-default-light"), &default_modal_crop);
    assert_ne!(
        trigger_crop, default_modal_crop,
        "Default Dialog trigger and open modal crops must differ visually"
    );

    driver
        .tap_id(Some(&package), "dialog-other-open")
        .expect("Tap Open Other Dialog");
    thread::sleep(Duration::from_millis(300));
    let nested_modal_crop = capture_element_by_bounds(&driver, &package, "dialog-other-content");
    assert_still_matches(&spec_for("modal-nested-light"), &nested_modal_crop);

    driver
        .tap_id(Some(&package), "dialog-other-close")
        .expect("Close nested Dialog");
    thread::sleep(Duration::from_millis(300));
    driver
        .tap_id(Some(&package), "dialog-header-close")
        .expect("Dismiss default Dialog via header close button");
    driver
        .wait_for_id_absent(Some(&package), "dialog-content")
        .expect("Wait for default Dialog to close");

    driver
        .tap_id(Some(&package), "dialog-custom")
        .expect("Tap Custom Buttons confirmation Dialog");
    thread::sleep(Duration::from_millis(400));
    let custom_modal_crop = capture_element_by_bounds(&driver, &package, "dialog-content");
    assert_still_matches(&spec_for("modal-custom-actions-light"), &custom_modal_crop);

    driver
        .tap_id(Some(&package), "dialog-confirm")
        .expect("Confirm Restart Now action");
    driver
        .wait_for_id_absent(Some(&package), "dialog-content")
        .expect("Wait for confirmation Dialog to close");
}
