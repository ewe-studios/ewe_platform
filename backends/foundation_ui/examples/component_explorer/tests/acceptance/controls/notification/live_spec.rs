//! Define shared live `Notification` acceptance scenarios for all cards and variants.

use super::{
    live_dsl::{LiveNotificationSpec, Step},
    live_protocol::{
        Check, Input, LiveNotificationPanel, MaxItemsOption, PlacementOption, SectionCard,
    },
};

const TRIGGER_TEXTS: [(&str, &str); 23] = [
    ("notif-placement-btn", "Placement: TopRight"),
    ("notif-max-btn", "Max items: 10"),
    ("notif-default", "Show Notification"),
    ("notif-type-info", "Info"),
    ("notif-type-success", "Success"),
    ("notif-type-warning", "Warning"),
    ("notif-type-error", "Error"),
    ("notif-titled-info", "Info"),
    ("notif-titled-success", "Success"),
    ("notif-titled-warning", "Warning"),
    ("notif-titled-error", "Error"),
    ("notif-unique", "Unique Notification"),
    ("notif-keyed-a", "A Notification"),
    ("notif-keyed-b", "B Notification"),
    ("notif-action", "Notification with Title"),
    ("notif-lifecycle", "Click vs Close"),
    ("notif-override-top-left", "TopLeft"),
    ("notif-override-bottom-right", "BottomRight"),
    ("notif-sys-only", "System only"),
    ("notif-sys-both", "In-app and system"),
    ("notif-custom", "Show Custom Notification"),
    ("notif-manual-show", "Show"),
    ("notif-manual-dismiss-all", "Dismiss All"),
];

const DEFAULT_PLACEMENTS: &[(&str, bool)] = &[
    ("TopLeft", false),
    ("TopCenter", false),
    ("TopRight", true),
    ("LeftCenter", false),
    ("RightCenter", false),
    ("BottomLeft", false),
    ("BottomCenter", false),
    ("BottomRight", false),
];

const DEFAULT_MAX_ITEMS: &[(&str, bool)] = &[
    ("1", false),
    ("2", false),
    ("3", false),
    ("5", false),
    ("10", true),
];

const LIMIT_TWO_MAX_ITEMS: &[(&str, bool)] = &[
    ("1", false),
    ("2", true),
    ("3", false),
    ("5", false),
    ("10", false),
];

pub(super) const THEME_TOGGLE_FLOW: &[Step] = &[
    Step {
        input: Input::Observe,
        checks: &[Check::IsDark(false)],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(true), Check::Title("Notification")],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(false), Check::Title("Notification")],
    },
];

pub(super) async fn run_all_cards_and_variants<D: LiveNotificationPanel>(driver: &mut D) {
    let mut spec = LiveNotificationSpec::new(driver);
    spec.perform(Input::Observe).await;
    spec.verify_check(Check::Title("Notification")).await;
    spec.verify_check(Check::Description(
        "Show transient feedback without interrupting the current task.",
    ))
    .await;
    spec.verify_check(Check::PlacementLabel("Placement: TopRight"))
        .await;
    spec.verify_check(Check::MaxItemsLabel("Max items: 10"))
        .await;
    spec.verify_check(Check::MenusClosed).await;
    spec.verify_check(Check::ElementPresent("notif-stack-root-top-right", false))
        .await;

    for section in SectionCard::ALL {
        let _ = section.index();
        let (heading_id, heading_text) = section.heading();
        let (caption_id, caption_text) = section.caption();
        spec.verify_check(Check::TextEquals(heading_id, heading_text))
            .await;
        spec.verify_check(Check::TextEquals(caption_id, caption_text))
            .await;
        spec.verify_check(Check::ElementVisible(section.frame_id()))
            .await;
    }

    for id in [
        "notif-override-top-center",
        "notif-override-top-right",
        "notif-override-left-center",
        "notif-override-right-center",
        "notif-override-bottom-left",
        "notif-override-bottom-center",
    ] {
        spec.verify_check(Check::ElementVisible(id)).await;
    }

    for (id, expected) in TRIGGER_TEXTS {
        spec.verify_check(Check::TextEquals(id, expected)).await;
    }
}

