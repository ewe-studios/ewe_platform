//! Define the shared live `Alert` acceptance scenarios covering every card and variant.

use super::{
    live_dsl::{LiveAlertSpec, Step},
    live_protocol::{Check, Input, LiveAlertPanel, SectionCard, SizeOption},
};

const VISIBLE_ELEMENTS: [&str; 16] = [
    "alert-workspace-frame",
    "alert-workspace-icon",
    "alert-maintenance-frame",
    "alert-maintenance-icon",
    "alert-maintenance-dismiss",
    "alert-transfer-frame",
    "alert-transfer-icon",
    "alert-recovery-frame",
    "alert-recovery-icon",
    "alert-payment-frame",
    "alert-payment-icon",
    "alert-reporting-frame",
    "alert-reporting-icon",
    "alert-reporting-dismiss",
    "alert-overlap-frame",
    "alert-overlap-icon",
];

const EXPECTED_TEXTS: [(&str, &str); 25] = [
    ("alert-workspace-title", "Workspace settings saved"),
    (
        "alert-workspace-message",
        "Your workspace is ready for the team.",
    ),
    ("alert-members", "12 members"),
    ("alert-members-access", "have access"),
    ("alert-billing", "Billing remains with the workspace owner"),
    ("alert-maintenance-title", "Scheduled maintenance"),
    (
        "alert-maintenance-message",
        "Maintenance starts Friday at 22:00 UTC.",
    ),
    ("alert-maintenance-dismiss", "Close"),
    ("alert-transfer-title", "Transfer submitted"),
    (
        "alert-transfer-message",
        "The transfer is queued and usually settles within one business day.",
    ),
    (
        "alert-recovery-message",
        "Two teammates still use recovery codes generated more than a year ago.\nAsk them to generate a fresh set in Security settings.",
    ),
    ("alert-payment-title", "Unable to process your payment."),
    (
        "alert-payment-message",
        "Please verify your billing information and try again.",
    ),
    ("alert-card", "Check your card details"),
    ("alert-funds", "Ensure sufficient funds"),
    ("alert-address", "Verify billing address"),
    (
        "alert-reporting-message",
        "Reporting is read-only while the nightly ledger closes.",
    ),
    ("alert-reporting-dismiss", "Close"),
    (
        "alert-update-message",
        "A new desktop update will install after you restart.",
    ),
    (
        "alert-import-message",
        "All 1,284 records finished importing.",
    ),
    (
        "alert-expiry-message",
        "Your API key expires in 6 days. Rotate it before August 19.",
    ),
    (
        "alert-disconnected-message",
        "Live updates are disconnected. Changes may be delayed.",
    ),
    ("alert-overlap-title", "Two events overlap by 30 minutes"),
    (
        "alert-overlap-message",
        "The quarterly planning review overlaps with the APAC operations call. Move one event or invite another owner before sending the agenda.",
    ),
    ("alert-size", "Size: Medium"),
];

const DEFAULT_SIZES: &[(&str, bool)] = &[
    ("XSmall", false),
    ("Small", false),
    ("Medium", true),
    ("Large", false),
];

const LARGE_SIZES: &[(&str, bool)] = &[
    ("XSmall", false),
    ("Small", false),
    ("Medium", false),
    ("Large", true),
];

pub(super) const TOOLBAR_SIZES_FLOW: &[Step] = &[
    Step {
        input: Input::OpenSizes,
        checks: &[Check::SizesMenu(DEFAULT_SIZES)],
    },
    Step {
        input: Input::ChooseSize(SizeOption::XSmall),
        checks: &[
            Check::SizeMenuClosed,
            Check::SizeLabel(SizeOption::XSmall.toolbar_label()),
            Check::ElementVisible("alert-workspace-frame"),
            Check::ElementVisible("alert-reporting-frame"),
        ],
    },
    Step {
        input: Input::OpenSizes,
        checks: &[],
    },
    Step {
        input: Input::ChooseSize(SizeOption::Small),
        checks: &[
            Check::SizeMenuClosed,
            Check::SizeLabel(SizeOption::Small.toolbar_label()),
        ],
    },
    Step {
        input: Input::OpenSizes,
        checks: &[],
    },
    Step {
        input: Input::ChooseSize(SizeOption::Large),
        checks: &[
            Check::SizeMenuClosed,
            Check::SizeLabel(SizeOption::Large.toolbar_label()),
        ],
    },
    Step {
        input: Input::OpenSizes,
        checks: &[Check::SizesMenu(LARGE_SIZES)],
    },
    Step {
        input: Input::ChooseSize(SizeOption::Medium),
        checks: &[
            Check::SizeMenuClosed,
            Check::SizeLabel(SizeOption::Medium.toolbar_label()),
            Check::ElementVisible("alert-workspace-frame"),
            Check::ElementVisible("alert-reporting-frame"),
        ],
    },
];

