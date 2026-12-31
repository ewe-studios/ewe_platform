//! Web visual acceptance tests for the Carousel component.
//!
//! Approved reference motion frames live in
//! `tests/visuals/carousel/web/references/next-slide/`.
//! Audited Desktop Graphical Processing Unit Interface (GPUI) golden reference
//! captures live in `tests/visuals/carousel/desktop_gpui/references/light.png`.

use std::{fs, io::Cursor, path::PathBuf};

use foundation_ui_native::inspect::visual::{
    assert_motion_matches, crop_png, MotionVisualSpec, VisualCaptureConfig, VisualCrop,
    VisualPlatform,
};
use image::ImageReader;

use crate::harness::{visuals_root, web::with_web_session};

/// Carousel sections rendered on `/components/carousel` with axis orientation.
const CAROUSEL_SECTIONS: [(&str, bool); 6] = [
    ("carousel-horizontal", false),
    ("carousel-custom-controls", false),
    ("carousel-multiple", false),
    ("carousel-vertical", true),
    ("carousel-looped", false),
    ("carousel-controlled", false),
];

/// Basic Carousel frame crop inside `tests/visuals/carousel/desktop_gpui/references/light.png`.
const DESKTOP_BASIC_FRAME_CROP: VisualCrop = VisualCrop::new(271, 244, 854, 466);

fn decode_non_uniform_rgba(png: &[u8], label: &str) -> image::RgbaImage {
    assert!(!png.is_empty(), "{label} capture must not be empty");
    let img = ImageReader::new(Cursor::new(png))
        .with_guessed_format()
        .expect("Detect Portable Network Graphics (PNG) format")
        .decode()
        .expect("Decode PNG image")
        .to_rgba8();
    let first = img.get_pixel(0, 0);
    assert!(
        img.pixels().any(|px| px != first),
        "{label} capture must contain non-uniform visual content"
    );
    img
}

/// Compute mean relative luminance of an RGBA image in `[0.0, 255.0]`.
fn mean_luminance(img: &image::RgbaImage) -> f64 {
    let mut sum = 0.0_f64;
    let count = f64::from(img.width()) * f64::from(img.height());
    for px in img.pixels() {
        sum += 0.2126 * f64::from(px[0]) + 0.7152 * f64::from(px[1]) + 0.0722 * f64::from(px[2]);
    }
    sum / count.max(1.0)
}

#[test]
fn carousel_web_next_slide_motion() {
    let config = VisualCaptureConfig::default();
    let root = visuals_root();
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

        let motion_spec =
            MotionVisualSpec::new(&root, "carousel", "next-slide", VisualPlatform::Web);
        assert_motion_matches(&motion_spec, &[frame_slide_1, frame_slide_2]);
    });
}

