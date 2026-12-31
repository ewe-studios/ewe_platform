//! Define shared live `Popover` acceptance scenarios for all cards and variants.

use super::{
    live_dsl::{LivePopoverSpec, Step},
    live_protocol::{AnchorEdge, Check, Input, LivePopoverPanel, SectionCard},
};

const TRIGGER_TEXTS: [(&str, &str); 10] = [
    ("popover-open", "Popover"),
    ("popover-default", "Default Open"),
    ("popover-edit", "Popup Form"),
    ("popover-list", "Popup List"),
    ("popover-right", "Right Click Popover"),
    ("popover-style", "Style Popover"),
    ("popover-async", "Async Menu"),
    ("popover-free", "Open"),
    ("popover-bounded", "Open"),
    ("popover-arrow", "Arrow"),
];

pub(super) const THEME_TOGGLE_FLOW: &[Step] = &[
    Step {
        input: Input::DismissEscape,
        checks: &[
            Check::ElementPresent("popover-form", false),
            Check::IsDark(false),
        ],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(true), Check::Title("Popover")],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(false), Check::Title("Popover")],
    },
];

pub(super) async fn run_all_cards_and_variants<D: LivePopoverPanel>(driver: &mut D) {
    let mut spec = LivePopoverSpec::new(driver);
    spec.perform(Input::Observe).await;
    spec.verify_check(Check::Title("Popover")).await;
    spec.verify_check(Check::Description("Show focused content beside a trigger."))
        .await;
    spec.verify_check(Check::ElementVisible("popover-form"))
        .await;
    spec.verify_check(Check::TextContains(
        "popover-form",
        "This popover is open by default when first rendered.",
    ))
    .await;

    spec.perform(Input::DismissEscape).await;
    spec.verify_check(Check::ElementPresent("popover-form", false))
        .await;

    for section in SectionCard::ALL {
        let _ = section.slug();
        let (heading_id, heading_text) = section.heading();
        let (caption_id, caption_text) = section.caption();
        spec.verify_check(Check::TextEquals(heading_id, heading_text))
            .await;
        spec.verify_check(Check::TextEquals(caption_id, caption_text))
            .await;
        spec.verify_check(Check::ElementVisible(section.frame_id()))
            .await;
    }

    for (id, expected) in TRIGGER_TEXTS {
        spec.verify_check(Check::TextEquals(id, expected)).await;
    }
    for edge in AnchorEdge::ALL {
        let (id, label) = edge.trigger();
        spec.verify_check(Check::TextEquals(id, label)).await;
    }
    spec.verify_check(Check::ArrowChecked(false)).await;
}

pub(super) async fn run_default_and_dismiss<D: LivePopoverPanel>(driver: &mut D) {
    LivePopoverSpec::new(driver)
        .run_steps(&[
            Step {
                input: Input::Observe,
                checks: &[
                    Check::ElementVisible("popover-form"),
                    Check::TextContains(
                        "popover-form",
                        "This popover is open by default when first rendered.",
                    ),
                ],
            },
            Step {
                input: Input::DismissEscape,
                checks: &[Check::ElementPresent("popover-form", false)],
            },
            Step {
                input: Input::Tap("popover-open"),
                checks: &[
                    Check::ElementVisible("popover-form"),
                    Check::TextEquals("popover-greeting", "Hello, this is a Popover."),
                    Check::ElementPresent("popover-divider", true),
                    Check::TextContains(
                        "popover-form",
                        "You can put any content here, including text, buttons, forms, and more.",
                    ),
                ],
            },
            Step {
                input: Input::DismissOutside,
                checks: &[Check::ElementPresent("popover-form", false)],
            },
            Step {
                input: Input::Tap("popover-default"),
                checks: &[
                    Check::ElementVisible("popover-form"),
                    Check::TextContains(
                        "popover-form",
                        "This popover is open by default when first rendered.",
                    ),
                ],
            },
            Step {
                input: Input::DismissEscape,
                checks: &[Check::ElementPresent("popover-form", false)],
            },
        ])
        .await;
}

