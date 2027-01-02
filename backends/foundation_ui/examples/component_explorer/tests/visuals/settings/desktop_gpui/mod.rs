//! Desktop GPUI visual acceptance tests for the `Settings` component.
//!
//! Audited Desktop GPUI golden reference captures live in
//! `tests/visuals/settings/desktop_gpui/references/`.

use std::{fs, io::Cursor};

use foundation_ui_native::inspect::visual::{
    crop_png, StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode, VisualThemeVariant,
};
use image::ImageReader;

use crate::harness::visuals_root;

/// Golden desktop viewport dimensions for `desktop_gpui/references/light.png` and `dark.png`.
const GOLDEN_WIDTH: u32 = 1141;
const GOLDEN_HEIGHT: u32 = 1399;

/// Sections visible inside the 1141x1399 Desktop GPUI light and dark goldens.
const DESKTOP_VISIBLE_SECTIONS: [(&str, VisualCrop); 4] = [
    ("toolbar", VisualCrop::new(260, 136, 876, 40)),
    ("sidebar", VisualCrop::new(267, 184, 232, 320)),
    ("appearance-box", VisualCrop::new(521, 288, 604, 336)),
    ("font-box", VisualCrop::new(521, 692, 604, 241)),
];

/// Inner `Settings` sections tracked across render modes.
const DESKTOP_MODE_SECTIONS: [(&str, VisualCrop); 2] = [
    ("appearance-box-light", VisualCrop::new(521, 288, 604, 336)),
    ("font-box-light", VisualCrop::new(521, 692, 604, 241)),
];

fn desktop_golden_spec(name: &str) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec = StillVisualSpec::new(&root, "settings", name, VisualPlatform::DesktopGpui);
    spec.platform_dir = root.join("settings").join("desktop_gpui");
    spec
}

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_MODE_SECTIONS {
            let mut spec =
                StillVisualSpec::new(&root, "settings", section, VisualPlatform::DesktopGpui)
                    .with_theme_variant(VisualThemeVariant::GpuiKit)
                    .with_render_mode(mode)
                    .with_actual_crop(crop);
            spec.platform_dir = root.join("settings").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn settings_desktop_gpui_golden_crops_are_valid() {
    for theme in ["light", "dark"] {
        let golden_path = desktop_golden_spec(theme).reference_path();
        assert!(
            golden_path.is_file(),
            "Desktop GPUI {theme} golden reference must exist at {}",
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
            "Desktop GPUI {theme} golden dimensions must match {GOLDEN_WIDTH}x{GOLDEN_HEIGHT}"
        );

        for (label, crop) in DESKTOP_VISIBLE_SECTIONS {
            assert!(
                crop.width > 0 && crop.height > 0,
                "Desktop GPUI {theme} {label} crop must have positive dimensions"
            );
            assert!(
                crop.x + crop.width <= GOLDEN_WIDTH && crop.y + crop.height <= GOLDEN_HEIGHT,
                "Desktop GPUI {theme} {label} crop {crop:?} exceeds {GOLDEN_WIDTH}x{GOLDEN_HEIGHT}"
            );
            let slice_bytes = crop_png(&golden_bytes, crop)
                .unwrap_or_else(|error| panic!("Crop golden PNG for {theme} {label}: {error}"));
            let slice_img = ImageReader::new(Cursor::new(&slice_bytes))
                .with_guessed_format()
                .expect("Detect cropped slice format")
                .decode()
                .expect("Decode cropped slice")
                .to_rgba8();
            let first_pixel = slice_img.get_pixel(0, 0);
            assert!(
                slice_img.pixels().any(|pixel| pixel != first_pixel),
                "Desktop GPUI {theme} {label} crop must contain non-uniform visual content"
            );
        }
    }
}

#[test]
fn settings_desktop_gpui_visual_specs_cover_modes_and_sections() {
    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_MODE_SECTIONS.len()
    );

    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("settings/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}
