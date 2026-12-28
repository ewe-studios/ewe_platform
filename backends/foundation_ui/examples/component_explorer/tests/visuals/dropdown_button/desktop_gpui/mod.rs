//! Desktop GPUI visual acceptance tests for the `DropdownButton` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/dropdown_button/desktop_gpui/references/`.
//! Each section crop targets the `GPUIKit` theme variant.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode,
    VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Toolbar row crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_TOOLBAR_CROP: VisualCrop = VisualCrop::new(260, 140, 870, 56);

/// Basic split section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_BASIC_SPLIT_CROP: VisualCrop = VisualCrop::new(260, 240, 870, 125);

/// Inner button options section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_INNER_BUTTON_OPTIONS_CROP: VisualCrop = VisualCrop::new(260, 385, 870, 125);

/// Inherited styling section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_INHERITED_STYLING_CROP: VisualCrop = VisualCrop::new(260, 530, 870, 125);

const DESKTOP_LIGHT_SECTION_CROPS: [(&str, VisualCrop); 4] = [
    ("toolbar", DESKTOP_TOOLBAR_CROP),
    ("basic-split", DESKTOP_BASIC_SPLIT_CROP),
    ("inner-button-options", DESKTOP_INNER_BUTTON_OPTIONS_CROP),
    ("inherited-styling", DESKTOP_INHERITED_STYLING_CROP),
];

fn desktop_golden_spec(name: &str, crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec =
        StillVisualSpec::new(&root, "dropdown_button", name, VisualPlatform::DesktopGpui)
            .with_crop(crop);
    spec.platform_dir = root.join("dropdown_button").join("desktop_gpui");
    spec
}

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_LIGHT_SECTION_CROPS {
            let mut spec = StillVisualSpec::new(
                &root,
                "dropdown_button",
                format!("{section}-light"),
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
fn dropdown_button_desktop_gpui_reference_and_section_crops_are_valid() {
    let toolbar_spec = desktop_golden_spec("light", DESKTOP_TOOLBAR_CROP);
    let reference_bytes = fs::read(toolbar_spec.reference_path())
        .expect("Read co-located Desktop GPUI light golden reference");

    let mut cropped_sections = Vec::with_capacity(DESKTOP_LIGHT_SECTION_CROPS.len());
    for (label, crop) in DESKTOP_LIGHT_SECTION_CROPS {
        let cropped = crop_png(&reference_bytes, crop)
            .unwrap_or_else(|error| panic!("Crop Desktop GPUI {label}: {error}"));
        assert!(
            !cropped.is_empty(),
            "{label} crop must contain Portable Network Graphics bytes"
        );

        let spec = desktop_golden_spec("light", crop);
        let report = assert_still_matches(&spec, &reference_bytes);
        assert_eq!(report.compared_width, crop.width);
        assert_eq!(report.compared_height, crop.height);
        cropped_sections.push((label, cropped));
    }

    for left in 0..cropped_sections.len() {
        for right in (left + 1)..cropped_sections.len() {
            assert_ne!(
                cropped_sections[left].1, cropped_sections[right].1,
                "{} and {} section crops must differ",
                cropped_sections[left].0, cropped_sections[right].0
            );
        }
    }

    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_LIGHT_SECTION_CROPS.len()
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

#[test]
#[ignore = "requires desktop GPUI host"]
fn dropdown_button_desktop_gpui_light_sections() {
    for (_, crop) in DESKTOP_LIGHT_SECTION_CROPS {
        let spec = desktop_golden_spec("light", crop);
        let bytes = fs::read(spec.reference_path()).expect("Load Desktop GPUI light capture");
        assert_still_matches(&spec, &bytes);
    }
}