pub(super) const DISMISS_BEHAVIOR_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("alert-maintenance-dismiss"),
        checks: &[
            Check::ElementPresent("alert-maintenance-frame", true),
            Check::TextEquals("alert-maintenance-title", "Scheduled maintenance"),
            Check::ElementPresent("alert-reporting-frame", true),
        ],
    },
    Step {
        input: Input::Tap("alert-reporting-dismiss"),
        checks: &[
            Check::ElementPresent("alert-reporting-frame", false),
            Check::ElementPresent("alert-reporting-message", false),
            Check::ElementPresent("alert-reporting-dismiss", false),
            Check::ElementVisible("alert-update-frame"),
            Check::ElementVisible("alert-import-frame"),
            Check::ElementVisible("alert-expiry-frame"),
            Check::ElementVisible("alert-disconnected-frame"),
        ],
    },
    Step {
        input: Input::Tap("alert-maintenance-dismiss"),
        checks: &[
            Check::ElementPresent("alert-maintenance-frame", true),
            Check::ElementPresent("alert-reporting-frame", false),
        ],
    },
];

pub(super) const THEME_TOGGLE_FLOW: &[Step] = &[
    Step {
        input: Input::Observe,
        checks: &[Check::IsDark(false)],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(true), Check::Title("Alert")],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(false), Check::Title("Alert")],
    },
];

pub(super) async fn run_all_cards_and_variants<D: LiveAlertPanel>(driver: &mut D) {
    let mut spec = LiveAlertSpec::new(driver);
    spec.perform(Input::Observe).await;
    spec.verify_check(Check::Title("Alert")).await;
    spec.verify_check(Check::Description(
        "Communicate important status changes without interrupting the user's workflow.",
    ))
    .await;
    spec.verify_check(Check::SizeLabel("Size: Medium")).await;
    spec.verify_check(Check::SizeMenuClosed).await;

    for section in SectionCard::ALL {
        let (heading_id, heading_text) = section.heading();
        let (desc_id, desc_text) = section.description();
        spec.verify_check(Check::TextEquals(heading_id, heading_text))
            .await;
        spec.verify_check(Check::TextEquals(desc_id, desc_text))
            .await;
        spec.verify_check(Check::ElementVisible(section.frame_id()))
            .await;
    }

    for id in VISIBLE_ELEMENTS {
        spec.verify_check(Check::ElementVisible(id)).await;
    }

    for (id, expected) in EXPECTED_TEXTS {
        spec.verify_check(Check::TextEquals(id, expected)).await;
    }
}

pub(super) async fn run_toolbar_sizes<D: LiveAlertPanel>(driver: &mut D) {
    LiveAlertSpec::new(driver)
        .run_steps(TOOLBAR_SIZES_FLOW)
        .await;
}

pub(super) async fn run_dismiss_behavior<D: LiveAlertPanel>(driver: &mut D) {
    LiveAlertSpec::new(driver)
        .run_steps(DISMISS_BEHAVIOR_FLOW)
        .await;
}

pub(super) async fn run_theme_toggle<D: LiveAlertPanel>(driver: &mut D) {
    LiveAlertSpec::new(driver)
        .run_steps(THEME_TOGGLE_FLOW)
        .await;
}

/// Enumerate every shared live `Alert` acceptance scenario.
#[derive(Clone, Copy, Debug)]
pub(super) enum Scenario {
    AllCardsAndVariants,
    ToolbarSizes,
    DismissBehavior,
    ThemeToggle,
}

/// Execute one shared `Alert` scenario on `driver`.
pub(super) async fn run_scenario<D: LiveAlertPanel>(driver: &mut D, scenario: Scenario) {
    match scenario {
        Scenario::AllCardsAndVariants => run_all_cards_and_variants(driver).await,
        Scenario::ToolbarSizes => run_toolbar_sizes(driver).await,
        Scenario::DismissBehavior => run_dismiss_behavior(driver).await,
        Scenario::ThemeToggle => run_theme_toggle(driver).await,
    }
}
