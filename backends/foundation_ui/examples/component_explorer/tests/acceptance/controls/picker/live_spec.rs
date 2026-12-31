//! Define shared `Picker` acceptance scenarios reused across Web, Android, and iOS.

use super::{
    live_dsl::{LivePickerSpec, Step},
    live_protocol::{Check, Input, LivePickerPanel, PickerCard},
};

/// Select one shared `Picker` live scenario to run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    AllNineCardsAndDefaults,
    NativeDropdownSelectionAndDismiss,
    NotificationsAndTriggers,
    ThemeToggle,
}

/// Execute the requested `Picker` scenario on any live host driver.
pub(super) async fn run_scenario<D: LivePickerPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LivePickerSpec::new(driver);
    match scenario {
        Scenario::AllNineCardsAndDefaults => all_nine_cards_and_defaults(&mut spec).await,
        Scenario::NativeDropdownSelectionAndDismiss => {
            native_dropdown_selection_and_dismiss(&mut spec).await;
        }
        Scenario::NotificationsAndTriggers => notifications_and_triggers(&mut spec).await,
        Scenario::ThemeToggle => theme_toggle(&mut spec).await,
    }
}

async fn all_nine_cards_and_defaults<D: LivePickerPanel>(spec: &mut LivePickerSpec<'_, D>) {
    spec.run_steps(&[Step {
        input: Input::Observe,
        checks: &[
            Check::Title("Picker"),
            Check::Description(
                "Native operating system file, folder, save, image, color, font, menu, and notification controls.",
            ),
            Check::ElementVisible("picker-gallery"),
        ],
    }])
    .await;

    for card in PickerCard::ALL {
        let (title_id, title_text) = card.title();
        let (value_id, value_text) = card.default_value();
        spec.verify_check(Check::ElementVisible(card.card_id()))
            .await;
        spec.verify_check(Check::TextEquals(title_id, title_text))
            .await;
        spec.verify_check(Check::ElementVisible(card.trigger_id()))
            .await;
        spec.verify_check(Check::TextEquals(value_id, value_text))
            .await;
    }

    spec.verify_check(Check::ElementVisible("picker-notif-send"))
        .await;
    spec.verify_check(Check::TextEquals(
        "picker-notif-delivery-value",
        "Delivery: No notification sent yet",
    ))
    .await;
}

async fn native_dropdown_selection_and_dismiss<D: LivePickerPanel>(
    spec: &mut LivePickerSpec<'_, D>,
) {
    spec.run_steps(&[
        Step {
            input: Input::Observe,
            checks: &[
                Check::TextEquals("picker-dropdown-value", "Selected: macOS AppKit"),
                Check::ElementPresent("picker-dropdown-linux", false),
            ],
        },
        Step {
            input: Input::Tap("picker-dropdown-trigger"),
            checks: &[
                Check::ElementPresent("picker-dropdown-macos", true),
                Check::ElementPresent("picker-dropdown-linux", true),
                Check::ElementPresent("picker-dropdown-windows", true),
            ],
        },
        Step {
            input: Input::SelectOption("picker-dropdown-linux"),
            checks: &[
                Check::TextEquals("picker-dropdown-value", "Selected: Linux Desktop"),
                Check::ElementPresent("picker-dropdown-linux", false),
            ],
        },
        Step {
            input: Input::Tap("picker-dropdown-trigger"),
            checks: &[Check::ElementPresent("picker-dropdown-windows", true)],
        },
        Step {
            input: Input::SelectOption("picker-dropdown-windows"),
            checks: &[
                Check::TextEquals("picker-dropdown-value", "Selected: Windows Win32"),
                Check::ElementPresent("picker-dropdown-windows", false),
            ],
        },
        Step {
            input: Input::Tap("picker-dropdown-trigger"),
            checks: &[Check::ElementPresent("picker-dropdown-macos", true)],
        },
        Step {
            input: Input::DismissDropdown,
            checks: &[
                Check::ElementPresent("picker-dropdown-macos", false),
                Check::TextEquals("picker-dropdown-value", "Selected: Windows Win32"),
            ],
        },
    ])
    .await;
}

async fn notifications_and_triggers<D: LivePickerPanel>(spec: &mut LivePickerSpec<'_, D>) {
    spec.run_steps(&[
        Step {
            input: Input::Observe,
            checks: &[
                Check::TextEquals("picker-save-file-value", "No destination chosen"),
                Check::TextEquals("picker-notif-permission-value", "Permission: Not requested"),
                Check::TextEquals(
                    "picker-notif-delivery-value",
                    "Delivery: No notification sent yet",
                ),
            ],
        },
        Step {
            input: Input::Tap("picker-save-file"),
            checks: &[Check::TextEquals("picker-save-file-value", "export.txt")],
        },
        Step {
            input: Input::Tap("picker-notif-permission"),
            checks: &[Check::TextEquals(
                "picker-notif-permission-value",
                "Permission: Requested",
            )],
        },
        Step {
            input: Input::Tap("picker-notif-send"),
            checks: &[Check::TextEquals(
                "picker-notif-delivery-value",
                "Delivery: Queued",
            )],
        },
    ])
    .await;
}

async fn theme_toggle<D: LivePickerPanel>(spec: &mut LivePickerSpec<'_, D>) {
    spec.verify_check(Check::IsDark(false)).await;
    spec.verify_check(Check::ElementVisible("picker-card-open-file"))
        .await;

    spec.perform(Input::ToggleTheme).await;
    spec.verify_check(Check::IsDark(true)).await;
    spec.verify_check(Check::ElementVisible("picker-card-open-file"))
        .await;
    spec.verify_check(Check::TextEquals(
        "picker-dropdown-value",
        "Selected: macOS AppKit",
    ))
    .await;

    spec.perform(Input::ToggleTheme).await;
    spec.verify_check(Check::IsDark(false)).await;
}
