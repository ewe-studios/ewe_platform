//! Web visual acceptance tests for the `Chart` component.
//!
//! Approved Portable Network Graphics (PNG) references live in
//! `tests/visuals/chart/web/references/`.
//! Each test captures a focused element crop for one chart family or interactive state.

use std::io::Cursor;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};
use image::ImageReader;

use crate::harness::{
    visuals_root,
    web::{with_web_session, WebVisualPage},
};

fn server_spec(name: &str) -> StillVisualSpec {
    StillVisualSpec::new(visuals_root(), "chart", name, VisualPlatform::Web)
        .with_render_mode(VisualRenderMode::ServerRendered)
}

fn assert_section_light_and_dark(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    selector: &str,
    section_slug: &str,
) {
    page.set_theme("light");
    page.assert_no_errors(&format!("chart-web-{section_slug}-light"));
    let light_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {selector}: {error}"));
    let light_report =
        assert_still_matches(&server_spec(&format!("{section_slug}-light")), &light_png);
    assert!(
        light_report.compared_width < config.viewport_width
            || light_report.compared_height < config.viewport_height,
        "Focused capture for {selector} must be smaller than the full viewport"
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("chart-web-{section_slug}-dark"));
    let dark_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {selector}: {error}"));
    let dark_report =
        assert_still_matches(&server_spec(&format!("{section_slug}-dark")), &dark_png);
    assert!(
        dark_report.compared_width < config.viewport_width
            || dark_report.compared_height < config.viewport_height,
        "Focused capture for {selector} must be smaller than the full viewport"
    );

    assert_ne!(
        light_png, dark_png,
        "Chart {section_slug} Light and Dark captures must differ"
    );
}

#[test]
fn chart_web_area_and_bar_sections() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Chart");
        assert_section_light_and_dark(page, config, "#chart-area-stacked-card", "area");
        assert_section_light_and_dark(page, config, "#chart-bar-card", "bar");
        assert_section_light_and_dark(page, config, "#chart-bar-rounded-card", "bar-rounded");
    });
}

#[test]
fn chart_web_round_and_radar_sections() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Chart");
        assert_section_light_and_dark(page, config, "#chart-pie-card", "pie");
        assert_section_light_and_dark(page, config, "#chart-pie-donut-card", "donut");
        assert_section_light_and_dark(page, config, "#chart-radar-card", "radar");
    });
}

#[test]
fn chart_web_candlestick_and_sankey_sections() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Chart");
        assert_section_light_and_dark(page, config, "#chart-candles-card", "candlestick");
        assert_section_light_and_dark(page, config, "#chart-flows-card", "sankey");
    });
}

#[test]
fn chart_web_hover_tooltip_active_state() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Chart");
        for mode in ["light", "dark"] {
            page.set_theme(mode);
            page.scroll_into_view("chart-bar-card");
            page.eval(
                r"(() => {
                    const canvas = document.getElementById('chart-bar-plot');
                    if (!canvas) return false;
                    const r = canvas.getBoundingClientRect();
                    canvas.dispatchEvent(new PointerEvent('pointermove', {
                        bubbles: true,
                        clientX: r.left + r.width * 0.35,
                        clientY: r.top + r.height * 0.5,
                        pointerType: 'mouse',
                    }));
                    return true;
                })()",
            );
            page.wait_for_condition(
                "chart hover tooltip visible",
                "Boolean(document.querySelector('.ewe-chart-tooltip:not([hidden])'))",
            );
            page.settle_reactive();
            page.assert_no_errors(&format!("chart-web-hover-tooltip-{mode}"));
            let hovered_png = page
                .capture_element("#chart-bar-card")
                .unwrap_or_else(|error| panic!("Capture Chart hover tooltip ({mode}): {error}"));
            assert_still_matches(&server_spec(&format!("hover-tooltip-{mode}")), &hovered_png);
        }
    });
}

fn luma(px: image::Rgba<u8>) -> f64 {
    0.2126 * f64::from(px[0]) + 0.7152 * f64::from(px[1]) + 0.0722 * f64::from(px[2])
}

