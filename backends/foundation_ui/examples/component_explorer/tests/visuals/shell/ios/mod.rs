//! Apple iOS visual acceptance tests for the Component Explorer shell.
//!
//! Verifies booted iOS Simulator capture and shell visual specifications across
//! `AppleIos` and `GpuiKit` theme variants in both on-device and server-rendered modes.

use foundation_ui_native::inspect::visual::{
    IosVisualDriver, StillVisualSpec, VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

const IOS_SHELL_STATES: [&str; 6] = [
    "home-light",
    "home-dark",
    "search-datepicker-light",
    "search-datepicker-dark",
    "detail-datepicker-light",
    "detail-datepicker-dark",
];

fn build_ios_shell_specs() -> Vec<StillVisualSpec> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for state in IOS_SHELL_STATES {
                let spec = StillVisualSpec::new(&root, "shell", state, VisualPlatform::Ios)
                    .with_theme_variant(theme)
                    .with_render_mode(mode);
                specs.push(spec);
            }
        }
    }
    specs
}

#[test]
fn shell_ios_live_capture_and_theme_specs() {
    let specs = build_ios_shell_specs();
    assert_eq!(
        specs.len(),
        IOS_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * IOS_SHELL_STATES.len()
    );
    for spec in &specs {
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("shell/ios"));
    }

    let driver = IosVisualDriver::default();
    assert!(
        driver.is_simulator_booted(),
        "Boot an iOS Simulator before running iOS shell visual capture"
    );

    let screen_png = driver
        .capture_screen_png()
        .expect("Capture booted iOS Simulator display");
    assert_ne!(
        screen_png,
        [] as [u8; 0],
        "Booted iOS Simulator capture must return PNG bytes"
    );
    let image = image::load_from_memory(&screen_png)
        .expect("Decode booted iOS Simulator PNG capture")
        .to_rgba8();
    assert!(
        image.width() > 0 && image.height() > 0,
        "Decoded iOS Simulator capture must have non-zero dimensions"
    );
}
