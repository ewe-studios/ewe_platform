//! Web visual acceptance tests for the `Chart` component.
//!
//! Approved Portable Network Graphics (PNG) references live in
//! `tests/visuals/chart/web/references/`.
//! Each test captures a focused element crop for one chart family or interactive state.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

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
                r#"(() => {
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
                })()"#,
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
