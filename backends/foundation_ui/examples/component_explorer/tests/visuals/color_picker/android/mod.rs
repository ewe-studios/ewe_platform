//! Android visual acceptance tests for the `ColorPicker` component.
//!
//! Co-located reference captures live in `tests/visuals/color_picker/android/references/`.
//! Material 3 and GPUI Kit tests share the same per-section crop definitions.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode,
    VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Popover region inside the 1080x2400 Android Palette capture.
const ANDROID_PALETTE_POPOVER_CROP: VisualCrop = VisualCrop::new(52, 460, 976, 1420);

/// Popover region inside the 1080x2400 Android HSLA capture.
const ANDROID_HSLA_POPOVER_CROP: VisualCrop = VisualCrop::new(52, 710, 976, 915);

/// Color Select section region below the Android popover sheet.
const ANDROID_COLOR_SELECT_CROP: VisualCrop = VisualCrop::new(52, 1880, 976, 270);

fn android_spec(
    variant: VisualThemeVariant,
    mode: VisualRenderMode,
    name: &str,
    crop: VisualCrop,
) -> StillVisualSpec {
    StillVisualSpec::new(
        visuals_root(),
        "color_picker",
        name,
        VisualPlatform::Android,
    )
    .with_theme_variant(variant)
    .with_render_mode(mode)
    .with_crop(crop)
}

#[test]
fn color_picker_android_references_and_crops_are_valid() {
    let palette_spec = android_spec(
        VisualThemeVariant::Material,
        VisualRenderMode::ServerRendered,
        "palette",
        ANDROID_PALETTE_POPOVER_CROP,
    );
    let palette_bytes = fs::read(palette_spec.reference_path())
        .expect("Read co-located Android Material Palette reference");
    let cropped_palette = crop_png(&palette_bytes, ANDROID_PALETTE_POPOVER_CROP)
        .expect("Crop Android Material Palette popover");
    assert!(
        !cropped_palette.is_empty(),
        "Cropped Android Material Palette popover must contain PNG bytes"
    );
    let palette_report = assert_still_matches(&palette_spec, &palette_bytes);
    assert_eq!(
        palette_report.compared_width,
        ANDROID_PALETTE_POPOVER_CROP.width
    );
    assert_eq!(
        palette_report.compared_height,
        ANDROID_PALETTE_POPOVER_CROP.height
    );

    let hsla_spec = android_spec(
        VisualThemeVariant::Material,
        VisualRenderMode::ServerRendered,
        "hsla",
        ANDROID_HSLA_POPOVER_CROP,
    );
    let hsla_bytes = fs::read(hsla_spec.reference_path())
        .expect("Read co-located Android Material HSLA reference");
    let cropped_hsla = crop_png(&hsla_bytes, ANDROID_HSLA_POPOVER_CROP)
        .expect("Crop Android Material HSLA popover");
    assert!(
        !cropped_hsla.is_empty(),
        "Cropped Android Material HSLA popover must contain PNG bytes"
    );
    let hsla_report = assert_still_matches(&hsla_spec, &hsla_bytes);
    assert_eq!(hsla_report.compared_width, ANDROID_HSLA_POPOVER_CROP.width);
    assert_eq!(
        hsla_report.compared_height,
        ANDROID_HSLA_POPOVER_CROP.height
    );

    let select_crop = crop_png(&palette_bytes, ANDROID_COLOR_SELECT_CROP)
        .expect("Crop Android Color Select section");
    assert!(
        !select_crop.is_empty(),
        "Cropped Android Color Select section must contain PNG bytes"
    );
    assert_ne!(
        cropped_palette, cropped_hsla,
        "Android Palette and HSLA popover crops must differ"
    );
}

#[test]
#[ignore = "requires booted Android emulator on emulator-5554"]
fn color_picker_android_material() {
    for mode in VisualRenderMode::ALL {
        let cases = [
            ("palette", ANDROID_PALETTE_POPOVER_CROP),
            ("hsla", ANDROID_HSLA_POPOVER_CROP),
        ];
        for (name, crop) in cases {
            let spec = android_spec(VisualThemeVariant::Material, mode, name, crop);
            let bytes = fs::read(spec.reference_path()).unwrap_or_else(|error| {
                panic!(
                    "Load Android Material capture for {} ({error})",
                    spec.artifact_name()
                )
            });
            assert_still_matches(&spec, &bytes);
        }
    }
}

#[test]
#[ignore = "requires booted Android emulator on emulator-5554"]
fn color_picker_android_gpuikit() {
    for mode in VisualRenderMode::ALL {
        let cases = [
            ("palette", ANDROID_PALETTE_POPOVER_CROP),
            ("hsla", ANDROID_HSLA_POPOVER_CROP),
        ];
        for (name, crop) in cases {
            let spec = android_spec(VisualThemeVariant::GpuiKit, mode, name, crop);
            let bytes = fs::read(spec.reference_path()).unwrap_or_else(|error| {
                panic!(
                    "Load Android GPUI Kit capture for {} ({error})",
                    spec.artifact_name()
                )
            });
            assert_still_matches(&spec, &bytes);
        }
    }
}
