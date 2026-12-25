//! Render the five Kit `HoverCard` sections using `foundation_ui::components::overlays`.

use crate::components::{
    overlays::{HoverCard, TooltipPlacement},
    visuals::{Avatar, AvatarSize},
    Button,
};
use foundation_ui_runtime::view::template_types::Html;

const CODE_SNIPPET: &str = "let card = HoverCard::new(\"account\")\n    .open_delay(Duration::from_millis(300))\n    .close_delay(Duration::from_millis(150));";

pub(super) fn render() -> Html {
    let sections = vec![
        section(
            1,
            "Default",
            "Shows supporting information without changing the current view.",
            default_section(),
        ),
        section(
            2,
            "Rich Content",
            "Cards can contain avatars, typography, and structured details.",
            rich_content_section(),
        ),
        section(
            3,
            "Long Content",
            "Bound the body and give the overflow one scroll owner, so a long card keeps its footprint.",
            long_content_section(),
        ),
        section(
            4,
            "Timing",
            "Open and close delays can match the interaction context.",
            timing_section(),
        ),
        section(
            5,
            "Position",
            "Content can anchor to each side of its trigger.",
            position_section(),
        ),
    ];
    foundation_ui_runtime::html! {
        <Stack id="hover-card-gallery" class="hc-page" align="center" spacing="24">{sections}</Stack>
    }
}

fn section(index: usize, heading: &'static str, caption: &'static str, body: Html) -> Html {
    let width_class = if index == 5 {
        "example-block hc-section-wide"
    } else {
        "example-block hc-section-narrow"
    };
    foundation_ui_runtime::html! {
        <Stack class={width_class} spacing="0">
            <Text id={format!("hover-card-heading-{index}")} class="att-heading">{heading}</Text>
            <Text id={format!("hover-card-caption-{index}")} class="att-caption">{caption}</Text>
            <Stack id={format!("hover-card-frame-{index}")} class="att-frame" align="center">
                {body}
            </Stack>
        </Stack>
    }
}

fn default_section() -> Html {
    let trigger = Button::passive("hc-default-trigger", "Hover over me")
        .with_utility_classes("hc-text-trigger")
        .render(true);
    let card = HoverCard::new("hc-default-card", "This is a hover card")
        .with_desktop_trigger("hc-default-trigger")
        .with_placement(TooltipPlacement::TopCenter)
        .render(foundation_ui_runtime::html! {
            <Stack width="450" spacing="4">
                <Text id="hc-default-title" class="hc-card-title">{"This is a hover card"}</Text>
                <Text id="hc-default-body" class="hc-card-body">{"You can display rich content when hovering over a trigger element."}</Text>
            </Stack>
        });
    foundation_ui_runtime::html! {
        <Stack align="center">{trigger}{card}</Stack>
    }
}

fn rich_content_section() -> Html {
    let trigger = Button::passive("hc-rich-trigger", "@huacnlee")
        .with_utility_classes("hc-link-trigger")
        .render(true);
    let avatar = Avatar::new("hc-rich-avatar", "Jason Lee")
        .with_size(AvatarSize::Medium)
        .render(Some("/explorer-media/avatar-jason.png".into()));
    let card = HoverCard::new("hc-rich-card", "Jason Lee")
        .with_desktop_trigger("hc-rich-trigger")
        .with_placement(TooltipPlacement::TopCenter)
        .render(foundation_ui_runtime::html! {
            <Stack width="320" axis="horizontal" align="start" spacing="12">
                {avatar}
                <Stack spacing="4">
                    <Text id="hc-rich-name" class="hc-card-title">{"Jason Lee"}</Text>
                    <Text id="hc-rich-handle" class="hc-card-handle">{"@huacnlee"}</Text>
                    <Text id="hc-rich-bio" class="hc-card-body">{"The author of GPUI Component."}</Text>
                </Stack>
            </Stack>
        });
    foundation_ui_runtime::html! {
        <Stack id="hc-rich-row" axis="horizontal" align="center" spacing="0">
            <Text id="hc-rich-prefix" class="hc-plain-text">{"Hover over "}</Text>
            {trigger}
            <Text id="hc-rich-suffix" class="hc-plain-text">{" to see their profile"}</Text>
            {card}
        </Stack>
    }
}

