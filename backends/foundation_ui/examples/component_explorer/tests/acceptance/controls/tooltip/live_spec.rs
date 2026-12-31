//! Define shared live `Tooltip` acceptance scenarios for all cards and variants.

use super::{
    live_dsl::{LiveTooltipSpec, Step},
    live_protocol::{Check, HintSide, Input, LiveTooltipPanel, SectionCard},
};

const TRIGGER_LABELS: [(&str, &str); 12] = [
    ("tooltip-search", "Search"),
    ("tooltip-info", "Info"),
    ("tooltip-right", "Hover me"),
    ("tooltip-immediate", "Immediate"),
    ("tooltip-default", "Default"),
    ("tooltip-slow", "Slow"),
    ("tooltip-checkbox", "Remember me"),
    ("tooltip-radio", "Radio with tooltip"),
    ("tooltip-bold", "Bold"),
    ("tooltip-favorite", "♡"),
    ("tooltip-custom", "Hover me"),
    ("tooltip-remove", "Remove me"),
];

const HINT_SPECS: [(&str, &str, &str, HintSide); 14] = [
    (
        "tooltip-search",
        "tooltip-search-hint",
        "This is a search Button.",
        HintSide::Right,
    ),
    (
        "tooltip-info",
        "tooltip-info-hint",
        "This is a tooltip with Action for display keybinding.  Control+Shift+Delete",
        HintSide::Top,
    ),
    (
        "tooltip-right",
        "tooltip-hover-hint",
        "This tooltip prefers the right side.",
        HintSide::Left,
    ),
    (
        "tooltip-immediate",
        "tooltip-immediate-hint",
        "Shows as soon as the pointer enters.",
        HintSide::Top,
    ),
    (
        "tooltip-default",
        "tooltip-default-hint",
        "Shows after the application default delay.",
        HintSide::Top,
    ),
    (
        "tooltip-slow",
        "tooltip-slow-hint",
        "Shows after 1 second.",
        HintSide::Top,
    ),
    (
        "tooltip-checkbox",
        "tooltip-check-hint",
        "This is a tooltip",
        HintSide::Top,
    ),
    (
        "tooltip-radio",
        "tooltip-radio-hint",
        "This is a radio button",
        HintSide::Top,
    ),
    (
        "tooltip-switch",
        "tooltip-switch-hint",
        "This is a switch",
        HintSide::Top,
    ),
    (
        "tooltip-bold",
        "tooltip-bold-hint",
        "Toggle bold",
        HintSide::Top,
    ),
    (
        "tooltip-favorite",
        "tooltip-favorite-hint",
        "Toggle favorite",
        HintSide::Top,
    ),
    (
        "tooltip-copy",
        "tooltip-copy-hint",
        "Copy to clipboard",
        HintSide::Top,
    ),
    (
        "tooltip-custom",
        "tooltip-custom-hint",
        "This is a default tooltip style by GPUI.  Control+Shift+Delete",
        HintSide::Top,
    ),
    (
        "tooltip-remove",
        "tooltip-shortcut",
        "Clicking this button removes the trigger.",
        HintSide::Top,
    ),
];

pub(super) const SELECTION_AND_TOGGLE_FLOW: &[Step] = &[
    Step {
        input: Input::Observe,
        checks: &[
            Check::Checked("tooltip-checkbox", true),
            Check::Checked("tooltip-radio", true),
            Check::Checked("tooltip-switch", true),
            Check::Checked("tooltip-bold", false),
            Check::Checked("tooltip-favorite", false),
        ],
    },
    Step {
        input: Input::Tap("tooltip-checkbox"),
        checks: &[Check::Checked("tooltip-checkbox", false)],
    },
    Step {
        input: Input::Tap("tooltip-checkbox"),
        checks: &[Check::Checked("tooltip-checkbox", true)],
    },
    Step {
        input: Input::Tap("tooltip-switch"),
        checks: &[Check::Checked("tooltip-switch", false)],
    },
    Step {
        input: Input::Tap("tooltip-switch"),
        checks: &[Check::Checked("tooltip-switch", true)],
    },
    Step {
        input: Input::Tap("tooltip-bold"),
        checks: &[Check::Checked("tooltip-bold", true)],
    },
    Step {
        input: Input::Tap("tooltip-bold"),
        checks: &[Check::Checked("tooltip-bold", false)],
    },
    Step {
        input: Input::Tap("tooltip-favorite"),
        checks: &[Check::Checked("tooltip-favorite", true)],
    },
    Step {
        input: Input::Tap("tooltip-favorite"),
        checks: &[Check::Checked("tooltip-favorite", false)],
    },
    Step {
        input: Input::Tap("tooltip-copy"),
        checks: &[Check::ElementVisible("tooltip-copy")],
    },
];

