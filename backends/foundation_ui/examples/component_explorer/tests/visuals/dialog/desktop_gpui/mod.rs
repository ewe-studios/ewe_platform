//! Desktop GPUI visual acceptance specifications for the `Dialog` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/dialog/desktop_gpui/references/`.
//! Off-screen Metal rendering and element-bounded capture run in the
//! main-thread `desktop_visual_compare` harness.

use foundation_ui_native::inspect::visual::{
    StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Golden desktop viewport dimensions for `desktop_gpui/references/light.png`.
const GOLDEN_WIDTH: u32 = 1141;
const GOLDEN_HEIGHT: u32 = 1399;

const DESKTOP_SECTIONS: [(&str, VisualCrop); 13] = [
    ("section-default-light", VisualCrop::new(271, 203, 853, 113)),
    (
        "section-custom-actions-light",
        VisualCrop::new(271, 368, 853, 113),
    ),
    (
        "section-scrollable-light",
        VisualCrop::new(271, 533, 853, 113),
    ),
    (
        "section-data-table-light",
        VisualCrop::new(271, 698, 853, 113),
    ),
    (
        "section-without-title-light",
        VisualCrop::new(271, 863, 853, 113),
    ),
    (
        "section-padding-light",
        VisualCrop::new(271, 1028, 853, 113),
    ),
    (
        "section-custom-style-light",
        VisualCrop::new(271, 1193, 853, 113),
    ),
    (
        "section-custom-content-light",
        VisualCrop::new(271, 909, 853, 113),
    ),
    (
        "section-selectable-text-light",
        VisualCrop::new(271, 1073, 853, 113),
    ),
    (
        "section-focus-return-light",
        VisualCrop::new(506, 1235, 384, 119),
    ),
    ("modal-default-light", VisualCrop::new(347, 140, 448, 322)),
    ("modal-nested-light", VisualCrop::new(347, 180, 448, 180)),
    (
        "modal-share-form-light",
        VisualCrop::new(347, 140, 448, 380),
    ),
];

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_SECTIONS {
            let mut spec =
                StillVisualSpec::new(&root, "dialog", section, VisualPlatform::DesktopGpui)
                    .with_theme_variant(VisualThemeVariant::GpuiKit)
                    .with_render_mode(mode)
                    .with_actual_crop(crop);
            spec.platform_dir = root.join("dialog").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

fn desktop_golden_spec(crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec =
        StillVisualSpec::new(&root, "dialog", "light", VisualPlatform::DesktopGpui).with_crop(crop);
    spec.platform_dir = root.join("dialog").join("desktop_gpui");
    spec
}

#[test]
fn dialog_desktop_gpui_golden_crops_are_valid() {
    let reference = desktop_golden_spec(DESKTOP_SECTIONS[0].1).reference_path();
    let (actual_w, actual_h) = image::ImageReader::open(&reference)
        .unwrap_or_else(|err| panic!("Open {}: {err}", reference.display()))
        .with_guessed_format()
        .expect("Detect Desktop GPUI golden PNG format")
        .into_dimensions()
        .expect("Read Desktop GPUI golden PNG dimensions");
    assert_eq!((actual_w, actual_h), (GOLDEN_WIDTH, GOLDEN_HEIGHT));
    for (section, crop) in DESKTOP_SECTIONS {
        let spec = desktop_golden_spec(crop);
        assert!(
            crop.width > 0 && crop.height > 0,
            "Desktop GPUI {section} crop must have positive dimensions"
        );
        assert!(
            crop.x + crop.width <= GOLDEN_WIDTH && crop.y + crop.height <= GOLDEN_HEIGHT,
            "Desktop GPUI {section} crop {crop:?} exceeds {GOLDEN_WIDTH}x{GOLDEN_HEIGHT}"
        );
        assert!(
            spec.reference_path().is_file(),
            "Desktop GPUI {section} golden reference must exist at {}",
            spec.reference_path().display()
        );
    }
}

#[test]
fn dialog_desktop_gpui_visual_specs_cover_modes_and_sections() {
    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_SECTIONS.len()
    );
    let golden = visuals_root()
        .join("dialog")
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
        assert!(spec.platform_dir.ends_with("dialog/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}
