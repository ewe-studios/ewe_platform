//! Web visual acceptance tests for the Alert component.
//!
//! Approved reference stills live in `tests/visuals/alert/web/references/`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform,
};

use crate::harness::{visuals_root, web::with_web_session};

#[test]
fn alert_web_light_and_dark_stills() {
    let config = VisualCaptureConfig::default();
    let root = visuals_root();
    with_web_session(config, |page| {
        page.open_panel("Alert");

        page.set_theme("light");
        page.assert_no_errors("alert-web-light");
        let light_png = page.capture_png_bytes();
        let light_spec = StillVisualSpec::new(&root, "alert", "light", VisualPlatform::Web);
        assert_still_matches(&light_spec, &light_png);

        page.set_theme("dark");
        page.assert_no_errors("alert-web-dark");
        let dark_png = page.capture_png_bytes();
        let dark_spec = StillVisualSpec::new(&root, "alert", "dark", VisualPlatform::Web);
        assert_still_matches(&dark_spec, &dark_png);

        assert_ne!(
            light_png, dark_png,
            "Alert Light and Dark stills must differ"
        );
    });
}

#[test]
fn alert_web_variants_focused_crop() {
    let config = VisualCaptureConfig::default();
    let root = visuals_root();
    with_web_session(config, |page| {
        page.open_panel("Alert");
        page.set_theme("light");
        page.assert_no_errors("alert-web-variants-focus");

        // Zoom directly into the Alert variants container via element bounding box.
        let variants_png = page
            .capture_element("#alert-variants-frame")
            .expect("Capture cropped Alert variants frame");
        let variants_spec =
            StillVisualSpec::new(&root, "alert", "variants-focus", VisualPlatform::Web);
        let variants_report = assert_still_matches(&variants_spec, &variants_png);
        assert!(
            variants_report.compared_width < config.viewport_width
                || variants_report.compared_height < config.viewport_height,
            "Focused element capture must slice down from the full viewport"
        );

        // Verify coordinate-based slicing on both actual and reference full-page captures.
        page.scroll_into_view("panel-title");
        let header_crop = page
            .element_crop_rect("#panel-title")
            .expect("Measure Alert panel title bounds");
        let full_png = page.capture_png_bytes();
        let header_spec = StillVisualSpec::new(&root, "alert", "header-crop", VisualPlatform::Web)
            .with_actual_crop(header_crop)
            .with_reference_crop(header_crop);
        let header_report = assert_still_matches(&header_spec, &full_png);
        assert_eq!(header_report.compared_width, header_crop.width);
        assert_eq!(header_report.compared_height, header_crop.height);
    });
}
