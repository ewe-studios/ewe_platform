//! Desktop GPUI visual acceptance tests for the `Input` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/input/desktop_gpui/references/`.
//! Each section crop targets the `GpuiKit` theme variant.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode,
    VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Size toolbar trigger crop inside the `1141x1399` Desktop GPUI light golden.
const DESKTOP_SIZE_TOOLBAR_CROP: VisualCrop = VisualCrop::new(1015, 145, 115, 40);

/// Default section crop inside the `1141x1399` Desktop GPUI light golden.
const DESKTOP_DEFAULT_SECTION_CROP: VisualCrop = VisualCrop::new(260, 185, 870, 185);

/// States section crop inside the `1141x1399` Desktop GPUI light golden.
const DESKTOP_STATES_SECTION_CROP: VisualCrop = VisualCrop::new(260, 380, 870, 235);

/// Content type section crop inside the `1141x1399` Desktop GPUI light golden.
const DESKTOP_CONTENT_TYPE_SECTION_CROP: VisualCrop = VisualCrop::new(260, 625, 870, 665);

/// Alignment section header crop inside the `1141x1399` Desktop GPUI light golden.
const DESKTOP_ALIGNMENT_SECTION_CROP: VisualCrop = VisualCrop::new(260, 1305, 870, 65);

const DESKTOP_LIGHT_SECTIONS: [(&str, VisualCrop); 5] = [
    ("size-toolbar", DESKTOP_SIZE_TOOLBAR_CROP),
    ("default", DESKTOP_DEFAULT_SECTION_CROP),
    ("states", DESKTOP_STATES_SECTION_CROP),
    ("content-type", DESKTOP_CONTENT_TYPE_SECTION_CROP),
    ("alignment", DESKTOP_ALIGNMENT_SECTION_CROP),
];

fn desktop_golden_spec(name: &str, crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec =
        StillVisualSpec::new(&root, "input", name, VisualPlatform::DesktopGpui).with_crop(crop);
    // Point to the Rust module directory `desktop_gpui/` where references are co-located.
    spec.platform_dir = root.join("input").join("desktop_gpui");
    spec
}

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_LIGHT_SECTIONS {
            let mut spec = StillVisualSpec::new(
                &root,
                "input",
                format!("{section}-light"),
                VisualPlatform::DesktopGpui,
            )
            .with_theme_variant(VisualThemeVariant::GpuiKit)
            .with_render_mode(mode)
            .with_actual_crop(crop);
            spec.platform_dir = root.join("input").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn input_desktop_gpui_reference_and_section_crops_are_valid() {
    let default_spec = desktop_golden_spec("light", DESKTOP_DEFAULT_SECTION_CROP);
    let reference_bytes = fs::read(default_spec.reference_path())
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
        crops[1].1, crops[2].1,
        "Default and States section crops must differ"
    );
    assert_ne!(
        crops[2].1, crops[3].1,
        "States and Content type section crops must differ"
    );
    assert_ne!(
        crops[1].1, crops[4].1,
        "Default and Alignment section crops must differ"
    );

    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_LIGHT_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("input/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}

#[test]
#[ignore = "requires desktop GPUI host"]
fn input_desktop_gpui_light_sections() {
    for (_, crop) in DESKTOP_LIGHT_SECTIONS {
        let spec = desktop_golden_spec("light", crop);
        let bytes = fs::read(spec.reference_path()).expect("Load Desktop GPUI light capture");
        assert_still_matches(&spec, &bytes);
    }
}
