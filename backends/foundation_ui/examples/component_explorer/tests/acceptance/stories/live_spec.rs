//! Shared Explorer Stories acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveStoriesSpec, Step},
    live_protocol::{Check, Input, LiveStoriesPanel},
};

/// Enumerate shared live acceptance scenarios for Explorer Stories.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    SwitchToStoriesAndFilter,
    OrderAndSettingsStories,
    WorkspaceAndCollectionStories,
    InterruptAndMessageStories,
    LanguageAndVisualsStories,
}

/// Execute one shared Explorer Stories scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveStoriesPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveStoriesSpec::new(driver);
    match scenario {
        Scenario::SwitchToStoriesAndFilter => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("catalog-stories"),
                    checks: &[
                        Check::Text("catalog-section-title", "Stories"),
                        Check::Visible("story-search"),
                        Check::Visible("focused-command"),
                    ],
                },
                Step {
                    input: Input::FillText("story-search", "quantity"),
                    checks: &[
                        Check::Visible("quantity-range"),
                        Check::Absent("focused-command"),
                    ],
                },
                Step {
                    input: Input::FillText("story-search", "zzz-none"),
                    checks: &[Check::Text("no-matching-stories", "No matching stories")],
                },
                Step {
                    input: Input::FillText("story-search", ""),
                    checks: &[Check::Visible("focused-command")],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[Check::ThemeDark(true), Check::Visible("focused-command")],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[Check::ThemeDark(false), Check::Visible("focused-command")],
                },
            ])
            .await;
        }
        Scenario::OrderAndSettingsStories => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("catalog-stories"),
                    checks: &[Check::Text("catalog-section-title", "Stories")],
                },
                Step {
                    input: Input::Click("quantity-range"),
                    checks: &[
                        Check::Visible("order-quantity"),
                        Check::Text("order-receipt", "No order submitted"),
                        Check::Text("accepted-order-count", "Accepted orders: 0"),
                    ],
                },
                Step {
                    input: Input::SubmitText("order-quantity", "0"),
                    checks: &[
                        Check::Text("quantity-feedback", "Quantity must be between 1 and 2000."),
                        Check::Text("accepted-order-count", "Accepted orders: 0"),
                    ],
                },
                Step {
                    input: Input::SubmitText("order-quantity", "12"),
                    checks: &[
                        Check::Text("order-receipt", "Order quantity: 12"),
                        Check::Text("accepted-order-count", "Accepted orders: 1"),
                    ],
                },
                Step {
                    input: Input::Click("show-catalog"),
                    checks: &[Check::Text("catalog-section-title", "Stories")],
                },
                Step {
                    input: Input::Click("product-updates"),
                    checks: &[
                        Check::Visible("product-updates-switch"),
                        Check::Text("accepted-setting-changes", "Accepted changes: 0"),
                    ],
                },
                Step {
                    input: Input::Click("product-updates-switch"),
                    checks: &[Check::Text(
                        "accepted-setting-changes",
                        "Accepted changes: 1",
                    )],
                },
                Step {
                    input: Input::Click("reset-settings"),
                    checks: &[Check::Text(
                        "accepted-setting-changes",
                        "Accepted changes: 0",
                    )],
                },
                Step {
                    input: Input::Click("show-catalog"),
                    checks: &[Check::Text("catalog-section-title", "Stories")],
                },
            ])
            .await;
        }
        Scenario::WorkspaceAndCollectionStories => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("catalog-stories"),
                    checks: &[Check::Text("catalog-section-title", "Stories")],
                },
                Step {
                    input: Input::Click("workspace-return"),
                    checks: &[
                        Check::Visible("workspace-tab-photos"),
                        Check::Text("workspace-selections", "Tab changes: 0"),
                    ],
                },
                Step {
                    input: Input::Click("workspace-tab-photos"),
                    checks: &[Check::Text("workspace-selections", "Tab changes: 1")],
                },
                Step {
                    input: Input::Click("show-catalog"),
                    checks: &[Check::Text("catalog-section-title", "Stories")],
                },
                Step {
                    input: Input::Click("collection-long"),
                    checks: &[
                        Check::Text("collection-selection", "No row selected"),
                        Check::Visible("collection-row-50"),
                    ],
                },
                Step {
                    input: Input::Click("collection-row-50"),
                    checks: &[Check::Text("collection-selection", "Selected: Row 50")],
                },
                Step {
                    input: Input::Click("collection-first"),
                    checks: &[
                        Check::Visible("collection-row-1"),
                        Check::Text("collection-selection", "Selected: Row 50"),
                    ],
                },
                Step {
                    input: Input::Click("collection-reveal"),
                    checks: &[Check::Visible("collection-row-50")],
                },
                Step {
                    input: Input::Click("collection-move"),
                    checks: &[Check::Text("collection-selection", "Selected: Row 51")],
                },
                Step {
                    input: Input::Click("show-catalog"),
                    checks: &[Check::Text("catalog-section-title", "Stories")],
                },
            ])
            .await;
        }
        Scenario::InterruptAndMessageStories => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("catalog-stories"),
                    checks: &[Check::Text("catalog-section-title", "Stories")],
                },
                Step {
                    input: Input::Click("interrupt-cancel-task"),
                    checks: &[
                        Check::Text("interrupt-status", "Task in progress"),
                        Check::Text("interrupt-announcements", "Task reports: 0"),
                        Check::Absent("interrupt-dialog"),
                    ],
                },
                Step {
                    input: Input::Click("interrupt-open"),
                    checks: &[Check::Visible("interrupt-dialog")],
                },
                Step {
                    input: Input::Click("interrupt-cancel-task"),
                    checks: &[
                        Check::Absent("interrupt-dialog"),
                        Check::Text("interrupt-status", "Task cancelled"),
                        Check::Text("interrupt-announcements", "Task reports: 1"),
                    ],
                },
                Step {
                    input: Input::Click("show-catalog"),
                    checks: &[Check::Text("catalog-section-title", "Stories")],
                },
                Step {
                    input: Input::Click("message-retry"),
                    checks: &[
                        Check::Text("message-attachment-status", "Attachment failed"),
                        Check::Text("message-retries", "Retries accepted: 0"),
                    ],
                },
                Step {
                    input: Input::Click("message-retry-attachment"),
                    checks: &[
                        Check::Text("message-attachment-status", "One file attached"),
                        Check::Text("message-retries", "Retries accepted: 1"),
                        Check::Text("message-successes", "Attachments completed: 1"),
                    ],
                },
                Step {
                    input: Input::Click("show-catalog"),
                    checks: &[Check::Text("catalog-section-title", "Stories")],
                },
            ])
            .await;
        }
        Scenario::LanguageAndVisualsStories => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("catalog-stories"),
                    checks: &[Check::Text("catalog-section-title", "Stories")],
                },
                Step {
                    input: Input::Click("focused-command"),
                    checks: &[
                        Check::Text("file-command", "File"),
                        Check::Text("next-file", "Notes"),
                    ],
                },
                Step {
                    input: Input::Click("file-command"),
                    checks: &[Check::Text("file-menu-count", "File menu opens: 1")],
                },
                Step {
                    input: Input::Click("refresh-file-list"),
                    checks: &[Check::Text("next-file", "Archive")],
                },
                Step {
                    input: Input::Click("language-fr"),
                    checks: &[Check::Text("file-command", "Fichier")],
                },
                Step {
                    input: Input::Click("language-en"),
                    checks: &[Check::Text("file-command", "File")],
                },
                Step {
                    input: Input::Click("show-catalog"),
                    checks: &[Check::Text("catalog-section-title", "Stories")],
                },
                Step {
                    input: Input::Click("visual-next-image"),
                    checks: &[
                        Check::Text("visual-position", "Image 1 of 3"),
                        Check::Text(
                            "visual-description",
                            "Visits by day. Monday 4, Tuesday 7, Wednesday 5.",
                        ),
                    ],
                },
                Step {
                    input: Input::Click("visual-change"),
                    checks: &[Check::Text(
                        "visual-description",
                        "Visits by day. Monday 4, Tuesday 9, Wednesday 5.",
                    )],
                },
                Step {
                    input: Input::Click("visual-next"),
                    checks: &[Check::Text("visual-position", "Image 2 of 3")],
                },
                Step {
                    input: Input::Click("visual-previous"),
                    checks: &[Check::Text("visual-position", "Image 1 of 3")],
                },
                Step {
                    input: Input::Click("show-catalog"),
                    checks: &[Check::Text("catalog-section-title", "Stories")],
                },
            ])
            .await;
        }
    }
}
