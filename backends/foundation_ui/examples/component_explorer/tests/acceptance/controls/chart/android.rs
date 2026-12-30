//! Exercise the Chart gallery on Android in both render modes.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::inspect::visual::VisualRenderMode;

use crate::support::android::{AndroidExplorerConfig, AndroidExplorerDriver};

const MAX_CHART_SCROLL_STEPS: usize = 48;

fn scroll_plot_into_viewport(driver: &AndroidExplorerDriver, plot_id: &str) {
    let mut node = driver
        .scroll_to(plot_id)
        .unwrap_or_else(|error| panic!("Scroll to Android chart surface {plot_id}: {error}"));
    for _ in 0..3 {
        if node.bounds.top >= 0 && node.bounds.bottom < 2240 {
            break;
        }
        let dy = if node.bounds.top < 0 {
            -((340 - node.bounds.top).clamp(160, 800))
        } else {
            (node.bounds.top - 340).clamp(160, 800)
        };
        let _ = driver.ui().swipe(540, 1400, 540, 1400 - dy, 650);
        let _ = driver.wait_for_settled();
        if let Ok(Some(updated)) = driver.node(plot_id) {
            if updated.is_visible() {
                node = updated;
            }
        }
    }
    assert!(
        node.bounds.top >= 0,
        "Android chart surface {plot_id} is clipped above the viewport: {:?}",
        node.bounds
    );
}

fn verify_chart_panel_on_android(mode: VisualRenderMode) {
    let mut config = AndroidExplorerConfig::from_env();
    config.ui = config.ui.with_max_scroll_steps(MAX_CHART_SCROLL_STEPS);
    let mut driver = AndroidExplorerDriver::launch_with_config(mode, config)
        .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
    driver
        .open_component("Chart")
        .expect("Open Chart panel on Android");
    let _ = driver.wait_for_settled();

    // Visit cards out of vertical order to verify bi-directional scrolling across the gallery.
    for plot_id in [
        "chart-area-stacked-plot",
        "chart-bar-plot",
        "chart-pie-donut-plot",
        "chart-radar-plot",
        "chart-candles-plot",
        "chart-flows-plot",
    ] {
        scroll_plot_into_viewport(&driver, plot_id);
        let bounds = driver
            .bounds(plot_id)
            .unwrap_or_else(|error| panic!("Read Android bounds for {plot_id}: {error}"));
        let rect = bounds.unwrap_or_else(|| panic!("Missing Android chart surface {plot_id}"));
        let cx = i32::midpoint(rect.left, rect.right);
        let cy = i32::midpoint(rect.top, rect.bottom);
        driver
            .ui()
            .tap_point(cx, cy)
            .unwrap_or_else(|error| panic!("Tap Android chart {plot_id}: {error}"));
        let _ = driver.wait_for_settled();
        let tapped = driver
            .node(plot_id)
            .unwrap_or_else(|error| panic!("Read Android chart {plot_id} after tap: {error}"))
            .unwrap_or_else(|| panic!("Android chart {plot_id} missing after tap"));
        assert!(
            !tapped.content_desc.trim().is_empty(),
            "Android chart {plot_id} must expose an interactive tooltip reading in content-desc after tap"
        );
    }

    driver
        .close()
        .expect("Close Android Component Explorer after Chart verification");
}

#[valtron_test]
async fn on_device_chart_gallery() {
    verify_chart_panel_on_android(VisualRenderMode::OnDevice);
}

#[valtron_test]
async fn server_rendered_chart_gallery() {
    verify_chart_panel_on_android(VisualRenderMode::ServerRendered);
}
