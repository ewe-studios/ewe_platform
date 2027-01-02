//! Shared `Collapsible` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveCollapsibleSpec, Step},
    live_protocol::{Check, Input, LiveCollapsiblePanel},
};

/// Enumerate shared live acceptance scenarios for the `Collapsible` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    AllSectionsAndInitialDisclosuresRender,
    BasicFaqAndBottomTriggersToggle,
    SettingsCheckboxesAndRowActionsToggle,
    NestedTreeAndProfilePreserveState,
    ThemeTogglePreservesDisclosures,
}

const INITIAL_CHECKS: &[Check] = &[
    Check::Text("panel-title", "Collapsible"),
    Check::Text(
        "panel-description",
        "An interactive element that expands/collapses.",
    ),
    Check::Text("collapsible-basic-heading", "Basic"),
    Check::Visible("collapsible-basic-frame"),
    Check::Text("collapsible-order-title", "Order #4189"),
    Check::Text("collapsible-status", "Status"),
    Check::Text("collapsible-shipped", "Shipped"),
    Check::Absent("collapsible-address"),
    Check::Text("collapsible-row-trigger-heading", "Row trigger"),
    Check::Visible("collapsible-row-trigger-frame"),
    Check::Text("collapsible-question", "How do I reset my password?"),
    Check::Absent("collapsible-answer"),
    Check::Text("collapsible-bottom-trigger-heading", "Bottom trigger"),
    Check::Visible("collapsible-bottom-trigger-frame"),
    Check::Text("collapsible-cycle", "3 days remaining in cycle"),
    Check::Text("collapsible-spent", "$18.08 / $20"),
    Check::Absent("collapsible-requests"),
    Check::Text("collapsible-settings-heading", "Settings"),
    Check::Visible("collapsible-settings-frame"),
    Check::Text("collapsible-settings-label", "Notification settings"),
    Check::Checked("collapsible-push", true),
    Check::Checked("collapsible-email", false),
    Check::Checked("collapsible-sms", false),
    Check::Text("collapsible-row-actions-heading", "Row actions"),
    Check::Visible("collapsible-row-actions-frame"),
    Check::Text("collapsible-api-label", "API Keys"),
    Check::Text("collapsible-production", "Production"),
    Check::Text("collapsible-development", "Development"),
    Check::Text("collapsible-staging", "Staging"),
    Check::Text("collapsible-nested-heading", "Nested"),
    Check::Visible("collapsible-nested-frame"),
    Check::Text("collapsible-components-label", "components"),
    Check::Text("collapsible-ui-label", "ui"),
    Check::Text("collapsible-login-label", "login_form.rs"),
    Check::Text("collapsible-main-label", "main.rs"),
    Check::Absent("collapsible-button-label"),
    Check::Text("collapsible-profile-heading", "Profile"),
    Check::Visible("collapsible-profile-frame"),
    Check::Text("collapsible-handle", "@huacnlee"),
    Check::Text("collapsible-activity-value", "2 hours ago"),
    Check::Text("collapsible-location-value", "Hong Kong"),
];

const BASIC_FAQ_AND_BOTTOM_STEPS: &[Step] = &[
    Step {
        input: Input::Click("collapsible-order"),
        checks: &[
            Check::Text("collapsible-status", "Status"),
            Check::Text("collapsible-shipped", "Shipped"),
            Check::Text("collapsible-shipping", "Shipping address"),
            Check::Text("collapsible-address", "100 Market St, San Francisco"),
            Check::Text("collapsible-quantity", "2x Studio Headphones"),
        ],
    },
    Step {
        input: Input::Click("collapsible-order"),
        checks: &[
            Check::Text("collapsible-shipped", "Shipped"),
            Check::Absent("collapsible-address"),
        ],
    },
    Step {
        input: Input::Click("collapsible-faq"),
        checks: &[Check::Text(
            "collapsible-answer",
            "Click the Forgot Password link on the sign in page, and we will send you an email with instructions to create a new one.",
        )],
    },
    Step {
        input: Input::Click("collapsible-faq"),
        checks: &[Check::Absent("collapsible-answer")],
    },
    Step {
        input: Input::Click("collapsible-toggle-usage"),
        checks: &[
            Check::Text("collapsible-requests", "Requests"),
            Check::Text("collapsible-requests-cost", "$210.84"),
            Check::Text("collapsible-storage", "Storage"),
            Check::Text("collapsible-storage-cost", "$20.45"),
        ],
    },
    Step {
        input: Input::Click("collapsible-billing"),
        checks: &[Check::Text("collapsible-requests", "Requests")],
    },
    Step {
        input: Input::Click("collapsible-toggle-usage"),
        checks: &[
            Check::Text("collapsible-spent", "$18.08 / $20"),
            Check::Absent("collapsible-requests"),
        ],
    },
];

