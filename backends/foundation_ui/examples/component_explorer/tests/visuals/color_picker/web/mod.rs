//! Web visual acceptance tests for the `ColorPicker` component.
//!
//! Approved reference stills live in `tests/visuals/color_picker/web/references/`.
//! Each test captures a focused element crop for one section or interactive state.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

use crate::harness::{visuals_root, web::with_web_session};

fn server_spec(name: &str) -> StillVisualSpec {
    StillVisualSpec::new(visuals_root(), "color_picker", name, VisualPlatform::Web)
        .with_render_mode(VisualRenderMode::ServerRendered)
}

#[test]
fn color_picker_web_theme_color_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("ColorPicker");

        page.set_theme("light");
        page.assert_no_errors("color-picker-web-theme-light");
        let light_png = page
            .capture_element("#color-picker-theme-frame")
            .expect("Capture cropped Theme Color frame in Light theme");
        let light_report = assert_still_matches(&server_spec("theme-color-light"), &light_png);
        assert!(
            light_report.compared_width < config.viewport_width
                || light_report.compared_height < config.viewport_height,
            "Theme Color crop must slice down from the full viewport"
        );

        page.set_theme("dark");
        page.assert_no_errors("color-picker-web-theme-dark");
        let dark_png = page
            .capture_element("#color-picker-theme-frame")
            .expect("Capture cropped Theme Color frame in Dark theme");
        assert_still_matches(&server_spec("theme-color-dark"), &dark_png);

        assert_ne!(
            light_png, dark_png,
            "Theme Color Light and Dark crops must differ"
        );
    });
}

#[test]
fn color_picker_web_color_select_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("ColorPicker");

        page.set_theme("light");
        page.assert_no_errors("color-picker-web-select-light");
        let light_png = page
            .capture_element("#color-picker-select-frame")
            .expect("Capture cropped Color Select frame in Light theme");
        let light_report = assert_still_matches(&server_spec("color-select-light"), &light_png);
        assert!(
            light_report.compared_width < config.viewport_width
                || light_report.compared_height < config.viewport_height,
            "Color Select crop must slice down from the full viewport"
        );

        page.set_theme("dark");
        page.assert_no_errors("color-picker-web-select-dark");
        let dark_png = page
            .capture_element("#color-picker-select-frame")
            .expect("Capture cropped Color Select frame in Dark theme");
        assert_still_matches(&server_spec("color-select-dark"), &dark_png);

        assert_ne!(
            light_png, dark_png,
            "Color Select Light and Dark crops must differ"
        );
    });
}

#[test]
fn color_picker_web_popover_palette_and_hsla() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("ColorPicker");
        page.set_theme("light");

        page.click_id("color-picker-accent");
        page.wait_for_condition(
            "palette popover visible",
            "Boolean(document.getElementById('color-picker-popup') && document.getElementById('color-picker-palette'))",
        );
        page.settle_reactive();
        page.assert_no_errors("color-picker-web-popover-palette-light");

        let palette_crop = page
            .element_crop_rect("#color-picker-popup")
            .expect("Measure open Palette popover bounds");
        let palette_light = page
            .capture_element("#color-picker-popup")
            .expect("Capture open Palette popover in Light theme");
        let palette_report =
            assert_still_matches(&server_spec("popover-palette-light"), &palette_light);
        assert_eq!(palette_report.compared_width, palette_crop.width);
        assert_eq!(palette_report.compared_height, palette_crop.height);

        page.set_theme("dark");
        page.assert_no_errors("color-picker-web-popover-palette-dark");
        let palette_dark = page
            .capture_element("#color-picker-popup")
            .expect("Capture open Palette popover in Dark theme");
        assert_still_matches(&server_spec("popover-palette-dark"), &palette_dark);
        assert_ne!(
            palette_light, palette_dark,
            "Palette popover Light and Dark crops must differ"
        );

        page.set_theme("light");
        page.click_id("color-picker-hsla");
        page.wait_for_condition(
            "HSLA sliders visible",
            "Boolean(document.getElementById('color-picker-hue') && document.getElementById('color-picker-alpha'))",
        );
        page.settle_reactive();
        page.assert_no_errors("color-picker-web-popover-hsla-light");

        let hsla_light = page
            .capture_element("#color-picker-popup")
            .expect("Capture open HSLA popover in Light theme");
        assert_still_matches(&server_spec("popover-hsla-light"), &hsla_light);
        assert_ne!(
            palette_light, hsla_light,
            "Palette and HSLA popovers must differ visually"
        );

        page.set_theme("dark");
        page.assert_no_errors("color-picker-web-popover-hsla-dark");
        let hsla_dark = page
            .capture_element("#color-picker-popup")
            .expect("Capture open HSLA popover in Dark theme");
        assert_still_matches(&server_spec("popover-hsla-dark"), &hsla_dark);
        assert_ne!(
            hsla_light, hsla_dark,
            "HSLA popover Light and Dark crops must differ"
        );
    });
}

#[test]
fn color_picker_web_swatch_selection_updates_preview() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("ColorPicker");
        page.set_theme("light");

        let initial_card = page
            .capture_element("#color-picker-theme-frame")
            .expect("Capture initial indigo Theme Color card");

        page.click_id("color-picker-accent");
        page.wait_for_condition(
            "red swatch visible",
            "Boolean(document.getElementById('color-picker-shade-ef4444'))",
        );
        page.click_id("color-picker-shade-ef4444");
        page.wait_for_text("color-picker-accent-value", "#EF4444");
        page.settle_reactive();
        page.assert_no_errors("color-picker-web-swatch-selected");

        let selected_card = page
            .capture_element("#color-picker-theme-frame")
            .expect("Capture updated red Theme Color card");
        assert_still_matches(&server_spec("swatch-selected-light"), &selected_card);
        assert_ne!(
            initial_card, selected_card,
            "Selecting a red swatch must change the preview card visually"
        );
    });
}

