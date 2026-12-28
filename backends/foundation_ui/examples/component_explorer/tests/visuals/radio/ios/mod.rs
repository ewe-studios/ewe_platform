//! Apple iOS visual acceptance tests for the `Radio` component.
//!
//! Co-located Apple Human Interface Guidelines (HIG) reference images live in
//! `tests/visuals/radio/ios/references/`. Each `Radio` section uses both
//! `VisualThemeVariant::AppleIos` and `VisualThemeVariant::GpuiKit` across
//! `VisualRenderMode::ALL`.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Full radio indicator bounds inside `radio-checked-ios.png` and `radio-unchecked-ios.png` (64x64).
const IOS_RADIO_SINGLE_CROP: VisualCrop = VisualCrop::new(0, 0, 64, 64);

/// Full radio states bounds inside `radio-states-ios.png` (144x64).
const IOS_RADIO_STATES_CROP: VisualCrop = VisualCrop::new(0, 0, 144, 64);

/// Full light and dark radio bounds inside `radio-light-dark-hig.png` (240x74).
const IOS_RADIO_LIGHT_DARK_CROP: VisualCrop = VisualCrop::new(0, 0, 240, 74);

const RADIO_SECTIONS: [(&str, VisualCrop); 4] = [
    ("delivery-light", VisualCrop::new(36, 260, 1107, 500)),
    ("billing-light", VisualCrop::new(36, 780, 1107, 280)),
    ("size-menu-light", VisualCrop::new(660, 200, 460, 380)),
    ("size-large-light", VisualCrop::new(36, 260, 1107, 540)),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in RADIO_SECTIONS {
                let spec = StillVisualSpec::new(&root, "radio", section, VisualPlatform::Ios)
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
fn radio_ios_references_crops_and_specs_are_valid() {
    let root = visuals_root();

    let checked_spec =
        StillVisualSpec::new(&root, "radio", "radio-checked-ios", VisualPlatform::Ios)
            .with_crop(IOS_RADIO_SINGLE_CROP);
    let checked_bytes = fs::read(checked_spec.reference_path())
        .expect("Read co-located Apple HIG checked radio reference");
    let checked_crop =
        crop_png(&checked_bytes, IOS_RADIO_SINGLE_CROP).expect("Crop Apple HIG checked radio");
    assert!(
        !checked_crop.is_empty(),
        "Cropped Apple HIG checked radio must contain Portable Network Graphics bytes"
    );
    let checked_report = assert_still_matches(&checked_spec, &checked_bytes);
    assert_eq!(checked_report.compared_width, IOS_RADIO_SINGLE_CROP.width);
    assert_eq!(checked_report.compared_height, IOS_RADIO_SINGLE_CROP.height);

    let unchecked_spec =
        StillVisualSpec::new(&root, "radio", "radio-unchecked-ios", VisualPlatform::Ios)
            .with_crop(IOS_RADIO_SINGLE_CROP);
    let unchecked_bytes = fs::read(unchecked_spec.reference_path())
        .expect("Read co-located Apple HIG unchecked radio reference");
    let unchecked_crop =
        crop_png(&unchecked_bytes, IOS_RADIO_SINGLE_CROP).expect("Crop Apple HIG unchecked radio");
    assert!(
        !unchecked_crop.is_empty(),
        "Cropped Apple HIG unchecked radio must contain Portable Network Graphics bytes"
    );
    let unchecked_report = assert_still_matches(&unchecked_spec, &unchecked_bytes);
    assert_eq!(unchecked_report.compared_width, IOS_RADIO_SINGLE_CROP.width);
    assert_eq!(
        unchecked_report.compared_height,
        IOS_RADIO_SINGLE_CROP.height
    );
    assert_ne!(
        checked_crop, unchecked_crop,
        "Apple HIG checked and unchecked radio crops must differ"
    );

    let states_spec = StillVisualSpec::new(&root, "radio", "radio-states-ios", VisualPlatform::Ios)
        .with_crop(IOS_RADIO_STATES_CROP);
    let states_bytes = fs::read(states_spec.reference_path())
        .expect("Read co-located Apple HIG radio states reference");
    let states_report = assert_still_matches(&states_spec, &states_bytes);
    assert_eq!(states_report.compared_width, IOS_RADIO_STATES_CROP.width);
    assert_eq!(states_report.compared_height, IOS_RADIO_STATES_CROP.height);

    let light_dark_spec =
        StillVisualSpec::new(&root, "radio", "radio-light-dark-hig", VisualPlatform::Ios)
            .with_crop(IOS_RADIO_LIGHT_DARK_CROP);
    let light_dark_bytes = fs::read(light_dark_spec.reference_path())
        .expect("Read co-located Apple HIG light and dark radio reference");
    let light_dark_report = assert_still_matches(&light_dark_spec, &light_dark_bytes);
    assert_eq!(
        light_dark_report.compared_width,
        IOS_RADIO_LIGHT_DARK_CROP.width
    );
    assert_eq!(
        light_dark_report.compared_height,
        IOS_RADIO_LIGHT_DARK_CROP.height
    );

    let specs = build_ios_specs();
    assert_eq!(
        specs.len(),
        IOS_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * RADIO_SECTIONS.len()
    );

    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("radio/ios"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("ios-on-device-")
                || name.starts_with("ios-server-")
                || name.starts_with("gpuikit-on-device-")
                || name.starts_with("gpuikit-server-"),
            "Unexpected iOS artifact name: {name}"
        );
    }
}

#[test]
#[ignore = "requires booted iOS Simulator"]
fn radio_ios_capture_sections() {
    let driver = IosVisualDriver::default();
    assert!(
        driver.is_simulator_booted(),
        "Boot an iOS Simulator before running iOS visual capture"
    );

    for (spec, crop) in build_ios_specs() {
        let cropped_png = driver
            .capture_cropped_png(crop)
            .unwrap_or_else(|error| panic!("Capture iOS {}: {error}", spec.artifact_name()));
        let spec_without_double_crop =
            StillVisualSpec::new(visuals_root(), "radio", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
