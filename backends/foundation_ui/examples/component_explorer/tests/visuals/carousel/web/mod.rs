//! Web visual acceptance tests for the Carousel component.
//!
//! Approved reference motion frames live in
//! `tests/visuals/carousel/web/references/next-slide/`.

use crate::harness::{
    assert_motion_matches, web::with_web_session, VisualCaptureConfig, VisualPlatform, VisualSpec,
};

#[test]
fn carousel_web_next_slide_motion() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.goto_path("/visuals/visual-next-image");
        page.set_theme("light");
        page.wait_for_text("visual-position", "Image 1 of 3");
        page.wait_for_condition(
            "slide 1 image decoded",
            "(() => { const img = document.getElementById('visual-image'); \
             return Boolean(img?.getAttribute('src')?.endsWith('visits.png') \
             && img.complete && img.naturalWidth > 0); })()",
        );
        page.assert_no_errors("carousel-slide-1");
        let frame_slide_1 = page.capture_png_bytes();

        page.click_id("visual-next");
        page.wait_for_text("visual-position", "Image 2 of 3");
        page.wait_for_condition(
            "slide 2 image decoded",
            "(() => { const img = document.getElementById('visual-image'); \
             return Boolean(img?.getAttribute('src')?.endsWith('trend.png') \
             && img.complete && img.naturalWidth > 0); })()",
        );
        page.settle_reactive();
        page.assert_no_errors("carousel-slide-2");
        let frame_slide_2 = page.capture_png_bytes();

        let motion_spec = VisualSpec::motion("carousel", "next-slide", VisualPlatform::Web);
        assert_motion_matches(&motion_spec, &[frame_slide_1, frame_slide_2]);
    });
}
