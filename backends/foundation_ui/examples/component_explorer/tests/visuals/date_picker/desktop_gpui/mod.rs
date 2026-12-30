//! Desktop GPUI visual acceptance specs for the `DatePicker` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/date_picker/desktop_gpui/references/`.

use foundation_ui_native::inspect::visual::{
    StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Golden desktop viewport dimensions for `desktop_gpui/references/light.png`.
const GOLDEN_WIDTH: u32 = 1141;
const GOLDEN_HEIGHT: u32 = 1399;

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

/// Full gallery sections and interactive popovers tracked across both render modes.
const DESKTOP_MODE_SECTIONS: [(&str, VisualCrop); 13] = [
    ("toolbar-light", DESKTOP_TOOLBAR_CROP),
    ("default-light", DESKTOP_DEFAULT_CROP),
    ("datetime-light", DESKTOP_DATETIME_CROP),
    ("disabled-light", DESKTOP_DISABLED_CROP),
    ("range-light", DESKTOP_RANGE_CROP),
    ("empty-range-light", DESKTOP_EMPTY_RANGE_CROP),
    ("year-range-light", DESKTOP_YEAR_RANGE_CROP),
    ("custom-style-light", DESKTOP_CUSTOM_STYLE_CROP),
    ("size-menu-light", VisualCrop::new(960, 188, 168, 180)),
    ("popover-default-light", VisualCrop::new(420, 265, 420, 320)),
    (
        "popover-datetime-light",
        VisualCrop::new(460, 445, 340, 360),
    ),
    ("popover-range-light", VisualCrop::new(340, 960, 620, 320)),
    (
        "popover-disabled-light",
        VisualCrop::new(460, 720, 340, 320),
    ),
];

fn desktop_spec(name: &str, crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec = StillVisualSpec::new(&root, "date_picker", name, VisualPlatform::DesktopGpui)
        .with_crop(crop);
    spec.platform_dir = root.join("date_picker").join("desktop_gpui");
    spec
}

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_MODE_SECTIONS {
            let mut spec =
                StillVisualSpec::new(&root, "date_picker", section, VisualPlatform::DesktopGpui)
                    .with_theme_variant(VisualThemeVariant::GpuiKit)
                    .with_render_mode(mode)
                    .with_actual_crop(crop);
            spec.platform_dir = root.join("date_picker").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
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
            crop.x + crop.width <= GOLDEN_WIDTH && crop.y + crop.height <= GOLDEN_HEIGHT,
            "Desktop GPUI {label} crop {crop:?} exceeds {GOLDEN_WIDTH}x{GOLDEN_HEIGHT}"
        );
        assert!(
            spec.reference_path().is_file(),
            "Desktop GPUI {label} reference must exist at {}",
            spec.reference_path().display()
        );
    }
}

#[test]
fn date_picker_desktop_gpui_visual_specs_cover_modes_and_sections() {
    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_MODE_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("date_picker/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}
