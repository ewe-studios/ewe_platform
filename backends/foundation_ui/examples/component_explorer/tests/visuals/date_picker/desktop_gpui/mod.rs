//! Desktop GPUI visual acceptance tests for the `DatePicker` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/date_picker/desktop_gpui/references/`.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, StillVisualSpec, VisualCrop, VisualPlatform,
};

use crate::harness::visuals_root;

/// Size toolbar crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_TOOLBAR_CROP: VisualCrop = VisualCrop::new(1010, 145, 118, 38);

/// Default section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_DEFAULT_CROP: VisualCrop = VisualCrop::new(260, 185, 870, 160);

/// Date and time section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_DATETIME_CROP: VisualCrop = VisualCrop::new(260, 365, 870, 255);

/// Disabled dates section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_DISABLED_CROP: VisualCrop = VisualCrop::new(260, 640, 870, 225);

/// Date range section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_RANGE_CROP: VisualCrop = VisualCrop::new(260, 885, 870, 135);

/// Empty range section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_EMPTY_RANGE_CROP: VisualCrop = VisualCrop::new(260, 1040, 870, 135);

/// Year range section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_YEAR_RANGE_CROP: VisualCrop = VisualCrop::new(260, 1195, 870, 135);

/// Custom style section header crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_CUSTOM_STYLE_CROP: VisualCrop = VisualCrop::new(260, 1345, 870, 48);

const DESKTOP_SECTIONS: [(&str, VisualCrop); 8] = [
    ("toolbar", DESKTOP_TOOLBAR_CROP),
    ("default", DESKTOP_DEFAULT_CROP),
    ("datetime", DESKTOP_DATETIME_CROP),
    ("disabled", DESKTOP_DISABLED_CROP),
    ("range", DESKTOP_RANGE_CROP),
    ("empty-range", DESKTOP_EMPTY_RANGE_CROP),
    ("year-range", DESKTOP_YEAR_RANGE_CROP),
    ("custom-style", DESKTOP_CUSTOM_STYLE_CROP),
];

fn desktop_spec(name: &str, crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec = StillVisualSpec::new(&root, "date_picker", name, VisualPlatform::DesktopGpui)
        .with_crop(crop);
    // Point to the Rust module directory `desktop_gpui/` where references are co-located.
    spec.platform_dir = root.join("date_picker").join("desktop_gpui");
    spec
}

#[test]
fn date_picker_desktop_gpui_reference_and_section_crops_are_valid() {
    let default_spec = desktop_spec("light", DESKTOP_DEFAULT_CROP);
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
        "Default and Date and time crops must differ"
    );
    assert_ne!(
        crops[2].1, crops[3].1,
        "Date and time and Disabled dates crops must differ"
    );
    assert_ne!(
        crops[3].1, crops[4].1,
        "Disabled dates and Date range crops must differ"
    );
    assert_ne!(
        crops[4].1, crops[5].1,
        "Date range and Empty range crops must differ"
    );
    assert_ne!(
        crops[5].1, crops[6].1,
        "Empty range and Year range crops must differ"
    );
    assert_ne!(
        crops[6].1, crops[7].1,
        "Year range and Custom style crops must differ"
    );
}

#[test]
#[ignore = "requires desktop GPUI host"]
fn date_picker_desktop_gpui_light_sections() {
    for (_, crop) in DESKTOP_SECTIONS {
        let spec = desktop_spec("light", crop);
        let bytes = fs::read(spec.reference_path()).expect("Load Desktop GPUI light capture");
        assert_still_matches(&spec, &bytes);
    }
}
