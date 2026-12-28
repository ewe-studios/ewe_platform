//! Desktop GPUI visual acceptance tests for the `Menu` component.
//!
//! Co-located golden reference captures live in
//! `tests/visuals/menu/desktop_gpui/references/`.
//! Each section crop targets the `GPUIKit` theme variant.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode,
    VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Popup Menu section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_POPUP_SECTION_CROP: VisualCrop = VisualCrop::new(260, 145, 870, 145);

/// Context Menu section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_CONTEXT_SECTION_CROP: VisualCrop = VisualCrop::new(260, 315, 870, 385);

/// Scrollable section crop inside the 1141x1399 Desktop GPUI light golden.
const DESKTOP_SCROLLABLE_SECTION_CROP: VisualCrop = VisualCrop::new(260, 725, 870, 145);

const DESKTOP_LIGHT_SECTION_CROPS: [(&str, VisualCrop); 3] = [
    ("popup-section", DESKTOP_POPUP_SECTION_CROP),
    ("context-section", DESKTOP_CONTEXT_SECTION_CROP),
    ("scrollable-section", DESKTOP_SCROLLABLE_SECTION_CROP),
];

fn desktop_golden_spec(name: &str, crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec =
        StillVisualSpec::new(&root, "menu", name, VisualPlatform::DesktopGpui).with_crop(crop);
    spec.platform_dir = root.join("menu").join("desktop_gpui");
    spec
}

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_LIGHT_SECTION_CROPS {
            let mut spec = StillVisualSpec::new(
                &root,
                "menu",
                format!("{section}-light"),
                VisualPlatform::DesktopGpui,
            )
            .with_theme_variant(VisualThemeVariant::GpuiKit)
            .with_render_mode(mode)
            .with_actual_crop(crop);
            spec.platform_dir = root.join("menu").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn menu_desktop_gpui_reference_and_section_crops_are_valid() {
    let popup_spec = desktop_golden_spec("light", DESKTOP_POPUP_SECTION_CROP);
    let reference_bytes = fs::read(popup_spec.reference_path())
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
        cropped_sections[0].1, cropped_sections[1].1,
        "Popup Menu and Context Menu section crops must differ"
    );
    assert_ne!(
        cropped_sections[0].1, cropped_sections[2].1,
        "Popup Menu and Scrollable section crops must differ"
    );
    assert_ne!(
        cropped_sections[1].1, cropped_sections[2].1,
        "Context Menu and Scrollable section crops must differ"
    );

    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_LIGHT_SECTION_CROPS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("menu/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}

#[test]
#[ignore = "requires desktop GPUI host"]
fn menu_desktop_gpui_light_sections() {
    for (_, crop) in DESKTOP_LIGHT_SECTION_CROPS {
        let spec = desktop_golden_spec("light", crop);
        let bytes = fs::read(spec.reference_path()).expect("Load Desktop GPUI light capture");
        assert_still_matches(&spec, &bytes);
    }
}
