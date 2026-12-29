//! Exercise the Chart gallery on Android in both render modes.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::inspect::visual::VisualRenderMode;

use crate::support::android::AndroidExplorerDriver;

fn verify_chart_panel_on_android(mode: VisualRenderMode) {
    let mut driver = AndroidExplorerDriver::launch(mode)
        .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
    driver
        .open_component("Chart")
        .expect("Open Chart panel on Android");
    let _ = driver.wait_for_settled();
    for plot_id in [
        "chart-area-stacked-plot",
        "chart-bar-plot",
        "chart-pie-donut-plot",
        "chart-radar-plot",
        "chart-candles-plot",
        "chart-flows-plot",
    ] {
        let _ = driver.scroll_to(plot_id);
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
}

#[valtron_test]
async fn on_device_chart_gallery() {
    verify_chart_panel_on_android(VisualRenderMode::OnDevice);
}

#[valtron_test]
async fn server_rendered_chart_gallery() {
    verify_chart_panel_on_android(VisualRenderMode::ServerRendered);
}