fn long_content_section() -> Html {
    let trigger = Button::passive("hc-long-trigger", "Hover for documentation")
        .with_utility_classes("hc-link-trigger")
        .render(true);
    let api_link = Button::passive("hover-card-api-link", "API reference")
        .with_utility_classes("hc-api-link")
        .as_link("HoverCard/api-link")
        .render(true);
    let card = HoverCard::new("hc-long-card", "HoverCard API documentation")
        .with_desktop_trigger("hc-long-trigger")
        .with_placement(TooltipPlacement::TopCenter)
        .render(foundation_ui_runtime::html! {
            <Stack width="440" height="180">
                <Scroll id="hover-card-scroll" class="hc-scroll">
                    <Stack spacing="8">
                        <Text id="hc-long-sig" class="hc-mono">{"pub fn open_delay(self, delay: Duration) -> Self"}</Text>
                        <Text id="hc-long-p1" class="hc-card-body">{"Sets how long the pointer must rest on the trigger before the card opens, and how long the card stays open once the pointer leaves."}</Text>
                        <Stack id="hc-long-code-box" class="hc-code-box">
                            <Text id="hc-long-code" class="hc-code-text">{CODE_SNIPPET}</Text>
                        </Stack>
                        <Text id="hc-long-p2" class="hc-card-body">{"The open delay is cancelled when the pointer leaves the trigger early, so a pointer passing over the trigger never flashes the card. Both delays default to the presentation in the theme."}</Text>
                        <Text id="hc-long-p3" class="hc-card-body">{"A long card keeps the same footprint as a short one: bound the body and let it scroll. Extending the card instead pushes it past the window edge, where the shell clips it and the reader cannot reach the rest."}</Text>
                        <Stack id="hc-long-see-row" axis="horizontal" align="center" spacing="4">
                            <Text id="hc-long-see" class="hc-card-body">{"See"}</Text>
                            {api_link}
                        </Stack>
                    </Stack>
                </Scroll>
            </Stack>
        });
    foundation_ui_runtime::html! {
        <Stack align="center" spacing="8">
            {trigger}
            <Text id="hc-long-hint" class="hc-muted-hint">{"Scroll inside the card for the rest"}</Text>
            {card}
        </Stack>
    }
}

fn timing_section() -> Html {
    let fast_trigger = Button::passive("hc-fast-trigger", "Fast Open (200ms)")
        .with_utility_classes("hc-outline-btn")
        .render(true);
    let fast_card = HoverCard::new("hc-fast-card", "This hover card opens after 200ms")
        .with_desktop_trigger("hc-fast-trigger")
        .with_placement(TooltipPlacement::TopCenter)
        .with_open_delay_ms(200)
        .with_close_delay_ms(100)
        .render(foundation_ui_runtime::html! {
            <Text id="hc-fast-text" class="hc-plain-text">{"This hover card opens after 200ms"}</Text>
        });

    let slow_trigger = Button::passive("hc-slow-trigger", "Slow Open (1000ms)")
        .with_utility_classes("hc-outline-btn")
        .render(true);
    let slow_card = HoverCard::new("hc-slow-card", "This hover card opens after 1000ms")
        .with_desktop_trigger("hc-slow-trigger")
        .with_placement(TooltipPlacement::TopCenter)
        .with_open_delay_ms(1000)
        .with_close_delay_ms(500)
        .render(foundation_ui_runtime::html! {
            <Text id="hc-slow-text" class="hc-plain-text">{"This hover card opens after 1000ms"}</Text>
        });

    foundation_ui_runtime::html! {
        <Stack axis="horizontal" align="center" spacing="16">
            {fast_trigger}{fast_card}
            {slow_trigger}{slow_card}
        </Stack>
    }
}

fn position_item(id: &'static str, label: &'static str, placement: TooltipPlacement) -> Html {
    let trigger_id = format!("hc-pos-{id}");
    let card_id = format!("hc-pos-card-{id}");
    let text_id = format!("hc-pos-text-{id}");
    let card_text = format!("Positioned at {label}");
    let trigger = Button::passive(trigger_id.clone(), label)
        .with_utility_classes("hc-outline-btn")
        .render(true);
    let card = HoverCard::new(card_id, card_text.clone())
        .with_desktop_trigger(trigger_id)
        .with_placement(placement)
        .render(foundation_ui_runtime::html! {
            <Text id={text_id} class="hc-plain-text">{card_text}</Text>
        });
    foundation_ui_runtime::html! {
        <Stack>{trigger}{card}</Stack>
    }
}

fn position_section() -> Html {
    let top = [
        position_item("top-left", "Top Left", TooltipPlacement::TopLeft),
        position_item("top-center", "Top Center", TooltipPlacement::TopCenter),
        position_item("top-right", "Top Right", TooltipPlacement::TopRight),
    ]
    .to_vec();
    let bottom = [
        position_item("bottom-left", "Bottom Left", TooltipPlacement::BottomLeft),
        position_item("bottom-center", "Bottom Center", TooltipPlacement::BottomCenter),
        position_item("bottom-right", "Bottom Right", TooltipPlacement::BottomRight),
    ]
    .to_vec();
    foundation_ui_runtime::html! {
        <Stack align="center" spacing="16">
            <Stack id="hc-pos-top-row" axis="horizontal" align="center" spacing="16">{top}</Stack>
            <Stack id="hc-pos-bottom-row" axis="horizontal" align="center" spacing="16">{bottom}</Stack>
        </Stack>
    }
}