pub(super) async fn run_form_and_list<D: LivePopoverPanel>(driver: &mut D) {
    let mut spec = LivePopoverSpec::new(driver);
    spec.run_steps(&[
        Step {
            input: Input::DismissEscape,
            checks: &[Check::ElementPresent("popover-form", false)],
        },
        Step {
            input: Input::Tap("popover-edit"),
            checks: &[
                Check::ElementVisible("popover-form"),
                Check::TextContains("popover-form", "This is a form container."),
                Check::TextContains("popover-form", "Click submit to dismiss the popover."),
                Check::ElementVisible("popover-input"),
                Check::ElementVisible("popover-submit"),
            ],
        },
        Step {
            input: Input::Type("popover-input", "keep"),
            checks: &[Check::InputValue("popover-input", "keep")],
        },
        Step {
            input: Input::DismissEscape,
            checks: &[Check::ElementPresent("popover-form", false)],
        },
        Step {
            input: Input::Tap("popover-edit"),
            checks: &[
                Check::ElementVisible("popover-form"),
                Check::InputValue("popover-input", "keep"),
            ],
        },
        Step {
            input: Input::Tap("popover-submit"),
            checks: &[Check::ElementPresent("popover-form", false)],
        },
        Step {
            input: Input::Tap("popover-list"),
            checks: &[
                Check::ElementVisible("popover-form"),
                Check::ElementVisible("popover-search"),
                Check::ElementVisible("popover-rows"),
                Check::ElementPresent("popover-item-0", true),
                Check::ElementPresent("popover-item-9", true),
            ],
        },
        Step {
            input: Input::Type("popover-search", "7"),
            checks: &[
                Check::ElementPresent("popover-item-6", false),
                Check::ElementVisible("popover-item-7"),
                Check::TextEquals("popover-item-7", "Item 7"),
            ],
        },
        Step {
            input: Input::Tap("popover-item-7"),
            checks: &[Check::ElementPresent("popover-form", false)],
        },
    ])
    .await;
}

#[allow(clippy::too_many_lines)]
pub(super) async fn run_context_style_boundary_and_async<D: LivePopoverPanel>(driver: &mut D) {
    LivePopoverSpec::new(driver)
        .run_steps(&[
            Step {
                input: Input::DismissEscape,
                checks: &[Check::ElementPresent("popover-form", false)],
            },
            // Primary tap leaves the context popover closed; secondary click opens it.
            Step {
                input: Input::Tap("popover-right"),
                checks: &[Check::ElementPresent("popover-form", false)],
            },
            Step {
                input: Input::SecondaryClick("popover-right"),
                checks: &[
                    Check::ElementVisible("popover-form"),
                    Check::TextEquals(
                        "popover-greeting",
                        "Hello, this is a Popover on the Bottom Right.",
                    ),
                    Check::ElementVisible("popover-dismiss"),
                ],
            },
            Step {
                input: Input::Tap("popover-dismiss"),
                checks: &[
                    Check::ElementPresent("popover-form", false),
                    Check::ResultEquals("You have clicked dismiss via DismissEvent."),
                ],
            },
            // Custom style popover.
            Step {
                input: Input::Tap("popover-style"),
                checks: &[
                    Check::ElementVisible("popover-form"),
                    Check::TextContains(
                        "popover-form",
                        "A styled Popover with custom background and text color.",
                    ),
                ],
            },
            Step {
                input: Input::DismissEscape,
                checks: &[Check::ElementPresent("popover-form", false)],
            },
            // Boundary popovers: free and bounded panes.
            Step {
                input: Input::Tap("popover-free"),
                checks: &[
                    Check::ElementVisible("popover-form"),
                    Check::TextContains(
                        "popover-form",
                        "Opens leftward from the trigger, wider than the room.",
                    ),
                ],
            },
            Step {
                input: Input::DismissEscape,
                checks: &[Check::ElementPresent("popover-form", false)],
            },
            Step {
                input: Input::Tap("popover-bounded"),
                checks: &[
                    Check::ElementVisible("popover-form"),
                    Check::TextContains(
                        "popover-form",
                        "Opens leftward from the trigger, wider than the room.",
                    ),
                ],
            },
            Step {
                input: Input::DismissEscape,
                checks: &[Check::ElementPresent("popover-form", false)],
            },
            // Async submenu: copy callback and delayed submenu load.
            Step {
                input: Input::Tap("popover-async"),
                checks: &[
                    Check::ElementVisible("popover-async-menu"),
                    Check::ElementVisible("popover-copy"),
                    Check::ElementVisible("popover-submenu"),
                ],
            },
            Step {
                input: Input::Tap("popover-copy"),
                checks: &[
                    Check::ElementPresent("popover-form", false),
                    Check::ResultEquals("You have clicked copy"),
                ],
            },
            Step {
                input: Input::Tap("popover-async"),
                checks: &[Check::ElementVisible("popover-submenu")],
            },
            Step {
                input: Input::Tap("popover-submenu"),
                checks: &[
                    Check::ElementVisible("popover-loading"),
                    Check::TextEquals("popover-loading", "Loading..."),
                ],
            },
            Step {
                input: Input::WaitAsyncLoaded,
                checks: &[
                    Check::ElementPresent("popover-loading", false),
                    Check::ElementVisible("popover-loaded-1"),
                    Check::ElementVisible("popover-loaded-2"),
                    Check::ElementVisible("popover-loaded-3"),
                ],
            },
            Step {
                input: Input::Tap("popover-loaded-2"),
                checks: &[
                    Check::ElementPresent("popover-form", false),
                    Check::ResultEquals("You have clicked info: 2"),
                ],
            },
        ])
        .await;
}

