//! Desktop GPUI visual acceptance tests for the `Dialog` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/dialog/desktop_gpui/references/`.
//! Each section crop targets the `GPUIKit` theme variant.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode,
    VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Options toolbar crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_TOOLBAR_CROP: VisualCrop = VisualCrop::new(260, 138, 870, 52);

/// Default section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_DEFAULT_CROP: VisualCrop = VisualCrop::new(260, 195, 870, 135);

/// Custom actions section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_CUSTOM_ACTIONS_CROP: VisualCrop = VisualCrop::new(260, 360, 870, 135);

/// Scrollable section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_SCROLLABLE_CROP: VisualCrop = VisualCrop::new(260, 525, 870, 135);

/// Data table section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_DATA_TABLE_CROP: VisualCrop = VisualCrop::new(260, 690, 870, 135);

/// Without title section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_WITHOUT_TITLE_CROP: VisualCrop = VisualCrop::new(260, 855, 870, 135);

/// Padding section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_PADDING_CROP: VisualCrop = VisualCrop::new(260, 1020, 870, 135);

/// Custom style section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_CUSTOM_STYLE_CROP: VisualCrop = VisualCrop::new(260, 1185, 870, 135);

/// Custom content heading crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_CUSTOM_CONTENT_CROP: VisualCrop = VisualCrop::new(260, 1340, 870, 40);

const DESKTOP_LIGHT_SECTION_CROPS: [(&str, VisualCrop); 9] = [
    ("toolbar-options", DESKTOP_TOOLBAR_CROP),
    ("section-default", DESKTOP_DEFAULT_CROP),
    ("section-custom-actions", DESKTOP_CUSTOM_ACTIONS_CROP),
    ("section-scrollable", DESKTOP_SCROLLABLE_CROP),
    ("section-data-table", DESKTOP_DATA_TABLE_CROP),
    ("section-without-title", DESKTOP_WITHOUT_TITLE_CROP),
    ("section-padding", DESKTOP_PADDING_CROP),
    ("section-custom-style", DESKTOP_CUSTOM_STYLE_CROP),
    ("section-custom-content", DESKTOP_CUSTOM_CONTENT_CROP),
];

fn desktop_golden_spec(name: &str, crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec =
        StillVisualSpec::new(&root, "dialog", name, VisualPlatform::DesktopGpui).with_crop(crop);
    spec.platform_dir = root.join("dialog").join("desktop_gpui");
    spec
}

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_LIGHT_SECTION_CROPS {
            let mut spec = StillVisualSpec::new(
                &root,
                "dialog",
                format!("{section}-light"),
                VisualPlatform::DesktopGpui,
            )
            .with_theme_variant(VisualThemeVariant::GpuiKit)
            .with_render_mode(mode)
            .with_actual_crop(crop);
            spec.platform_dir = root.join("dialog").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn dialog_desktop_gpui_reference_and_section_crops_are_valid() {
    let default_spec = desktop_golden_spec("light", DESKTOP_DEFAULT_CROP);
    let reference_bytes = fs::read(default_spec.reference_path())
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

    assert_ne!(
        cropped_sections[1].1, cropped_sections[3].1,
        "Default and Scrollable section crops must differ"
    );
    assert_ne!(
        cropped_sections[4].1, cropped_sections[7].1,
        "Data table and Custom style section crops must differ"
    );

    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_LIGHT_SECTION_CROPS.len()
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

#[test]
#[ignore = "requires desktop GPUI host"]
fn dialog_desktop_gpui_light_sections() {
    for (_, crop) in DESKTOP_LIGHT_SECTION_CROPS {
        let spec = desktop_golden_spec("light", crop);
        let bytes = fs::read(spec.reference_path()).expect("Load Desktop GPUI light capture");
        assert_still_matches(&spec, &bytes);
    }
}