#[test]
fn color_picker_web_size_variants() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("ColorPicker");
        page.set_theme("light");

        page.click_id("color-picker-size");
        page.wait_for_condition(
            "XSmall size option visible",
            "Boolean(document.getElementById('color-picker-size-xs'))",
        );
        page.click_id("color-picker-size-xs");
        page.wait_for_text("color-picker-size", "Size: XSmall");
        page.settle_reactive();
        page.assert_no_errors("color-picker-web-size-xs");

        let xs_select = page
            .capture_element("#color-picker-select-frame")
            .expect("Capture XSmall Color Select frame");
        assert_still_matches(&server_spec("size-xs-light"), &xs_select);

        page.click_id("color-picker-size");
        page.wait_for_condition(
            "Large size option visible",
            "Boolean(document.getElementById('color-picker-size-lg'))",
        );
        page.click_id("color-picker-size-lg");
        page.wait_for_text("color-picker-size", "Size: Large");
        page.settle_reactive();
        page.assert_no_errors("color-picker-web-size-lg");

        let lg_select = page
            .capture_element("#color-picker-select-frame")
            .expect("Capture Large Color Select frame");
        assert_still_matches(&server_spec("size-lg-light"), &lg_select);

        assert_ne!(
            xs_select, lg_select,
            "XSmall and Large Color Select variants must differ visually"
        );
    });
}

#[test]
fn color_picker_web_floating_popover_anchors_and_dismisses() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("ColorPicker");
        page.set_theme("light");

        let before_select_top = page
            .eval(
                "document.getElementById('color-picker-select-frame').getBoundingClientRect().top",
            )
            .as_f64()
            .expect("Measure #color-picker-select-frame top before opening popover");

        page.click_id("color-picker-accent");
        page.wait_for_condition(
            "floating color picker popover visible",
            "Boolean(document.getElementById('color-picker-popup') && document.getElementById('color-picker-palette'))",
        );
        page.settle_reactive();
        page.assert_no_errors("color-picker-web-floating-open");

        if let Ok(path) = std::env::var("EWE_SAVE_FLOATING_COLOR_PICKER_SCREENSHOT") {
            let png = page.capture_png_bytes();
            if let Some(parent) = std::path::Path::new(&path).parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            std::fs::write(&path, png).expect("Write floating ColorPicker screenshot");
        }

        let geometry = page.eval(
            "(() => { \
                const popup = document.getElementById('color-picker-popup'); \
                const anchor = document.getElementById('color-picker-accent'); \
                const selectFrame = document.getElementById('color-picker-select-frame'); \
                const pr = popup.getBoundingClientRect(); \
                const ar = anchor.getBoundingClientRect(); \
                return { \
                    position: getComputedStyle(popup).position, \
                    zIndex: getComputedStyle(popup).zIndex, \
                    popup: { left: pr.left, top: pr.top, right: pr.right, bottom: pr.bottom, width: pr.width, height: pr.height }, \
                    anchor: { left: ar.left, top: ar.top, right: ar.right, bottom: ar.bottom, width: ar.width, height: ar.height }, \
                    selectTop: selectFrame.getBoundingClientRect().top, \
                    viewport: { width: window.innerWidth, height: window.innerHeight } \
                }; \
            })()",
        );

        let position = geometry["position"].as_str().unwrap_or("");
        assert_eq!(
            position, "fixed",
            "ColorPicker popover must use position: fixed, got geometry: {geometry}"
        );

        let popup_left = geometry["popup"]["left"].as_f64().unwrap();
        let popup_top = geometry["popup"]["top"].as_f64().unwrap();
        let popup_right = geometry["popup"]["right"].as_f64().unwrap();
        let popup_bottom = geometry["popup"]["bottom"].as_f64().unwrap();
        let anchor_left = geometry["anchor"]["left"].as_f64().unwrap();
        let anchor_top = geometry["anchor"]["top"].as_f64().unwrap();
        let anchor_right = geometry["anchor"]["right"].as_f64().unwrap();
        let anchor_bottom = geometry["anchor"]["bottom"].as_f64().unwrap();
        let vw = geometry["viewport"]["width"].as_f64().unwrap();
        let vh = geometry["viewport"]["height"].as_f64().unwrap();
        let after_select_top = geometry["selectTop"].as_f64().unwrap();

        assert!(
            popup_left >= 0.0
                && popup_top >= 0.0
                && popup_right <= vw + 1.0
                && popup_bottom <= vh + 1.0,
            "ColorPicker popover must stay within viewport bounds: {geometry}"
        );

        let horizontal_gap = (popup_left - anchor_right)
            .abs()
            .min((anchor_left - popup_right).abs())
            .min((popup_left - anchor_left).abs());
        let vertical_gap = (popup_top - anchor_bottom)
            .abs()
            .min((anchor_top - popup_bottom).abs())
            .min((popup_top - anchor_top).abs());
        assert!(
            horizontal_gap <= 64.0 && vertical_gap <= 64.0,
            "ColorPicker popover must anchor beside or next to its trigger: {geometry}"
        );

        assert!(
            (after_select_top - before_select_top).abs() <= 1.0,
            "Opening ColorPicker popover must not shift inline document flow (before={before_select_top}, after={after_select_top})"
        );

        page.click_id("panel-title");
        page.wait_for_condition(
            "floating color picker popover dismissed on outside click",
            "document.getElementById('color-picker-popup') === null",
        );
        page.settle_reactive();
        page.assert_no_errors("color-picker-web-floating-dismissed");
    });
}
