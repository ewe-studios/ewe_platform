//! Apple iOS visual acceptance tests for the `Message` component.
//!
//! Verified Apple Human Interface Guidelines (HIG) sliced Portable Network
//! Graphics (PNG) references live in `tests/visuals/message/ios/references/`.
//! Each `Message` section uses both `VisualThemeVariant::AppleIos` and
//! `VisualThemeVariant::GpuiKit` across on-device and server-rendered modes.

use std::fs;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, IosVisualDriver, StillVisualSpec, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

/// Full 780x464 Apple HIG `chat-message-ios.png` reference crop.
const IOS_REFERENCE_FULL_CROP: VisualCrop = VisualCrop::new(0, 0, 780, 464);

/// Upper message rows crop inside `chat-message-ios.png`.
const IOS_REFERENCE_UPPER_CROP: VisualCrop = VisualCrop::new(0, 0, 780, 232);

/// Lower message rows crop inside `chat-message-ios.png`.
const IOS_REFERENCE_LOWER_CROP: VisualCrop = VisualCrop::new(0, 232, 780, 232);

/// Focused section crop rectangles inside a 1206x2622 iOS Simulator frame.
const MESSAGE_SECTIONS: [(&str, VisualCrop); 11] = [
    ("alignment-light", VisualCrop::new(36, 260, 1134, 480)),
    ("avatar-light", VisualCrop::new(36, 760, 1134, 540)),
    (
        "header-and-footer-light",
        VisualCrop::new(36, 1320, 1134, 480),
    ),
    ("actions-light", VisualCrop::new(36, 1820, 1134, 440)),
    ("attachment-light", VisualCrop::new(36, 260, 1134, 580)),
    (
        "multiple-bubbles-light",
        VisualCrop::new(36, 860, 1134, 560),
    ),
    ("group-light", VisualCrop::new(36, 1440, 1134, 400)),
    ("custom-surface-light", VisualCrop::new(36, 1860, 1134, 360)),
    ("ghost-light", VisualCrop::new(36, 260, 1134, 340)),
    ("imessage-light", VisualCrop::new(36, 620, 1134, 580)),
    (
        "android-messages-light",
        VisualCrop::new(36, 1220, 1134, 580),
    ),
];

fn build_ios_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in MESSAGE_SECTIONS {
                let spec = StillVisualSpec::new(&root, "message", section, VisualPlatform::Ios)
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
fn message_ios_references_and_crops_are_valid() {
    let root = visuals_root();
    let full_spec = StillVisualSpec::new(&root, "message", "chat-message-ios", VisualPlatform::Ios)
        .with_crop(IOS_REFERENCE_FULL_CROP);
    let reference_bytes =
        fs::read(full_spec.reference_path()).expect("Read Apple HIG reference `chat-message-ios`");

    let full_report = assert_still_matches(&full_spec, &reference_bytes);
    assert_eq!(full_report.compared_width, IOS_REFERENCE_FULL_CROP.width);
    assert_eq!(full_report.compared_height, IOS_REFERENCE_FULL_CROP.height);

    let upper_spec =
        StillVisualSpec::new(&root, "message", "chat-message-ios", VisualPlatform::Ios)
            .with_crop(IOS_REFERENCE_UPPER_CROP);
    let upper_crop = crop_png(&reference_bytes, IOS_REFERENCE_UPPER_CROP)
        .expect("Crop upper Apple HIG chat-message-ios rows");
    assert!(
        !upper_crop.is_empty(),
        "Upper Apple HIG reference crop must contain PNG bytes"
    );
    let upper_report = assert_still_matches(&upper_spec, &reference_bytes);
    assert_eq!(upper_report.compared_width, IOS_REFERENCE_UPPER_CROP.width);
    assert_eq!(
        upper_report.compared_height,
        IOS_REFERENCE_UPPER_CROP.height
    );

    let lower_spec =
        StillVisualSpec::new(&root, "message", "chat-message-ios", VisualPlatform::Ios)
            .with_crop(IOS_REFERENCE_LOWER_CROP);
    let lower_crop = crop_png(&reference_bytes, IOS_REFERENCE_LOWER_CROP)
        .expect("Crop lower Apple HIG chat-message-ios rows");
    assert!(
        !lower_crop.is_empty(),
        "Lower Apple HIG reference crop must contain PNG bytes"
    );
    let lower_report = assert_still_matches(&lower_spec, &reference_bytes);
    assert_eq!(lower_report.compared_width, IOS_REFERENCE_LOWER_CROP.width);
    assert_eq!(
        lower_report.compared_height,
        IOS_REFERENCE_LOWER_CROP.height
    );

    assert_ne!(
        upper_crop, lower_crop,
        "Upper and lower Apple HIG chat-message-ios crops must differ"
    );

    let specs = build_ios_specs();
    assert_eq!(
        specs.len(),
        IOS_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * MESSAGE_SECTIONS.len()
    );
    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("message/ios"));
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
fn message_ios_capture_sections() {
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
            StillVisualSpec::new(visuals_root(), "message", spec.name, VisualPlatform::Ios)
                .with_theme_variant(spec.theme_variant.expect("iOS theme variant"))
                .with_render_mode(spec.render_mode.expect("iOS render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}
