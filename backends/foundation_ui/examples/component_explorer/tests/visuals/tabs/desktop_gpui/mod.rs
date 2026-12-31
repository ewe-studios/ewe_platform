//! Desktop GPUI visual acceptance tests for the `Tabs` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/tabs/desktop_gpui/references/`.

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
    ("toolbar", VisualCrop::new(780, 145, 345, 40)),
    ("standard", VisualCrop::new(268, 218, 860, 72)),
    ("underline", VisualCrop::new(268, 352, 860, 76)),
    ("pill", VisualCrop::new(268, 488, 860, 74)),
    ("outline", VisualCrop::new(268, 622, 860, 74)),
    ("segmented", VisualCrop::new(268, 756, 860, 74)),
    ("folder", VisualCrop::new(268, 890, 860, 160)),
    ("dynamic", VisualCrop::new(268, 1134, 860, 132)),
];

/// Full `Tabs` gallery cards and interactive states tracked across render modes.
const DESKTOP_MODE_SECTIONS: [(&str, VisualCrop); 15] = [
    ("standard-light", VisualCrop::new(268, 218, 860, 72)),
    ("underline-light", VisualCrop::new(268, 352, 860, 76)),
    ("pill-light", VisualCrop::new(268, 488, 860, 74)),
    ("outline-light", VisualCrop::new(268, 622, 860, 74)),
    ("segmented-light", VisualCrop::new(268, 756, 860, 74)),
    ("folder-light", VisualCrop::new(268, 890, 860, 160)),
    ("dynamic-light", VisualCrop::new(268, 1134, 860, 132)),
    ("fill-light", VisualCrop::new(268, 1340, 860, 56)),
    (
        "underline-active-switch-light",
        VisualCrop::new(268, 352, 860, 76),
    ),
    ("size-menu-light", VisualCrop::new(780, 180, 140, 160)),
    ("size-xsmall-light", VisualCrop::new(268, 352, 860, 64)),
    ("size-large-light", VisualCrop::new(268, 352, 860, 88)),
    ("max-width-90-light", VisualCrop::new(268, 352, 860, 76)),
    ("dynamic-added-light", VisualCrop::new(268, 1134, 860, 132)),
    ("show-more-light", VisualCrop::new(268, 218, 860, 72)),
];

fn desktop_golden_spec() -> StillVisualSpec {
    let root = visuals_root();
    let mut spec = StillVisualSpec::new(&root, "tabs", "light", VisualPlatform::DesktopGpui);
    spec.platform_dir = root.join("tabs").join("desktop_gpui");
    spec
}

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_MODE_SECTIONS {
            let mut spec =
                StillVisualSpec::new(&root, "tabs", section, VisualPlatform::DesktopGpui)
                    .with_theme_variant(VisualThemeVariant::GpuiKit)
                    .with_render_mode(mode)
                    .with_actual_crop(crop);
            spec.platform_dir = root.join("tabs").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn tabs_desktop_gpui_golden_crops_are_valid() {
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
fn tabs_desktop_gpui_visual_specs_cover_modes_and_sections() {
    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_MODE_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("tabs/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}
