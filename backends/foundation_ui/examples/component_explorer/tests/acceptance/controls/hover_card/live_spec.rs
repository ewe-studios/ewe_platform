//! Define shared live `HoverCard` acceptance scenarios for all sections and variants.

use super::{
    live_dsl::{LiveHoverCardSpec, Step},
    live_protocol::{CardSide, Check, Input, LiveHoverCardPanel, SectionCard},
};

const TRIGGER_LABELS: [(&str, &str); 11] = [
    ("hc-default-trigger", "Hover over me"),
    ("hc-rich-trigger", "@huacnlee"),
    ("hc-long-trigger", "Hover for documentation"),
    ("hc-fast-trigger", "Fast Open (200ms)"),
    ("hc-slow-trigger", "Slow Open (1000ms)"),
    ("hc-pos-top-left", "Top Left"),
    ("hc-pos-top-center", "Top Center"),
    ("hc-pos-top-right", "Top Right"),
    ("hc-pos-bottom-left", "Bottom Left"),
    ("hc-pos-bottom-center", "Bottom Center"),
    ("hc-pos-bottom-right", "Bottom Right"),
];

const POSITION_SPECS: [(&str, &str, &str, &str, CardSide); 6] = [
    (
        "hc-pos-top-left",
        "hc-pos-card-top-left",
        "hc-pos-text-top-left",
        "Positioned at Top Left",
        CardSide::Top,
    ),
    (
        "hc-pos-top-center",
        "hc-pos-card-top-center",
        "hc-pos-text-top-center",
        "Positioned at Top Center",
        CardSide::Top,
    ),
    (
        "hc-pos-top-right",
        "hc-pos-card-top-right",
        "hc-pos-text-top-right",
        "Positioned at Top Right",
        CardSide::Top,
    ),
    (
        "hc-pos-bottom-left",
        "hc-pos-card-bottom-left",
        "hc-pos-text-bottom-left",
        "Positioned at Bottom Left",
        CardSide::Bottom,
    ),
    (
        "hc-pos-bottom-center",
        "hc-pos-card-bottom-center",
        "hc-pos-text-bottom-center",
        "Positioned at Bottom Center",
        CardSide::Bottom,
    ),
    (
        "hc-pos-bottom-right",
        "hc-pos-card-bottom-right",
        "hc-pos-text-bottom-right",
        "Positioned at Bottom Right",
        CardSide::Bottom,
    ),
];

const THEME_TOGGLE_FLOW: &[Step] = &[
    Step {
        input: Input::Observe,
        checks: &[Check::ThemeDark(false)],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[
            Check::ThemeDark(true),
            Check::Title("HoverCard"),
            Check::ElementVisible("hc-default-trigger"),
        ],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[
            Check::ThemeDark(false),
            Check::Title("HoverCard"),
            Check::ElementVisible("hc-default-trigger"),
        ],
    },
];

pub(super) async fn run_all_sections_and_triggers<D: LiveHoverCardPanel>(driver: &mut D) {
    let mut spec = LiveHoverCardSpec::new(driver);
    spec.perform(Input::Observe).await;
    spec.verify_check(Check::Title("HoverCard")).await;
    spec.verify_check(Check::Description(
        "A hover card displays content when hovering over a trigger element, with configurable delays.",
    ))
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
    spec.verify_check(Check::TextEquals(
        "hc-long-hint",
        "Scroll inside the card for the rest",
    ))
    .await;
}

pub(super) async fn run_default_and_rich_content_reveal<D: LiveHoverCardPanel>(driver: &mut D) {
    let mut spec = LiveHoverCardSpec::new(driver);
    spec.perform(Input::Observe).await;

    spec.verify_check(Check::CardHiddenFromTouch("hc-default-card"))
        .await;
    spec.perform(Input::Hover("hc-default-trigger")).await;
    spec.verify_check(Check::CardRevealed {
        trigger_id: "hc-default-trigger",
        card_id: "hc-default-card",
        text_id: "hc-default-title",
        expected_text: "This is a hover card",
        side: CardSide::Top,
    })
    .await;
    spec.perform(Input::Hover("hc-default-card")).await;
    spec.verify_check(Check::CardRevealed {
        trigger_id: "hc-default-trigger",
        card_id: "hc-default-card",
        text_id: "hc-default-body",
        expected_text: "You can display rich content when hovering over a trigger element.",
        side: CardSide::Top,
    })
    .await;
    spec.perform(Input::Hover("panel-title")).await;
    spec.verify_check(Check::CardHiddenOnWeb("hc-default-card"))
        .await;

    spec.verify_check(Check::CardHiddenFromTouch("hc-rich-card"))
        .await;
    spec.perform(Input::Hover("hc-rich-trigger")).await;
    spec.verify_check(Check::CardRevealed {
        trigger_id: "hc-rich-trigger",
        card_id: "hc-rich-card",
        text_id: "hc-rich-name",
        expected_text: "Jason Lee",
        side: CardSide::Top,
    })
    .await;
    spec.perform(Input::Hover("panel-title")).await;
    spec.verify_check(Check::CardHiddenOnWeb("hc-rich-card"))
        .await;
}

