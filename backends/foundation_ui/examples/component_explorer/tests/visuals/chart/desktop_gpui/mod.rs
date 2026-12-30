//! Desktop GPUI visual acceptance specifications for the `Chart` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/chart/desktop_gpui/references/`.

use foundation_ui_native::inspect::visual::{
    StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Golden desktop viewport dimensions for `desktop_gpui/references/light.png`.
const GOLDEN_WIDTH: u32 = 1141;
const GOLDEN_HEIGHT: u32 = 1399;

/// Sections visible inside the 1141x1399 Desktop GPUI light golden capture.
const DESKTOP_VISIBLE_SECTIONS: [(&str, VisualCrop); 6] = [
    ("toolbar", VisualCrop::new(1030, 100, 100, 40)),
    ("area", VisualCrop::new(270, 145, 860, 280)),
    ("pie", VisualCrop::new(270, 435, 425, 290)),
    ("donut", VisualCrop::new(705, 435, 425, 290)),
    ("padded-donut", VisualCrop::new(270, 735, 425, 290)),
    ("pie-label", VisualCrop::new(705, 735, 425, 290)),
];

/// Full gallery chart families and hover states tracked across both render modes.
const DESKTOP_MODE_SECTIONS: [(&str, VisualCrop); 10] = [
    ("area-light", VisualCrop::new(270, 145, 860, 280)),
    ("pie-light", VisualCrop::new(270, 435, 425, 290)),
    ("donut-light", VisualCrop::new(705, 435, 425, 290)),
    ("padded-donut-light", VisualCrop::new(270, 735, 425, 290)),
    ("pie-label-light", VisualCrop::new(705, 735, 425, 290)),
    ("radar-light", VisualCrop::new(270, 145, 425, 310)),
    ("bar-light", VisualCrop::new(270, 145, 425, 310)),
    ("bar-rounded-light", VisualCrop::new(705, 145, 425, 310)),
    ("candlestick-light", VisualCrop::new(270, 145, 425, 310)),
    ("sankey-light", VisualCrop::new(270, 145, 860, 340)),
];

fn desktop_golden_spec(crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec =
        StillVisualSpec::new(&root, "chart", "light", VisualPlatform::DesktopGpui).with_crop(crop);
    spec.platform_dir = root.join("chart").join("desktop_gpui");
    spec
}

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_MODE_SECTIONS {
            let mut spec =
                StillVisualSpec::new(&root, "chart", section, VisualPlatform::DesktopGpui)
                    .with_theme_variant(VisualThemeVariant::GpuiKit)
                    .with_render_mode(mode)
                    .with_actual_crop(crop);
            spec.platform_dir = root.join("chart").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn chart_desktop_gpui_golden_crops_are_valid() {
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
fn chart_desktop_gpui_visual_specs_cover_modes_and_sections() {
    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_MODE_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("chart/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}