fn is_neutral(px: image::Rgba<u8>) -> bool {
    let max_c = px[0].max(px[1]).max(px[2]);
    let min_c = px[0].min(px[1]).min(px[2]);
    max_c.saturating_sub(min_c) <= 22
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
fn scan_radar_ring_edges(
    img: &image::RgbaImage,
    bg_luma: f64,
    dark: bool,
    outer_radius_ratio: f64,
    min_contrast: f64,
) -> (usize, f64, f64) {
    let (w, h) = img.dimensions();
    let cx = f64::from(w) / 2.0;
    let cy = f64::from(h) / 2.0;
    let side = f64::from(w.min(h));
    let min_r = (side * 0.18).round() as i32;
    let max_r = (side * (outer_radius_ratio + 0.04)).round() as i32;
    let mut visible_ring_edges = 0usize;
    let mut best_ring_contrast = 0.0_f64;
    let mut detected_apothem_sum = 0.0_f64;
    let mut detected_apothem_count = 0usize;
    for i in 0..6 {
        let angle = (f64::from(i) * 60.0 + 30.0).to_radians();
        let dx = angle.sin();
        let dy = -angle.cos();
        let mut edge_max_contrast = 0.0_f64;
        let mut outer_hit_r = 0.0_f64;
        for r_px in min_r..=max_r {
            let r = f64::from(r_px);
            let px_x = (cx + dx * r).round();
            let px_y = (cy + dy * r).round();
            if px_x < 0.0 || px_y < 0.0 || px_x >= f64::from(w) || px_y >= f64::from(h) {
                continue;
            }
            let pixel = *img.get_pixel(px_x as u32, px_y as u32);
            if !is_neutral(pixel) {
                continue;
            }
            let contrast = if dark {
                luma(pixel) - bg_luma
            } else {
                bg_luma - luma(pixel)
            };
            if contrast > edge_max_contrast {
                edge_max_contrast = contrast;
            }
            if contrast >= min_contrast {
                outer_hit_r = r;
            }
        }
        if edge_max_contrast > best_ring_contrast {
            best_ring_contrast = edge_max_contrast;
        }
        if edge_max_contrast >= min_contrast {
            visible_ring_edges += 1;
            detected_apothem_sum += outer_hit_r;
            detected_apothem_count += 1;
        }
    }
    let outer_r = if detected_apothem_count > 0 {
        (detected_apothem_sum / detected_apothem_count as f64) / (std::f64::consts::FRAC_PI_6).cos()
    } else {
        0.0
    };
    (visible_ring_edges, best_ring_contrast, outer_r)
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn scan_radar_spokes(
    img: &image::RgbaImage,
    bg_luma: f64,
    dark: bool,
    outer_r: f64,
    min_contrast: f64,
) -> (usize, f64) {
    let (w, h) = img.dimensions();
    let cx = f64::from(w) / 2.0;
    let cy = f64::from(h) / 2.0;
    let mut visible_spokes = 0usize;
    let mut best_spoke_contrast = 0.0_f64;
    for i in 0..6 {
        let angle = (f64::from(i) * 60.0).to_radians();
        let dx = angle.sin();
        let dy = -angle.cos();
        let normal_x = -dy;
        let normal_y = dx;
        let base_x = cx + dx * (outer_r * 0.90);
        let base_y = cy + dy * (outer_r * 0.90);
        let mut spoke_max_contrast = 0.0_f64;
        for dt in -3..=3 {
            let px_x = (base_x + normal_x * f64::from(dt)).round();
            let px_y = (base_y + normal_y * f64::from(dt)).round();
            if px_x < 0.0 || px_y < 0.0 || px_x >= f64::from(w) || px_y >= f64::from(h) {
                continue;
            }
            let pixel = *img.get_pixel(px_x as u32, px_y as u32);
            if !is_neutral(pixel) {
                continue;
            }
            let contrast = if dark {
                luma(pixel) - bg_luma
            } else {
                bg_luma - luma(pixel)
            };
            if contrast > spoke_max_contrast {
                spoke_max_contrast = contrast;
            }
        }
        if spoke_max_contrast > best_spoke_contrast {
            best_spoke_contrast = spoke_max_contrast;
        }
        if spoke_max_contrast >= min_contrast {
            visible_spokes += 1;
        }
    }
    (visible_spokes, best_spoke_contrast)
}

/// Verify that a Radar chart canvas renders crisp neutral net lines (outer hexagon
/// ring and radial spokes) with clear contrast against the chart card background.
fn assert_radar_net_lines_visible(png: &[u8], name: &str, mode: &str, outer_radius_ratio: f64) {
    let img = ImageReader::new(Cursor::new(png))
        .with_guessed_format()
        .unwrap_or_else(|e| panic!("Guess PNG format for {name} ({mode}): {e}"))
        .decode()
        .unwrap_or_else(|e| panic!("Decode PNG for {name} ({mode}): {e}"))
        .to_rgba8();
    let (w, h) = img.dimensions();
    assert!(
        w >= 100 && h >= 100,
        "{name} ({mode}) canvas too small: {w}x{h}"
    );

    // Sample the card background from the top-left corner of the plot canvas.
    let bg = *img.get_pixel(2, 2);
    let bg_luma = luma(bg);
    let dark = mode == "dark";
    if dark {
        assert!(
            bg_luma < 70.0,
            "{name} ({mode}) expected dark card background, got luma {bg_luma:.1} ({bg:?})"
        );
    } else {
        assert!(
            bg_luma > 190.0,
            "{name} ({mode}) expected light card background, got luma {bg_luma:.1} ({bg:?})"
        );
    }

    let min_contrast = if dark { 30.0 } else { 25.0 };

    // 1. Scan along the 6 hexagon apothem rays (30, 90, 150, 210, 270, 330 deg),
    // which pass through the midpoints of the concentric polygon rings with no text overlays.
    let (visible_ring_edges, best_ring_contrast, outer_r) =
        scan_radar_ring_edges(&img, bg_luma, dark, outer_radius_ratio, min_contrast);
    assert!(
        visible_ring_edges >= 4,
        "{name} ({mode}): outer Radar net ring is not visibly drawn against background (luma={bg_luma:.1}): \
         only {visible_ring_edges}/6 outer ring edges reached contrast >= {min_contrast:.1} \
         (best neutral contrast = {best_ring_contrast:.1})"
    );

    // 2. Check outer segments of the 6 radial spokes near the detected outer polygon radius.
    let (visible_spokes, best_spoke_contrast) =
        scan_radar_spokes(&img, bg_luma, dark, outer_r, min_contrast);
    assert!(
        visible_spokes >= 2,
        "{name} ({mode}): Radar radial spokes are not visibly drawn against background (luma={bg_luma:.1}): \
         only {visible_spokes}/6 spokes reached contrast >= {min_contrast:.1} \
         (best neutral contrast = {best_spoke_contrast:.1})"
    );
}

#[test]
fn chart_web_radar_net_lines_visible_in_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let radar_plots = [
        (
            "Product Score",
            "#chart-radar-card",
            "#chart-radar-plot",
            92.8 / 232.0,
        ),
        (
            "Alpha vs Beta",
            "#chart-radar-multiple-card",
            "#chart-radar-multiple-plot",
            81.6 / 204.0,
        ),
        (
            "Review Grades",
            "#chart-radar-dots-card",
            "#chart-radar-dots-plot",
            64.0 / 232.0,
        ),
        (
            "Beta Profile",
            "#chart-radar-lines-only-card",
            "#chart-radar-lines-only-plot",
            81.6 / 204.0,
        ),
    ];
    with_web_session(config, |page| {
        page.open_panel("Chart");
        for mode in ["light", "dark"] {
            page.set_theme(mode);
            for (name, card_selector, plot_selector, radius_ratio) in radar_plots {
                let card_id = card_selector.trim_start_matches('#');
                page.scroll_into_view(card_id);
                page.settle_reactive();
                page.assert_no_errors(&format!("chart-web-radar-net-{card_id}-{mode}"));
                let plot_png = page.capture_element(plot_selector).unwrap_or_else(|error| {
                    panic!("Capture {name} {plot_selector} ({mode}): {error}")
                });
                assert_radar_net_lines_visible(&plot_png, name, mode, radius_ratio);
            }
        }
    });
}
