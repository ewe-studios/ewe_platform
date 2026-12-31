//! Define the shared live `Clipboard` acceptance scenarios covering every card and variant.

use super::{
    dsl::{LiveClipboardSpec, Step},
    protocol::{Check, CopyControl, Input, LiveClipboardPanel, SectionCard},
};

/// Select one shared `Clipboard` acceptance scenario.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    AllCardsAndVariants,
    DefaultCopyAndTimers,
    WithInputEditAndCopy,
    KeyboardAndIndependentDeadlines,
    NarrowViewportPreviewAndRejection,
}

pub(super) const DEFAULT_COPY_FLOW: &[Step] = &[
    Step {
        input: Input::SeedClipboard("previous text"),
        checks: &[
            Check::ClipboardText("previous text"),
            Check::ClipboardWriteCount(0),
            Check::NoticeVisible(false),
            Check::Icons("copy.svg", "copy.svg"),
        ],
    },
    Step {
        input: Input::TapCopy(CopyControl::Default),
        checks: &[
            Check::ClipboardText("masked :false"),
            Check::ClipboardWriteCount(1),
            Check::NoticeVisible(true),
            Check::ConfirmationText("Copied value: masked :false"),
            Check::Icons("check.svg", "copy.svg"),
            Check::InputValue("clipboard-input", "https://github.com"),
        ],
    },
    Step {
        input: Input::TapCopy(CopyControl::Default),
        checks: &[
            Check::ClipboardText("masked :false"),
            Check::ClipboardWriteCount(1),
            Check::Icons("check.svg", "copy.svg"),
        ],
    },
    Step {
        input: Input::AdvanceMs(1999),
        checks: &[
            Check::Icons("check.svg", "copy.svg"),
            Check::NoticeVisible(true),
        ],
    },
    Step {
        input: Input::AdvanceMs(1),
        checks: &[
            Check::Icons("copy.svg", "copy.svg"),
            Check::NoticeVisible(true),
            Check::ConfirmationText("Copied value: masked :false"),
        ],
    },
    Step {
        input: Input::AdvanceMs(2999),
        checks: &[
            Check::NoticeVisible(true),
            Check::ConfirmationText("Copied value: masked :false"),
        ],
    },
    Step {
        input: Input::AdvanceMs(1),
        checks: &[
            Check::NoticeVisible(false),
            Check::ClipboardText("masked :false"),
            Check::ClipboardWriteCount(1),
        ],
    },
];

pub(super) const WITH_INPUT_FLOW: &[Step] = &[
    Step {
        input: Input::TapCopy(CopyControl::Suffix),
        checks: &[
            Check::ClipboardText("https://github.com"),
            Check::ClipboardWriteCount(1),
            Check::NoticeVisible(true),
            Check::ConfirmationText("Copied value: https://github.com"),
            Check::Icons("copy.svg", "check.svg"),
            Check::InputValue("clipboard-input", "https://github.com"),
        ],
    },
    Step {
        input: Input::EditInput("Résumé 42"),
        checks: &[
            Check::InputValue("clipboard-input", "Résumé 42"),
            Check::ClipboardText("https://github.com"),
            Check::ClipboardWriteCount(1),
        ],
    },
    Step {
        input: Input::TapCopy(CopyControl::Suffix),
        checks: &[
            Check::ClipboardText("https://github.com"),
            Check::ClipboardWriteCount(1),
            Check::Icons("copy.svg", "check.svg"),
        ],
    },
    Step {
        input: Input::AdvanceMs(2000),
        checks: &[Check::Icons("copy.svg", "copy.svg")],
    },
    Step {
        input: Input::TapCopy(CopyControl::Suffix),
        checks: &[
            Check::ClipboardText("Résumé 42"),
            Check::ClipboardWriteCount(2),
            Check::ConfirmationText("Copied value: Résumé 42"),
            Check::Icons("copy.svg", "check.svg"),
        ],
    },
    Step {
        input: Input::AdvanceMs(2000),
        checks: &[Check::Icons("copy.svg", "copy.svg")],
    },
    Step {
        input: Input::EditInput("  Résumé 42  "),
        checks: &[
            Check::InputValue("clipboard-input", "  Résumé 42  "),
            Check::ClipboardText("Résumé 42"),
            Check::ClipboardWriteCount(2),
        ],
    },
    Step {
        input: Input::TapCopy(CopyControl::Suffix),
        checks: &[
            Check::ClipboardText("  Résumé 42  "),
            Check::ClipboardWriteCount(3),
            Check::ConfirmationText("Copied value:   Résumé 42  "),
            Check::Icons("copy.svg", "check.svg"),
        ],
    },
    Step {
        input: Input::AdvanceMs(2000),
        checks: &[Check::Icons("copy.svg", "copy.svg")],
    },
    Step {
        input: Input::EditInput(""),
        checks: &[
            Check::InputValue("clipboard-input", ""),
            Check::ClipboardText("  Résumé 42  "),
            Check::ClipboardWriteCount(3),
        ],
    },
    Step {
        input: Input::TapCopy(CopyControl::Suffix),
        checks: &[
            Check::ClipboardText(""),
            Check::ClipboardWriteCount(4),
            Check::ConfirmationText("Copied value: "),
            Check::Icons("copy.svg", "check.svg"),
        ],
    },
];

