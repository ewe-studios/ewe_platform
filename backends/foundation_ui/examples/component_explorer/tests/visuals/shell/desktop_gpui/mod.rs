//! Desktop Graphical Processing Unit Interface (GPUI) visual tests for `Shell`.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/shell/desktop_gpui/references/`.
//! Each section uses the `GpuiKit` theme variant across on-device and
//! server-rendered frame modes.

use foundation_ui_native::inspect::visual::{
    StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const DESKTOP_SHELL_SECTIONS: [(&str, VisualCrop); 11] = [
    ("header-light", VisualCrop::new(0, 0, 1280, 64)),
    ("header-dark", VisualCrop::new(0, 0, 1280, 64)),
    ("home-catalog-light", VisualCrop::new(0, 64, 1280, 800)),
    ("home-catalog-dark", VisualCrop::new(0, 64, 1280, 800)),
    ("search-datepicker-light", VisualCrop::new(0, 64, 1280, 420)),
    ("detail-datepicker-light", VisualCrop::new(0, 0, 1280, 864)),
    ("detail-datepicker-dark", VisualCrop::new(0, 0, 1280, 864)),
    ("boards-row-light", VisualCrop::new(270, 160, 860, 460)),
    ("freq-section-light", VisualCrop::new(270, 640, 860, 220)),
    ("motion-section-light", VisualCrop::new(270, 880, 860, 280)),
    (
        "boundary-section-light",
        VisualCrop::new(270, 1180, 860, 200),
    ),
];

fn build_desktop_gpui_shell_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_SHELL_SECTIONS {
            let mut spec =
                StillVisualSpec::new(&root, "shell", section, VisualPlatform::DesktopGpui)
                    .with_theme_variant(VisualThemeVariant::GpuiKit)
                    .with_render_mode(mode)
                    .with_actual_crop(crop);
            spec.platform_dir = root.join("shell").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn shell_desktop_gpui_visual_specs_cover_modes_and_sections() {
    let specs = build_desktop_gpui_shell_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_SHELL_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("shell/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}