pub(super) async fn run_anchors_and_arrows<D: LivePopoverPanel>(driver: &mut D) {
    let mut spec = LivePopoverSpec::new(driver);
    spec.perform(Input::DismissEscape).await;
    spec.verify_check(Check::ElementPresent("popover-form", false))
        .await;
    spec.verify_check(Check::ArrowChecked(false)).await;

    for edge in AnchorEdge::ALL {
        let (trigger_id, _) = edge.trigger();
        spec.perform(Input::Tap(trigger_id)).await;
        spec.verify_check(Check::ElementVisible("popover-form"))
            .await;
        spec.verify_check(Check::TextContains("popover-form", "Popover content"))
            .await;
        spec.verify_check(Check::ElementPresent("popover-tip", false))
            .await;
        spec.perform(Input::DismissEscape).await;
        spec.verify_check(Check::ElementPresent("popover-form", false))
            .await;
    }

    spec.perform(Input::ToggleArrow).await;
    spec.verify_check(Check::ArrowChecked(true)).await;

    for edge in AnchorEdge::ALL {
        let (trigger_id, _) = edge.trigger();
        spec.perform(Input::Tap(trigger_id)).await;
        spec.verify_check(Check::ElementVisible("popover-form"))
            .await;
        spec.verify_check(Check::ElementVisible("popover-tip"))
            .await;
        spec.verify_check(Check::TextEquals("popover-tip", edge.arrow_glyph()))
            .await;
        spec.perform(Input::DismissEscape).await;
        spec.verify_check(Check::ElementPresent("popover-form", false))
            .await;
    }

    spec.perform(Input::ToggleArrow).await;
    spec.verify_check(Check::ArrowChecked(false)).await;
}

pub(super) async fn run_theme_toggle<D: LivePopoverPanel>(driver: &mut D) {
    LivePopoverSpec::new(driver)
        .run_steps(THEME_TOGGLE_FLOW)
        .await;
}

/// Enumerate every shared live `Popover` acceptance scenario.
#[derive(Clone, Copy, Debug)]
pub(super) enum Scenario {
    AllCardsAndVariants,
    DefaultAndDismiss,
    FormAndList,
    ContextStyleBoundaryAndAsync,
    AnchorsAndArrows,
    ThemeToggle,
}

/// Execute one shared `Popover` scenario on `driver`.
pub(super) async fn run_scenario<D: LivePopoverPanel>(driver: &mut D, scenario: Scenario) {
    match scenario {
        Scenario::AllCardsAndVariants => run_all_cards_and_variants(driver).await,
        Scenario::DefaultAndDismiss => run_default_and_dismiss(driver).await,
        Scenario::FormAndList => run_form_and_list(driver).await,
        Scenario::ContextStyleBoundaryAndAsync => {
            run_context_style_boundary_and_async(driver).await;
        }
        Scenario::AnchorsAndArrows => run_anchors_and_arrows(driver).await,
        Scenario::ThemeToggle => run_theme_toggle(driver).await,
    }
}