pub(super) async fn run_long_content_and_timing_cards<D: LiveHoverCardPanel>(driver: &mut D) {
    let mut spec = LiveHoverCardSpec::new(driver);
    spec.perform(Input::Observe).await;

    for (trigger_id, card_id, text_id, expected_text) in [
        (
            "hc-long-trigger",
            "hc-long-card",
            "hover-card-api-link",
            "API reference",
        ),
        (
            "hc-fast-trigger",
            "hc-fast-card",
            "hc-fast-text",
            "This hover card opens after 200ms",
        ),
        (
            "hc-slow-trigger",
            "hc-slow-card",
            "hc-slow-text",
            "This hover card opens after 1000ms",
        ),
    ] {
        spec.verify_check(Check::CardHiddenFromTouch(card_id)).await;
        spec.perform(Input::Hover(trigger_id)).await;
        spec.verify_check(Check::CardRevealed {
            trigger_id,
            card_id,
            text_id,
            expected_text,
            side: CardSide::Top,
        })
        .await;
        if card_id == "hc-fast-card" {
            spec.verify_check(Check::CardHiddenOnWeb("hc-slow-card"))
                .await;
        } else if card_id == "hc-slow-card" {
            spec.verify_check(Check::CardHiddenOnWeb("hc-fast-card"))
                .await;
        }
        spec.perform(Input::Hover("panel-title")).await;
        spec.verify_check(Check::CardHiddenOnWeb(card_id)).await;
    }
}

pub(super) async fn run_position_anchors_reveal<D: LiveHoverCardPanel>(driver: &mut D) {
    let mut spec = LiveHoverCardSpec::new(driver);
    spec.perform(Input::Observe).await;

    for (trigger_id, card_id, text_id, expected_text, side) in POSITION_SPECS {
        spec.verify_check(Check::CardHiddenFromTouch(card_id)).await;
        spec.perform(Input::Hover(trigger_id)).await;
        spec.verify_check(Check::CardRevealed {
            trigger_id,
            card_id,
            text_id,
            expected_text,
            side,
        })
        .await;
        spec.perform(Input::Hover("panel-title")).await;
        spec.verify_check(Check::CardHiddenOnWeb(card_id)).await;
    }
}

pub(super) async fn run_theme_toggle<D: LiveHoverCardPanel>(driver: &mut D) {
    LiveHoverCardSpec::new(driver)
        .run_steps(THEME_TOGGLE_FLOW)
        .await;
}

/// Enumerate every shared live `HoverCard` acceptance scenario.
#[derive(Clone, Copy, Debug)]
pub(super) enum Scenario {
    AllSectionsAndTriggers,
    DefaultAndRichContentReveal,
    LongContentAndTimingCards,
    PositionAnchorsReveal,
    ThemeToggle,
}

/// Execute one shared scenario against any live `HoverCard` panel driver.
pub(super) async fn run_scenario<D: LiveHoverCardPanel>(driver: &mut D, scenario: Scenario) {
    match scenario {
        Scenario::AllSectionsAndTriggers => run_all_sections_and_triggers(driver).await,
        Scenario::DefaultAndRichContentReveal => run_default_and_rich_content_reveal(driver).await,
        Scenario::LongContentAndTimingCards => run_long_content_and_timing_cards(driver).await,
        Scenario::PositionAnchorsReveal => run_position_anchors_reveal(driver).await,
        Scenario::ThemeToggle => run_theme_toggle(driver).await,
    }
}
