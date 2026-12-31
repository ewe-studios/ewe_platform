//! Exercise the Chart gallery on the live iOS Simulator.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use crate::support::ios::IosExplorerDriver;

const MAX_CHART_SCROLL_STEPS: usize = 32;
const NAV_BAR_CLEARANCE_Y_PT: f64 = 120.0;
const VIEWPORT_BOTTOM_Y_PT: f64 = 860.0;
const FAST_SCROLL_BELOW_Y_PT: f64 = 1200.0;
const FAST_SCROLL_ABOVE_Y_PT: f64 = -800.0;

fn is_on_screen(state: &IosElementState) -> bool {
    state.exists
        && state.hittable
        && state.frame.is_some_and(|frame| {
            frame.y >= NAV_BAR_CLEARANCE_Y_PT
                && frame.y < VIEWPORT_BOTTOM_Y_PT
                && frame.width > 0.0
                && frame.height > 0.0
        })
}

async fn scroll_to_element(driver: &mut IosExplorerDriver, element_id: &str) -> bool {
    let Ok(mut state) = driver.read_element(element_id).await else {
        return false;
    };
    if is_on_screen(&state) {
        return true;
    }

    let mut prev_frame = state.frame;
    let mut unchanged = 0usize;
    for _ in 0..MAX_CHART_SCROLL_STEPS {
        let direction = match state.frame {
            Some(frame) if state.exists && frame.y < FAST_SCROLL_ABOVE_Y_PT => "down-fast",
            Some(frame) if state.exists && frame.y < NAV_BAR_CLEARANCE_Y_PT => "down",
            Some(frame) if state.exists && frame.y > FAST_SCROLL_BELOW_Y_PT => "up-fast",
            _ => "up",
        };
        if driver.scroll(direction, None).await.is_err() {
            return false;
        }
        state = match driver.read_element(element_id).await {
            Ok(next) => next,
            Err(_) => return false,
        };
        if is_on_screen(&state) {
            return true;
        }
        if state.exists && prev_frame.is_some() && state.frame == prev_frame {
            unchanged += 1;
            if unchanged >= 2 {
                break;
            }
        } else {
            unchanged = 0;
        }
        prev_frame = state.frame;
    }

    prev_frame = state.frame;
    unchanged = 0;
    for _ in 0..MAX_CHART_SCROLL_STEPS {
        if driver.scroll("down", None).await.is_err() {
            break;
        }
        state = match driver.read_element(element_id).await {
            Ok(next) => next,
            Err(_) => return false,
        };
        if is_on_screen(&state) {
            return true;
        }
        if state.exists && prev_frame.is_some() && state.frame == prev_frame {
            unchanged += 1;
            if unchanged >= 2 {
                break;
            }
        } else {
            unchanged = 0;
        }
        prev_frame = state.frame;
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
