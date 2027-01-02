//! Shared `Settings` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveSettingsSpec, Step},
    live_protocol::{Check, Input, LiveSettingsPanel},
};

/// Enumerate shared live acceptance scenarios for the `Settings` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialGallerySectionsRender,
    NavigationSearchAndRevealFlow,
    DensityChangeAndResetAll,
    ThemeTogglePreservesSettingsSections,
}

/// Execute one shared `Settings` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveSettingsPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveSettingsSpec::new(driver);
    match scenario {
        Scenario::InitialGallerySectionsRender => {
            spec.verify_all(&[
                Check::Visible("settings-toolbar"),
                Check::Text("settings-showing-status", "Showing: General"),
                Check::Text("settings-page-title", "General"),
                Check::Visible("settings-nav-general"),
                Check::Visible("settings-nav-software-update"),
                Check::Visible("settings-nav-about"),
                Check::Visible("settings-group-appearance"),
                Check::Visible("settings-group-font"),
                Check::Visible("settings-group-other"),
                Check::Absent("settings-reset-all"),
            ])
            .await;
        }
        Scenario::NavigationSearchAndRevealFlow => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("settings-nav-software-update"),
                    checks: &[
                        Check::Text("settings-page-title", "Software Update"),
                        Check::Text("settings-showing-status", "Showing: Software Update"),
                        Check::Visible("settings-group-updates"),
                    ],
                },
                Step {
                    input: Input::Click("settings-open-general-font"),
                    checks: &[
                        Check::Text("settings-page-title", "General"),
                        Check::Visible("settings-group-font"),
                        Check::Visible("settings-font-footer"),
                    ],
                },
                Step {
                    input: Input::Click("settings-reveal-auto-update"),
                    checks: &[
                        Check::Text("settings-page-title", "Software Update"),
                        Check::Visible("settings-row-updates-auto-update"),
                    ],
                },
                Step {
                    input: Input::Click("settings-nav-about"),
                    checks: &[
                        Check::Text("settings-page-title", "About"),
                        Check::Text("settings-about-name", "GPUI Component"),
                        Check::Visible("settings-group-links"),
                    ],
                },
                Step {
                    input: Input::Type("settings-search", "update"),
                    checks: &[
                        Check::Text("settings-page-title", "Software Update"),
                        Check::Visible("settings-row-updates-auto-update"),
                    ],
                },
            ])
            .await;
        }
        Scenario::DensityChangeAndResetAll => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("settings-density-compact"),
                    checks: &[
                        Check::Visible("settings-reset-all"),
                        Check::Visible("settings-density-reset"),
                    ],
                },
                Step {
                    input: Input::Click("settings-reset-all"),
                    checks: &[
                        Check::Absent("settings-reset-all"),
                        Check::Absent("settings-density-reset"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesSettingsSections => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Visible("settings-group-appearance"),
                        Check::Visible("settings-group-font"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Visible("settings-group-appearance"),
                        Check::Visible("settings-group-font"),
                    ],
                },
            ])
            .await;
        }
    }
}
