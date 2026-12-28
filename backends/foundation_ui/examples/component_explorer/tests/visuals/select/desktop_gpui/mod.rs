//! Desktop GPUI visual acceptance tests for the `Select` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/select/desktop_gpui/references/`.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, StillVisualSpec, VisualCrop, VisualPlatform,
};

use crate::harness::visuals_root;

/// Size and Options toolbar crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_TOOLBAR_CROP: VisualCrop = VisualCrop::new(945, 140, 185, 45);

/// Search and clear section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_SEARCH_AND_CLEAR_CROP: VisualCrop = VisualCrop::new(260, 190, 870, 135);

/// Menu width section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_MENU_WIDTH_CROP: VisualCrop = VisualCrop::new(260, 345, 870, 135);

/// Disabled section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_DISABLED_CROP: VisualCrop = VisualCrop::new(260, 500, 870, 135);

/// Title prefix section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_TITLE_PREFIX_CROP: VisualCrop = VisualCrop::new(260, 655, 870, 135);

/// Menu height section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_MENU_HEIGHT_CROP: VisualCrop = VisualCrop::new(260, 810, 870, 135);

/// Search section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_SEARCH_CROP: VisualCrop = VisualCrop::new(260, 965, 870, 135);

/// Empty section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_EMPTY_CROP: VisualCrop = VisualCrop::new(260, 1120, 870, 135);

/// Custom appearance section header crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_CUSTOM_APPEARANCE_CROP: VisualCrop = VisualCrop::new(260, 1285, 870, 85);

const DESKTOP_SECTIONS: [(&str, VisualCrop); 9] = [
    ("toolbar", DESKTOP_TOOLBAR_CROP),
    ("search-and-clear", DESKTOP_SEARCH_AND_CLEAR_CROP),
    ("menu-width", DESKTOP_MENU_WIDTH_CROP),
    ("disabled", DESKTOP_DISABLED_CROP),
    ("title-prefix", DESKTOP_TITLE_PREFIX_CROP),
    ("menu-height", DESKTOP_MENU_HEIGHT_CROP),
    ("search", DESKTOP_SEARCH_CROP),
    ("empty", DESKTOP_EMPTY_CROP),
    ("custom-appearance", DESKTOP_CUSTOM_APPEARANCE_CROP),
];

fn desktop_spec(name: &str, crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec =
        StillVisualSpec::new(&root, "select", name, VisualPlatform::DesktopGpui).with_crop(crop);
    // Point to the Rust module directory `desktop_gpui/` where references are co-located.
    spec.platform_dir = root.join("select").join("desktop_gpui");
    spec
}

#[test]
fn select_desktop_gpui_reference_and_section_crops_are_valid() {
    let default_spec = desktop_spec("light", DESKTOP_SEARCH_AND_CLEAR_CROP);
    let reference_bytes = fs::read(default_spec.reference_path())
        .expect("Read co-located Desktop GPUI light golden reference");

    let mut crops = Vec::with_capacity(DESKTOP_SECTIONS.len());
    for (label, crop) in DESKTOP_SECTIONS {
        let cropped = crop_png(&reference_bytes, crop)
            .unwrap_or_else(|error| panic!("Crop Desktop GPUI {label} section: {error}"));
        assert!(
            !cropped.is_empty(),
            "Desktop GPUI {label} crop must be non-empty"
        );
        let spec = desktop_spec("light", crop);
        let report = assert_still_matches(&spec, &reference_bytes);
        assert_eq!(report.compared_width, crop.width);
        assert_eq!(report.compared_height, crop.height);
        crops.push((label, cropped));
    }

    assert_ne!(
        crops[1].1, crops[2].1,
        "Search and clear and Menu width crops must differ"
    );
    assert_ne!(
        crops[2].1, crops[3].1,
        "Menu width and Disabled crops must differ"
    );
    assert_ne!(
        crops[3].1, crops[4].1,
        "Disabled and Title prefix crops must differ"
    );
    assert_ne!(
        crops[4].1, crops[5].1,
        "Title prefix and Menu height crops must differ"
    );
    assert_ne!(
        crops[5].1, crops[6].1,
        "Menu height and Search crops must differ"
    );
    assert_ne!(crops[6].1, crops[7].1, "Search and Empty crops must differ");
    assert_ne!(
        crops[7].1, crops[8].1,
        "Empty and Custom appearance crops must differ"
    );
}

#[test]
#[ignore = "requires desktop GPUI host"]
fn select_desktop_gpui_light_sections() {
    for (_, crop) in DESKTOP_SECTIONS {
        let spec = desktop_spec("light", crop);
        let bytes = fs::read(spec.reference_path()).expect("Load Desktop GPUI light capture");
        assert_still_matches(&spec, &bytes);
    }
}
