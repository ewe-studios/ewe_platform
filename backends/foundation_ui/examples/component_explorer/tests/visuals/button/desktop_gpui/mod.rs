//! Desktop `GPUI` visual acceptance tests for the `Button` component.
//!
//! Co-located golden Portable Network Graphics (PNG) reference captures live in
//! `tests/visuals/button/desktop_gpui/references/`.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode,
    VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Size and Options toolbar crop inside the 1141x1399 Desktop `GPUI` light golden.
const DESKTOP_TOOLBAR_CROP: VisualCrop = VisualCrop::new(940, 145, 185, 40);

/// Pressed style section crop inside the 1141x1399 Desktop `GPUI` light golden.
const DESKTOP_PRESSED_CROP: VisualCrop = VisualCrop::new(265, 225, 860, 75);

/// Variants section crop inside the 1141x1399 Desktop `GPUI` light golden.
const DESKTOP_VARIANTS_CROP: VisualCrop = VisualCrop::new(265, 390, 860, 125);

/// Icons section crop inside the 1141x1399 Desktop `GPUI` light golden.
const DESKTOP_ICONS_CROP: VisualCrop = VisualCrop::new(265, 605, 860, 75);

/// Progress section crop inside the 1141x1399 Desktop `GPUI` light golden.
const DESKTOP_PROGRESS_CROP: VisualCrop = VisualCrop::new(265, 775, 860, 70);

/// Outline section crop inside the 1141x1399 Desktop `GPUI` light golden.
const DESKTOP_OUTLINE_CROP: VisualCrop = VisualCrop::new(265, 940, 860, 155);

/// Dropdown section crop inside the 1141x1399 Desktop `GPUI` light golden.
const DESKTOP_DROPDOWN_CROP: VisualCrop = VisualCrop::new(265, 1185, 860, 125);

const DESKTOP_LIGHT_CROPS: [(&str, VisualCrop); 7] = [
    ("toolbar", DESKTOP_TOOLBAR_CROP),
    ("pressed", DESKTOP_PRESSED_CROP),
    ("variants", DESKTOP_VARIANTS_CROP),
    ("icons", DESKTOP_ICONS_CROP),
    ("progress", DESKTOP_PROGRESS_CROP),
    ("outline", DESKTOP_OUTLINE_CROP),
    ("dropdown", DESKTOP_DROPDOWN_CROP),
];

fn desktop_spec(name: &str, crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec =
        StillVisualSpec::new(&root, "button", name, VisualPlatform::DesktopGpui).with_crop(crop);
    // Point to the Rust module directory `desktop_gpui/` where references are co-located.
    spec.platform_dir = root.join("button").join("desktop_gpui");
    spec
}

fn build_desktop_mode_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_LIGHT_CROPS {
            let mut spec = StillVisualSpec::new(
                &root,
                "button",
                format!("{section}-light"),
                VisualPlatform::DesktopGpui,
            )
            .with_theme_variant(VisualThemeVariant::GpuiKit)
            .with_render_mode(mode)
            .with_actual_crop(crop);
            spec.platform_dir = root.join("button").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn button_desktop_gpui_reference_and_section_crops_are_valid() {
    let base_spec = desktop_spec("light", DESKTOP_VARIANTS_CROP);
    let reference_bytes = fs::read(base_spec.reference_path())
        .expect("Read co-located Desktop GPUI light golden reference");

    let mut cropped_sections = Vec::with_capacity(DESKTOP_LIGHT_CROPS.len());
    for (label, crop) in DESKTOP_LIGHT_CROPS {
        let cropped = crop_png(&reference_bytes, crop)
            .unwrap_or_else(|error| panic!("Crop Desktop GPUI `{label}` section: {error}"));
        assert!(
            !cropped.is_empty(),
            "Desktop GPUI `{label}` crop must be non-empty"
        );
        let spec = desktop_spec("light", crop);
        let report = assert_still_matches(&spec, &reference_bytes);
        assert_eq!(report.compared_width, crop.width);
        assert_eq!(report.compared_height, crop.height);
        cropped_sections.push((label, cropped));
    }

    assert_ne!(
        cropped_sections[1].1, cropped_sections[2].1,
        "Pressed style and Variants section crops must differ"
    );
    assert_ne!(
        cropped_sections[2].1, cropped_sections[5].1,
        "Variants and Outline section crops must differ"
    );

    let mode_specs = build_desktop_mode_specs();
    assert_eq!(
        mode_specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_LIGHT_CROPS.len()
    );
    for (spec, crop) in &mode_specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("button/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}

#[test]
#[ignore = "requires desktop GPUI host"]
fn button_desktop_gpui_light_sections() {
    for (_, crop) in DESKTOP_LIGHT_CROPS {
        let spec = desktop_spec("light", crop);
        let bytes = fs::read(spec.reference_path()).expect("Load Desktop GPUI light capture");
        assert_still_matches(&spec, &bytes);
    }
}
