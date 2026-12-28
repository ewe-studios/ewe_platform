//! Desktop GPUI visual acceptance tests for the `Switch` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/switch/desktop_gpui/references/`.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, StillVisualSpec, VisualCrop, VisualPlatform,
};

use crate::harness::visuals_root;

/// Size toolbar trigger crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_SIZE_TOOLBAR_CROP: VisualCrop = VisualCrop::new(1015, 140, 115, 45);

/// Default section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_DEFAULT_SECTION_CROP: VisualCrop = VisualCrop::new(260, 190, 870, 260);

/// Long labels section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_LONG_LABELS_SECTION_CROP: VisualCrop = VisualCrop::new(260, 480, 870, 240);

/// Disabled section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_DISABLED_SECTION_CROP: VisualCrop = VisualCrop::new(260, 740, 870, 125);

/// Color section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_COLOR_SECTION_CROP: VisualCrop = VisualCrop::new(260, 890, 870, 125);

const DESKTOP_SECTIONS: [(&str, VisualCrop); 5] = [
    ("size-toolbar", DESKTOP_SIZE_TOOLBAR_CROP),
    ("default", DESKTOP_DEFAULT_SECTION_CROP),
    ("long-labels", DESKTOP_LONG_LABELS_SECTION_CROP),
    ("disabled", DESKTOP_DISABLED_SECTION_CROP),
    ("color", DESKTOP_COLOR_SECTION_CROP),
];

fn desktop_spec(name: &str, crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec =
        StillVisualSpec::new(&root, "switch", name, VisualPlatform::DesktopGpui).with_crop(crop);
    // Point to the Rust module directory `desktop_gpui/` where references are co-located.
    spec.platform_dir = root.join("switch").join("desktop_gpui");
    spec
}

#[test]
fn switch_desktop_gpui_reference_and_section_crops_are_valid() {
    let default_spec = desktop_spec("light", DESKTOP_DEFAULT_SECTION_CROP);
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
        "Default and Long labels crops must differ"
    );
    assert_ne!(
        crops[2].1, crops[3].1,
        "Long labels and Disabled crops must differ"
    );
    assert_ne!(
        crops[3].1, crops[4].1,
        "Disabled and Color crops must differ"
    );
}

#[test]
#[ignore = "requires desktop GPUI host"]
fn switch_desktop_gpui_light_sections() {
    for (_, crop) in DESKTOP_SECTIONS {
        let spec = desktop_spec("light", crop);
        let bytes = fs::read(spec.reference_path()).expect("Load Desktop GPUI light capture");
        assert_still_matches(&spec, &bytes);
    }
}