pub(super) const KEYBOARD_AND_DEADLINES_FLOW: &[Step] = &[
    Step {
        input: Input::PressEnterCopy(CopyControl::Default),
        checks: &[
            Check::ClipboardText("masked :false"),
            Check::ClipboardWriteCount(1),
            Check::Icons("check.svg", "copy.svg"),
            Check::ConfirmationText("Copied value: masked :false"),
        ],
    },
    Step {
        input: Input::AdvanceMs(1000),
        checks: &[Check::Icons("check.svg", "copy.svg")],
    },
    Step {
        input: Input::PressEnterCopy(CopyControl::Suffix),
        checks: &[
            Check::ClipboardText("https://github.com"),
            Check::ClipboardWriteCount(2),
            Check::Icons("check.svg", "check.svg"),
            Check::ConfirmationText("Copied value: https://github.com"),
        ],
    },
    Step {
        input: Input::AdvanceMs(1000),
        checks: &[Check::Icons("copy.svg", "check.svg")],
    },
    Step {
        input: Input::AdvanceMs(1000),
        checks: &[Check::Icons("copy.svg", "copy.svg")],
    },
];

pub(super) const NARROW_PREVIEW_AND_REJECTION_FLOW: &[Step] = &[
    Step {
        input: Input::NarrowViewport,
        checks: &[Check::SuffixFitsInRow],
    },
    Step {
        input: Input::TapCopy(CopyControl::Suffix),
        checks: &[
            Check::ClipboardText("https://github.com"),
            Check::ClipboardWriteCount(1),
            Check::ConfirmationText("Copied value: https://github.com"),
        ],
    },
    Step {
        input: Input::AdvanceMs(2000),
        checks: &[Check::Icons("copy.svg", "copy.svg")],
    },
    Step {
        input: Input::TriggerRejectedCopy,
        checks: &[
            Check::ClipboardText("https://github.com"),
            Check::ClipboardWriteCount(1),
        ],
    },
    Step {
        input: Input::DefaultViewport,
        checks: &[],
    },
    Step {
        input: Input::OpenPreview,
        checks: &[
            Check::InputValue("gallery-clipboard-input", "Project brief.pdf"),
            Check::TextEquals("gallery-clipboard-confirmation", "Ready to copy"),
        ],
    },
    Step {
        input: Input::EditPreview("Project brief.pdfsample"),
        checks: &[
            Check::InputValue("gallery-clipboard-input", "Project brief.pdfsample"),
            Check::ClipboardText("https://github.com"),
            Check::ClipboardWriteCount(1),
        ],
    },
    Step {
        input: Input::TapCopy(CopyControl::Preview),
        checks: &[
            Check::ClipboardText("Project brief.pdfsample"),
            Check::ClipboardWriteCount(2),
            Check::TextEquals(
                "gallery-clipboard-confirmation",
                "Copied: Project brief.pdfsample",
            ),
        ],
    },
    Step {
        input: Input::TapPreviewReset,
        checks: &[
            Check::ClipboardText("Project brief.pdfsample"),
            Check::ClipboardWriteCount(2),
            Check::TextEquals("gallery-clipboard-confirmation", "Ready to copy"),
        ],
    },
];

/// Run `scenario` against `panel`.
pub(super) async fn run_scenario(panel: &mut impl LiveClipboardPanel, scenario: Scenario) {
    let mut spec = LiveClipboardSpec::new(panel);
    match scenario {
        Scenario::AllCardsAndVariants => {
            spec.verify_check(Check::Title("Clipboard")).await;
            spec.verify_check(Check::Description(
                "Copy text or generated values to the clipboard.",
            ))
            .await;
            for card in SectionCard::ALL {
                spec.verify_check(Check::ElementVisible(card.frame_id()))
                    .await;
                let (h_id, h_text) = card.heading();
                spec.verify_check(Check::TextEquals(h_id, h_text)).await;
                let (d_id, d_text) = card.description();
                spec.verify_check(Check::TextEquals(d_id, d_text)).await;
            }
            spec.verify_check(Check::TextEquals("clipboard-default-label", "Copy value"))
                .await;
            spec.verify_check(Check::InputValue("clipboard-input", "https://github.com"))
                .await;
            spec.verify_check(Check::Icons("copy.svg", "copy.svg"))
                .await;
            spec.verify_check(Check::NoticeVisible(false)).await;
            spec.verify_check(Check::ClipboardWriteCount(0)).await;
        }
        Scenario::DefaultCopyAndTimers => {
            spec.run_steps(DEFAULT_COPY_FLOW).await;
        }
        Scenario::WithInputEditAndCopy => {
            spec.run_steps(WITH_INPUT_FLOW).await;
        }
        Scenario::KeyboardAndIndependentDeadlines => {
            spec.run_steps(KEYBOARD_AND_DEADLINES_FLOW).await;
        }
        Scenario::NarrowViewportPreviewAndRejection => {
            spec.run_steps(NARROW_PREVIEW_AND_REJECTION_FLOW).await;
        }
    }
}
