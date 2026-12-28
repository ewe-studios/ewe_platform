//! Apple iOS visual acceptance tests for the `Combobox` component.
//!
//! Co-located reference captures live in `tests/visuals/combobox/ios/references/`.
//! Apple Human Interface Guidelines (HIG) and GPUI Kit tests verify all `Combobox`
//! sections across on-device and server-rendered frame modes.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Full searchable combobox surface inside the 760x676 Apple HIG `searchable-combobox-ios.png` reference.
const IOS_REFERENCE_SURFACE_CROP: VisualCrop = VisualCrop::new(32, 32, 696, 612);

/// Search input field crop inside `searchable-combobox-ios.png`.
const IOS_REFERENCE_SEARCH_FIELD_CROP: VisualCrop = VisualCrop::new(40, 36, 680, 96);

/// Selected match row with checkmark inside `searchable-combobox-ios.png`.
const IOS_REFERENCE_SELECTED_ROW_CROP: VisualCrop = VisualCrop::new(40, 152, 680, 116);

/// Unselected match row inside `searchable-combobox-ios.png`.
const IOS_REFERENCE_UNSELECTED_ROW_CROP: VisualCrop = VisualCrop::new(40, 272, 680, 116);

/// Section crop rectangles inside a 1179x2556 iOS Simulator capture.
const COMBOBOX_SECTIONS: [(&str, VisualCrop); 15] = [
    ("default-light", VisualCrop::new(36, 260, 1107, 240)),
    ("multiple-light", VisualCrop::new(36, 520, 1107, 240)),
    ("groups-light", VisualCrop::new(36, 780, 1107, 240)),
    ("disabled-light", VisualCrop::new(36, 1040, 1107, 240)),
    ("icons-light", VisualCrop::new(36, 1300, 1107, 240)),
    ("check-light", VisualCrop::new(36, 1560, 1107, 240)),
    ("footer-light", VisualCrop::new(36, 1820, 1107, 240)),
    ("custom-light", VisualCrop::new(36, 2080, 1107, 240)),
    ("badges-light", VisualCrop::new(36, 260, 1107, 240)),
    ("maximum-light", VisualCrop::new(36, 520, 1107, 240)),
    ("pinned-light", VisualCrop::new(36, 780, 1107, 240)),
    ("rich-light", VisualCrop::new(36, 1040, 1107, 240)),
    ("overflow-light", VisualCrop::new(36, 1300, 1107, 240)),
    ("count-light", VisualCrop::new(36, 1560, 1107, 240)),
    ("values-light", VisualCrop::new(36, 1820, 1107, 320)),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in COMBOBOX_SECTIONS {
                let spec = StillVisualSpec::new(&root, "combobox", section, VisualPlatform::Ios)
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
fn combobox_ios_references_and_crops_are_valid() {
    let surface_spec = StillVisualSpec::new(
        visuals_root(),
        "combobox",
        "searchable-combobox-ios",
        VisualPlatform::Ios,
    )
    .with_crop(IOS_REFERENCE_SURFACE_CROP);
    let reference_bytes = fs::read(surface_spec.reference_path())
        .expect("Read co-located Apple HIG searchable-combobox-ios reference");

    let cropped_surface = crop_png(&reference_bytes, IOS_REFERENCE_SURFACE_CROP)
        .expect("Crop Apple HIG searchable-combobox-ios surface");
    assert!(
        !cropped_surface.is_empty(),
        "Cropped Apple HIG searchable-combobox-ios surface must contain PNG bytes"
    );
    let surface_report = assert_still_matches(&surface_spec, &reference_bytes);
    assert_eq!(
        surface_report.compared_width,
        IOS_REFERENCE_SURFACE_CROP.width
    );
    assert_eq!(
        surface_report.compared_height,
        IOS_REFERENCE_SURFACE_CROP.height
    );

    let search_field = crop_png(&reference_bytes, IOS_REFERENCE_SEARCH_FIELD_CROP)
        .expect("Crop Apple HIG search input field");
    let selected_row = crop_png(&reference_bytes, IOS_REFERENCE_SELECTED_ROW_CROP)
        .expect("Crop Apple HIG selected option row");
    let unselected_row = crop_png(&reference_bytes, IOS_REFERENCE_UNSELECTED_ROW_CROP)
        .expect("Crop Apple HIG unselected option row");
    assert_ne!(
        search_field, selected_row,
        "Apple HIG search field and selected option row must differ"
    );
    assert_ne!(
        selected_row, unselected_row,
        "Apple HIG selected and unselected option rows must differ"
    );

    let specs = build_ios_specs();
    assert_eq!(
        specs.len(),
        IOS_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * COMBOBOX_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("combobox/ios"));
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
fn combobox_ios_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "combobox", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
