//! Desktop GPUI visual acceptance tests for the `Slider` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/slider/desktop_gpui/references/`.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, StillVisualSpec, VisualCrop, VisualPlatform,
};

use crate::harness::visuals_root;

/// Options toolbar trigger crop inside the `1141x1399` Desktop GPUI light golden.
const DESKTOP_OPTIONS_TOOLBAR_CROP: VisualCrop = VisualCrop::new(1045, 140, 85, 42);

/// Default horizontal slider crop inside the `1141x1399` Desktop GPUI light golden.
const DESKTOP_DEFAULT_CROP: VisualCrop = VisualCrop::new(260, 185, 870, 190);

/// Range slider crop inside the `1141x1399` Desktop GPUI light golden.
const DESKTOP_RANGE_CROP: VisualCrop = VisualCrop::new(260, 410, 870, 190);

/// Reverse slider crop inside the `1141x1399` Desktop GPUI light golden.
const DESKTOP_REVERSE_CROP: VisualCrop = VisualCrop::new(260, 630, 870, 150);

/// Duration tick-scale slider crop inside the `1141x1399` Desktop GPUI light golden.
const DESKTOP_DURATION_CROP: VisualCrop = VisualCrop::new(260, 815, 870, 175);

/// Color temperature slider crop inside the `1141x1399` Desktop GPUI light golden.
const DESKTOP_COLOR_TEMP_CROP: VisualCrop = VisualCrop::new(260, 1025, 870, 175);

/// Vertical Color Picker sliders crop inside the `1141x1399` Desktop GPUI light golden.
const DESKTOP_COLOR_PICKER_CROP: VisualCrop = VisualCrop::new(260, 1230, 870, 140);

/// All Desktop GPUI light golden section crops.
const DESKTOP_SECTION_CROPS: [(&str, VisualCrop); 7] = [
    ("options", DESKTOP_OPTIONS_TOOLBAR_CROP),
    ("default", DESKTOP_DEFAULT_CROP),
    ("range", DESKTOP_RANGE_CROP),
    ("reverse", DESKTOP_REVERSE_CROP),
    ("duration", DESKTOP_DURATION_CROP),
    ("color-temperature", DESKTOP_COLOR_TEMP_CROP),
    ("color-picker", DESKTOP_COLOR_PICKER_CROP),
];

fn desktop_spec(name: &str, crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec =
        StillVisualSpec::new(&root, "slider", name, VisualPlatform::DesktopGpui).with_crop(crop);
    // Point to the Rust module directory `desktop_gpui/` where references are co-located.
    spec.platform_dir = root.join("slider").join("desktop_gpui");
    spec
}

#[test]
fn slider_desktop_gpui_reference_and_section_crops_are_valid() {
    let reference_spec = desktop_spec("light", DESKTOP_DEFAULT_CROP);
    let reference_bytes = fs::read(reference_spec.reference_path())
        .expect("Read co-located Desktop GPUI light golden reference");

    let mut cropped_sections = Vec::with_capacity(DESKTOP_SECTION_CROPS.len());
    for (label, crop) in DESKTOP_SECTION_CROPS {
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
        cropped_sections.push((label, cropped));
    }

    assert_ne!(
        cropped_sections[1].1, cropped_sections[2].1,
        "Default and Range section crops must differ"
    );
    assert_ne!(
        cropped_sections[2].1, cropped_sections[4].1,
        "Range and Duration section crops must differ"
    );
    assert_ne!(
        cropped_sections[4].1, cropped_sections[6].1,
        "Duration and Color Picker section crops must differ"
    );
}

#[test]
#[ignore = "requires desktop GPUI host"]
fn slider_desktop_gpui_light_sections() {
    for (_, crop) in DESKTOP_SECTION_CROPS {
        let spec = desktop_spec("light", crop);
        let bytes = fs::read(spec.reference_path()).expect("Load Desktop GPUI light capture");
        assert_still_matches(&spec, &bytes);
    }
}
