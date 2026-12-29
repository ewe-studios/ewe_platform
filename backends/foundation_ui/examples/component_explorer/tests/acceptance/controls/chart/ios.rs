//! Exercise the Chart gallery on the live iOS Simulator.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::inspect::visual::VisualRenderMode;

use crate::support::ios::IosExplorerDriver;

async fn verify_chart_panel_on_ios(mode: VisualRenderMode) {
    let mut driver = IosExplorerDriver::start(mode)
        .await
        .unwrap_or_else(|error| panic!("Launch iOS explorer ({}): {error}", mode.slug()));
    driver
        .open_panel("Chart")
        .await
        .expect("Open Chart panel on iOS");
    let _ = driver.wait_settled().await;
    for plot_id in [
        "chart-area-stacked-plot",
        "chart-bar-plot",
        "chart-pie-donut-plot",
        "chart-radar-plot",
        "chart-candles-plot",
        "chart-flows-plot",
    ] {
        driver
            .tap(plot_id)
            .await
            .unwrap_or_else(|error| panic!("Tap iOS chart {plot_id}: {error}"));
        let _ = driver.wait_settled().await;
    }
    let _ = driver.finish().await;
}

#[valtron_test]
async fn on_device_chart_gallery() {
    verify_chart_panel_on_ios(VisualRenderMode::OnDevice).await;
}

#[valtron_test]
async fn server_rendered_chart_gallery() {
    verify_chart_panel_on_ios(VisualRenderMode::ServerRendered).await;
}
