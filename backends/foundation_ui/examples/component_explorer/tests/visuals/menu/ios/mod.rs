//! Apple iOS visual acceptance tests for the `Menu` component.
//!
//! Co-located Apple Human Interface Guidelines (HIG) reference images live in
//! `tests/visuals/menu/ios/references/`. Each `Menu` section uses both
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

/// Full pull-down menu surface crop inside `pulldown-menu.png` (337x582).
const IOS_PULLDOWN_SURFACE_CROP: VisualCrop = VisualCrop::new(8, 8, 321, 566);

/// Quick-action header bar crop inside `pulldown-menu.png` (337x582).
const IOS_PULLDOWN_HEADER_CROP: VisualCrop = VisualCrop::new(16, 16, 305, 96);

/// Destructive item row crop inside `pulldown-menu.png` (337x582).
const IOS_PULLDOWN_DESTRUCTIVE_CROP: VisualCrop = VisualCrop::new(16, 500, 305, 68);

const MENU_SECTIONS: [(&str, VisualCrop); 11] = [
    ("popup-section-light", VisualCrop::new(36, 240, 1107, 280)),
    ("context-section-light", VisualCrop::new(36, 540, 1107, 660)),
    (
        "scrollable-section-light",
        VisualCrop::new(36, 1220, 1107, 280),
    ),
    ("popup-edit-light", VisualCrop::new(72, 360, 620, 1120)),
    (
        "popup-edit-check-left-light",
        VisualCrop::new(72, 360, 620, 1120),
    ),
    (
        "popup-edit-check-right-light",
        VisualCrop::new(72, 360, 620, 1120),
    ),
    ("submenu-links-light", VisualCrop::new(460, 1020, 520, 340)),
    (
        "popup-destructive-light",
        VisualCrop::new(240, 360, 620, 600),
    ),
    ("popup-context-1-light", VisualCrop::new(140, 620, 620, 780)),
    (
        "popup-scrollable-long-light",
        VisualCrop::new(72, 580, 620, 780),
    ),
    (
        "popup-scrollable-short-light",
        VisualCrop::new(400, 580, 620, 440),
    ),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in MENU_SECTIONS {
                let spec = StillVisualSpec::new(&root, "menu", section, VisualPlatform::Ios)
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
fn menu_ios_references_crops_and_specs_are_valid() {
    let root = visuals_root();

    let pulldown_spec = StillVisualSpec::new(&root, "menu", "pulldown-menu", VisualPlatform::Ios)
        .with_crop(IOS_PULLDOWN_SURFACE_CROP);
    let pulldown_bytes = fs::read(pulldown_spec.reference_path())
        .expect("Read co-located Apple HIG pull-down menu reference");
    let surface_crop = crop_png(&pulldown_bytes, IOS_PULLDOWN_SURFACE_CROP)
        .expect("Crop Apple HIG pull-down menu surface");
    let header_crop = crop_png(&pulldown_bytes, IOS_PULLDOWN_HEADER_CROP)
        .expect("Crop Apple HIG pull-down menu header");
    let destructive_crop = crop_png(&pulldown_bytes, IOS_PULLDOWN_DESTRUCTIVE_CROP)
        .expect("Crop Apple HIG pull-down menu destructive item");

    assert!(
        !surface_crop.is_empty(),
        "Pull-down menu surface crop must contain Portable Network Graphics bytes"
    );
    assert!(
        !header_crop.is_empty(),
        "Pull-down menu header crop must contain Portable Network Graphics bytes"
    );
    assert!(
        !destructive_crop.is_empty(),
        "Pull-down menu destructive crop must contain Portable Network Graphics bytes"
    );
    assert_ne!(
        header_crop, destructive_crop,
        "Pull-down menu header and destructive row crops must differ"
    );

    let report = assert_still_matches(&pulldown_spec, &pulldown_bytes);
    assert_eq!(report.compared_width, IOS_PULLDOWN_SURFACE_CROP.width);
    assert_eq!(report.compared_height, IOS_PULLDOWN_SURFACE_CROP.height);

    let specs = build_ios_specs();
    assert_eq!(
        specs.len(),
        IOS_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * MENU_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("menu/ios"));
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
fn menu_ios_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "menu", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
