//! Desktop GPUI visual acceptance tests for the `Select` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/select/desktop_gpui/references/`.

use std::{fs, io::Cursor};

use foundation_ui_native::inspect::visual::{
    crop_png, StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode, VisualThemeVariant,
};
use image::ImageReader;

use crate::harness::visuals_root;

/// Golden desktop viewport dimensions for `desktop_gpui/references/light.png`.
const GOLDEN_WIDTH: u32 = 1141;
const GOLDEN_HEIGHT: u32 = 1399;

/// Sections visible inside the 1141x1399 Desktop GPUI light golden capture.
const DESKTOP_VISIBLE_SECTIONS: [(&str, VisualCrop); 9] = [
    ("toolbar", VisualCrop::new(930, 145, 200, 40)),
    ("search-and-clear", VisualCrop::new(268, 240, 860, 72)),
    ("menu-width", VisualCrop::new(268, 398, 860, 70)),
    ("disabled", VisualCrop::new(268, 555, 860, 70)),
    ("title-prefix", VisualCrop::new(268, 712, 860, 70)),
    ("menu-height", VisualCrop::new(268, 868, 860, 72)),
    ("search", VisualCrop::new(268, 1025, 860, 72)),
    ("empty", VisualCrop::new(268, 1182, 860, 72)),
    ("custom-appearance", VisualCrop::new(268, 1340, 860, 32)),
];

/// Full `Select` gallery cards, popups, and size states tracked across render modes.
const DESKTOP_MODE_SECTIONS: [(&str, VisualCrop); 20] = [
    ("search-and-clear-light", VisualCrop::new(268, 240, 860, 72)),
    ("menu-width-light", VisualCrop::new(268, 398, 860, 70)),
    ("disabled-light", VisualCrop::new(268, 555, 860, 70)),
    ("title-prefix-light", VisualCrop::new(268, 712, 860, 70)),
    ("menu-height-light", VisualCrop::new(268, 868, 860, 72)),
    ("variable-height-light", VisualCrop::new(268, 868, 860, 72)),
    (
        "variable-long-text-light",
        VisualCrop::new(268, 868, 860, 72),
    ),
    ("search-light", VisualCrop::new(268, 1025, 860, 72)),
    ("empty-light", VisualCrop::new(268, 1182, 860, 72)),
    (
        "custom-appearance-light",
        VisualCrop::new(268, 1340, 860, 56),
    ),
    ("values-light", VisualCrop::new(268, 1182, 860, 200)),
    ("dropdown-open-light", VisualCrop::new(498, 452, 400, 280)),
    ("fruit-selected-light", VisualCrop::new(268, 398, 860, 70)),
    (
        "searchable-popup-light",
        VisualCrop::new(558, 294, 280, 290),
    ),
    (
        "search-and-clear-cleared-light",
        VisualCrop::new(268, 240, 860, 72),
    ),
    (
        "variable-height-popup-light",
        VisualCrop::new(558, 920, 280, 240),
    ),
    ("empty-popup-light", VisualCrop::new(558, 1236, 280, 120)),
    ("size-menu-light", VisualCrop::new(930, 185, 140, 160)),
    ("size-xsmall-light", VisualCrop::new(268, 240, 860, 64)),
    ("size-large-light", VisualCrop::new(268, 240, 860, 84)),
];

fn desktop_golden_spec() -> StillVisualSpec {
    let root = visuals_root();
    let mut spec = StillVisualSpec::new(&root, "select", "light", VisualPlatform::DesktopGpui);
    spec.platform_dir = root.join("select").join("desktop_gpui");
    spec
}

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_MODE_SECTIONS {
            let mut spec =
                StillVisualSpec::new(&root, "select", section, VisualPlatform::DesktopGpui)
                    .with_theme_variant(VisualThemeVariant::GpuiKit)
                    .with_render_mode(mode)
                    .with_actual_crop(crop);
            spec.platform_dir = root.join("select").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn select_desktop_gpui_golden_crops_are_valid() {
    let golden_path = desktop_golden_spec().reference_path();
    assert!(
        golden_path.is_file(),
        "Desktop GPUI golden reference must exist at {}",
        golden_path.display()
    );

    let golden_bytes = fs::read(&golden_path)
        .unwrap_or_else(|error| panic!("Read golden PNG {}: {error}", golden_path.display()));
    let (width, height) = ImageReader::new(Cursor::new(&golden_bytes))
        .with_guessed_format()
        .expect("Detect Desktop GPUI golden PNG format")
        .into_dimensions()
        .expect("Read Desktop GPUI golden PNG dimensions");
    assert_eq!(
        (width, height),
        (GOLDEN_WIDTH, GOLDEN_HEIGHT),
        "Desktop GPUI golden dimensions must match {GOLDEN_WIDTH}x{GOLDEN_HEIGHT}"
    );

    for (label, crop) in DESKTOP_VISIBLE_SECTIONS {
        assert!(
            crop.width > 0 && crop.height > 0,
            "Desktop GPUI {label} crop must have positive dimensions"
        );
        assert!(
            crop.x + crop.width <= GOLDEN_WIDTH && crop.y + crop.height <= GOLDEN_HEIGHT,
            "Desktop GPUI {label} crop {crop:?} exceeds {GOLDEN_WIDTH}x{GOLDEN_HEIGHT}"
        );
        let slice_bytes = crop_png(&golden_bytes, crop)
            .unwrap_or_else(|error| panic!("Crop golden PNG for {label}: {error}"));
        let slice_img = ImageReader::new(Cursor::new(&slice_bytes))
            .with_guessed_format()
            .expect("Detect cropped slice format")
            .decode()
            .expect("Decode cropped slice")
            .to_rgba8();
        let first_pixel = slice_img.get_pixel(0, 0);
        assert!(
            slice_img.pixels().any(|pixel| pixel != first_pixel),
            "Desktop GPUI {label} crop must contain non-uniform visual content"
        );
    }
}

#[test]
fn select_desktop_gpui_visual_specs_cover_modes_and_sections() {
    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_MODE_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("select/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}
