//! Shared mobile acceptance scenarios for the `Sidebar` floating drawer.

use super::{live_dsl::SidebarSteps, live_protocol::LiveSidebarPanel};

#[derive(Clone, Copy, Debug)]
pub enum Scenario {
    FloatingDrawerOpensByDefaultOverPage,
    BackdropDismissAndHamburgerReopen,
    RouteSelectionUpdatesPageAndClosesDrawer,
    OptionsRightSideMovesFloatingDrawer,
    ThemeTogglePreservesSidebar,
}

pub async fn run_scenario<P: LiveSidebarPanel>(panel: &mut P, scenario: Scenario) {
    let mut steps = SidebarSteps::new(panel);
    match scenario {
        Scenario::FloatingDrawerOpensByDefaultOverPage => {
            steps.expect_visible("sidebar-sample-drawer").await;
            steps.expect_visible("sidebar-close").await;
            steps.expect_visible("sidebar-sales").await;
            steps.tap("sidebar-close").await;
            steps.expect_absent("sidebar-sample-drawer").await;
            steps.expect_visible("sidebar-toggle").await;
            steps.expect_visible("sidebar-current").await;
            steps.expect_visible("sidebar-content").await;
            steps.expect_visible("sidebar-summary-projects").await;
        }
        Scenario::BackdropDismissAndHamburgerReopen => {
            steps.expect_visible("sidebar-sample-drawer").await;
            steps.tap_backdrop().await;
            steps.expect_absent("sidebar-sample-drawer").await;
            steps.expect_visible("sidebar-toggle").await;
            steps.tap("sidebar-toggle").await;
            steps.expect_visible("sidebar-sample-drawer").await;
        }
        Scenario::RouteSelectionUpdatesPageAndClosesDrawer => {
            steps.expect_visible("sidebar-sample-drawer").await;
            steps.tap("sidebar-sales").await;
            steps.expect_absent("sidebar-sample-drawer").await;
            steps
                .expect_text("sidebar-current", "Sales and Marketing")
                .await;
        }
        Scenario::OptionsRightSideMovesFloatingDrawer => {
            steps.tap("sidebar-close").await;
            steps.expect_absent("sidebar-sample-drawer").await;
            steps.tap("sidebar-options").await;
            steps.tap("sidebar-right").await;
            steps.tap("sidebar-toggle").await;
            steps.expect_visible("sidebar-sample-drawer").await;
        }
        Scenario::ThemeTogglePreservesSidebar => {
            steps.tap("sidebar-close").await;
            steps.expect_absent("sidebar-sample-drawer").await;
            steps.toggle_theme().await;
            steps.expect_theme_dark(true).await;
            steps.expect_visible("sidebar-toggle").await;
            steps.expect_visible("sidebar-content").await;
            steps.toggle_theme().await;
            steps.expect_theme_dark(false).await;
        }
    }
}
