//! Exercise the Chart gallery on the live iOS Simulator.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use crate::support::ios::IosExplorerDriver;

const MAX_CHART_SCROLL_STEPS: usize = 48;

fn is_on_screen(state: &IosElementState) -> bool {
    state.exists
        && state.hittable
        && state
            .frame
            .is_some_and(|frame| frame.y >= 0.0 && frame.width > 0.0 && frame.height > 0.0)
}

async fn scroll_to_element(driver: &mut IosExplorerDriver, element_id: &str) -> bool {
    if let Ok(state) = driver.read_element(element_id).await {
        if is_on_screen(&state) {
            return true;
        }
    }
    for _ in 0..MAX_CHART_SCROLL_STEPS {
        let direction = match driver.read_element(element_id).await {
            Ok(state) if is_on_screen(&state) => return true,
            Ok(state) if state.exists && state.frame.is_some_and(|frame| frame.y < 0.0) => "down",
            _ => "up",
        };
        let _ = driver.scroll(direction, None).await;
        let _ = driver.wait_settled().await;
        if let Ok(state) = driver.read_element(element_id).await {
            if is_on_screen(&state) {
                return true;
            }
        }
    }
    for _ in 0..MAX_CHART_SCROLL_STEPS {
        let _ = driver.scroll("down", None).await;
        let _ = driver.wait_settled().await;
        if let Ok(state) = driver.read_element(element_id).await {
            if is_on_screen(&state) {
                return true;
            }
        }
    }
    false
}

async fn verify_chart_panel_on_ios(mode: VisualRenderMode) {
    let config =
        IosExplorerDriver::default_config(mode).with_max_scroll_attempts(MAX_CHART_SCROLL_STEPS);
    let mut driver = IosExplorerDriver::start_with_config(config)
        .await
        .unwrap_or_else(|error| panic!("Launch iOS explorer ({}): {error}", mode.slug()));
    driver
        .open_panel("Chart")
        .await
        .expect("Open Chart panel on iOS");
    let _ = driver.wait_settled().await;

    // Visit cards out of vertical order to verify bi-directional scrolling across the gallery.
    for plot_id in [
        "chart-area-stacked-plot",
        "chart-bar-plot",
        "chart-pie-donut-plot",
        "chart-radar-plot",
        "chart-candles-plot",
        "chart-flows-plot",
    ] {
        assert!(
            scroll_to_element(&mut driver, plot_id).await,
            "Scroll iOS chart surface {plot_id} into viewport ({mode:?})"
        );
        driver
            .tap(plot_id)
            .await
            .unwrap_or_else(|error| panic!("Tap iOS chart {plot_id}: {error}"));
        let _ = driver.wait_settled().await;
        let state = driver
            .read_element(plot_id)
            .await
            .unwrap_or_else(|error| panic!("Read iOS chart {plot_id} after tap: {error}"));
        assert!(
            state.exists,
            "iOS chart surface {plot_id} must remain present after tap"
        );
    }

    driver
        .finish()
        .await
        .expect("Finish iOS Component Explorer session");
}

#[valtron_test]
async fn on_device_chart_gallery() {
    verify_chart_panel_on_ios(VisualRenderMode::OnDevice).await;
}

#[valtron_test]
async fn server_rendered_chart_gallery() {
    verify_chart_panel_on_ios(VisualRenderMode::ServerRendered).await;
}
