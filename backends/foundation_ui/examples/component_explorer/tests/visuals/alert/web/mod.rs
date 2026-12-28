//! Web visual acceptance tests for the Alert component.
//!
//! Approved reference stills live in `tests/visuals/alert/web/references/`.

use crate::harness::{
    assert_still_matches, web::with_web_session, VisualCaptureConfig, VisualPlatform, VisualSpec,
};

#[test]
fn alert_web_light_and_dark_stills() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Alert");

        page.set_theme("light");
        page.assert_no_errors("alert-web-light");
        let light_png = page.capture_png_bytes();
        let light_spec = VisualSpec::still("alert", "light", VisualPlatform::Web);
        assert_still_matches(&light_spec, &light_png);

        page.set_theme("dark");
        page.assert_no_errors("alert-web-dark");
        let dark_png = page.capture_png_bytes();
        let dark_spec = VisualSpec::still("alert", "dark", VisualPlatform::Web);
        assert_still_matches(&dark_spec, &dark_png);

        assert_ne!(
            light_png, dark_png,
            "Alert Light and Dark stills must differ"
        );
    });
}