#[allow(clippy::too_many_lines)]
pub(super) async fn run_default_and_semantic_types<D: LiveNotificationPanel>(driver: &mut D) {
    let mut spec = LiveNotificationSpec::new(driver);
    spec.run_steps(&[
        Step {
            input: Input::Tap("notif-default"),
            checks: &[
                Check::ElementVisible("notif-default-1"),
                Check::TextEquals("notif-default-1-message", "This is a notification."),
                Check::ElementPresent("notif-default-1-title", false),
                Check::ElementPresent("notif-default-1-icon", false),
                Check::ElementHiddenFromDisplay("notif-default-1-expire"),
            ],
        },
        Step {
            input: Input::DismissCard("notif-default-1", "notif-default-1-close"),
            checks: &[Check::ElementPresent("notif-default-1", false)],
        },
    ])
    .await;

    for (btn, card_id, msg_id, icon_id, title_id, msg) in [
        (
            "notif-type-info",
            "notif-info-2",
            "notif-info-2-message",
            "notif-info-2-icon",
            "notif-info-2-title",
            "You have been saved file successfully.",
        ),
        (
            "notif-type-success",
            "notif-success-3",
            "notif-success-3-message",
            "notif-success-3-icon",
            "notif-success-3-title",
            "We have received your payment successfully.",
        ),
        (
            "notif-type-warning",
            "notif-warning-4",
            "notif-warning-4-message",
            "notif-warning-4-icon",
            "notif-warning-4-title",
            "The network is not stable, please check your connection.",
        ),
        (
            "notif-type-error",
            "notif-error-5",
            "notif-error-5-message",
            "notif-error-5-icon",
            "notif-error-5-title",
            "There have some error occurred. Please try again later.",
        ),
    ] {
        spec.perform(Input::Tap(btn)).await;
        spec.verify_check(Check::ElementVisible(card_id)).await;
        spec.verify_check(Check::TextEquals(msg_id, msg)).await;
        spec.verify_check(Check::ElementVisible(icon_id)).await;
        spec.verify_check(Check::ElementPresent(title_id, false))
            .await;
        let close_id = match card_id {
            "notif-info-2" => "notif-info-2-close",
            "notif-success-3" => "notif-success-3-close",
            "notif-warning-4" => "notif-warning-4-close",
            _ => "notif-error-5-close",
        };
        spec.perform(Input::DismissCard(card_id, close_id)).await;
        spec.verify_check(Check::ElementPresent(card_id, false))
            .await;
    }

    for (btn, card_id, title_id, msg_id, icon_id, close_id, title, msg) in [
        (
            "notif-titled-info",
            "notif-t-info-6",
            "notif-t-info-6-title",
            "notif-t-info-6-message",
            "notif-t-info-6-icon",
            "notif-t-info-6-close",
            "All changes saved",
            "Your changes have been saved to the cloud and will sync across all of your devices.",
        ),
        (
            "notif-titled-success",
            "notif-t-success-7",
            "notif-t-success-7-title",
            "notif-t-success-7-message",
            "notif-t-success-7-icon",
            "notif-t-success-7-close",
            "Payment received",
            "Your payment of $99.00 was processed and a receipt has been emailed to you.",
        ),
        (
            "notif-titled-warning",
            "notif-t-warning-8",
            "notif-t-warning-8-title",
            "notif-t-warning-8-message",
            "notif-t-warning-8-icon",
            "notif-t-warning-8-close",
            "Connection unstable",
            "Your network connection is unstable. Some changes may take longer to save.",
        ),
        (
            "notif-titled-error",
            "notif-t-error-9",
            "notif-t-error-9-title",
            "notif-t-error-9-message",
            "notif-t-error-9-icon",
            "notif-t-error-9-close",
            "Request failed",
            "We couldn't reach the server. Check your internet connection and try again.",
        ),
    ] {
        spec.perform(Input::Tap(btn)).await;
        spec.verify_check(Check::ElementVisible(card_id)).await;
        spec.verify_check(Check::TextEquals(title_id, title)).await;
        spec.verify_check(Check::TextEquals(msg_id, msg)).await;
        spec.verify_check(Check::ElementVisible(icon_id)).await;
        spec.perform(Input::DismissCard(card_id, close_id)).await;
        spec.verify_check(Check::ElementPresent(card_id, false))
            .await;
    }
}

