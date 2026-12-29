//! Desktop GPUI visual acceptance specs for the `DatePicker` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/date_picker/desktop_gpui/references/`.

use foundation_ui_native::inspect::visual::{StillVisualSpec, VisualCrop, VisualPlatform};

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
    spec.platform_dir = root.join("date_picker").join("desktop_gpui");
    spec
}

#[test]
fn date_picker_desktop_gpui_specs_are_valid() {
    for (label, crop) in DESKTOP_SECTIONS {
        let spec = desktop_spec("light", crop);
        assert!(
            crop.width > 0 && crop.height > 0,
            "Desktop GPUI {label} crop must have positive dimensions"
        );
        assert!(
            spec.reference_path().is_file(),
            "Desktop GPUI {label} reference must exist at {}",
            spec.reference_path().display()
        );
    }
}
