//! Render the Text and Card Skeleton gallery sections matching the Kit reference.

use super::{Html, Site};
use crate::components::overlays::{Skeleton, SkeletonVariant};

#[derive(Debug, Default)]
pub(super) struct Examples;

impl Examples {
    pub(super) fn change(command: &str) -> bool {
        command == "reset"
    }

    pub(super) fn render(site: Site) -> Html {
        let pulse = matches!(site, Site::Detail);
        let text_group = text_example(pulse);
        if matches!(site, Site::Preview) {
            return text_group;
        }
        let text_section = section(
            "skeleton-text",
            "Text",
            "Represents an avatar and text while profile content loads.",
            text_group,
        );
        let card_section = section(
            "skeleton-card",
            "Card",
            "Combines media and text placeholders in a content card.",
            card_example(),
        );
        foundation_ui_runtime::html! {
            <Stack class="kit-skeleton-page" align="center" spacing="48">
                {text_section}
                {card_section}
            </Stack>
        }
    }
}

fn text_example(pulse: bool) -> Html {
    let avatar = Skeleton::new("skeleton-avatar", "")
        .with_variant(SkeletonVariant::Circle)
        .with_size("48", "48")
        .with_pulse(pulse)
        .with_utility_classes(if pulse {
            "kit-skeleton-circle"
        } else {
            "kit-skeleton-circle static-preview"
        })
        .render(None);
    let first = Skeleton::new("skeleton-text-first", "")
        .with_variant(SkeletonVariant::Text)
        .with_height("16")
        .with_pulse(pulse)
        .with_utility_classes(if pulse {
            "kit-skeleton-bar-full"
        } else {
            "kit-skeleton-bar-full static-preview"
        })
        .render(None);
    let second = Skeleton::new("skeleton-text-second", "")
        .with_variant(SkeletonVariant::Text)
        .with_height("16")
        .with_pulse(pulse)
        .with_utility_classes(if pulse {
            "kit-skeleton-bar-two-thirds"
        } else {
            "kit-skeleton-bar-two-thirds static-preview"
        })
        .render(None);
    foundation_ui_runtime::html! {
        <Stack id="skeleton-text-row" axis="horizontal" align="center" spacing="12" class="kit-skeleton-text-row">
            {avatar}
            <Stack spacing="8" class="kit-skeleton-text-lines">
                {first}
                {second}
            </Stack>
        </Stack>
    }
}

fn card_example() -> Html {
    let media = Skeleton::new("skeleton-media", "")
        .with_variant(SkeletonVariant::Rect)
        .with_height("180")
        .with_utility_classes("kit-skeleton-media")
        .render(None);
    let first = Skeleton::new("skeleton-card-first", "")
        .with_variant(SkeletonVariant::Text)
        .with_height("16")
        .with_utility_classes("kit-skeleton-bar-full")
        .render(None);
    let second = Skeleton::new("skeleton-card-second", "")
        .with_variant(SkeletonVariant::Text)
        .with_size("200", "16")
        .with_utility_classes("kit-skeleton-bar-card")
        .render(None);
    foundation_ui_runtime::html! {
        <Stack id="skeleton-card-stack" spacing="8" class="kit-skeleton-card-stack">
            {media}
            {first}
            {second}
        </Stack>
    }
}

fn section(id: &str, title: &str, description: &str, body: Html) -> Html {
    let heading = format!("{id}-heading");
    let caption = format!("{id}-description");
    let frame = format!("{id}-frame");
    let title = title.to_owned();
    let description = description.to_owned();
    foundation_ui_runtime::html! {
        <Stack class="kit-combo-section" spacing="0">
            <Text id={heading} class="kit-combo-heading">{title}</Text>
            <Text id={caption} class="kit-combo-description">{description}</Text>
            <Stack id={frame} class="kit-combo-frame" align="center">
                {body}
            </Stack>
        </Stack>
    }
}
