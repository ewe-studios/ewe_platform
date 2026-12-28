//! Android visual acceptance tests for the `Checkbox` component.
//!
//! Co-located Material 3 sliced reference images live in
//! `tests/visuals/checkbox/android/references/`. Each `Checkbox` section uses
//! both `VisualThemeVariant::Material` and `VisualThemeVariant::GpuiKit`
//! across `VisualRenderMode::ALL`.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidVisualDriver, StillVisualSpec, VisualCrop,
    VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

/// Full 144x144 bounds of each sliced Material 3 checkbox state reference.
const MATERIAL_STATE_CROP: VisualCrop = VisualCrop::new(0, 0, 144, 144);

/// Inner glyph region inside each 144x144 Material 3 checkbox state reference.
const MATERIAL_GLYPH_CROP: VisualCrop = VisualCrop::new(24, 24, 96, 96);

const MATERIAL_STATE_REFERENCES: [&str; 3] = ["unchecked", "checked", "indeterminate"];

const CHECKBOX_SECTIONS: [(&str, VisualCrop); 7] = [
    ("default-light", VisualCrop::new(32, 240, 1016, 260)),
    ("unlabelled-light", VisualCrop::new(32, 520, 1016, 220)),
    ("indeterminate-light", VisualCrop::new(32, 760, 1016, 460)),
    ("disabled-light", VisualCrop::new(32, 1240, 1016, 260)),
    ("labels-light", VisualCrop::new(32, 1520, 1016, 560)),
    ("size-menu-light", VisualCrop::new(620, 180, 420, 360)),
    ("size-large-light", VisualCrop::new(32, 240, 1016, 300)),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in CHECKBOX_SECTIONS {
                let spec =
                    StillVisualSpec::new(&root, "checkbox", section, VisualPlatform::Android)
                        .with_theme_variant(theme)
                        .with_render_mode(mode)
                        .with_actual_crop(crop);
                specs.push((spec, crop));
            }
        }
    }
    specs
}

#[test]
fn checkbox_android_references_crops_and_specs_are_valid() {
    let root = visuals_root();
    let mut glyph_crops = Vec::with_capacity(MATERIAL_STATE_REFERENCES.len());

    for name in MATERIAL_STATE_REFERENCES {
        let spec = StillVisualSpec::new(&root, "checkbox", name, VisualPlatform::Android)
            .with_crop(MATERIAL_STATE_CROP);
        let bytes = fs::read(spec.reference_path())
            .unwrap_or_else(|error| panic!("Read Android Material reference {name}: {error}"));
        let report = assert_still_matches(&spec, &bytes);
        assert_eq!(report.compared_width, MATERIAL_STATE_CROP.width);
        assert_eq!(report.compared_height, MATERIAL_STATE_CROP.height);

        let glyph = crop_png(&bytes, MATERIAL_GLYPH_CROP)
            .unwrap_or_else(|error| panic!("Crop Android Material glyph {name}: {error}"));
        assert!(
            !glyph.is_empty(),
            "Cropped Android Material glyph {name} must contain Portable Network Graphics bytes"
        );
        glyph_crops.push(glyph);
    }

    assert_ne!(
        glyph_crops[0], glyph_crops[1],
        "Unchecked and checked Material references must differ"
    );
    assert_ne!(
        glyph_crops[1], glyph_crops[2],
        "Checked and indeterminate Material references must differ"
    );
    assert_ne!(
        glyph_crops[0], glyph_crops[2],
        "Unchecked and indeterminate Material references must differ"
    );

    let specs = build_android_specs();
    assert_eq!(
        specs.len(),
        ANDROID_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * CHECKBOX_SECTIONS.len()
    );

    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("checkbox/android"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("material-on-device-")
                || name.starts_with("material-server-")
                || name.starts_with("gpuikit-on-device-")
                || name.starts_with("gpuikit-server-"),
            "Unexpected Android artifact name: {name}"
        );
    }
}

#[test]
#[ignore = "requires booted Android emulator"]
fn checkbox_android_capture_sections() {
    let driver = AndroidVisualDriver::default();
    assert!(
        driver.is_device_ready(),
        "Boot an Android emulator or attach a device before running Android visual capture"
    );

    for (spec, crop) in build_android_specs() {
        let cropped_png = driver
            .capture_cropped_png(crop)
            .unwrap_or_else(|error| panic!("Capture Android {}: {error}", spec.artifact_name()));
        let spec_without_double_crop = StillVisualSpec::new(
            visuals_root(),
            "checkbox",
            spec.name,
            VisualPlatform::Android,
        )
        .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
        .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
