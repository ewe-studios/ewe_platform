//! Desktop GPUI visual acceptance tests for the Alert component.
//!
//! Each Alert section uses the GPUI Kit theme variant across on-device and
//! server-rendered frame modes.

use foundation_ui_native::inspect::visual::{
    StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ALERT_SECTIONS: [(&str, VisualCrop); 7] = [
    ("default-light", VisualCrop::new(280, 220, 960, 260)),
    ("variants-light", VisualCrop::new(280, 500, 960, 540)),
    ("banner-light", VisualCrop::new(280, 220, 960, 480)),
    ("custom-icon-light", VisualCrop::new(280, 720, 960, 260)),
    ("banner-dismissed-light", VisualCrop::new(280, 220, 960, 400)),
    ("size-menu-light", VisualCrop::new(1040, 180, 200, 220)),
    ("density-large-light", VisualCrop::new(280, 220, 960, 320)),
];

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in ALERT_SECTIONS {
            let spec =
                StillVisualSpec::new(&root, "alert", section, VisualPlatform::DesktopGpui)
                    .with_theme_variant(VisualThemeVariant::GpuiKit)
                    .with_render_mode(mode)
                    .with_actual_crop(crop);
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn alert_desktop_gpui_visual_specs_cover_modes_and_sections() {
    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * ALERT_SECTIONS.len()
    );

    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("alert/desktop-gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}
