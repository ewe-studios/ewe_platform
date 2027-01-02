//! Web visual acceptance tests for the `Marker` component.
//!
//! Compares Light theme `Marker` section frames directly against their audited
//! Desktop Graphical Processing Unit Interface (GPUI) golden crops at
//! `tests/visuals/marker/desktop_gpui/references/light.png` and verifies Dark
//! theme rendering, lower scrolled sections, and semantic theme contrast on
//! `/components/marker`.

use std::{fs, io::Cursor, path::Path};

use foundation_ui_native::inspect::visual::{
    crop_png, VisualCaptureConfig, VisualCrop, VisualThresholds,
};
use image::ImageReader;

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_FRAMES: [(&str, &str, VisualCrop); 4] = [
    (
        "#marker-variants-frame",
        "variants-frame",
        VisualCrop::new(271, 203, 854, 138),
    ),
    (
        "#marker-alignment-frame",
        "alignment-frame",
        VisualCrop::new(271, 432, 854, 241),
    ),
    (
        "#marker-status-sec-frame",
        "status-frame",
        VisualCrop::new(271, 764, 854, 154),
    ),
    (
        "#marker-with-icon-frame",
        "with-icon-frame",
        VisualCrop::new(271, 1009, 854, 121),
    ),
];

fn save_critic_artifact(file_name: &str, png_bytes: &[u8]) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .expect("component_explorer sits 4 levels below workspace root")
        .join(".artefacts/native-menu-marker-critic");
    fs::create_dir_all(&dir).expect("Create .artefacts/native-menu-marker-critic directory");
    fs::write(dir.join(file_name), png_bytes).expect("Write Marker critic PNG");
}

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    golden_crop: VisualCrop,
    thresholds: VisualThresholds,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("marker-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "marker",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("marker-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");
    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.75)
        .with_max_diff_pct(15.0)
        .with_max_height_mismatch_ratio(0.18)
}

