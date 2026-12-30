//! Desktop GPUI visual acceptance tests for the `Form` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/form/desktop_gpui/references/`.
//! Off-screen Metal rendering and element-bounded capture run in the
//! main-thread `desktop_visual_compare` harness.

use foundation_ui_native::inspect::visual::{
    StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Golden desktop viewport dimensions for `desktop_gpui/references/light.png`.
const GOLDEN_WIDTH: u32 = 1141;
const GOLDEN_HEIGHT: u32 = 1399;

/// Sections visible inside the 1141x1399 Desktop GPUI light golden capture.
const DESKTOP_VISIBLE_SECTIONS: [(&str, VisualCrop); 9] = [
    ("toolbar", VisualCrop::new(920, 155, 200, 45)),
    ("name-field", VisualCrop::new(260, 210, 870, 72)),
    ("email-field", VisualCrop::new(260, 286, 870, 68)),
    ("bio-field", VisualCrop::new(260, 358, 870, 165)),
    ("full-width-field", VisualCrop::new(260, 520, 870, 40)),
    ("birthday-field", VisualCrop::new(260, 555, 870, 85)),
    ("newsletter-field", VisualCrop::new(260, 640, 870, 40)),
    ("color-field", VisualCrop::new(260, 675, 870, 70)),
    ("future-events-field", VisualCrop::new(260, 748, 870, 38)),
];

/// Full Form cards, layouts, sizes, and popup states tracked across both render modes.
const DESKTOP_MODE_SECTIONS: [(&str, VisualCrop); 22] = [
    (
        "default-vertical-light",
        VisualCrop::new(260, 210, 870, 575),
    ),
    ("name-field-light", VisualCrop::new(260, 210, 870, 72)),
    ("email-field-light", VisualCrop::new(260, 286, 870, 68)),
    ("bio-field-light", VisualCrop::new(260, 358, 870, 165)),
    ("full-width-field-light", VisualCrop::new(260, 520, 870, 40)),
    ("birthday-field-light", VisualCrop::new(260, 555, 870, 85)),
    ("newsletter-field-light", VisualCrop::new(260, 640, 870, 40)),
    ("color-field-light", VisualCrop::new(260, 675, 870, 70)),
    (
        "future-events-field-light",
        VisualCrop::new(260, 748, 870, 38),
    ),
    ("options-menu-light", VisualCrop::new(960, 200, 170, 80)),
    ("horizontal-light", VisualCrop::new(260, 210, 870, 520)),
    (
        "horizontal-multicolumn-light",
        VisualCrop::new(260, 210, 870, 420),
    ),
    ("multicolumn-light", VisualCrop::new(260, 210, 870, 450)),
    ("size-menu-light", VisualCrop::new(900, 200, 140, 140)),
    ("size-xsmall-light", VisualCrop::new(260, 210, 870, 520)),
    ("size-large-light", VisualCrop::new(260, 210, 870, 640)),
    ("birthday-open-light", VisualCrop::new(260, 595, 320, 320)),
    (
        "birthday-selected-light",
        VisualCrop::new(260, 555, 870, 85),
    ),
    ("color-popup-light", VisualCrop::new(260, 715, 290, 290)),
    ("color-selected-light", VisualCrop::new(260, 675, 870, 70)),
    (
        "newsletter-checked-light",
        VisualCrop::new(260, 640, 870, 40),
    ),
    (
        "future-events-checked-light",
        VisualCrop::new(260, 748, 870, 38),
    ),
];

fn desktop_golden_spec(crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec =
        StillVisualSpec::new(&root, "form", "light", VisualPlatform::DesktopGpui).with_crop(crop);
    spec.platform_dir = root.join("form").join("desktop_gpui");
    spec
}

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_MODE_SECTIONS {
            let mut spec =
                StillVisualSpec::new(&root, "form", section, VisualPlatform::DesktopGpui)
                    .with_theme_variant(VisualThemeVariant::GpuiKit)
                    .with_render_mode(mode)
                    .with_actual_crop(crop);
            spec.platform_dir = root.join("form").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn form_desktop_gpui_golden_crops_are_valid() {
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
fn form_desktop_gpui_visual_specs_cover_modes_and_sections() {
    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_MODE_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("form/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}
