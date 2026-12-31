//! Desktop GPUI visual acceptance tests for the `Input` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/input/desktop_gpui/references/`.
//! Off-screen Metal rendering and element-bounded capture run in the
//! main-thread `desktop_visual_compare` harness.

use foundation_ui_native::inspect::visual::{
    StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode, VisualThemeVariant,
};
use image::ImageReader;

use crate::harness::visuals_root;

/// Golden desktop viewport dimensions for `desktop_gpui/references/light.png`.
const GOLDEN_WIDTH: u32 = 1141;
const GOLDEN_HEIGHT: u32 = 1399;

/// Sections visible inside the 1141x1399 Desktop GPUI light golden capture.
const DESKTOP_VISIBLE_SECTIONS: [(&str, VisualCrop); 4] = [
    ("toolbar", VisualCrop::new(1015, 140, 115, 45)),
    ("default", VisualCrop::new(260, 238, 870, 116)),
    ("states", VisualCrop::new(260, 439, 870, 164)),
    ("content-type", VisualCrop::new(260, 688, 870, 596)),
];

/// Full gallery sections, interactive states, and sizes tracked across both render modes.
const DESKTOP_MODE_SECTIONS: [(&str, VisualCrop); 25] = [
    ("default-light", VisualCrop::new(260, 238, 870, 116)),
    ("states-light", VisualCrop::new(260, 439, 870, 164)),
    ("content-type-light", VisualCrop::new(260, 688, 870, 596)),
    ("alignment-light", VisualCrop::new(260, 238, 870, 110)),
    ("prefix-suffix-light", VisualCrop::new(260, 238, 870, 180)),
    ("composed-states-light", VisualCrop::new(260, 440, 870, 130)),
    ("currency-light", VisualCrop::new(260, 590, 870, 100)),
    ("phone-mask-light", VisualCrop::new(260, 710, 870, 120)),
    ("mask-pattern-light", VisualCrop::new(260, 850, 870, 120)),
    ("validation-light", VisualCrop::new(260, 990, 870, 90)),
    ("clear-on-escape-light", VisualCrop::new(260, 1100, 870, 90)),
    ("focused-value-light", VisualCrop::new(260, 238, 870, 80)),
    (
        "custom-appearance-light",
        VisualCrop::new(260, 340, 870, 100),
    ),
    ("context-menu-light", VisualCrop::new(260, 460, 870, 110)),
    ("text-color-light", VisualCrop::new(260, 590, 870, 90)),
    (
        "atomic-inline-tokens-light",
        VisualCrop::new(260, 700, 870, 240),
    ),
    ("list-light", VisualCrop::new(260, 960, 870, 110)),
    ("completion-light", VisualCrop::new(260, 1090, 870, 120)),
    ("default-cleared-light", VisualCrop::new(260, 238, 870, 116)),
    ("default-typed-light", VisualCrop::new(260, 238, 870, 116)),
    (
        "states-password-revealed-light",
        VisualCrop::new(260, 439, 870, 164),
    ),
    ("size-menu-light", VisualCrop::new(980, 180, 150, 160)),
    ("size-xsmall-light", VisualCrop::new(260, 238, 870, 105)),
    ("size-small-light", VisualCrop::new(260, 238, 870, 110)),
    ("size-large-light", VisualCrop::new(260, 238, 870, 130)),
];

fn desktop_golden_spec(crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec =
        StillVisualSpec::new(&root, "input", "light", VisualPlatform::DesktopGpui).with_crop(crop);
    spec.platform_dir = root.join("input").join("desktop_gpui");
    spec
}

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_MODE_SECTIONS {
            let mut spec =
                StillVisualSpec::new(&root, "input", section, VisualPlatform::DesktopGpui)
                    .with_theme_variant(VisualThemeVariant::GpuiKit)
                    .with_render_mode(mode)
                    .with_actual_crop(crop);
            spec.platform_dir = root.join("input").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn input_desktop_gpui_golden_crops_are_valid() {
    let golden = desktop_golden_spec(DESKTOP_VISIBLE_SECTIONS[0].1).reference_path();
    let (width, height) = ImageReader::open(&golden)
        .unwrap_or_else(|error| panic!("Open Desktop GPUI golden {}: {error}", golden.display()))
        .with_guessed_format()
        .expect("Detect Desktop GPUI golden format")
        .into_dimensions()
        .expect("Read Desktop GPUI golden dimensions");
    assert_eq!(
        (width, height),
        (GOLDEN_WIDTH, GOLDEN_HEIGHT),
        "Desktop GPUI golden dimensions must match {GOLDEN_WIDTH}x{GOLDEN_HEIGHT}"
    );

    for (label, crop) in DESKTOP_VISIBLE_SECTIONS {
        let spec = desktop_golden_spec(crop);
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
fn input_desktop_gpui_visual_specs_cover_modes_and_sections() {
    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_MODE_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("input/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}
