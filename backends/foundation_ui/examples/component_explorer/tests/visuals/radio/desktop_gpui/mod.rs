//! Desktop GPUI visual acceptance tests for the `Radio` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/radio/desktop_gpui/references/`.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode,
    VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Size toolbar trigger crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_SIZE_TOOLBAR_CROP: VisualCrop = VisualCrop::new(1015, 140, 115, 45);

/// Delivery section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_DELIVERY_CROP: VisualCrop = VisualCrop::new(260, 185, 870, 225);

/// Billing cycle section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_BILLING_CROP: VisualCrop = VisualCrop::new(260, 435, 870, 115);

const DESKTOP_SECTION_CROPS: [(&str, VisualCrop); 3] = [
    ("size-toolbar", DESKTOP_SIZE_TOOLBAR_CROP),
    ("delivery", DESKTOP_DELIVERY_CROP),
    ("billing", DESKTOP_BILLING_CROP),
];

fn desktop_golden_spec(crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec =
        StillVisualSpec::new(&root, "radio", "light", VisualPlatform::DesktopGpui).with_crop(crop);
    // Point to the Rust module directory `desktop_gpui/` where references are co-located.
    spec.platform_dir = root.join("radio").join("desktop_gpui");
    spec
}

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_SECTION_CROPS {
            let mut spec = StillVisualSpec::new(
                &root,
                "radio",
                format!("{section}-light"),
                VisualPlatform::DesktopGpui,
            )
            .with_theme_variant(VisualThemeVariant::GpuiKit)
            .with_render_mode(mode)
            .with_actual_crop(crop);
            spec.platform_dir = root.join("radio").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn radio_desktop_gpui_reference_and_section_crops_are_valid() {
    let delivery_spec = desktop_golden_spec(DESKTOP_DELIVERY_CROP);
    let reference_bytes = fs::read(delivery_spec.reference_path())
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
        crops[0], crops[1],
        "Size toolbar and Delivery crops must differ"
    );
    assert_ne!(
        crops[1], crops[2],
        "Delivery and Billing cycle crops must differ"
    );

    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_SECTION_CROPS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("radio/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}

#[test]
#[ignore = "requires desktop GPUI host"]
fn radio_desktop_gpui_light_sections() {
    for (_, crop) in DESKTOP_SECTION_CROPS {
        let spec = desktop_golden_spec(crop);
        let bytes = fs::read(spec.reference_path()).expect("Load Desktop GPUI light capture");
        assert_still_matches(&spec, &bytes);
    }
}
