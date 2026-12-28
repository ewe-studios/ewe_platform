//! Desktop GPUI visual acceptance tests for the `Form` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/form/desktop_gpui/references/`.
//! Each section crop targets the `GpuiKit` theme variant.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode,
    VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Size and Options toolbar crop inside the `1141x1399` Desktop GPUI light golden.
const DESKTOP_TOOLBAR_CROP: VisualCrop = VisualCrop::new(920, 155, 200, 45);

/// Name, Email, and Bio fields crop inside the `1141x1399` Desktop GPUI light golden.
const DESKTOP_TEXT_FIELDS_CROP: VisualCrop = VisualCrop::new(260, 210, 870, 315);

/// Full-width form line crop inside the `1141x1399` Desktop GPUI light golden.
const DESKTOP_FULL_WIDTH_CROP: VisualCrop = VisualCrop::new(260, 520, 870, 40);

/// Birthday picker field crop inside the `1141x1399` Desktop GPUI light golden.
const DESKTOP_BIRTHDAY_CROP: VisualCrop = VisualCrop::new(260, 555, 870, 85);

/// Newsletter switch row crop inside the `1141x1399` Desktop GPUI light golden.
const DESKTOP_NEWSLETTER_CROP: VisualCrop = VisualCrop::new(260, 640, 870, 40);

/// Theme color and future events checkbox crop inside the `1141x1399` Desktop GPUI light golden.
const DESKTOP_COLOR_AND_FUTURE_CROP: VisualCrop = VisualCrop::new(260, 675, 870, 110);

const DESKTOP_LIGHT_SECTIONS: [(&str, VisualCrop); 6] = [
    ("toolbar", DESKTOP_TOOLBAR_CROP),
    ("text-fields", DESKTOP_TEXT_FIELDS_CROP),
    ("full-width", DESKTOP_FULL_WIDTH_CROP),
    ("birthday", DESKTOP_BIRTHDAY_CROP),
    ("newsletter", DESKTOP_NEWSLETTER_CROP),
    ("color-and-future", DESKTOP_COLOR_AND_FUTURE_CROP),
];

fn desktop_golden_spec(name: &str, crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec =
        StillVisualSpec::new(&root, "form", name, VisualPlatform::DesktopGpui).with_crop(crop);
    // Point to the Rust module directory `desktop_gpui/` where references are co-located.
    spec.platform_dir = root.join("form").join("desktop_gpui");
    spec
}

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
fn form_desktop_gpui_reference_and_section_crops_are_valid() {
    let text_spec = desktop_golden_spec("light", DESKTOP_TEXT_FIELDS_CROP);
    let reference_bytes = fs::read(text_spec.reference_path())
        .expect("Read co-located Desktop GPUI light golden reference");

    let mut crops = Vec::with_capacity(DESKTOP_LIGHT_SECTIONS.len());
    for (label, crop) in DESKTOP_LIGHT_SECTIONS {
        let cropped = crop_png(&reference_bytes, crop)
            .unwrap_or_else(|error| panic!("Crop Desktop GPUI {label} section: {error}"));
        assert!(
            !cropped.is_empty(),
            "Desktop GPUI {label} crop must be non-empty"
        );
        let spec = desktop_golden_spec("light", crop);
        let report = assert_still_matches(&spec, &reference_bytes);
        assert_eq!(report.compared_width, crop.width);
        assert_eq!(report.compared_height, crop.height);
        crops.push((label, cropped));
    }

    assert_ne!(
        crops[1].1, crops[3].1,
        "Text fields and Birthday section crops must differ"
    );
    assert_ne!(
        crops[3].1, crops[5].1,
        "Birthday and Color section crops must differ"
    );
    assert_ne!(
        crops[2].1, crops[4].1,
        "Full-width and Newsletter section crops must differ"
    );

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

#[test]
#[ignore = "requires desktop GPUI host"]
fn form_desktop_gpui_light_sections() {
    for (_, crop) in DESKTOP_LIGHT_SECTIONS {
        let spec = desktop_golden_spec("light", crop);
        let bytes = fs::read(spec.reference_path()).expect("Load Desktop GPUI light capture");
        assert_still_matches(&spec, &bytes);
    }
}
