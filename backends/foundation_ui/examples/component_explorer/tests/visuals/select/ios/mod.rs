//! Apple iOS visual acceptance tests for the `Select` component.
//!
//! Co-located reference captures live in `tests/visuals/select/ios/references/`.
//! Apple Human Interface Guidelines (HIG) and GPUI Kit tests verify all `Select`
//! sections across on-device and server-rendered frame modes.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Selected row with checkmark inside the 337x456 Apple HIG `popup-menu.png` reference.
const IOS_REFERENCE_SELECTED_ROW_CROP: VisualCrop = VisualCrop::new(12, 16, 313, 56);

/// Unselected row inside the 337x456 Apple HIG `popup-menu.png` reference.
const IOS_REFERENCE_UNSELECTED_ROW_CROP: VisualCrop = VisualCrop::new(12, 74, 313, 56);

/// Footer action row below the separator inside `popup-menu.png`.
const IOS_REFERENCE_CUSTOM_ROW_CROP: VisualCrop = VisualCrop::new(12, 376, 313, 64);

/// Section crop rectangles inside a 1179x2556 iOS Simulator capture.
const SELECT_SECTIONS: [(&str, VisualCrop); 13] = [
    (
        "search-and-clear-light",
        VisualCrop::new(36, 260, 1107, 240),
    ),
    ("menu-width-light", VisualCrop::new(36, 520, 1107, 240)),
    ("disabled-light", VisualCrop::new(36, 780, 1107, 240)),
    ("title-prefix-light", VisualCrop::new(36, 1040, 1107, 240)),
    ("menu-height-light", VisualCrop::new(36, 1300, 1107, 240)),
    (
        "variable-height-light",
        VisualCrop::new(36, 1560, 1107, 240),
    ),
    (
        "variable-long-text-light",
        VisualCrop::new(36, 1820, 1107, 240),
    ),
    ("search-light", VisualCrop::new(36, 2080, 1107, 240)),
    ("empty-light", VisualCrop::new(36, 260, 1107, 240)),
    (
        "custom-appearance-light",
        VisualCrop::new(36, 520, 1107, 260),
    ),
    ("values-light", VisualCrop::new(36, 800, 1107, 320)),
    ("dropdown-open-light", VisualCrop::new(36, 520, 1107, 720)),
    ("size-large-light", VisualCrop::new(36, 260, 1107, 260)),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in SELECT_SECTIONS {
                let spec = StillVisualSpec::new(&root, "select", section, VisualPlatform::Ios)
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
fn select_ios_references_and_crops_are_valid() {
    let selected_spec =
        StillVisualSpec::new(visuals_root(), "select", "popup-menu", VisualPlatform::Ios)
            .with_crop(IOS_REFERENCE_SELECTED_ROW_CROP);
    let reference_bytes = fs::read(selected_spec.reference_path())
        .expect("Read co-located Apple HIG popup-menu reference");

    let cropped_selected = crop_png(&reference_bytes, IOS_REFERENCE_SELECTED_ROW_CROP)
        .expect("Crop Apple HIG selected popup-menu row");
    assert!(
        !cropped_selected.is_empty(),
        "Cropped Apple HIG selected popup-menu row must contain PNG bytes"
    );
    let selected_report = assert_still_matches(&selected_spec, &reference_bytes);
    assert_eq!(
        selected_report.compared_width,
        IOS_REFERENCE_SELECTED_ROW_CROP.width
    );
    assert_eq!(
        selected_report.compared_height,
        IOS_REFERENCE_SELECTED_ROW_CROP.height
    );

    let unselected_spec =
        StillVisualSpec::new(visuals_root(), "select", "popup-menu", VisualPlatform::Ios)
            .with_crop(IOS_REFERENCE_UNSELECTED_ROW_CROP);
    let cropped_unselected = crop_png(&reference_bytes, IOS_REFERENCE_UNSELECTED_ROW_CROP)
        .expect("Crop Apple HIG unselected popup-menu row");
    assert!(
        !cropped_unselected.is_empty(),
        "Cropped Apple HIG unselected popup-menu row must contain PNG bytes"
    );
    let unselected_report = assert_still_matches(&unselected_spec, &reference_bytes);
    assert_eq!(
        unselected_report.compared_width,
        IOS_REFERENCE_UNSELECTED_ROW_CROP.width
    );
    assert_eq!(
        unselected_report.compared_height,
        IOS_REFERENCE_UNSELECTED_ROW_CROP.height
    );

    let custom_spec =
        StillVisualSpec::new(visuals_root(), "select", "popup-menu", VisualPlatform::Ios)
            .with_crop(IOS_REFERENCE_CUSTOM_ROW_CROP);
    let cropped_custom = crop_png(&reference_bytes, IOS_REFERENCE_CUSTOM_ROW_CROP)
        .expect("Crop Apple HIG Custom popup-menu row");
    assert!(
        !cropped_custom.is_empty(),
        "Cropped Apple HIG Custom popup-menu row must contain PNG bytes"
    );
    let custom_report = assert_still_matches(&custom_spec, &reference_bytes);
    assert_eq!(
        custom_report.compared_width,
        IOS_REFERENCE_CUSTOM_ROW_CROP.width
    );
    assert_eq!(
        custom_report.compared_height,
        IOS_REFERENCE_CUSTOM_ROW_CROP.height
    );

    assert_ne!(
        cropped_selected, cropped_unselected,
        "Apple HIG selected and unselected popup-menu row crops must differ"
    );
    assert_ne!(
        cropped_unselected, cropped_custom,
        "Apple HIG unselected and Custom popup-menu row crops must differ"
    );

    let specs = build_ios_specs();
    assert_eq!(
        specs.len(),
        IOS_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * SELECT_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("select/ios"));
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
fn select_ios_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "select", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
