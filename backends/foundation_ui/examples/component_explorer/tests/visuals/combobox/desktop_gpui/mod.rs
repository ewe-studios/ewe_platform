//! Desktop GPUI visual acceptance tests for the `Combobox` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/combobox/desktop_gpui/references/`.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, StillVisualSpec, VisualCrop, VisualPlatform,
};

use crate::harness::visuals_root;

/// Default section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_DEFAULT_CROP: VisualCrop = VisualCrop::new(260, 145, 870, 135);

/// Multiple section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_MULTIPLE_CROP: VisualCrop = VisualCrop::new(260, 305, 870, 135);

/// Groups section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_GROUPS_CROP: VisualCrop = VisualCrop::new(260, 460, 870, 135);

/// Disabled items section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_DISABLED_CROP: VisualCrop = VisualCrop::new(260, 620, 870, 135);

/// Icons section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_ICONS_CROP: VisualCrop = VisualCrop::new(260, 775, 870, 135);

/// Check icon section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_CHECK_CROP: VisualCrop = VisualCrop::new(260, 930, 870, 135);

/// Footer section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_FOOTER_CROP: VisualCrop = VisualCrop::new(260, 1085, 870, 135);

/// Custom trigger section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_CUSTOM_CROP: VisualCrop = VisualCrop::new(260, 1240, 870, 135);

const DESKTOP_SECTIONS: [(&str, VisualCrop); 8] = [
    ("default", DESKTOP_DEFAULT_CROP),
    ("multiple", DESKTOP_MULTIPLE_CROP),
    ("groups", DESKTOP_GROUPS_CROP),
    ("disabled", DESKTOP_DISABLED_CROP),
    ("icons", DESKTOP_ICONS_CROP),
    ("check", DESKTOP_CHECK_CROP),
    ("footer", DESKTOP_FOOTER_CROP),
    ("custom", DESKTOP_CUSTOM_CROP),
];

fn desktop_spec(name: &str, crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec =
        StillVisualSpec::new(&root, "combobox", name, VisualPlatform::DesktopGpui).with_crop(crop);
    spec.platform_dir = root.join("combobox").join("desktop_gpui");
    spec
}

#[test]
fn combobox_desktop_gpui_reference_and_section_crops_are_valid() {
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

    for pair in crops.windows(2) {
        assert_ne!(
            pair[0].1, pair[1].1,
            "{} and {} crops must differ",
            pair[0].0, pair[1].0
        );
    }
}

#[test]
#[ignore = "requires desktop GPUI host"]
fn combobox_desktop_gpui_light_sections() {
    for (_, crop) in DESKTOP_SECTIONS {
        let spec = desktop_spec("light", crop);
        let bytes = fs::read(spec.reference_path()).expect("Load Desktop GPUI light capture");
        assert_still_matches(&spec, &bytes);
    }
}