#[test]
fn carousel_web_gallery_layout_controls_and_golden_parity() {
    let config = VisualCaptureConfig::default();
    let root = visuals_root();
    let golden_path = root
        .join("carousel")
        .join("desktop_gpui")
        .join("references")
        .join("light.png");
    let golden_bytes = fs::read(&golden_path).unwrap_or_else(|error| {
        panic!(
            "Read audited Desktop GPUI golden {}: {error}",
            golden_path.display()
        )
    });
    let golden_basic_bytes = crop_png(&golden_bytes, DESKTOP_BASIC_FRAME_CROP)
        .expect("Crop audited Desktop GPUI Basic frame");
    let golden_basic_img =
        decode_non_uniform_rgba(&golden_basic_bytes, "desktop gpui basic frame golden");

    with_web_session(config, |page| {
        page.goto_path("/components/carousel");
        page.set_theme("light");
        page.wait_for_text("panel-title", "Carousel");
        page.wait_for_condition(
            "carousel sections rendered",
            "Boolean(document.getElementById('carousel-horizontal') && document.getElementById('carousel-controlled-next'))",
        );
        page.settle_reactive();
        page.assert_no_errors("carousel-web-gallery-light");

        for (id, is_vertical) in CAROUSEL_SECTIONS {
            page.scroll_into_view(&format!("{id}-frame"));
            let check = page.eval(&format!(
                r"(() => {{
                    const frame = document.getElementById('{id}-frame');
                    const track = document.getElementById('{id}');
                    const prev = document.getElementById('{id}-previous');
                    const next = document.getElementById('{id}-next');
                    if (!frame || !track || !prev || !next) {{
                        return {{ ok: false, reason: 'missing element' }};
                    }}
                    const f = frame.getBoundingClientRect();
                    const t = track.getBoundingClientRect();
                    const centeredDelta = Math.abs((t.left + t.width / 2) - (f.left + f.width / 2));
                    const inspectControl = (btn, isNext) => {{
                        btn.scrollIntoView({{ block: 'center', inline: 'nearest' }});
                        const fb = frame.getBoundingClientRect();
                        const tb = track.getBoundingClientRect();
                        const b = btn.getBoundingClientRect();
                        const nonZero = b.width > 0 && b.height > 0;
                        const insideFrame = b.left >= fb.left - 1 && b.right <= fb.right + 1
                            && b.top >= fb.top - 1 && b.bottom <= fb.bottom + 1;
                        const separated = {is_vertical}
                            ? (isNext ? b.top >= tb.bottom - 1 : b.bottom <= tb.top + 1)
                            : (isNext ? b.left >= tb.right - 1 : b.right <= tb.left + 1);
                        const cx = b.left + b.width / 2;
                        const cy = b.top + b.height / 2;
                        const hit = document.elementFromPoint(cx, cy);
                        const wrapper = btn.closest('.button-with-content');
                        const hitOk = Boolean(hit) && (
                            hit === btn
                            || btn.contains(hit)
                            || (wrapper && wrapper.contains(hit))
                        );
                        return {{
                            nonZero,
                            insideFrame,
                            separated,
                            hitOk,
                            hitTag: hit ? hit.tagName : null,
                            hitId: hit ? hit.id : null,
                            rect: {{ left: b.left, right: b.right, top: b.top, bottom: b.bottom, width: b.width, height: b.height }},
                            frame: {{ left: fb.left, right: fb.right, top: fb.top, bottom: fb.bottom }},
                            track: {{ left: tb.left, right: tb.right, top: tb.top, bottom: tb.bottom }},
                        }};
                    }};
                    const prevInfo = inspectControl(prev, false);
                    const nextInfo = inspectControl(next, true);
                    const ok = centeredDelta <= 2
                        && prevInfo.nonZero && prevInfo.insideFrame && prevInfo.separated && prevInfo.hitOk
                        && nextInfo.nonZero && nextInfo.insideFrame && nextInfo.separated && nextInfo.hitOk;
                    return {{ ok, centeredDelta, prev: prevInfo, next: nextInfo }};
                }})()"
            ));
            assert_eq!(
                check.get("ok").and_then(serde_json::Value::as_bool),
                Some(true),
                "Web Carousel section {id} failed control layout or hit-test check: {check}"
            );
        }

        page.scroll_into_view("carousel-horizontal-frame");
        page.settle_reactive();
        let light_basic = page
            .capture_element("#carousel-horizontal-frame")
            .expect("Capture Web Carousel Basic frame in Light theme");
        let web_basic_img = decode_non_uniform_rgba(&light_basic, "web carousel basic light");
        if let Ok(path) = std::env::var("EWE_CAROUSEL_WEB_CAPTURE_PATH") {
            let out = PathBuf::from(path);
            if let Some(parent) = out.parent() {
                let _ = fs::create_dir_all(parent);
            }
            fs::write(&out, &light_basic).expect("Write Web Carousel capture artifact");
        }

        // Compare Light Basic frame luminance against the audited Desktop GPUI golden.
        let golden_lum = mean_luminance(&golden_basic_img);
        let web_lum = mean_luminance(&web_basic_img);
        assert!(
            (golden_lum - web_lum).abs() <= 25.0,
            "Web Light Basic frame luminance ({web_lum:.1}) diverges from audited Desktop GPUI golden ({golden_lum:.1})"
        );

        page.set_theme("dark");
        page.assert_no_errors("carousel-web-gallery-dark");
        let dark_basic = page
            .capture_element("#carousel-horizontal-frame")
            .expect("Capture Web Carousel Basic frame in Dark theme");
        let _ = decode_non_uniform_rgba(&dark_basic, "web carousel basic dark");
        assert_ne!(
            light_basic, dark_basic,
            "Carousel Basic frame must differ between Light and Dark themes"
        );
    });
}
