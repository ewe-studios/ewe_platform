//! Desktop GPUI visual acceptance specifications for the `Message` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/message/desktop_gpui/references/`.
//! Off-screen Metal rendering and element-bounded capture run in the
//! main-thread `desktop_visual_compare` harness.

use foundation_ui_native::inspect::visual::{
    StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const DESKTOP_SECTIONS: [(&str, VisualCrop); 11] = [
    ("alignment-light", VisualCrop::new(271, 203, 853, 240)),
    ("avatar-light", VisualCrop::new(271, 463, 853, 280)),
    (
        "header-and-footer-light",
        VisualCrop::new(271, 763, 853, 240),
    ),
    ("actions-light", VisualCrop::new(271, 1023, 853, 220)),
    ("attachment-light", VisualCrop::new(271, 203, 853, 280)),
    (
        "multiple-bubbles-light",
        VisualCrop::new(271, 503, 853, 260),
    ),
    ("group-light", VisualCrop::new(271, 783, 853, 200)),
    ("custom-surface-light", VisualCrop::new(271, 1003, 853, 180)),
    ("ghost-light", VisualCrop::new(271, 203, 853, 180)),
    ("imessage-light", VisualCrop::new(271, 403, 853, 300)),
    (
        "android-messages-light",
        VisualCrop::new(271, 723, 853, 300),
    ),
];

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_SECTIONS {
            let mut spec =
                StillVisualSpec::new(&root, "message", section, VisualPlatform::DesktopGpui)
                    .with_theme_variant(VisualThemeVariant::GpuiKit)
                    .with_render_mode(mode)
                    .with_actual_crop(crop);
            spec.platform_dir = root.join("message").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn message_desktop_gpui_visual_specs_cover_modes_and_sections() {
    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_SECTIONS.len()
    );
    let golden = visuals_root()
        .join("message")
        .join("desktop_gpui")
        .join("references")
        .join("light.png");
    assert!(
        golden.is_file(),
        "Desktop GPUI golden reference must exist at {}",
        golden.display()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("message/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}
