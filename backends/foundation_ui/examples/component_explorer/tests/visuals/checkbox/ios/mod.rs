//! Apple iOS visual acceptance tests for the `Checkbox` component.
//!
//! Co-located Apple Human Interface Guidelines (HIG) reference images live in
//! `tests/visuals/checkbox/ios/references/`. Each `Checkbox` section uses both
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

/// Grouped selection list region inside `inset-grouped-list.png` (704x432).
const IOS_INSET_LIST_CROP: VisualCrop = VisualCrop::new(32, 32, 640, 368);

/// Toggle control region inside `toggle-switch.png` (670x326).
const IOS_TOGGLE_CONTROL_CROP: VisualCrop = VisualCrop::new(32, 32, 606, 262);

const CHECKBOX_SECTIONS: [(&str, VisualCrop); 7] = [
    ("default-light", VisualCrop::new(36, 260, 1107, 280)),
    ("unlabelled-light", VisualCrop::new(36, 560, 1107, 240)),
    ("indeterminate-light", VisualCrop::new(36, 820, 1107, 500)),
    ("disabled-light", VisualCrop::new(36, 1340, 1107, 280)),
    ("labels-light", VisualCrop::new(36, 1640, 1107, 600)),
    ("size-menu-light", VisualCrop::new(660, 200, 460, 380)),
    ("size-large-light", VisualCrop::new(36, 260, 1107, 320)),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in CHECKBOX_SECTIONS {
                let spec = StillVisualSpec::new(&root, "checkbox", section, VisualPlatform::Ios)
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
fn checkbox_ios_references_crops_and_specs_are_valid() {
    let root = visuals_root();

    let list_spec =
        StillVisualSpec::new(&root, "checkbox", "inset-grouped-list", VisualPlatform::Ios)
            .with_crop(IOS_INSET_LIST_CROP);
    let list_bytes = fs::read(list_spec.reference_path())
        .expect("Read co-located Apple HIG inset grouped list reference");
    let list_crop =
        crop_png(&list_bytes, IOS_INSET_LIST_CROP).expect("Crop Apple HIG inset grouped list");
    assert!(
        !list_crop.is_empty(),
        "Cropped Apple HIG inset grouped list must contain Portable Network Graphics bytes"
    );
    let list_report = assert_still_matches(&list_spec, &list_bytes);
    assert_eq!(list_report.compared_width, IOS_INSET_LIST_CROP.width);
    assert_eq!(list_report.compared_height, IOS_INSET_LIST_CROP.height);

    let toggle_spec = StillVisualSpec::new(&root, "checkbox", "toggle-switch", VisualPlatform::Ios)
        .with_crop(IOS_TOGGLE_CONTROL_CROP);
    let toggle_bytes = fs::read(toggle_spec.reference_path())
        .expect("Read co-located Apple HIG toggle switch reference");
    let toggle_crop =
        crop_png(&toggle_bytes, IOS_TOGGLE_CONTROL_CROP).expect("Crop Apple HIG toggle switch");
    assert!(
        !toggle_crop.is_empty(),
        "Cropped Apple HIG toggle switch must contain Portable Network Graphics bytes"
    );
    let toggle_report = assert_still_matches(&toggle_spec, &toggle_bytes);
    assert_eq!(toggle_report.compared_width, IOS_TOGGLE_CONTROL_CROP.width);
    assert_eq!(
        toggle_report.compared_height,
        IOS_TOGGLE_CONTROL_CROP.height
    );
    assert_ne!(
        list_crop, toggle_crop,
        "Apple HIG inset grouped list and toggle switch crops must differ"
    );

    let specs = build_ios_specs();
    assert_eq!(
        specs.len(),
        IOS_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * CHECKBOX_SECTIONS.len()
    );

    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("checkbox/ios"));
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
fn checkbox_ios_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "checkbox", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
