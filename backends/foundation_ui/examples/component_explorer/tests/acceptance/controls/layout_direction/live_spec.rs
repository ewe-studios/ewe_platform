//! Shared `LayoutDirection` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveLayoutDirectionSpec, Step},
    live_protocol::{Check, Input, LiveLayoutDirectionPanel},
};

/// Enumerate shared live acceptance scenarios for the `LayoutDirection` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialDirectionAndArabicFormRender,
    ToggleDirectionToRtlAndBackToLtr,
    ArabicFormControlsWorkAcrossDirectionToggle,
    ThemeTogglePreservesLayoutDirection,
}

/// Execute one shared `LayoutDirection` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveLayoutDirectionPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveLayoutDirectionSpec::new(driver);
    match scenario {
        Scenario::InitialDirectionAndArabicFormRender => {
            spec.verify_all(&[
                Check::Text("layout-direction-heading", "Direction"),
                Check::Visible("layout-direction-direction-frame"),
                Check::Text("layout-direction-status", "Left to right"),
                Check::Text("layout-direction-flip", "Switch to Right to Left"),
                Check::Text("layout-direction-form-heading", "Arabic Form"),
                Check::Visible("layout-direction-form-frame"),
                Check::Text("layout-direction-tab-account", "الحساب"),
                Check::Text("layout-direction-tab-profile", "الملف الشخصي"),
                Check::Text("layout-direction-tab-settings", "الإعدادات"),
                Check::Text("layout-direction-name-label", "الاسم"),
                Check::Text("layout-direction-notifications-label", "الإشعارات"),
                Check::Text("layout-direction-volume-label", "مستوى الصوت"),
                Check::Text("layout-direction-save", "حفظ"),
                Check::Text("layout-direction-cancel", "إلغاء"),
                Check::Text("layout-direction-next", "التالي"),
            ])
            .await;
        }
        Scenario::ToggleDirectionToRtlAndBackToLtr => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("layout-direction-flip"),
                    checks: &[
                        Check::Text("layout-direction-status", "Right to left"),
                        Check::Text("layout-direction-flip", "Switch to Left to Right"),
                        Check::Visible("layout-direction-form-frame"),
                    ],
                },
                Step {
                    input: Input::Click("layout-direction-flip"),
                    checks: &[
                        Check::Text("layout-direction-status", "Left to right"),
                        Check::Text("layout-direction-flip", "Switch to Right to Left"),
                        Check::Visible("layout-direction-form-frame"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ArabicFormControlsWorkAcrossDirectionToggle => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("layout-direction-tab-settings"),
                    checks: &[Check::Text("layout-direction-tab-settings", "الإعدادات")],
                },
                Step {
                    input: Input::Click("layout-direction-remember"),
                    checks: &[Check::Visible("layout-direction-remember")],
                },
                Step {
                    input: Input::Click("layout-direction-notifications"),
                    checks: &[Check::Visible("layout-direction-notifications")],
                },
                Step {
                    input: Input::Click("layout-direction-flip"),
                    checks: &[
                        Check::Text("layout-direction-status", "Right to left"),
                        Check::Visible("layout-direction-save"),
                        Check::Visible("layout-direction-cancel"),
                    ],
                },
                Step {
                    input: Input::Click("layout-direction-flip"),
                    checks: &[
                        Check::Text("layout-direction-status", "Left to right"),
                        Check::Visible("layout-direction-save"),
                        Check::Visible("layout-direction-cancel"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesLayoutDirection => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Visible("layout-direction-direction-frame"),
                        Check::Text("layout-direction-status", "Left to right"),
                        Check::Visible("layout-direction-form-frame"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Visible("layout-direction-direction-frame"),
                        Check::Text("layout-direction-status", "Left to right"),
                        Check::Visible("layout-direction-form-frame"),
                    ],
                },
            ])
            .await;
        }
    }
}
