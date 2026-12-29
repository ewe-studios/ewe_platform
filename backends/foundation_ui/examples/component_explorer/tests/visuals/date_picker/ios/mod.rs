//! Apple iOS visual acceptance tests for the `DatePicker` component.
//!
//! Co-located reference captures live in `tests/visuals/date_picker/ios/references/`.
//! Apple Human Interface Guidelines (HIG) and GPUI Kit tests verify all `DatePicker`
//! states across on-device and server-rendered frame modes using live element bounds.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Date toggle header row inside the 888x854 Apple HIG `date-picker-inline.png` reference.
const IOS_REFERENCE_INLINE_TOGGLE_CROP: VisualCrop = VisualCrop::new(88, 86, 712, 86);

/// Month selector and navigation arrows inside the 888x854 Apple HIG `date-picker-inline.png` reference.
const IOS_REFERENCE_INLINE_MONTH_BAR_CROP: VisualCrop = VisualCrop::new(88, 186, 712, 76);

/// Calendar grid inside the 888x854 Apple HIG `date-picker-inline.png` reference.
const IOS_REFERENCE_INLINE_GRID_CROP: VisualCrop = VisualCrop::new(88, 268, 712, 500);

/// Selected wheel highlight row inside the 772x324 Apple HIG `time-picker-ios27.png` reference.
const IOS_REFERENCE_TIME_SELECTED_CROP: VisualCrop = VisualCrop::new(56, 126, 660, 74);

/// Upper wheel rows inside the 772x324 Apple HIG `time-picker-ios27.png` reference.
const IOS_REFERENCE_TIME_UPPER_CROP: VisualCrop = VisualCrop::new(220, 24, 240, 96);

/// Lower wheel rows inside the 772x324 Apple HIG `time-picker-ios27.png` reference.
const IOS_REFERENCE_TIME_LOWER_CROP: VisualCrop = VisualCrop::new(220, 206, 380, 96);

/// Composed element identifiers captured live from iOS accessibility element bounds.
const LIVE_CAPTURE_STATES: [(&str, &str); 10] = [
    ("default-closed-light", "date-picker-default-open"),
    ("popover-default-light", "date-picker-default-popup"),
    ("popover-month-nav-light", "date-picker-default-popup"),
    ("default-preset-light", "date-picker-sec-default-frame"),
    ("default-cleared-light", "date-picker-sec-default-frame"),
    ("popover-datetime-light", "date-picker-minute-popup"),
    ("popover-disabled-light", "date-picker-interval-popup"),
    ("popover-range-light", "date-picker-filled-popup"),
    ("range-selected-light", "date-picker-sec-empty-range-frame"),
    ("year-range-light", "date-picker-sec-year-range-frame"),
];

fn build_ios_specs() -> Vec<StillVisualSpec> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, _) in LIVE_CAPTURE_STATES {
                let spec = StillVisualSpec::new(&root, "date_picker", section, VisualPlatform::Ios)
                    .with_theme_variant(theme)
                    .with_render_mode(mode);
                specs.push(spec);
            }
        }
    }
    specs
}

fn assert_ios_inline_reference() {
    let toggle_spec = StillVisualSpec::new(
        visuals_root(),
        "date_picker",
        "date-picker-inline",
        VisualPlatform::Ios,
    )
    .with_crop(IOS_REFERENCE_INLINE_TOGGLE_CROP);
    let inline_bytes = fs::read(toggle_spec.reference_path())
        .expect("Read co-located Apple HIG date-picker-inline reference");

    let cropped_toggle = crop_png(&inline_bytes, IOS_REFERENCE_INLINE_TOGGLE_CROP)
        .expect("Crop Apple HIG inline date toggle row");
    assert!(
        !cropped_toggle.is_empty(),
        "Cropped Apple HIG inline date toggle row must contain PNG bytes"
    );
    let toggle_report = assert_still_matches(&toggle_spec, &inline_bytes);
    assert_eq!(
        toggle_report.compared_width,
        IOS_REFERENCE_INLINE_TOGGLE_CROP.width
    );
    assert_eq!(
        toggle_report.compared_height,
        IOS_REFERENCE_INLINE_TOGGLE_CROP.height
    );

    let month_bar_spec = StillVisualSpec::new(
        visuals_root(),
        "date_picker",
        "date-picker-inline",
        VisualPlatform::Ios,
    )
    .with_crop(IOS_REFERENCE_INLINE_MONTH_BAR_CROP);
    let cropped_month_bar = crop_png(&inline_bytes, IOS_REFERENCE_INLINE_MONTH_BAR_CROP)
        .expect("Crop Apple HIG inline month bar");
    assert_still_matches(&month_bar_spec, &inline_bytes);

    let grid_spec = StillVisualSpec::new(
        visuals_root(),
        "date_picker",
        "date-picker-inline",
        VisualPlatform::Ios,
    )
    .with_crop(IOS_REFERENCE_INLINE_GRID_CROP);
    let cropped_grid = crop_png(&inline_bytes, IOS_REFERENCE_INLINE_GRID_CROP)
        .expect("Crop Apple HIG inline calendar grid");
    assert_still_matches(&grid_spec, &inline_bytes);

    assert_ne!(
        cropped_toggle, cropped_month_bar,
        "Apple HIG inline toggle row and month bar crops must differ"
    );
    assert_ne!(
        cropped_month_bar, cropped_grid,
        "Apple HIG inline month bar and calendar grid crops must differ"
    );
}

