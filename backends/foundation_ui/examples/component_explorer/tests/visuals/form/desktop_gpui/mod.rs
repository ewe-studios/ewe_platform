//! Desktop GPUI visual acceptance tests for the `Form` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/form/desktop_gpui/references/`.
//! Each section uses the `GpuiKit` theme variant across on-device and
//! server-rendered frame modes.

use foundation_ui_native::inspect::visual::{
    StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const DESKTOP_LIGHT_SECTIONS: [(&str, VisualCrop); 6] = [
    ("toolbar", VisualCrop::new(920, 155, 200, 45)),
    ("text-fields", VisualCrop::new(260, 210, 870, 315)),
    ("full-width", VisualCrop::new(260, 520, 870, 40)),
    ("birthday", VisualCrop::new(260, 555, 870, 85)),
    ("newsletter", VisualCrop::new(260, 640, 870, 40)),
    ("color-and-future", VisualCrop::new(260, 675, 870, 110)),
];

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_LIGHT_SECTIONS {
            let mut spec = StillVisualSpec::new(
                &root,
                "form",
                format!("{section}-light"),
                VisualPlatform::DesktopGpui,
            )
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
fn form_desktop_gpui_visual_specs_cover_modes_and_sections() {
    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_LIGHT_SECTIONS.len()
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
