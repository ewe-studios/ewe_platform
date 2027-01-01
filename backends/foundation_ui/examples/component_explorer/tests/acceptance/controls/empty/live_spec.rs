//! Shared `Empty` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveEmptySpec, Step},
    live_protocol::{Check, Input, LiveEmptyPanel},
};

/// Enumerate shared live acceptance scenarios for the `Empty` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialSectionsAndLayout,
    DefaultCreateImportAndReset,
    DialogsAndRefreshNotification,
    SearchFilterAndClear,
    ThemeToggle,
}

/// Execute one shared `Empty` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveEmptyPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveEmptySpec::new(driver);
    match scenario {
        Scenario::InitialSectionsAndLayout => {
            spec.verify_all(&[
                Check::Text("panel-title", "Empty"),
                Check::Text(
                    "panel-description",
                    "Compose empty states with icons, avatars, actions, and custom content.",
                ),
                Check::Text("empty-default-title", "No projects yet"),
                Check::Visible("empty-create-project"),
                Check::Visible("empty-import-sample"),
                Check::Visible("empty-learn-more"),
                Check::Text("empty-outline-title", "Cloud storage is empty"),
                Check::Visible("empty-upload-files"),
                Check::Text("empty-background-title", "No notifications"),
                Check::Visible("empty-refresh"),
                Check::Text("empty-avatar-title", "Alex is offline"),
                Check::Visible("empty-leave-message"),
                Check::Text("empty-avatar-group-title", "No team members"),
                Check::Visible("empty-invite-members"),
                Check::Text("empty-search-empty-title", "No projects found"),
                Check::Visible("empty-clear-search"),
                Check::Absent("empty-project-row-0"),
                Check::Text("empty-custom-title", "Looking for a project?"),
                Check::Visible("empty-page-search"),
                Check::Visible("empty-read-docs"),
                Check::Text("empty-constrained-title", "还没有共享文件"),
                Check::Visible("empty-add-shared-file"),
                Check::Text("empty-minimal-title", "No recent activity"),
                Check::Absent("empty-minimal-content"),
                Check::Absent("empty-minimal-extra"),
            ])
            .await;
        }
        Scenario::DefaultCreateImportAndReset => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("empty-create-project"),
                    checks: &[
                        Check::Text("empty-default-project", "Untitled project"),
                        Check::Visible("empty-reset-example"),
                        Check::Absent("empty-create-project"),
                        Check::Absent("empty-import-sample"),
                        Check::Absent("empty-learn-more"),
                    ],
                },
                Step {
                    input: Input::Click("empty-reset-example"),
                    checks: &[
                        Check::Text("empty-default-title", "No projects yet"),
                        Check::Visible("empty-create-project"),
                        Check::Visible("empty-import-sample"),
                        Check::Visible("empty-learn-more"),
                    ],
                },
                Step {
                    input: Input::Click("empty-import-sample"),
                    checks: &[
                        Check::Text("empty-default-project", "Starter project"),
                        Check::Visible("empty-reset-example"),
                        Check::Absent("empty-create-project"),
                    ],
                },
                Step {
                    input: Input::Click("empty-reset-example"),
                    checks: &[
                        Check::Text("empty-default-title", "No projects yet"),
                        Check::Visible("empty-create-project"),
                    ],
                },
            ])
            .await;
        }
        Scenario::DialogsAndRefreshNotification => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("empty-upload-files"),
                    checks: &[
                        Check::Text("empty-dialog-title", "Upload files"),
                        Check::Visible("empty-dialog-close"),
                    ],
                },
                Step {
                    input: Input::Click("empty-dialog-close"),
                    checks: &[
                        Check::Absent("empty-dialog"),
                        Check::Text("empty-outline-title", "Cloud storage is empty"),
                    ],
                },
                Step {
                    input: Input::Click("empty-refresh"),
                    checks: &[
                        Check::Text("empty-refresh-notice-title", "No new notifications"),
                        Check::Visible("empty-refresh-notice-close"),
                    ],
                },
                Step {
                    input: Input::Click("empty-refresh-notice-close"),
                    checks: &[
                        Check::Absent("empty-refresh-notice-title"),
                        Check::Text("empty-background-title", "No notifications"),
                    ],
                },
                Step {
                    input: Input::Click("empty-leave-message"),
                    checks: &[
                        Check::Text("empty-dialog-title", "Message Alex"),
                        Check::Visible("empty-dialog-close"),
                    ],
                },
                Step {
                    input: Input::Click("empty-dialog-close"),
                    checks: &[
                        Check::Absent("empty-dialog"),
                        Check::Text("empty-avatar-title", "Alex is offline"),
                    ],
                },
                Step {
                    input: Input::Click("empty-invite-members"),
                    checks: &[
                        Check::Text("empty-dialog-title", "Invite members"),
                        Check::Visible("empty-dialog-close"),
                    ],
                },
                Step {
                    input: Input::Click("empty-dialog-close"),
                    checks: &[
                        Check::Absent("empty-dialog"),
                        Check::Text("empty-avatar-group-title", "No team members"),
                    ],
                },
                Step {
                    input: Input::Click("empty-add-shared-file"),
                    checks: &[
                        Check::Text("empty-dialog-title", "添加文件"),
                        Check::Visible("empty-dialog-close"),
                    ],
                },
                Step {
                    input: Input::Click("empty-dialog-close"),
                    checks: &[
                        Check::Absent("empty-dialog"),
                        Check::Text("empty-constrained-title", "还没有共享文件"),
                    ],
                },
            ])
            .await;
        }
        Scenario::SearchFilterAndClear => {
            spec.verify_all(&[
                Check::Text("empty-search-empty-title", "No projects found"),
                Check::Absent("empty-project-row-0"),
            ])
            .await;
            spec.run_steps(&[
                Step {
                    input: Input::Click("empty-clear-search"),
                    checks: &[
                        Check::Absent("empty-search-empty"),
                        Check::Text("empty-project-row-0-label", "Design system"),
                        Check::Text("empty-project-row-1-label", "Website"),
                        Check::Text("empty-project-row-2-label", "Mobile app"),
                    ],
                },
                Step {
                    input: Input::TypeInto("empty-search", "wEb"),
                    checks: &[
                        Check::Absent("empty-project-row-0"),
                        Check::Text("empty-project-row-1-label", "Website"),
                        Check::Absent("empty-project-row-2"),
                    ],
                },
                Step {
                    input: Input::TypeInto("empty-search", "Archive"),
                    checks: &[
                        Check::Text("empty-search-empty-title", "No projects found"),
                        Check::Absent("empty-project-row-1"),
                    ],
                },
                Step {
                    input: Input::Click("empty-search-clear"),
                    checks: &[
                        Check::Absent("empty-search-empty"),
                        Check::Text("empty-project-row-0-label", "Design system"),
                        Check::Text("empty-project-row-1-label", "Website"),
                        Check::Text("empty-project-row-2-label", "Mobile app"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ThemeToggle => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Visible("empty-default-title"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Visible("empty-default-title"),
                    ],
                },
            ])
            .await;
        }
    }
}
