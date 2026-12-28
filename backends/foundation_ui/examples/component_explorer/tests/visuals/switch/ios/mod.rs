//! Apple iOS visual acceptance tests for the `Switch` component.
//!
//! Co-located reference captures live in `tests/visuals/switch/ios/references/`.
//! Apple Human Interface Guidelines (HIG) and GPUI Kit tests verify all `Switch`
//! sections across on-device and server-rendered frame modes.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Top Off switch row inside the 670x326 Apple HIG `toggle-switch.png` reference.
const IOS_REFERENCE_OFF_ROW_CROP: VisualCrop = VisualCrop::new(60, 60, 550, 100);

/// Bottom On switch row inside the 670x326 Apple HIG `toggle-switch.png` reference.
const IOS_REFERENCE_ON_ROW_CROP: VisualCrop = VisualCrop::new(60, 166, 550, 100);

/// Section crop rectangles inside a 1179x2556 iOS Simulator capture.
const SWITCH_SECTIONS: [(&str, VisualCrop); 6] = [
    ("default-light", VisualCrop::new(36, 260, 1107, 440)),
    ("long-labels-light", VisualCrop::new(36, 720, 1107, 440)),
    ("disabled-light", VisualCrop::new(36, 1180, 1107, 280)),
    ("color-light", VisualCrop::new(36, 1480, 1107, 280)),
    ("default-toggled-light", VisualCrop::new(36, 260, 1107, 440)),
    ("size-large-light", VisualCrop::new(36, 260, 1107, 460)),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in SWITCH_SECTIONS {
                let spec = StillVisualSpec::new(&root, "switch", section, VisualPlatform::Ios)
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
fn switch_ios_references_and_crops_are_valid() {
    let off_spec = StillVisualSpec::new(
        visuals_root(),
        "switch",
        "toggle-switch",
        VisualPlatform::Ios,
    )
    .with_crop(IOS_REFERENCE_OFF_ROW_CROP);
    let reference_bytes = fs::read(off_spec.reference_path())
        .expect("Read co-located Apple HIG toggle-switch reference");

    let cropped_off = crop_png(&reference_bytes, IOS_REFERENCE_OFF_ROW_CROP)
        .expect("Crop Apple HIG Off switch row");
    assert!(
        !cropped_off.is_empty(),
        "Cropped Apple HIG Off switch row must contain PNG bytes"
    );
    let off_report = assert_still_matches(&off_spec, &reference_bytes);
    assert_eq!(off_report.compared_width, IOS_REFERENCE_OFF_ROW_CROP.width);
    assert_eq!(
        off_report.compared_height,
        IOS_REFERENCE_OFF_ROW_CROP.height
    );

    let on_spec = StillVisualSpec::new(
        visuals_root(),
        "switch",
        "toggle-switch",
        VisualPlatform::Ios,
    )
    .with_crop(IOS_REFERENCE_ON_ROW_CROP);
    let cropped_on = crop_png(&reference_bytes, IOS_REFERENCE_ON_ROW_CROP)
        .expect("Crop Apple HIG On switch row");
    assert!(
        !cropped_on.is_empty(),
        "Cropped Apple HIG On switch row must contain PNG bytes"
    );
    let on_report = assert_still_matches(&on_spec, &reference_bytes);
    assert_eq!(on_report.compared_width, IOS_REFERENCE_ON_ROW_CROP.width);
    assert_eq!(on_report.compared_height, IOS_REFERENCE_ON_ROW_CROP.height);

    assert_ne!(
        cropped_off, cropped_on,
        "Apple HIG Off and On switch row crops must differ"
    );

    let specs = build_ios_specs();
    assert_eq!(
        specs.len(),
        IOS_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * SWITCH_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("switch/ios"));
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
fn switch_ios_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "switch", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
