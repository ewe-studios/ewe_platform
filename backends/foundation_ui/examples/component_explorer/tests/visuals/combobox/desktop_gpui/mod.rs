//! Desktop GPUI visual acceptance specs for the `Combobox` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/combobox/desktop_gpui/references/`.

use foundation_ui_native::inspect::visual::{
    StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Golden desktop viewport dimensions for `desktop_gpui/references/light.png`.
const GOLDEN_WIDTH: u32 = 1141;
const GOLDEN_HEIGHT: u32 = 1399;

/// Sections visible inside the 1141x1399 Desktop GPUI light golden capture.
const DESKTOP_VISIBLE_SECTIONS: [(&str, VisualCrop); 8] = [
    ("default", VisualCrop::new(260, 145, 870, 130)),
    ("multiple", VisualCrop::new(260, 295, 870, 130)),
    ("groups", VisualCrop::new(260, 450, 870, 130)),
    ("disabled", VisualCrop::new(260, 605, 870, 130)),
    ("icons", VisualCrop::new(260, 760, 870, 130)),
    ("check", VisualCrop::new(260, 915, 870, 130)),
    ("footer", VisualCrop::new(260, 1070, 870, 130)),
    ("custom", VisualCrop::new(260, 1225, 870, 130)),
];

/// Full gallery sections and popup states tracked across both render modes.
const DESKTOP_MODE_SECTIONS: [(&str, VisualCrop); 18] = [
    ("default-light", VisualCrop::new(260, 145, 870, 130)),
    ("multiple-light", VisualCrop::new(260, 295, 870, 130)),
    ("groups-light", VisualCrop::new(260, 450, 870, 130)),
    ("disabled-light", VisualCrop::new(260, 605, 870, 130)),
    ("icons-light", VisualCrop::new(260, 760, 870, 130)),
    ("check-light", VisualCrop::new(260, 915, 870, 130)),
    ("footer-light", VisualCrop::new(260, 1070, 870, 130)),
    ("custom-light", VisualCrop::new(260, 1225, 870, 130)),
    ("badges-light", VisualCrop::new(260, 145, 870, 130)),
    ("maximum-light", VisualCrop::new(260, 295, 870, 130)),
    ("pinned-light", VisualCrop::new(260, 450, 870, 130)),
    ("rich-light", VisualCrop::new(260, 605, 870, 130)),
    ("overflow-light", VisualCrop::new(260, 760, 870, 130)),
    ("count-light", VisualCrop::new(260, 915, 870, 130)),
    ("values-light", VisualCrop::new(260, 1070, 870, 220)),
    ("open-default-light", VisualCrop::new(540, 210, 310, 260)),
    ("open-groups-light", VisualCrop::new(540, 515, 310, 320)),
    ("open-footer-light", VisualCrop::new(540, 1135, 310, 240)),
];

fn desktop_golden_spec(crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec = StillVisualSpec::new(&root, "combobox", "light", VisualPlatform::DesktopGpui)
        .with_crop(crop);
    spec.platform_dir = root.join("combobox").join("desktop_gpui");
    spec
}

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_MODE_SECTIONS {
            let mut spec =
                StillVisualSpec::new(&root, "combobox", section, VisualPlatform::DesktopGpui)
                    .with_theme_variant(VisualThemeVariant::GpuiKit)
                    .with_render_mode(mode)
                    .with_actual_crop(crop);
            spec.platform_dir = root.join("combobox").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn combobox_desktop_gpui_golden_crops_are_valid() {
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
fn combobox_desktop_gpui_visual_specs_cover_modes_and_sections() {
    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_MODE_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("combobox/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}