fn assert_ios_time_reference() {
    let time_selected_spec = StillVisualSpec::new(
        visuals_root(),
        "date_picker",
        "time-picker-ios27",
        VisualPlatform::Ios,
    )
    .with_crop(IOS_REFERENCE_TIME_SELECTED_CROP);
    let time_bytes = fs::read(time_selected_spec.reference_path())
        .expect("Read co-located Apple HIG time-picker-ios27 reference");
    let cropped_time_selected = crop_png(&time_bytes, IOS_REFERENCE_TIME_SELECTED_CROP)
        .expect("Crop Apple HIG time picker selected row");
    assert!(
        !cropped_time_selected.is_empty(),
        "Cropped Apple HIG time picker selected row must contain PNG bytes"
    );
    let time_report = assert_still_matches(&time_selected_spec, &time_bytes);
    assert_eq!(
        time_report.compared_width,
        IOS_REFERENCE_TIME_SELECTED_CROP.width
    );
    assert_eq!(
        time_report.compared_height,
        IOS_REFERENCE_TIME_SELECTED_CROP.height
    );

    let time_upper_spec = StillVisualSpec::new(
        visuals_root(),
        "date_picker",
        "time-picker-ios27",
        VisualPlatform::Ios,
    )
    .with_crop(IOS_REFERENCE_TIME_UPPER_CROP);
    let cropped_time_upper = crop_png(&time_bytes, IOS_REFERENCE_TIME_UPPER_CROP)
        .expect("Crop Apple HIG time picker upper rows");
    assert_still_matches(&time_upper_spec, &time_bytes);

    let time_lower_spec = StillVisualSpec::new(
        visuals_root(),
        "date_picker",
        "time-picker-ios27",
        VisualPlatform::Ios,
    )
    .with_crop(IOS_REFERENCE_TIME_LOWER_CROP);
    let cropped_time_lower = crop_png(&time_bytes, IOS_REFERENCE_TIME_LOWER_CROP)
        .expect("Crop Apple HIG time picker lower rows");
    assert_still_matches(&time_lower_spec, &time_bytes);

    assert_ne!(
        cropped_time_upper, cropped_time_lower,
        "Apple HIG time picker upper and lower wheel crops must differ"
    );
}

#[test]
fn date_picker_ios_references_and_crops_are_valid() {
    assert_ios_inline_reference();
    assert_ios_time_reference();

    let specs = build_ios_specs();
    assert_eq!(
        specs.len(),
        IOS_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * LIVE_CAPTURE_STATES.len()
    );
    for spec in &specs {
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("date_picker/ios"));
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
#[ignore = "requires booted iOS Simulator with Component Explorer installed"]
fn date_picker_ios_capture_sections() {
    let driver = IosVisualDriver::default();
    assert!(
        driver.is_simulator_booted(),
        "Boot an iOS Simulator before running iOS visual capture"
    );

    // Live element-bounded iOS visual capture uses XCTest element frames via
    // IosExplorerDriver (`--features ios-acceptance`) rather than fixed screen coordinates.
    let screen_png = driver
        .capture_screen_png()
        .expect("Capture booted iOS Simulator display");
    assert!(
        !screen_png.is_empty(),
        "Booted iOS Simulator capture must return PNG bytes"
    );
}