#[test]
fn marker_web_all_section_frames_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("marker", "Marker");
        page.set_theme("light");
        save_critic_artifact("marker-top-light.png", &page.capture_png_bytes());
        page.set_theme("dark");
        save_critic_artifact("marker-top-dark.png", &page.capture_png_bytes());

        for (selector, label, golden_crop) in GOLDEN_FRAMES {
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }

        // Verify horizontal alignment geometry on centered and end-aligned Marker rows.
        page.set_theme("light");
        let alignment_geometry_ok = page
            .eval(
                "(() => { \
                    const col = document.getElementById('marker-alignment-column')?.getBoundingClientRect(); \
                    const lead = document.getElementById('marker-align-leading-text')?.getBoundingClientRect(); \
                    const enc = document.getElementById('marker-align-encrypted-text')?.getBoundingClientRect(); \
                    const deliv = document.getElementById('marker-align-delivered-text')?.getBoundingClientRect(); \
                    if (!col || !lead || !enc || !deliv) return false; \
                    const colCenter = col.left + col.width / 2; \
                    const encCenter = enc.left + enc.width / 2; \
                    const isCentered = Math.abs(encCenter - colCenter) <= 36; \
                    const isEndAligned = deliv.left > lead.left + 200 && Math.abs(deliv.right - col.right) <= 12; \
                    return isCentered && isEndAligned; \
                })()",
            )
            .as_bool()
            .unwrap_or(false);
        assert!(
            alignment_geometry_ok,
            "Marker .marker-center and .marker-end rows must align horizontally inside the column"
        );

        // Verify shimmer sweep styling on Loading styles rows.
        let shimmer_styled = page
            .eval(
                "(() => { \
                    const el = document.getElementById('marker-loading-thinking-text'); \
                    if (!el) return false; \
                    const cs = getComputedStyle(el); \
                    return cs.backgroundImage.includes('linear-gradient') \
                        && (cs.backgroundClip === 'text' || cs.webkitBackgroundClip === 'text'); \
                })()",
            )
            .as_bool()
            .unwrap_or(false);
        assert!(
            shimmer_styled,
            "Running Marker shimmer text must render a background-clip text gradient sweep"
        );

        // Scroll via real CDP mouse_wheel to mid sections (Loading styles & Shimmer settings) and capture Light + Dark.
        page.mouse_wheel(600.0, 500.0, 0.0, 700.0);
        page.settle_reactive();
        page.set_theme("light");
        page.assert_no_errors("marker-web-mid-light");
        save_critic_artifact("marker-mid-light.png", &page.capture_png_bytes());
        page.set_theme("dark");
        page.assert_no_errors("marker-web-mid-dark");
        save_critic_artifact("marker-mid-dark.png", &page.capture_png_bytes());

        // Compare the top visible slice of loading-frame (matching the 145px visible crop at the
        // bottom of the 1141x1399 Desktop GPUI golden) against the audited Desktop GPUI golden.
        page.set_theme("light");
        let loading_light_full = page
            .capture_element("#marker-loading-frame")
            .unwrap_or_else(|error| panic!("Capture Light loading-frame: {error}"));
        let (lw, lh) = ImageReader::new(Cursor::new(&loading_light_full))
            .with_guessed_format()
            .expect("Detect loading-frame PNG format")
            .into_dimensions()
            .expect("Read loading-frame PNG dimensions");
        let visible_h = lh.min((u64::from(lw) * 145 / 854) as u32);
        let loading_light_slice =
            crop_png(&loading_light_full, VisualCrop::new(0, 0, lw, visible_h))
                .unwrap_or_else(|error| panic!("Crop Light loading-frame top slice: {error}"));
        assert_web_matches_desktop_golden(
            "marker",
            "loading-frame-light",
            &loading_light_slice,
            Some(VisualCrop::new(271, 1221, 854, 145)),
            thresholds,
        );
        page.set_theme("dark");
        let loading_dark_full = page
            .capture_element("#marker-loading-frame")
            .unwrap_or_else(|error| panic!("Capture Dark loading-frame: {error}"));
        assert_ne!(
            loading_light_full, loading_dark_full,
            "loading-frame Light and Dark captures must differ"
        );

        // Scroll via real CDP mouse_wheel to lower sections (Separator, Border, Links & buttons, Custom style) and capture Light + Dark.
        page.mouse_wheel(600.0, 500.0, 0.0, 1200.0);
        page.settle_reactive();
        page.set_theme("light");
        page.assert_no_errors("marker-web-bottom-light");
        save_critic_artifact("marker-bottom-light.png", &page.capture_png_bytes());
        page.set_theme("dark");
        page.assert_no_errors("marker-web-bottom-dark");
        save_critic_artifact("marker-bottom-dark.png", &page.capture_png_bytes());
    });
}

#[test]
fn marker_web_surface_and_semantic_status_theme_contrast() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    with_web_session(config, |page| {
        page.open_component_route("marker", "Marker");
        page.set_theme("light");
        let light_online_color = page
            .eval("getComputedStyle(document.getElementById('marker-status-online-text')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_failed_color = page
            .eval("getComputedStyle(document.getElementById('marker-status-failed-text')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_custom_bg = page
            .eval(
                "getComputedStyle(document.getElementById('marker-custom-pinned')).backgroundColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_muted_color = page
            .eval("getComputedStyle(document.getElementById('marker-variants-plain-text')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        assert_ne!(
            light_online_color, light_muted_color,
            "Online status must use semantic green rather than muted text"
        );
        assert_ne!(
            light_failed_color, light_muted_color,
            "Failed status must use semantic red rather than muted text"
        );

        page.set_theme("dark");
        let dark_custom_bg = page
            .eval(
                "getComputedStyle(document.getElementById('marker-custom-pinned')).backgroundColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_muted_color = page
            .eval("getComputedStyle(document.getElementById('marker-variants-plain-text')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        assert_ne!(
            light_custom_bg, dark_custom_bg,
            "Marker custom surface background must switch between Light and Dark themes"
        );
        assert_ne!(
            light_muted_color, dark_muted_color,
            "Marker status text color must switch between Light and Dark themes"
        );
        page.assert_no_errors("marker-web-contrast");
    });
}
