//! Desktop GPUI visual acceptance specifications for the `DropdownButton` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/dropdown_button/desktop_gpui/references/`.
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
const DESKTOP_VISIBLE_SECTIONS: [(&str, VisualCrop); 4] = [
    ("toolbar", VisualCrop::new(920, 145, 205, 50)),
    ("basic-split", VisualCrop::new(260, 225, 870, 130)),
    ("inner-button-options", VisualCrop::new(260, 375, 870, 130)),
    ("inherited-styling", VisualCrop::new(260, 525, 870, 130)),
];

/// All gallery cards, variants, and popup menus tracked across both render modes.
const DESKTOP_MODE_SECTIONS: [(&str, VisualCrop); 13] = [
    ("basic-split-light", VisualCrop::new(260, 225, 870, 130)),
    (
        "inner-button-options-light",
        VisualCrop::new(260, 375, 870, 130),
    ),
    (
        "inherited-styling-light",
        VisualCrop::new(260, 525, 870, 130),
    ),
    (
        "toolbar-size-menu-light",
        VisualCrop::new(880, 185, 160, 160),
    ),
    (
        "basic-split-large-light",
        VisualCrop::new(260, 225, 870, 130),
    ),
    (
        "toolbar-options-menu-light",
        VisualCrop::new(960, 185, 160, 200),
    ),
    (
        "basic-split-disabled-light",
        VisualCrop::new(260, 225, 870, 130),
    ),
    (
        "inner-button-options-loading-light",
        VisualCrop::new(260, 375, 870, 130),
    ),
    (
        "basic-split-selected-light",
        VisualCrop::new(260, 225, 870, 130),
    ),
    (
        "basic-split-compact-light",
        VisualCrop::new(260, 225, 870, 130),
    ),
    (
        "basic-split-menu-light",
        VisualCrop::new(560, 305, 220, 120),
    ),
    (
        "inner-button-options-menu-light",
        VisualCrop::new(560, 455, 220, 120),
    ),
    (
        "inherited-styling-menu-light",
        VisualCrop::new(560, 605, 220, 120),
    ),
];

fn desktop_golden_spec(crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec = StillVisualSpec::new(
        &root,
        "dropdown_button",
        "light",
        VisualPlatform::DesktopGpui,
    )
    .with_crop(crop);
    spec.platform_dir = root.join("dropdown_button").join("desktop_gpui");
    spec
}

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_MODE_SECTIONS {
            let mut spec = StillVisualSpec::new(
                &root,
                "dropdown_button",
                section,
                VisualPlatform::DesktopGpui,
            )
            .with_theme_variant(VisualThemeVariant::GpuiKit)
            .with_render_mode(mode)
            .with_actual_crop(crop);
            spec.platform_dir = root.join("dropdown_button").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn dropdown_button_desktop_gpui_golden_crops_are_valid() {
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
fn dropdown_button_desktop_gpui_visual_specs_cover_modes_and_sections() {
    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_MODE_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("dropdown_button/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}
