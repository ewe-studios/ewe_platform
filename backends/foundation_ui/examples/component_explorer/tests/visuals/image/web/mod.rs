//! Web visual acceptance tests for the `Image` component.
//!
//! Opens the direct `/components/image` route, compares Light theme gallery
//! captures against the audited Desktop GPUI golden crops, and verifies Dark
//! theme rendering, artwork sizing, and object-fit geometry.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

/// Cross-platform Web-vs-Desktop GPUI thresholds for Image frames.
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.85)
        .with_max_diff_pct(15.0)
        .with_max_height_mismatch_ratio(0.25)
}

fn verify_section_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    desktop_crop: Option<VisualCrop>,
) {
    page.set_theme("light");
    page.assert_no_errors(&format!("image-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    if let Some(crop) = desktop_crop {
        assert_web_matches_desktop_golden(
            "image",
            &format!("{label}-light"),
            &light,
            Some(crop),
            cross_platform_thresholds(),
        );
    }

    page.set_theme("dark");
    page.assert_no_errors(&format!("image-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
}

#[test]
fn image_web_section_and_frames_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("image", "Image");
        verify_section_light_and_dark(
            page,
            "#image-svg-outer",
            "outer-frame",
            Some(VisualCrop::new(271, 204, 854, 212)),
        );
        verify_section_light_and_dark(
            page,
            "#image-svg-frame",
            "inner-frame",
            Some(VisualCrop::new(458, 220, 480, 180)),
        );
        verify_section_light_and_dark(page, "#image-svg-section", "section", None);
    });
}

#[test]
fn image_web_artwork_sizing_object_fit_and_theme_borders() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("image", "Image");
        page.set_theme("light");

        let light_border = page
            .eval("getComputedStyle(document.getElementById('image-svg-frame')).borderTopColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        let geometry = page.eval(
            "(() => { \
                const el = document.getElementById('image-svg'); \
                const img = el && el.tagName === 'IMG' ? el : el?.querySelector('img'); \
                const frame = document.getElementById('image-svg-frame'); \
                const is = img ? getComputedStyle(img) : null; \
                const fs = frame ? getComputedStyle(frame) : null; \
                const iw = is ? parseFloat(is.width) : 0; \
                const ih = is ? parseFloat(is.height) : 0; \
                const fw = fs ? parseFloat(fs.width) : 0; \
                const fh = fs ? parseFloat(fs.height) : 0; \
                const loaded = Boolean(img && img.complete && img.naturalWidth > 0 && img.naturalHeight > 0); \
                return { \
                    ok: loaded \
                        && Math.abs(iw - 152) <= 2 && Math.abs(ih - 92) <= 2 \
                        && is?.objectFit === 'contain' \
                        && fw > 0 && Math.abs(fh - 180) <= 2, \
                    iw, \
                    ih, \
                    fw, \
                    fh, \
                    loaded, \
                }; \
            })()",
        );
        assert_eq!(
            geometry.get("ok").and_then(serde_json::Value::as_bool),
            Some(true),
            "Image artwork sizing and frame geometry must hold on Web: {geometry}"
        );

        page.set_theme("dark");
        let dark_border = page
            .eval("getComputedStyle(document.getElementById('image-svg-frame')).borderTopColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert_ne!(
            light_border, dark_border,
            "Image frame border color must switch between Light and Dark themes"
        );
    });
}