pub(super) const REMOVE_AND_RESTORE_FLOW: &[Step] = &[
    Step {
        input: Input::Observe,
        checks: &[
            Check::ElementVisible("tooltip-remove"),
            Check::TextEquals("tooltip-remove", "Remove me"),
            Check::ElementPresent("tooltip-restore", false),
        ],
    },
    Step {
        input: Input::Tap("tooltip-remove"),
        checks: &[
            Check::ElementPresent("tooltip-remove", false),
            Check::ElementPresent("tooltip-shortcut", false),
            Check::ElementVisible("tooltip-restore"),
            Check::TextEquals("tooltip-restore", "Restore button"),
        ],
    },
    Step {
        input: Input::Tap("tooltip-restore"),
        checks: &[
            Check::ElementPresent("tooltip-restore", false),
            Check::ElementVisible("tooltip-remove"),
            Check::TextEquals("tooltip-remove", "Remove me"),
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
        checks: &[Check::IsDark(true), Check::Title("Tooltip")],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(false), Check::Title("Tooltip")],
    },
];

pub(super) async fn run_all_cards_and_variants<D: LiveTooltipPanel>(driver: &mut D) {
    let mut spec = LiveTooltipSpec::new(driver);
    spec.perform(Input::Observe).await;
    spec.verify_check(Check::Title("Tooltip")).await;
    spec.verify_check(Check::Description("Describe a control on hover."))
        .await;

    for section in SectionCard::ALL {
        let (heading_id, heading_text) = section.heading();
        let (caption_id, caption_text) = section.caption();
        spec.verify_check(Check::TextEquals(heading_id, heading_text))
            .await;
        spec.verify_check(Check::TextEquals(caption_id, caption_text))
            .await;
        spec.verify_check(Check::ElementVisible(section.frame_id()))
            .await;
    }

    for (id, expected) in TRIGGER_LABELS {
        spec.verify_check(Check::ElementVisible(id)).await;
        spec.verify_check(Check::TextEquals(id, expected)).await;
    }
    spec.verify_check(Check::ElementVisible("tooltip-switch"))
        .await;
    spec.verify_check(Check::ElementVisible("tooltip-copy"))
        .await;
}

pub(super) async fn run_hints_and_placements<D: LiveTooltipPanel>(driver: &mut D) {
    let mut spec = LiveTooltipSpec::new(driver);
    spec.perform(Input::Observe).await;

    for (trigger_id, hint_id, expected_text, side) in HINT_SPECS {
        spec.verify_check(Check::HintHiddenFromTouch(hint_id)).await;
        spec.perform(Input::Hover(trigger_id)).await;
        spec.verify_check(Check::HintRevealed {
            trigger_id,
            hint_id,
            expected_text,
            side,
        })
        .await;
        spec.perform(Input::Hover("panel-title")).await;
        spec.verify_check(Check::HintHiddenOnWeb(hint_id)).await;
    }

    // Keyboard focus reveals the shortcut tooltip and blur dismisses it.
    spec.perform(Input::Focus("tooltip-info")).await;
    spec.verify_check(Check::HintRevealed {
        trigger_id: "tooltip-info",
        hint_id: "tooltip-info-hint",
        expected_text:
            "This is a tooltip with Action for display keybinding.  Control+Shift+Delete",
        side: HintSide::Top,
    })
    .await;
    spec.perform(Input::Blur("tooltip-info")).await;
    spec.verify_check(Check::HintHiddenOnWeb("tooltip-info-hint"))
        .await;
}

pub(super) async fn run_selection_toggles_and_clipboard<D: LiveTooltipPanel>(driver: &mut D) {
    LiveTooltipSpec::new(driver)
        .run_steps(SELECTION_AND_TOGGLE_FLOW)
        .await;
}

pub(super) async fn run_remove_and_restore_trigger<D: LiveTooltipPanel>(driver: &mut D) {
    LiveTooltipSpec::new(driver)
        .run_steps(REMOVE_AND_RESTORE_FLOW)
        .await;
}

pub(super) async fn run_theme_toggle<D: LiveTooltipPanel>(driver: &mut D) {
    LiveTooltipSpec::new(driver)
        .run_steps(THEME_TOGGLE_FLOW)
        .await;
}

/// Enumerate every shared live `Tooltip` acceptance scenario.
#[derive(Clone, Copy, Debug)]
pub(super) enum Scenario {
    AllCardsAndVariants,
    HintsAndPlacements,
    SelectionTogglesAndClipboard,
    RemoveAndRestoreTrigger,
    ThemeToggle,
}

/// Execute one shared scenario against any live `Tooltip` panel driver.
pub(super) async fn run_scenario<D: LiveTooltipPanel>(driver: &mut D, scenario: Scenario) {
    match scenario {
        Scenario::AllCardsAndVariants => run_all_cards_and_variants(driver).await,
        Scenario::HintsAndPlacements => run_hints_and_placements(driver).await,
        Scenario::SelectionTogglesAndClipboard => run_selection_toggles_and_clipboard(driver).await,
        Scenario::RemoveAndRestoreTrigger => run_remove_and_restore_trigger(driver).await,
        Scenario::ThemeToggle => run_theme_toggle(driver).await,
    }
}
