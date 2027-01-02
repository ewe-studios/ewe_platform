//! Shared `StatusBar` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveStatusBarSpec, Step},
    live_protocol::{Check, Input, LiveStatusBarPanel},
};

/// Enumerate shared live acceptance scenarios for the `StatusBar` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialGallerySectionsRender,
    CommandClicksShowAndDismissNotices,
    PassiveItemsRemainInactive,
    ThemeTogglePreservesStatusBars,
}

/// Execute one shared `StatusBar` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveStatusBarPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveStatusBarSpec::new(driver);
    match scenario {
        Scenario::InitialGallerySectionsRender => {
            spec.verify_all(&[
                Check::Absent("status-bar-notice-title"),
                Check::Text("status-bar-editor-heading", "Editor"),
                Check::Visible("status-bar-editor-frame"),
                Check::Text("status-bar-branch-label", "main"),
                Check::Text("status-bar-ok-count", "0"),
                Check::Text("status-bar-info-count", "2"),
                Check::Text("status-bar-position", "Ln 12, Col 34"),
                Check::Text("status-bar-encoding", "UTF-8"),
                Check::Text("status-bar-language", "Rust"),
                Check::Text("status-bar-app-heading", "Application"),
                Check::Visible("status-bar-app-frame"),
                Check::Text("status-bar-connected-text", "Connected"),
                Check::Text("status-bar-sync-label", "Syncing…"),
                Check::Text("status-bar-saved-text", "All changes saved"),
                Check::Text("status-bar-notifications-label", "3"),
                Check::Text("status-bar-align-heading", "Alignment"),
                Check::Visible("status-bar-align-frame"),
                Check::Text("status-bar-align-1-center", "Center only → start-aligned"),
                Check::Text("status-bar-align-2-start", "Left"),
                Check::Text("status-bar-align-2-center", "Center → end (only left)"),
                Check::Text("status-bar-align-3-center", "Center → start (only right)"),
                Check::Text("status-bar-align-3-end", "Right"),
                Check::Text("status-bar-align-4-start", "Left"),
                Check::Text(
                    "status-bar-align-4-center",
                    "Center → centered (left + right)",
                ),
                Check::Text("status-bar-align-4-end", "Right"),
                Check::Text("status-bar-align-5-start", "Left"),
                Check::Text("status-bar-align-5-end", "Right"),
            ])
            .await;
        }
        Scenario::CommandClicksShowAndDismissNotices => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("status-bar-branch"),
                    checks: &[Check::Text("status-bar-notice-title", "Switch branch")],
                },
                Step {
                    input: Input::Click("status-bar-position"),
                    checks: &[Check::Text("status-bar-notice-title", "Go to Line/Column")],
                },
                Step {
                    input: Input::Click("status-bar-encoding"),
                    checks: &[Check::Text("status-bar-notice-title", "Select encoding")],
                },
                Step {
                    input: Input::Click("status-bar-language"),
                    checks: &[Check::Text("status-bar-notice-title", "Select language")],
                },
                Step {
                    input: Input::Click("status-bar-notifications"),
                    checks: &[Check::Text("status-bar-notice-title", "3 notifications")],
                },
                Step {
                    input: Input::Click("status-bar-notice-close"),
                    checks: &[Check::Absent("status-bar-notice-title")],
                },
            ])
            .await;
        }
        Scenario::PassiveItemsRemainInactive => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("status-bar-ok-metric"),
                    checks: &[
                        Check::Absent("status-bar-notice-title"),
                        Check::Text("status-bar-ok-count", "0"),
                    ],
                },
                Step {
                    input: Input::Click("status-bar-info-metric"),
                    checks: &[
                        Check::Absent("status-bar-notice-title"),
                        Check::Text("status-bar-info-count", "2"),
                    ],
                },
                Step {
                    input: Input::Click("status-bar-connected"),
                    checks: &[
                        Check::Absent("status-bar-notice-title"),
                        Check::Text("status-bar-connected-text", "Connected"),
                    ],
                },
                Step {
                    input: Input::Click("status-bar-syncing"),
                    checks: &[
                        Check::Absent("status-bar-notice-title"),
                        Check::Text("status-bar-sync-label", "Syncing…"),
                    ],
                },
                Step {
                    input: Input::Click("status-bar-saved"),
                    checks: &[
                        Check::Absent("status-bar-notice-title"),
                        Check::Text("status-bar-saved-text", "All changes saved"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesStatusBars => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Visible("status-bar-editor-frame"),
                        Check::Text("status-bar-branch-label", "main"),
                        Check::Visible("status-bar-app-frame"),
                        Check::Text("status-bar-sync-label", "Syncing…"),
                        Check::Visible("status-bar-align-frame"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Visible("status-bar-editor-frame"),
                        Check::Text("status-bar-branch-label", "main"),
                        Check::Visible("status-bar-app-frame"),
                        Check::Text("status-bar-sync-label", "Syncing…"),
                        Check::Visible("status-bar-align-frame"),
                    ],
                },
            ])
            .await;
        }
    }
}
