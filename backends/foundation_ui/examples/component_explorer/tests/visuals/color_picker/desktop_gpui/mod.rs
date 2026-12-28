//! Desktop GPUI visual acceptance tests for the `ColorPicker` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/color_picker/desktop_gpui/references/`.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, StillVisualSpec, VisualCrop, VisualPlatform,
};

use crate::harness::visuals_root;

/// Theme Color section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_THEME_COLOR_CROP: VisualCrop = VisualCrop::new(260, 195, 870, 335);

/// Color Select section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_COLOR_SELECT_CROP: VisualCrop = VisualCrop::new(260, 570, 870, 175);

/// Size toolbar trigger crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_SIZE_TOOLBAR_CROP: VisualCrop = VisualCrop::new(1015, 140, 115, 45);

fn desktop_spec(name: &str, crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec =
        StillVisualSpec::new(&root, "color_picker", name, VisualPlatform::DesktopGpui)
            .with_crop(crop);
    // Point to the Rust module directory `desktop_gpui/` where references are co-located.
    spec.platform_dir = root.join("color_picker").join("desktop_gpui");
    spec
}

#[test]
fn color_picker_desktop_gpui_reference_and_section_crops_are_valid() {
    let theme_spec = desktop_spec("light", DESKTOP_THEME_COLOR_CROP);
    let reference_bytes = fs::read(theme_spec.reference_path())
        .expect("Read co-located Desktop GPUI light golden reference");

    let theme_crop =
        crop_png(&reference_bytes, DESKTOP_THEME_COLOR_CROP).expect("Crop Theme Color section");
    let select_crop =
        crop_png(&reference_bytes, DESKTOP_COLOR_SELECT_CROP).expect("Crop Color Select section");
    let size_crop =
        crop_png(&reference_bytes, DESKTOP_SIZE_TOOLBAR_CROP).expect("Crop Size toolbar control");

    assert!(!theme_crop.is_empty(), "Theme Color crop must be non-empty");
    assert!(
        !select_crop.is_empty(),
        "Color Select crop must be non-empty"
    );
    assert!(!size_crop.is_empty(), "Size toolbar crop must be non-empty");
    assert_ne!(
        theme_crop, select_crop,
        "Theme Color and Color Select crops must differ"
    );

    let theme_report = assert_still_matches(&theme_spec, &reference_bytes);
    assert_eq!(theme_report.compared_width, DESKTOP_THEME_COLOR_CROP.width);
    assert_eq!(
        theme_report.compared_height,
        DESKTOP_THEME_COLOR_CROP.height
    );

    let select_spec = desktop_spec("light", DESKTOP_COLOR_SELECT_CROP);
    let select_report = assert_still_matches(&select_spec, &reference_bytes);
    assert_eq!(
        select_report.compared_width,
        DESKTOP_COLOR_SELECT_CROP.width
    );
    assert_eq!(
        select_report.compared_height,
        DESKTOP_COLOR_SELECT_CROP.height
    );
}

#[test]
#[ignore = "requires desktop GPUI host"]
fn color_picker_desktop_gpui_light_sections() {
    let crops = [
        DESKTOP_THEME_COLOR_CROP,
        DESKTOP_COLOR_SELECT_CROP,
        DESKTOP_SIZE_TOOLBAR_CROP,
    ];
    for crop in crops {
        let spec = desktop_spec("light", crop);
        let bytes = fs::read(spec.reference_path()).expect("Load Desktop GPUI light capture");
        assert_still_matches(&spec, &bytes);
    }
}
