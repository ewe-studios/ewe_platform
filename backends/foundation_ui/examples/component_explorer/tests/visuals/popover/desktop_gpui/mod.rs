//! Desktop GPUI visual acceptance tests for the `Popover` component.
//!
//! Audited Desktop GPUI golden reference captures live in
//! `tests/visuals/popover/desktop_gpui/references/`.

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
const DESKTOP_VISIBLE_SECTIONS: [(&str, VisualCrop); 8] = [
    ("default", VisualCrop::new(271, 203, 854, 66)),
    ("default-open-popover", VisualCrop::new(685, 254, 412, 60)),
    ("form", VisualCrop::new(271, 368, 854, 66)),
    ("list", VisualCrop::new(271, 533, 854, 66)),
    ("right", VisualCrop::new(271, 698, 854, 66)),
    ("style", VisualCrop::new(271, 863, 854, 66)),
    ("async", VisualCrop::new(271, 1028, 854, 66)),
    ("boundary", VisualCrop::new(271, 1193, 854, 177)),
];

/// Full Popover sections and interactive popovers tracked across render modes.
const DESKTOP_MODE_SECTIONS: [(&str, VisualCrop); 13] = [
    ("default-light", VisualCrop::new(271, 203, 854, 66)),
    (
        "default-open-popover-light",
        VisualCrop::new(685, 254, 412, 60),
    ),
    ("form-light", VisualCrop::new(271, 368, 854, 66)),
    ("list-light", VisualCrop::new(271, 533, 854, 66)),
    ("right-light", VisualCrop::new(271, 698, 854, 66)),
    ("style-light", VisualCrop::new(271, 863, 854, 66)),
    ("async-light", VisualCrop::new(271, 1028, 854, 66)),
    ("boundary-light", VisualCrop::new(271, 1193, 854, 177)),
    ("anchor-light", VisualCrop::new(271, 1100, 854, 240)),
    ("form-popover-light", VisualCrop::new(560, 440, 290, 210)),
    ("list-popover-light", VisualCrop::new(560, 605, 260, 200)),
    ("style-popover-light", VisualCrop::new(560, 935, 290, 90)),
    (
        "anchor-arrow-popover-light",
        VisualCrop::new(560, 1160, 160, 90),
    ),
];

fn desktop_golden_spec() -> StillVisualSpec {
    let root = visuals_root();
    let mut spec = StillVisualSpec::new(&root, "popover", "light", VisualPlatform::DesktopGpui);
    spec.platform_dir = root.join("popover").join("desktop_gpui");
    spec
}

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_MODE_SECTIONS {
            let mut spec =
                StillVisualSpec::new(&root, "popover", section, VisualPlatform::DesktopGpui)
                    .with_theme_variant(VisualThemeVariant::GpuiKit)
                    .with_render_mode(mode)
                    .with_actual_crop(crop);
            spec.platform_dir = root.join("popover").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn popover_desktop_gpui_golden_crops_are_valid() {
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
fn popover_desktop_gpui_visual_specs_cover_modes_and_sections() {
    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_MODE_SECTIONS.len()
    );

    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("popover/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}
