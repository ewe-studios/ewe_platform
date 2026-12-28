//! Desktop `GPUI` visual acceptance tests for the `Message` component.
//!
//! Co-located golden Portable Network Graphics (PNG) reference captures live in
//! `tests/visuals/message/desktop_gpui/references/`.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode,
    VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Alignment `Message` section crop inside the 1141x1399 Desktop `GPUI` light golden.
const DESKTOP_ALIGNMENT_CROP: VisualCrop = VisualCrop::new(265, 195, 860, 250);

/// Avatar `Message` section crop inside the 1141x1399 Desktop `GPUI` light golden.
const DESKTOP_AVATAR_CROP: VisualCrop = VisualCrop::new(265, 525, 860, 265);

/// Header and footer `Message` section crop inside the 1141x1399 Desktop `GPUI` light golden.
const DESKTOP_HEADER_AND_FOOTER_CROP: VisualCrop = VisualCrop::new(265, 865, 860, 245);

/// Actions `Message` section crop inside the 1141x1399 Desktop `GPUI` light golden.
const DESKTOP_ACTIONS_CROP: VisualCrop = VisualCrop::new(265, 1190, 860, 185);

const DESKTOP_LIGHT_CROPS: [(&str, VisualCrop); 4] = [
    ("alignment", DESKTOP_ALIGNMENT_CROP),
    ("avatar", DESKTOP_AVATAR_CROP),
    ("header-and-footer", DESKTOP_HEADER_AND_FOOTER_CROP),
    ("actions", DESKTOP_ACTIONS_CROP),
];

/// All 11 `Message` section crops for Desktop `GPUI` capture runs.
const DESKTOP_ALL_SECTIONS: [(&str, VisualCrop); 11] = [
    ("alignment", DESKTOP_ALIGNMENT_CROP),
    ("avatar", DESKTOP_AVATAR_CROP),
    ("header-and-footer", DESKTOP_HEADER_AND_FOOTER_CROP),
    ("actions", DESKTOP_ACTIONS_CROP),
    ("attachment", VisualCrop::new(265, 195, 860, 320)),
    ("multiple-bubbles", VisualCrop::new(265, 540, 860, 300)),
    ("group", VisualCrop::new(265, 860, 860, 220)),
    ("custom-surface", VisualCrop::new(265, 1100, 860, 180)),
    ("ghost", VisualCrop::new(265, 195, 860, 180)),
    ("imessage", VisualCrop::new(265, 400, 860, 360)),
    ("android-messages", VisualCrop::new(265, 780, 860, 360)),
];

fn desktop_spec(name: &str, crop: VisualCrop) -> StillVisualSpec {
    let root = visuals_root();
    let mut spec =
        StillVisualSpec::new(&root, "message", name, VisualPlatform::DesktopGpui).with_crop(crop);
    // Point to the Rust module directory `desktop_gpui/` where references are co-located.
    spec.platform_dir = root.join("message").join("desktop_gpui");
    spec
}

fn build_desktop_mode_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_ALL_SECTIONS {
            let mut spec = StillVisualSpec::new(
                &root,
                "message",
                format!("{section}-light"),
                VisualPlatform::DesktopGpui,
            )
            .with_theme_variant(VisualThemeVariant::GpuiKit)
            .with_render_mode(mode)
            .with_actual_crop(crop);
            spec.platform_dir = root.join("message").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn message_desktop_gpui_reference_and_section_crops_are_valid() {
    let base_spec = desktop_spec("light", DESKTOP_ALIGNMENT_CROP);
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
        cropped_sections[0].1, cropped_sections[1].1,
        "Alignment and Avatar Message section crops must differ"
    );
    assert_ne!(
        cropped_sections[2].1, cropped_sections[3].1,
        "Header and footer and Actions Message section crops must differ"
    );

    let mode_specs = build_desktop_mode_specs();
    assert_eq!(
        mode_specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_ALL_SECTIONS.len()
    );
    for (spec, crop) in &mode_specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("message/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}

#[test]
#[ignore = "requires desktop GPUI host"]
fn message_desktop_gpui_light_sections() {
    for (_, crop) in DESKTOP_LIGHT_CROPS {
        let spec = desktop_spec("light", crop);
        let bytes = fs::read(spec.reference_path()).expect("Load Desktop GPUI light capture");
        assert_still_matches(&spec, &bytes);
    }
}
