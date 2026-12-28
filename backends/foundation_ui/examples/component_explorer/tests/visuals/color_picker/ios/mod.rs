//! Apple iOS visual acceptance tests for the `ColorPicker` component.
//!
//! Co-located reference captures live in `tests/visuals/color_picker/ios/references/`.
//! Apple Human Interface Guidelines (HIG) and GPUI Kit tests verify focused popover crops.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode,
    VisualThemeVariant,
};

use crate::harness::visuals_root;

/// Official Apple HIG `Colors` popover rectangle inside `apple-hig-color-picker.png` (1478x1138).
const APPLE_HIG_COLORS_POPOVER_CROP: VisualCrop = VisualCrop::new(840, 195, 375, 610);

/// Palette popover rectangle inside the 1206x2622 iOS Simulator capture.
const IOS_PALETTE_POPOVER_CROP: VisualCrop = VisualCrop::new(64, 755, 1078, 1355);

/// Hue Saturation Lightness Alpha (HSLA) popover rectangle inside the 1206x2622 iOS Simulator capture.
const IOS_HSLA_POPOVER_CROP: VisualCrop = VisualCrop::new(64, 920, 1078, 1025);

/// Color Select section rectangle below the iOS popover sheet.
const IOS_COLOR_SELECT_CROP: VisualCrop = VisualCrop::new(64, 2130, 1078, 340);

fn ios_spec(
    variant: VisualThemeVariant,
    mode: VisualRenderMode,
    name: &str,
    crop: VisualCrop,
) -> StillVisualSpec {
    StillVisualSpec::new(visuals_root(), "color_picker", name, VisualPlatform::Ios)
        .with_theme_variant(variant)
        .with_render_mode(mode)
        .with_crop(crop)
}

#[test]
fn color_picker_ios_references_and_crops_are_valid() {
    let hig_spec = StillVisualSpec::new(
        visuals_root(),
        "color_picker",
        "apple-hig-color-picker",
        VisualPlatform::Ios,
    )
    .with_crop(APPLE_HIG_COLORS_POPOVER_CROP);
    let hig_bytes = fs::read(hig_spec.reference_path())
        .expect("Read co-located Apple HIG ColorPicker reference");
    let cropped_hig = crop_png(&hig_bytes, APPLE_HIG_COLORS_POPOVER_CROP)
        .expect("Crop Apple HIG Colors popover");
    assert!(
        !cropped_hig.is_empty(),
        "Cropped Apple HIG Colors popover must contain PNG bytes"
    );
    let hig_report = assert_still_matches(&hig_spec, &hig_bytes);
    assert_eq!(
        hig_report.compared_width,
        APPLE_HIG_COLORS_POPOVER_CROP.width
    );
    assert_eq!(
        hig_report.compared_height,
        APPLE_HIG_COLORS_POPOVER_CROP.height
    );

    let palette_spec = ios_spec(
        VisualThemeVariant::AppleIos,
        VisualRenderMode::ServerRendered,
        "palette",
        IOS_PALETTE_POPOVER_CROP,
    );
    let palette_bytes = fs::read(palette_spec.reference_path())
        .expect("Read co-located iOS Server Palette reference");
    let cropped_palette =
        crop_png(&palette_bytes, IOS_PALETTE_POPOVER_CROP).expect("Crop iOS Palette popover");
    let palette_report = assert_still_matches(&palette_spec, &palette_bytes);
    assert_eq!(
        palette_report.compared_width,
        IOS_PALETTE_POPOVER_CROP.width
    );
    assert_eq!(
        palette_report.compared_height,
        IOS_PALETTE_POPOVER_CROP.height
    );

    let hsla_spec = ios_spec(
        VisualThemeVariant::AppleIos,
        VisualRenderMode::ServerRendered,
        "hsla",
        IOS_HSLA_POPOVER_CROP,
    );
    let hsla_bytes =
        fs::read(hsla_spec.reference_path()).expect("Read co-located iOS Server HSLA reference");
    let cropped_hsla = crop_png(&hsla_bytes, IOS_HSLA_POPOVER_CROP).expect("Crop iOS HSLA popover");
    let hsla_report = assert_still_matches(&hsla_spec, &hsla_bytes);
    assert_eq!(hsla_report.compared_width, IOS_HSLA_POPOVER_CROP.width);
    assert_eq!(hsla_report.compared_height, IOS_HSLA_POPOVER_CROP.height);

    let select_crop =
        crop_png(&palette_bytes, IOS_COLOR_SELECT_CROP).expect("Crop iOS Color Select section");
    assert!(
        !select_crop.is_empty(),
        "Cropped iOS Color Select section must contain PNG bytes"
    );
    assert_ne!(
        cropped_palette, cropped_hsla,
        "iOS Palette and HSLA popover crops must differ"
    );
}

#[test]
#[ignore = "requires booted iOS Simulator"]
fn color_picker_ios_apple_hig() {
    let hig_spec = StillVisualSpec::new(
        visuals_root(),
        "color_picker",
        "apple-hig-color-picker",
        VisualPlatform::Ios,
    )
    .with_crop(APPLE_HIG_COLORS_POPOVER_CROP);
    let hig_bytes = fs::read(hig_spec.reference_path())
        .expect("Read Apple HIG reference image for Colors popover");
    assert_still_matches(&hig_spec, &hig_bytes);

    for mode in VisualRenderMode::ALL {
        let cases = [
            ("palette", IOS_PALETTE_POPOVER_CROP),
            ("hsla", IOS_HSLA_POPOVER_CROP),
        ];
        for (name, crop) in cases {
            let spec = ios_spec(VisualThemeVariant::AppleIos, mode, name, crop);
            let bytes = fs::read(spec.reference_path()).unwrap_or_else(|error| {
                panic!(
                    "Load iOS Apple HIG capture for {} ({error})",
                    spec.artifact_name()
                )
            });
            assert_still_matches(&spec, &bytes);
        }
    }
}

#[test]
#[ignore = "requires booted iOS Simulator"]
fn color_picker_ios_gpuikit() {
    for mode in VisualRenderMode::ALL {
        let cases = [
            ("palette", IOS_PALETTE_POPOVER_CROP),
            ("hsla", IOS_HSLA_POPOVER_CROP),
        ];
        for (name, crop) in cases {
            let spec = ios_spec(VisualThemeVariant::GpuiKit, mode, name, crop);
            let bytes = fs::read(spec.reference_path()).unwrap_or_else(|error| {
                panic!(
                    "Load iOS GPUI Kit capture for {} ({error})",
                    spec.artifact_name()
                )
            });
            assert_still_matches(&spec, &bytes);
        }
    }
}
