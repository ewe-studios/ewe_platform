//! Desktop GPUI visual acceptance tests for the `Checkbox` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/checkbox/desktop_gpui/references/`.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode,
    VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Size toolbar trigger crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_SIZE_TOOLBAR_CROP: VisualCrop = VisualCrop::new(1015, 140, 115, 45);

/// Default section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_DEFAULT_CROP: VisualCrop = VisualCrop::new(260, 185, 870, 115);

/// Without label section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_UNLABELLED_CROP: VisualCrop = VisualCrop::new(260, 320, 870, 115);

/// Indeterminate group section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_INDETERMINATE_CROP: VisualCrop = VisualCrop::new(260, 455, 870, 195);

/// Disabled section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_DISABLED_CROP: VisualCrop = VisualCrop::new(260, 670, 870, 115);

/// Labels section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_LABELS_CROP: VisualCrop = VisualCrop::new(260, 805, 870, 250);

const DESKTOP_SECTION_CROPS: [(&str, VisualCrop); 6] = [
    ("size-toolbar", DESKTOP_SIZE_TOOLBAR_CROP),
    ("default", DESKTOP_DEFAULT_CROP),
    ("unlabelled", DESKTOP_UNLABELLED_CROP),
    ("indeterminate", DESKTOP_INDETERMINATE_CROP),
    ("disabled", DESKTOP_DISABLED_CROP),
    ("labels", DESKTOP_LABELS_CROP),
];

fn desktop_golden_spec(crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec = StillVisualSpec::new(&root, "checkbox", "light", VisualPlatform::DesktopGpui)
        .with_crop(crop);
    // Point to the Rust module directory `desktop_gpui/` where references are co-located.
    spec.platform_dir = root.join("checkbox").join("desktop_gpui");
    spec
}

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_SECTION_CROPS {
            let mut spec = StillVisualSpec::new(
                &root,
                "checkbox",
                format!("{section}-light"),
                VisualPlatform::DesktopGpui,
            )
            .with_theme_variant(VisualThemeVariant::GpuiKit)
            .with_render_mode(mode)
            .with_actual_crop(crop);
            spec.platform_dir = root.join("checkbox").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn checkbox_desktop_gpui_reference_and_section_crops_are_valid() {
    let default_spec = desktop_golden_spec(DESKTOP_DEFAULT_CROP);
    let reference_bytes = fs::read(default_spec.reference_path())
        .expect("Read co-located Desktop GPUI light golden reference");

    let mut crops = Vec::with_capacity(DESKTOP_SECTION_CROPS.len());
    for (label, crop) in DESKTOP_SECTION_CROPS {
        let cropped = crop_png(&reference_bytes, crop)
            .unwrap_or_else(|error| panic!("Crop Desktop GPUI {label} section: {error}"));
        assert!(
            !cropped.is_empty(),
            "Desktop GPUI {label} crop must contain Portable Network Graphics bytes"
        );
        let spec = desktop_golden_spec(crop);
        let report = assert_still_matches(&spec, &reference_bytes);
        assert_eq!(report.compared_width, crop.width);
        assert_eq!(report.compared_height, crop.height);
        crops.push(cropped);
    }

    assert_ne!(
        crops[1], crops[2],
        "Default and Without label crops must differ"
    );
    assert_ne!(
        crops[2], crops[3],
        "Without label and Indeterminate crops must differ"
    );
    assert_ne!(
        crops[3], crops[4],
        "Indeterminate and Disabled crops must differ"
    );
    assert_ne!(crops[4], crops[5], "Disabled and Labels crops must differ");

    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_SECTION_CROPS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("checkbox/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}

#[test]
#[ignore = "requires desktop GPUI host"]
fn checkbox_desktop_gpui_light_sections() {
    for (_, crop) in DESKTOP_SECTION_CROPS {
        let spec = desktop_golden_spec(crop);
        let bytes = fs::read(spec.reference_path()).expect("Load Desktop GPUI light capture");
        assert_still_matches(&spec, &bytes);
    }
}