#[allow(clippy::too_many_lines)]
pub(super) async fn run_unique_keyed_and_limits<D: LiveNotificationPanel>(driver: &mut D) {
    LiveNotificationSpec::new(driver)
        .run_steps(&[
            Step {
                input: Input::Tap("notif-unique"),
                checks: &[
                    Check::ElementVisible("notif-unique-card"),
                    Check::TextEquals(
                        "notif-unique-card-message",
                        "This is a unique notification.",
                    ),
                ],
            },
            Step {
                input: Input::Tap("notif-unique"),
                checks: &[
                    Check::ElementVisible("notif-unique-card"),
                    Check::TextEquals(
                        "notif-unique-card-message",
                        "This is a unique notification.",
                    ),
                ],
            },
            Step {
                input: Input::DismissCard("notif-unique-card", "notif-unique-card-close"),
                checks: &[Check::ElementPresent("notif-unique-card", false)],
            },
            Step {
                input: Input::Tap("notif-keyed-a"),
                checks: &[
                    Check::ElementVisible("notif-key-a"),
                    Check::TextEquals("notif-key-a-message", "This is A unique notification."),
                ],
            },
            Step {
                input: Input::Tap("notif-keyed-b"),
                checks: &[
                    Check::ElementVisible("notif-key-b"),
                    Check::TextEquals("notif-key-b-message", "This is B unique notification."),
                    Check::ElementPresent("notif-key-a", true),
                ],
            },
            Step {
                input: Input::OpenMaxItems,
                checks: &[Check::MaxItemsMenu(DEFAULT_MAX_ITEMS)],
            },
            Step {
                input: Input::ChooseMaxItems(MaxItemsOption::One),
                checks: &[
                    Check::MenusClosed,
                    Check::MaxItemsLabel(const { MaxItemsOption::One.toolbar_label() }),
                    Check::ElementPresent("notif-key-b", true),
                    Check::ElementPresent("notif-key-a", false),
                ],
            },
            Step {
                input: Input::OpenMaxItems,
                checks: &[],
            },
            Step {
                input: Input::ChooseMaxItems(MaxItemsOption::Two),
                checks: &[
                    Check::MenusClosed,
                    Check::MaxItemsLabel(const { MaxItemsOption::Two.toolbar_label() }),
                    Check::ElementPresent("notif-key-a", true),
                    Check::ElementPresent("notif-key-b", true),
                ],
            },
            Step {
                input: Input::OpenMaxItems,
                checks: &[Check::MaxItemsMenu(LIMIT_TWO_MAX_ITEMS)],
            },
            Step {
                input: Input::ChooseMaxItems(MaxItemsOption::Two),
                checks: &[Check::MenusClosed],
            },
            Step {
                input: Input::Tap("notif-keyed-a"),
                checks: &[
                    Check::ElementPresent("notif-key-a", true),
                    Check::ElementPresent("notif-key-b", true),
                ],
            },
            Step {
                input: Input::Tap("notif-unique"),
                checks: &[
                    Check::ElementPresent("notif-unique-card", true),
                    Check::ElementPresent("notif-key-a", true),
                    Check::ElementPresent("notif-key-b", false),
                ],
            },
            Step {
                input: Input::OpenMaxItems,
                checks: &[],
            },
            Step {
                input: Input::ChooseMaxItems(MaxItemsOption::Ten),
                checks: &[
                    Check::MenusClosed,
                    Check::MaxItemsLabel(const { MaxItemsOption::Ten.toolbar_label() }),
                ],
            },
            Step {
                input: Input::DismissCard("notif-unique-card", "notif-unique-card-close"),
                checks: &[Check::ElementPresent("notif-unique-card", false)],
            },
            Step {
                input: Input::DismissCard("notif-key-a", "notif-key-a-close"),
                checks: &[Check::ElementPresent("notif-key-a", false)],
            },
        ])
        .await;
}

