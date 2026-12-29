//! Android visual acceptance tests for the `Chart` component.
//!
//! Verified Material 3 sliced Portable Network Graphics (PNG) references live in
//! `tests/visuals/chart/android/references/`. Each live capture reads the target
//! chart card bounds through `AndroidUiDriver` and crops the screenshot.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidUiConfig, AndroidUiDriver, StillVisualSpec,
    VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const SERVER_PACKAGE: &str = "io.ewe.examples.componentexplorer";
const ON_DEVICE_PACKAGE: &str = "io.ewe.examples.componentexplorer.local";

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

const CHART_SECTIONS: [(&str, &str); 6] = [
    ("chart-area-stacked-card", "area-light"),
    ("chart-bar-card", "bar-light"),
    ("chart-pie-donut-card", "donut-light"),
    ("chart-radar-card", "radar-light"),
    ("chart-candles-card", "candlestick-light"),
    ("chart-flows-card", "sankey-light"),
];

#[test]
fn chart_android_capture_sections() {
    let driver = AndroidUiDriver::new(AndroidUiConfig::default());
    assert!(
        driver.is_device_ready(),
        "Boot an Android emulator or attach a device before running Android visual capture"
    );

    let root = visuals_root();
    for mode in VisualRenderMode::ALL {
        let package = match mode {
            VisualRenderMode::ServerRendered => SERVER_PACKAGE,
            VisualRenderMode::OnDevice => ON_DEVICE_PACKAGE,
        };
        driver
            .launch_app(package, None)
            .unwrap_or_else(|error| panic!("Launch Android app ({package}): {error}"));
        let _ = driver.wait_for_settled();
        let search = driver
            .find_by_id("component-search")
            .unwrap_or_else(|error| panic!("Find component-search: {error}"));
        if let Some(node) = search {
            let _ = driver.tap_center(&node);
            let _ = driver.type_text("Chart");
            let _ = driver.press_key("KEYCODE_ENTER");
            let _ = driver.wait_for_settled();
        }
        if let Ok(Some(card)) = driver.find_by_id("Chart") {
            let _ = driver.tap_center(&card);
            let _ = driver.wait_for_settled();
        }

        for theme in ANDROID_THEME_VARIANTS {
            for (card_id, slug) in CHART_SECTIONS {
                let Some(node) = driver
                    .scroll_to_id(card_id, 12)
                    .unwrap_or_else(|error| panic!("Scroll to {card_id}: {error}"))
                else {
                    panic!("Chart card `{card_id}` not found on Android");
                };
                let crop = node
                    .bounds
                    .to_visual_crop()
                    .unwrap_or_else(|| panic!("Empty bounds for Android chart card `{card_id}`"));
                let full_png = driver.capture_png().unwrap_or_else(|error| {
                    panic!("Capture Android screen for `{card_id}`: {error}")
                });
                let cropped = crop_png(&full_png, crop)
                    .unwrap_or_else(|error| panic!("Crop Android chart `{card_id}`: {error}"));
                let spec = StillVisualSpec::new(&root, "chart", slug, VisualPlatform::Android)
                    .with_theme_variant(theme)
                    .with_render_mode(mode);
                assert_still_matches(&spec, &cropped);
            }
        }
    }
}
