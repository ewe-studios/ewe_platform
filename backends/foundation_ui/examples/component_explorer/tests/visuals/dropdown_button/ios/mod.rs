//! Apple iOS visual acceptance tests for the `DropdownButton` component.
//!
//! Co-located Apple Human Interface Guidelines (HIG) reference images live in
//! `tests/visuals/dropdown_button/ios/references/`. Each `DropdownButton`
//! section uses both `VisualThemeVariant::AppleIos` and
//! `VisualThemeVariant::GpuiKit` across `VisualRenderMode::ALL`.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Full trigger bounds inside `pulldown-button-trigger.png` (360x160).
const IOS_PULLDOWN_TRIGGER_FULL_CROP: VisualCrop = VisualCrop::new(0, 0, 360, 160);

/// Button pill crop inside `pulldown-button-trigger.png` (360x160).
const IOS_PULLDOWN_TRIGGER_PILL_CROP: VisualCrop = VisualCrop::new(24, 24, 312, 112);

/// Full open pull-down button and menu crop inside `pulldown-button-open.png` (580x588).
const IOS_PULLDOWN_OPEN_FULL_CROP: VisualCrop = VisualCrop::new(0, 0, 580, 588);

/// Upper trigger region inside `pulldown-button-open.png` (580x588).
const IOS_PULLDOWN_OPEN_TOP_CROP: VisualCrop = VisualCrop::new(16, 16, 548, 120);

/// Lower menu region inside `pulldown-button-open.png` (580x588).
const IOS_PULLDOWN_OPEN_MENU_CROP: VisualCrop = VisualCrop::new(16, 200, 548, 360);

const DROPDOWN_BUTTON_SECTIONS: [(&str, VisualCrop); 8] = [
    (
        "toolbar-size-menu-light",
        VisualCrop::new(560, 260, 290, 350),
    ),
    (
        "toolbar-options-menu-light",
        VisualCrop::new(780, 260, 310, 410),
    ),
    ("basic-split-light", VisualCrop::new(36, 370, 1107, 240)),
    (
        "inner-button-options-light",
        VisualCrop::new(36, 650, 1107, 240),
    ),
    (
        "inherited-styling-light",
        VisualCrop::new(36, 930, 1107, 240),
    ),
    (
        "basic-split-menu-light",
        VisualCrop::new(450, 520, 500, 240),
    ),
    (
        "inner-button-options-menu-light",
        VisualCrop::new(450, 800, 500, 240),
    ),
    (
        "inherited-styling-menu-light",
        VisualCrop::new(450, 1080, 500, 240),
    ),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in DROPDOWN_BUTTON_SECTIONS {
                let spec =
                    StillVisualSpec::new(&root, "dropdown_button", section, VisualPlatform::Ios)
                        .with_theme_variant(theme)
                        .with_render_mode(mode)
                        .with_actual_crop(crop);
                specs.push((spec, crop));
            }
        }
    }
    specs
}

fn assert_ios_pulldown_trigger() {
    let root = visuals_root();

    let trigger_spec = StillVisualSpec::new(
        &root,
        "dropdown_button",
        "pulldown-button-trigger",
        VisualPlatform::Ios,
    )
    .with_crop(IOS_PULLDOWN_TRIGGER_FULL_CROP);
    let trigger_bytes = fs::read(trigger_spec.reference_path())
        .expect("Read co-located Apple HIG pull-down button trigger reference");
    let pill_crop = crop_png(&trigger_bytes, IOS_PULLDOWN_TRIGGER_PILL_CROP)
        .expect("Crop Apple HIG pull-down button trigger pill");

    assert!(
        !pill_crop.is_empty(),
        "Pull-down button trigger crop must contain Portable Network Graphics bytes"
    );

    let report = assert_still_matches(&trigger_spec, &trigger_bytes);
    assert_eq!(report.compared_width, IOS_PULLDOWN_TRIGGER_FULL_CROP.width);
    assert_eq!(
        report.compared_height,
        IOS_PULLDOWN_TRIGGER_FULL_CROP.height
    );
}

fn assert_ios_pulldown_open() {
    let root = visuals_root();

    let open_spec = StillVisualSpec::new(
        &root,
        "dropdown_button",
        "pulldown-button-open",
        VisualPlatform::Ios,
    )
    .with_crop(IOS_PULLDOWN_OPEN_FULL_CROP);
    let open_bytes = fs::read(open_spec.reference_path())
        .expect("Read co-located Apple HIG open pull-down button reference");
    let top_crop = crop_png(&open_bytes, IOS_PULLDOWN_OPEN_TOP_CROP)
        .expect("Crop Apple HIG open pull-down top region");
    let menu_crop = crop_png(&open_bytes, IOS_PULLDOWN_OPEN_MENU_CROP)
        .expect("Crop Apple HIG open pull-down menu region");

    assert!(
        !top_crop.is_empty(),
        "Pull-down open top crop must contain Portable Network Graphics bytes"
    );
    assert!(
        !menu_crop.is_empty(),
        "Pull-down open menu crop must contain Portable Network Graphics bytes"
    );
    assert_ne!(
        top_crop, menu_crop,
        "Pull-down open top and menu crops must differ"
    );

    let report = assert_still_matches(&open_spec, &open_bytes);
    assert_eq!(report.compared_width, IOS_PULLDOWN_OPEN_FULL_CROP.width);
    assert_eq!(report.compared_height, IOS_PULLDOWN_OPEN_FULL_CROP.height);
}

#[test]
fn dropdown_button_ios_references_crops_and_specs_are_valid() {
    assert_ios_pulldown_trigger();
    assert_ios_pulldown_open();

    let specs = build_ios_specs();
    assert_eq!(
        specs.len(),
        IOS_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * DROPDOWN_BUTTON_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("dropdown_button/ios"));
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
fn dropdown_button_ios_capture_sections() {
    let driver = IosVisualDriver::default();
    assert!(
        driver.is_simulator_booted(),
        "Boot an iOS Simulator before running iOS visual capture"
    );

    for (spec, crop) in build_ios_specs() {
        let cropped_png = driver
            .capture_cropped_png(crop)
            .unwrap_or_else(|error| panic!("Capture iOS {}: {error}", spec.artifact_name()));
        let spec_without_double_crop = StillVisualSpec::new(
            visuals_root(),
            "dropdown_button",
            spec.name,
            VisualPlatform::Ios,
        )
        .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
        .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