#[allow(clippy::too_many_lines)]
pub(super) async fn run_action_lifecycle_placement_custom_and_manual<D: LiveNotificationPanel>(
    driver: &mut D,
) {
    LiveNotificationSpec::new(driver)
        .run_steps(&[
            // Inline action dismisses the card when tapped.
            Step {
                input: Input::Tap("notif-action"),
                checks: &[
                    Check::ElementVisible("notif-action-1"),
                    Check::TextEquals("notif-action-1-title", "Uh oh! Something went wrong."),
                    Check::TextEquals(
                        "notif-action-1-message",
                        "There was a problem with your request.",
                    ),
                    Check::TextEquals("notif-inline-retry", "Retry"),
                ],
            },
            Step {
                input: Input::Tap("notif-inline-retry"),
                checks: &[Check::ElementPresent("notif-action-1", false)],
            },
            // Lifecycle card dismisses on body tap and independently on close tap.
            Step {
                input: Input::Tap("notif-lifecycle"),
                checks: &[
                    Check::ElementVisible("notif-lifecycle-card"),
                    Check::TextEquals("notif-lifecycle-card-title", "on_click vs on_close"),
                    Check::ElementPresent("notif-lifecycle-card-expire", false),
                ],
            },
            Step {
                input: Input::Tap("notif-lifecycle-card"),
                checks: &[Check::ElementPresent("notif-lifecycle-card", false)],
            },
            Step {
                input: Input::Tap("notif-lifecycle"),
                checks: &[Check::ElementVisible("notif-lifecycle-card")],
            },
            Step {
                input: Input::DismissCard("notif-lifecycle-card", "notif-lifecycle-card-close"),
                checks: &[Check::ElementPresent("notif-lifecycle-card", false)],
            },
            // Per-notification placement override keeps toolbar setting unchanged.
            Step {
                input: Input::Tap("notif-override-bottom-left"),
                checks: &[
                    Check::ElementVisible("notif-stack-root-bottom-left"),
                    Check::TextEquals("notif-override-2-title", "Placement Override"),
                    Check::TextEquals(
                        "notif-override-2-message",
                        "This notification is placed at BottomLeft",
                    ),
                    Check::PlacementLabel("Placement: TopRight"),
                ],
            },
            Step {
                input: Input::DismissCard("notif-override-2", "notif-override-2-close"),
                checks: &[Check::ElementPresent("notif-override-2", false)],
            },
            // Toolbar placement menu switches global placement and restores TopRight.
            Step {
                input: Input::OpenPlacement,
                checks: &[Check::PlacementMenu(DEFAULT_PLACEMENTS)],
            },
            Step {
                input: Input::ChoosePlacement(PlacementOption::BottomCenter),
                checks: &[
                    Check::MenusClosed,
                    Check::PlacementLabel(const { PlacementOption::BottomCenter.toolbar_label() }),
                ],
            },
            Step {
                input: Input::Tap("notif-default"),
                checks: &[Check::ElementVisible("notif-stack-root-bottom-center")],
            },
            Step {
                input: Input::DismissCard("notif-default-3", "notif-default-3-close"),
                checks: &[Check::ElementPresent("notif-default-3", false)],
            },
            Step {
                input: Input::OpenPlacement,
                checks: &[],
            },
            Step {
                input: Input::ChoosePlacement(PlacementOption::TopRight),
                checks: &[
                    Check::MenusClosed,
                    Check::PlacementLabel(const { PlacementOption::TopRight.toolbar_label() }),
                ],
            },
            // System notification: sys-only adds no stack; sys-both displays in-app card.
            Step {
                input: Input::Tap("notif-sys-only"),
                checks: &[Check::ElementPresent("notif-stack-root-top-right", false)],
            },
            Step {
                input: Input::Tap("notif-sys-both"),
                checks: &[
                    Check::ElementVisible("notif-sys-both-4"),
                    Check::TextEquals("notif-sys-both-4-title", "Build finished"),
                    Check::TextEquals(
                        "notif-sys-both-4-message",
                        "Shown as a toast and in the notification center.",
                    ),
                ],
            },
            Step {
                input: Input::DismissCard("notif-sys-both-4", "notif-sys-both-4-close"),
                checks: &[Check::ElementPresent("notif-sys-both-4", false)],
            },
            // Custom content renders application content without a leading icon.
            Step {
                input: Input::Tap("notif-custom"),
                checks: &[
                    Check::ElementVisible("notif-custom-5"),
                    Check::TextEquals("notif-custom-intro", "This is a custom notification."),
                    Check::TextEquals("notif-custom-item-1", "• List item 1"),
                    Check::TextEquals("notif-custom-item-2", "• List item 2"),
                    Check::TextEquals("notification-custom-link", "Click here"),
                    Check::ElementPresent("notif-custom-5-icon", false),
                ],
            },
            Step {
                input: Input::DismissCard("notif-custom-5", "notif-custom-5-close"),
                checks: &[Check::ElementPresent("notif-custom-5", false)],
            },
            // Manual close dismisses only manual notices and keeps Lifecycle intact.
            Step {
                input: Input::Tap("notif-lifecycle"),
                checks: &[Check::ElementPresent("notif-lifecycle-card", true)],
            },
            Step {
                input: Input::Tap("notif-manual-show"),
                checks: &[
                    Check::ElementVisible("notif-manual-6"),
                    Check::TextEquals(
                        "notif-manual-6-message",
                        "You can close this notification by clicking the Close button.",
                    ),
                ],
            },
            Step {
                input: Input::Tap("notif-manual-dismiss-all"),
                checks: &[
                    Check::ElementPresent("notif-manual-6", false),
                    Check::ElementPresent("notif-lifecycle-card", true),
                ],
            },
            Step {
                input: Input::DismissCard("notif-lifecycle-card", "notif-lifecycle-card-close"),
                checks: &[Check::ElementPresent("notif-lifecycle-card", false)],
            },
        ])
        .await;
}

pub(super) async fn run_theme_toggle<D: LiveNotificationPanel>(driver: &mut D) {
    LiveNotificationSpec::new(driver)
        .run_steps(THEME_TOGGLE_FLOW)
        .await;
}

/// Enumerate every shared live `Notification` acceptance scenario.
#[derive(Clone, Copy, Debug)]
pub(super) enum Scenario {
    AllCardsAndVariants,
    DefaultAndSemanticTypes,
    UniqueKeyedAndLimits,
    ActionLifecyclePlacementCustomAndManual,
    ThemeToggle,
}

/// Execute one shared `Notification` scenario on `driver`.
pub(super) async fn run_scenario<D: LiveNotificationPanel>(driver: &mut D, scenario: Scenario) {
    match scenario {
        Scenario::AllCardsAndVariants => run_all_cards_and_variants(driver).await,
        Scenario::DefaultAndSemanticTypes => run_default_and_semantic_types(driver).await,
        Scenario::UniqueKeyedAndLimits => run_unique_keyed_and_limits(driver).await,
        Scenario::ActionLifecyclePlacementCustomAndManual => {
            run_action_lifecycle_placement_custom_and_manual(driver).await;
        }
        Scenario::ThemeToggle => run_theme_toggle(driver).await,
    }
}