const SETTINGS_AND_ACTIONS_STEPS: &[Step] = &[
    Step {
        input: Input::Click("collapsible-email"),
        checks: &[
            Check::Checked("collapsible-push", true),
            Check::Checked("collapsible-email", true),
            Check::Checked("collapsible-sms", false),
        ],
    },
    Step {
        input: Input::Click("collapsible-settings"),
        checks: &[
            Check::Absent("collapsible-push"),
            Check::Absent("collapsible-email"),
            Check::Absent("collapsible-sms"),
        ],
    },
    Step {
        input: Input::Click("collapsible-settings"),
        checks: &[
            Check::Checked("collapsible-push", true),
            Check::Checked("collapsible-email", true),
            Check::Checked("collapsible-sms", false),
        ],
    },
    Step {
        input: Input::Click("collapsible-api-keys"),
        checks: &[Check::Absent("collapsible-production")],
    },
    Step {
        input: Input::Click("collapsible-add-key"),
        checks: &[Check::Absent("collapsible-production")],
    },
    Step {
        input: Input::Click("collapsible-api-keys"),
        checks: &[
            Check::Text("collapsible-production", "Production"),
            Check::Text("collapsible-development", "Development"),
            Check::Text("collapsible-staging", "Staging"),
        ],
    },
];

const NESTED_AND_PROFILE_STEPS: &[Step] = &[
    Step {
        input: Input::Click("collapsible-ui"),
        checks: &[
            Check::Text("collapsible-button-label", "button.rs"),
            Check::Text("collapsible-card-label", "card.rs"),
            Check::Text("collapsible-dialog-label", "dialog.rs"),
        ],
    },
    Step {
        input: Input::Click("collapsible-components"),
        checks: &[
            Check::Absent("collapsible-ui-label"),
            Check::Absent("collapsible-button-label"),
            Check::Text("collapsible-main-label", "main.rs"),
        ],
    },
    Step {
        input: Input::Click("collapsible-components"),
        checks: &[
            Check::Text("collapsible-ui-label", "ui"),
            Check::Text("collapsible-button-label", "button.rs"),
            Check::Text("collapsible-dialog-label", "dialog.rs"),
        ],
    },
    Step {
        input: Input::Click("collapsible-profile"),
        checks: &[
            Check::Text("collapsible-handle", "@huacnlee"),
            Check::Absent("collapsible-location-value"),
        ],
    },
    Step {
        input: Input::Click("collapsible-profile"),
        checks: &[
            Check::Text("collapsible-activity-value", "2 hours ago"),
            Check::Text("collapsible-online-value", "Today, 9:00 AM"),
            Check::Text("collapsible-location-value", "Hong Kong"),
        ],
    },
];

const THEME_STEPS: &[Step] = &[
    Step {
        input: Input::Click("collapsible-order"),
        checks: &[Check::Text(
            "collapsible-address",
            "100 Market St, San Francisco",
        )],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[
            Check::ThemeDark(true),
            Check::Text("panel-title", "Collapsible"),
            Check::Visible("collapsible-basic-frame"),
            Check::Text("collapsible-address", "100 Market St, San Francisco"),
        ],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[
            Check::ThemeDark(false),
            Check::Text("panel-title", "Collapsible"),
            Check::Visible("collapsible-basic-frame"),
            Check::Text("collapsible-address", "100 Market St, San Francisco"),
        ],
    },
];

/// Execute one shared `Collapsible` scenario against any live host driver.
pub(super) async fn run_scenario<D: LiveCollapsiblePanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveCollapsibleSpec::new(driver);
    match scenario {
        Scenario::AllSectionsAndInitialDisclosuresRender => spec.verify_all(INITIAL_CHECKS).await,
        Scenario::BasicFaqAndBottomTriggersToggle => {
            spec.run_steps(BASIC_FAQ_AND_BOTTOM_STEPS).await;
        }
        Scenario::SettingsCheckboxesAndRowActionsToggle => {
            spec.run_steps(SETTINGS_AND_ACTIONS_STEPS).await;
        }
        Scenario::NestedTreeAndProfilePreserveState => {
            spec.run_steps(NESTED_AND_PROFILE_STEPS).await;
        }
        Scenario::ThemeTogglePreservesDisclosures => spec.run_steps(THEME_STEPS).await,
    }
}
