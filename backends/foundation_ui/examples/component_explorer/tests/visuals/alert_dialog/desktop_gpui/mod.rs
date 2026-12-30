//! Desktop GPUI visual acceptance specifications for the `AlertDialog` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/alert_dialog/desktop_gpui/references/`.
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
const DESKTOP_VISIBLE_SECTIONS: [(&str, VisualCrop); 7] = [
    ("section-default", VisualCrop::new(271, 195, 854, 108)),
    (
        "section-imperative-api",
        VisualCrop::new(271, 360, 854, 108),
    ),
    ("section-icon", VisualCrop::new(271, 525, 854, 108)),
    ("section-destructive", VisualCrop::new(271, 690, 854, 108)),
    ("section-without-title", VisualCrop::new(271, 855, 854, 108)),
    (
        "section-custom-footer",
        VisualCrop::new(271, 1020, 854, 108),
    ),
    (
        "section-custom-content",
        VisualCrop::new(271, 1185, 854, 108),
    ),
];

/// Full gallery sections, modals, and notifications tracked across both render modes.
const DESKTOP_SECTIONS: [(&str, VisualCrop); 24] = [
    ("section-default-light", VisualCrop::new(271, 195, 854, 108)),
    (
        "section-imperative-api-light",
        VisualCrop::new(271, 360, 854, 108),
    ),
    ("section-icon-light", VisualCrop::new(271, 525, 854, 108)),
    (
        "section-destructive-light",
        VisualCrop::new(271, 690, 854, 108),
    ),
    (
        "section-without-title-light",
        VisualCrop::new(271, 855, 854, 108),
    ),
    (
        "section-custom-footer-light",
        VisualCrop::new(271, 1020, 854, 108),
    ),
    (
        "section-custom-content-light",
        VisualCrop::new(271, 1185, 854, 108),
    ),
    (
        "section-keyboard-light",
        VisualCrop::new(271, 900, 854, 108),
    ),
    (
        "section-confirm-mode-light",
        VisualCrop::new(271, 1065, 854, 108),
    ),
    (
        "section-prevent-close-light",
        VisualCrop::new(271, 1230, 854, 108),
    ),
    ("modal-default-light", VisualCrop::new(347, 610, 448, 182)),
    (
        "modal-imperative-api-light",
        VisualCrop::new(347, 625, 448, 151),
    ),
    ("modal-icon-light", VisualCrop::new(347, 567, 448, 266)),
    (
        "modal-destructive-light",
        VisualCrop::new(347, 623, 448, 155),
    ),
    (
        "modal-without-title-light",
        VisualCrop::new(347, 635, 448, 130),
    ),
    (
        "modal-custom-footer-light",
        VisualCrop::new(347, 625, 448, 151),
    ),
    (
        "modal-custom-content-light",
        VisualCrop::new(347, 623, 448, 155),
    ),
    ("modal-keyboard-light", VisualCrop::new(347, 635, 448, 129)),
    (
        "modal-confirm-mode-light",
        VisualCrop::new(347, 632, 448, 136),
    ),
    (
        "modal-prevent-close-light",
        VisualCrop::new(347, 620, 448, 160),
    ),
    (
        "toast-draft-cancel-light",
        VisualCrop::new(420, 32, 300, 48),
    ),
    (
        "toast-draft-discard-light",
        VisualCrop::new(420, 32, 300, 48),
    ),
    ("toast-sync-wait-light", VisualCrop::new(420, 32, 300, 48)),
    ("toast-sync-closed-light", VisualCrop::new(420, 32, 300, 48)),
];

fn desktop_golden_spec(crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec =
        StillVisualSpec::new(&root, "alert_dialog", "light", VisualPlatform::DesktopGpui)
            .with_crop(crop);
    spec.platform_dir = root.join("alert_dialog").join("desktop_gpui");
    spec
}

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_SECTIONS {
            let mut spec =
                StillVisualSpec::new(&root, "alert_dialog", section, VisualPlatform::DesktopGpui)
                    .with_theme_variant(VisualThemeVariant::GpuiKit)
                    .with_render_mode(mode)
                    .with_actual_crop(crop);
            spec.platform_dir = root.join("alert_dialog").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn alert_dialog_desktop_gpui_golden_crops_are_valid() {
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
fn alert_dialog_desktop_gpui_visual_specs_cover_modes_and_sections() {
    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("alert_dialog/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}
