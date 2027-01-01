//! Web visual acceptance tests for the `Icon` component.
//!
//! Opens the direct `/components/icon` route, compares Light theme showcase
//! captures against the audited Desktop GPUI golden crops, and verifies Dark
//! theme rendering, sizes, and semantic colors.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

/// Cross-platform Web-vs-Desktop GPUI thresholds for Icon showcase frames
/// (accounts for Chromium vs CoreText font and SVG rasterization).
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.68)
        .with_max_diff_pct(15.0)
        .with_max_height_mismatch_ratio(0.25)
}

fn verify_section_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    desktop_crop: VisualCrop,
) {
    page.set_theme("light");
    page.assert_no_errors(&format!("icon-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "icon",
        &format!("{label}-light"),
        &light,
        Some(desktop_crop),
        cross_platform_thresholds(),
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("icon-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
}

#[test]
fn icon_web_sections_render_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("icon", "Icon");
        verify_section_light_and_dark(
            page,
            "#icon-svg-frame",
            "svg-bytes-frame",
            VisualCrop::new(271, 200, 854, 108),
        );
        verify_section_light_and_dark(
            page,
            "#icon-clone-frame",
            "clone-frame",
            VisualCrop::new(271, 396, 854, 68),
        );
        verify_section_light_and_dark(
            page,
            "#icon-set-frame",
            "icon-set-frame",
            VisualCrop::new(271, 554, 854, 64),
        );
        verify_section_light_and_dark(
            page,
            "#icon-color-frame",
            "color-frame",
            VisualCrop::new(271, 708, 854, 66),
        );
        verify_section_light_and_dark(
            page,
            "#icon-buttons-frame",
            "icon-buttons-frame",
            VisualCrop::new(271, 864, 854, 72),
        );
        verify_section_light_and_dark(
            page,
            "#icon-custom-frame",
            "custom-size-frame",
            VisualCrop::new(271, 1024, 854, 64),
        );
    });
}

#[test]
fn icon_web_semantic_colors_and_geometry_styling() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("icon", "Icon");
        page.set_theme("light");
        let light_ink = page
            .eval("getComputedStyle(document.getElementById('icon-set-info')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        let style_audit = page.eval(
            "(() => { \
                const small = document.getElementById('icon-svg-small')?.getBoundingClientRect() ?? null; \
                const large = document.getElementById('icon-svg-large')?.getBoundingClientRect() ?? null; \
                const maxEl = document.getElementById('icon-color-maximize'); \
                const minEl = document.getElementById('icon-color-minimize'); \
                const counter = document.getElementById('icon-custom-counter')?.getBoundingClientRect() ?? null; \
                const maxColor = maxEl ? getComputedStyle(maxEl).color : ''; \
                const minColor = minEl ? getComputedStyle(minEl).color : ''; \
                return { \
                    ok: Boolean(small && large && counter) \
                        && Math.abs(small.width - 14) <= 2 \
                        && Math.abs(large.width - 24) <= 2 \
                        && Math.abs(counter.width - 20) <= 2 \
                        && maxColor !== '' && minColor !== '' && maxColor !== minColor, \
                    maxColor, \
                    minColor, \
                }; \
            })()",
        );
        assert!(
            style_audit.get("ok").and_then(serde_json::Value::as_bool) == Some(true),
            "Icon sizes and semantic colors must hold on Web: {style_audit}"
        );

        page.set_theme("dark");
        let dark_ink = page
            .eval("getComputedStyle(document.getElementById('icon-set-info')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert_ne!(
            light_ink, dark_ink,
            "Icon foreground ink must switch between Light and Dark themes"
        );
    });
}

fn count_matching_pixels(png_bytes: &[u8], predicate: impl Fn([u8; 4]) -> bool) -> usize {
    let image = image::load_from_memory(png_bytes)
        .expect("Decode captured Web icon PNG")
        .to_rgba8();
    image.pixels().filter(|pixel| predicate(pixel.0)).count()
}

fn is_green_stroke([r, g, b, a]: [u8; 4]) -> bool {
    a > 128 && g > r.saturating_add(25) && g > b.saturating_add(25)
}

fn is_red_stroke([r, g, b, a]: [u8; 4]) -> bool {
    a > 128 && r > g.saturating_add(25) && r > b.saturating_add(25)
}

#[test]
fn icon_web_colored_icons_render_target_hues_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("icon", "Icon");

        for theme in ["light", "dark"] {
            page.set_theme(theme);
            page.assert_no_errors(&format!("icon-web-hues-{theme}"));

            let max_png = page
                .capture_element("#icon-color-maximize")
                .unwrap_or_else(|err| panic!("Capture #icon-color-maximize ({theme}): {err}"));
            let max_green = count_matching_pixels(&max_png, is_green_stroke);
            assert!(
                max_green >= 10,
                "#icon-color-maximize must render green pixels in {theme} mode (found {max_green})"
            );

            let min_png = page
                .capture_element("#icon-color-minimize")
                .unwrap_or_else(|err| panic!("Capture #icon-color-minimize ({theme}): {err}"));
            let min_red = count_matching_pixels(&min_png, is_red_stroke);
            assert!(
                min_red >= 10,
                "#icon-color-minimize must render red pixels in {theme} mode (found {min_red})"
            );

            let danger_png = page
                .capture_element("#icon-btn-danger-glyph")
                .unwrap_or_else(|err| panic!("Capture #icon-btn-danger-glyph ({theme}): {err}"));
            let danger_red = count_matching_pixels(&danger_png, is_red_stroke);
            assert!(
                danger_red >= 10,
                "#icon-btn-danger-glyph must render red pixels in {theme} mode (found {danger_red})"
            );

            let success_png = page
                .capture_element("#icon-btn-success-glyph")
                .unwrap_or_else(|err| panic!("Capture #icon-btn-success-glyph ({theme}): {err}"));
            let success_green = count_matching_pixels(&success_png, is_green_stroke);
            assert!(
                success_green >= 10,
                "#icon-btn-success-glyph must render green pixels in {theme} mode (found {success_green})"
            );
        }
    });
}
