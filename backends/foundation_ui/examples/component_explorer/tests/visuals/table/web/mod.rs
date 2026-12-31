//! Web visual acceptance tests for the `Table` component.
//!
//! Captures focused element crops in Light and Dark themes for toolbar,
//! default and bordered table sections, open size menu, and density presets
//! without self-bootstrapping unverified Web baselines.

use std::io::Cursor;

use foundation_ui_native::inspect::visual::VisualCaptureConfig;
use image::ImageReader;

use crate::harness::web::{with_web_session, WebVisualPage};

const SECTION_SELECTORS: [(&str, &str); 3] = [
    ("#table-toolbar", "toolbar"),
    ("#table-default-frame", "default-frame"),
    ("#table-bordered-frame", "bordered-frame"),
];

fn assert_non_uniform_crop(png: &[u8], label: &str, config: VisualCaptureConfig) {
    assert!(!png.is_empty(), "{label} capture must not be empty");
    let img = ImageReader::new(Cursor::new(png))
        .with_guessed_format()
        .expect("Detect Web Portable Network Graphics (PNG) format")
        .decode()
        .expect("Decode Web PNG")
        .to_rgba8();
    assert!(
        img.width() < config.viewport_width || img.height() < config.viewport_height,
        "{label} crop {}x{} must be focused below viewport {}x{}",
        img.width(),
        img.height(),
        config.viewport_width,
        config.viewport_height
    );
    let first = img.get_pixel(0, 0);
    assert!(
        img.pixels().any(|px| px != first),
        "{label} capture must contain non-uniform visual content"
    );
}

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    selector: &str,
    label: &str,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("table-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_non_uniform_crop(&light, &format!("{label} light"), config);

    page.set_theme("dark");
    page.assert_no_errors(&format!("table-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_non_uniform_crop(&dark, &format!("{label} dark"), config);

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

#[test]
fn table_web_sections_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Table");
        for (selector, label) in SECTION_SELECTORS {
            capture_light_and_dark(page, config, selector, label);
        }
    });
}

#[test]
fn table_web_size_menu_and_density_variants() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Table");
        page.set_theme("light");

        page.click_id("table-size");
        page.wait_for_condition(
            "table size menu opened",
            "Boolean(document.getElementById('table-size-menu'))",
        );
        page.settle_reactive();
        capture_light_and_dark(page, config, "#table-size-menu", "size-menu");

        page.set_theme("light");
        page.click_id("table-size-xsmall");
        page.wait_for_text("table-size", "Size: XSmall");
        page.wait_for_condition(
            "table size menu closed after XSmall",
            "!document.getElementById('table-size-menu')",
        );
        page.settle_reactive();
        let (xsmall_default, _) =
            capture_light_and_dark(page, config, "#table-default-frame", "default-xsmall");
        let (xsmall_bordered, _) =
            capture_light_and_dark(page, config, "#table-bordered-frame", "bordered-xsmall");

        page.set_theme("light");
        page.click_id("table-size");
        page.wait_for_condition(
            "table size menu reopened for Large",
            "Boolean(document.getElementById('table-size-menu'))",
        );
        page.click_id("table-size-large");
        page.wait_for_text("table-size", "Size: Large");
        page.wait_for_condition(
            "table size menu closed after Large",
            "!document.getElementById('table-size-menu')",
        );
        page.settle_reactive();
        let (large_default, _) =
            capture_light_and_dark(page, config, "#table-default-frame", "default-large");
        let (large_bordered, _) =
            capture_light_and_dark(page, config, "#table-bordered-frame", "bordered-large");

        assert_ne!(
            xsmall_default, large_default,
            "XSmall and Large Default Table frames must render distinctly"
        );
        assert_ne!(
            xsmall_bordered, large_bordered,
            "XSmall and Large Bordered Table frames must render distinctly"
        );
    });
}
