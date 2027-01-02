//! Define shared `Marker` scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveMarkerSpec, Step},
    live_protocol::{Check, Input, LiveMarkerPanel},
};

/// Enumerate every live acceptance scenario for `Marker`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    VariantsAndAlignment,
    StatusAndIcons,
    LoadingAndShimmerSettings,
    SeparatorBorderLinksCustomAndTheme,
}

const VARIANTS_AND_ALIGNMENT_CHECKS: &[Check] = &[
    Check::Visible("marker-sample"),
    Check::Text("marker-variants-heading", "Variants"),
    Check::Text("marker-variants-plain-text", "Plain status update"),
    Check::Text("marker-variants-separator-text", "Earlier messages"),
    Check::Visible("marker-variants-separator-line-before"),
    Check::Visible("marker-variants-separator-line-after"),
    Check::Text("marker-variants-border-text", "Unread messages"),
    Check::Text("marker-alignment-heading", "Alignment"),
    Check::Text("marker-align-leading-text", "Leading by default"),
    Check::Text(
        "marker-align-encrypted-text",
        "Messages are end-to-end encrypted",
    ),
    Check::Text("marker-align-failed-text", "The message could not be sent."),
    Check::Text("marker-retry-send", "Retry"),
    Check::Text("marker-align-delivered-text", "Delivered"),
    Check::Text("marker-align-today-text", "Today"),
    Check::Visible("marker-align-today-line-before"),
];

const STATUS_AND_ICONS_CHECKS: &[Check] = &[
    Check::Text("marker-status-sec-heading", "Status"),
    Check::Text("marker-status-online-text", "Online"),
    Check::Visible("marker-status-online-icon"),
    Check::Text("marker-status-typing-text", "Alice is typing…"),
    Check::Visible("marker-status-typing-spinner"),
    Check::Text("marker-status-unread-text", "Unread notifications"),
    Check::Visible("marker-status-unread-icon"),
    Check::Text(
        "marker-status-failed-text",
        "Message could not be delivered",
    ),
    Check::Visible("marker-status-failed-icon"),
    Check::Text("marker-with-icon-heading", "With icon"),
    Check::Text("marker-icon-updated-text", "Conversation details updated"),
    Check::Visible("marker-icon-updated-icon"),
    Check::Text("marker-icon-pinned-text", "Pinned for your team"),
    Check::Visible("marker-icon-pinned-icon"),
    Check::Text("marker-icon-none-text", "No icon is required"),
];

const LOADING_AND_SHIMMER_CHECKS: &[Check] = &[
    Check::Text("marker-loading-heading", "Loading styles"),
    Check::Text(
        "marker-loading-spinner-text",
        "shadcn/ui · Loading messages…",
    ),
    Check::Visible("marker-loading-spinner-glyph"),
    Check::Text("marker-loading-thinking-text", "ChatGPT · Thinking"),
    Check::Text("marker-loading-exploring-text", "正在探索 4 个文件…"),
    Check::Text(
        "marker-loading-custom-text",
        "Custom color, width, and direction",
    ),
    Check::Text(
        "marker-loading-reusable",
        "Reusable shimmer without a Marker",
    ),
    Check::Text("marker-shimmer-settings-heading", "Shimmer settings"),
    Check::Text("marker-shimmer-faster-text", "Faster highlight sweep"),
    Check::Text("marker-shimmer-wider-text", "Wider highlight band"),
    Check::Text("marker-shimmer-reverse-text", "Right-to-left sweep"),
    Check::Text("marker-shimmer-primary-text", "Semantic primary highlight"),
    Check::Text("marker-shimmer-once-text", "Play the highlight once"),
    Check::Text("marker-shimmer-disabled-text", "Loading is disabled"),
];

const LOWER_SECTIONS_CHECKS: &[Check] = &[
    Check::Text("marker-separator-heading", "Separator"),
    Check::Text("marker-sep-today-text", "Today"),
    Check::Visible("marker-sep-today-line-before"),
    Check::Visible("marker-sep-today-line-after"),
    Check::Text("marker-sep-pinned-text", "Pinned messages"),
    Check::Text("marker-border-heading", "Border"),
    Check::Text("marker-border-unread-text", "3 unread messages"),
    Check::Text(
        "marker-border-replies-text",
        "New replies since your last visit",
    ),
    Check::Text("marker-links-heading", "Links and buttons"),
    Check::Text(
        "marker-documentation-link",
        "Open the component documentation",
    ),
    Check::Text("marker-links-draft-text", "A saved draft is ready"),
    Check::Text("marker-open-draft", "Open draft"),
    Check::Text("marker-custom-heading", "Custom style"),
    Check::Text("marker-custom-pinned-text", "Pinned message"),
];

const INTERACTION_AND_THEME_STEPS: &[Step] = &[
    Step {
        input: Input::Click("marker-retry-send"),
        checks: &[Check::Text(
            "marker-align-failed-text",
            "The message could not be sent.",
        )],
    },
    Step {
        input: Input::Click("marker-open-draft"),
        checks: &[Check::Text(
            "marker-links-draft-text",
            "A saved draft is ready",
        )],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[
            Check::ThemeDark(true),
            Check::Visible("marker-variants-plain-text"),
        ],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[
            Check::ThemeDark(false),
            Check::Visible("marker-variants-plain-text"),
        ],
    },
];

pub(super) async fn run_scenario<D: LiveMarkerPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveMarkerSpec::new(driver);
    match scenario {
        Scenario::VariantsAndAlignment => spec.verify_all(VARIANTS_AND_ALIGNMENT_CHECKS).await,
        Scenario::StatusAndIcons => spec.verify_all(STATUS_AND_ICONS_CHECKS).await,
        Scenario::LoadingAndShimmerSettings => spec.verify_all(LOADING_AND_SHIMMER_CHECKS).await,
        Scenario::SeparatorBorderLinksCustomAndTheme => {
            spec.verify_all(LOWER_SECTIONS_CHECKS).await;
            spec.run_steps(INTERACTION_AND_THEME_STEPS).await;
        }
    }
}
