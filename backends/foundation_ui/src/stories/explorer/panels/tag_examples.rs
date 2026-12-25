//! Compare a single set of labels across fill, shape and size choices.
use super::super::examples::section;
use super::{sample_actions, Html, Tag, TagShape, TagStyle, TagVariant, Visuals};
use crate::components::{
    menus::{Menu, MenuCommand, MenuEntry, MenuPopupPlacement},
    visuals::TagSize,
    Button,
};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Size {
    XSmall,
    Small,
    #[default]
    Medium,
    Large,
}

impl Size {
    const ALL: [Self; 4] = [Self::XSmall, Self::Small, Self::Medium, Self::Large];

    pub(super) fn change(&mut self, command: &str) -> bool {
        *self = match command {
            "size-xsmall" => Self::XSmall,
            "size-small" => Self::Small,
            "size-medium" | "reset" => Self::Medium,
            "size-large" => Self::Large,
            _ => return false,
        };
        true
    }

    const fn label(self) -> &'static str {
        match self {
            Self::XSmall => "XSmall",
            Self::Small => "Small",
            Self::Medium => "Medium",
            Self::Large => "Large",
        }
    }

    const fn command(self) -> &'static str {
        match self {
            Self::XSmall => "size-xsmall",
            Self::Small => "size-small",
            Self::Medium => "size-medium",
            Self::Large => "size-large",
        }
    }

    fn class(self) -> &'static str {
        match self {
            Self::XSmall | Self::Small => "example-tag-small",
            Self::Medium => "example-tag-medium",
            Self::Large => "example-tag-large",
        }
    }

    const fn tag_size(self) -> TagSize {
        match self {
            Self::XSmall => TagSize::XSmall,
            Self::Small => TagSize::Small,
            Self::Medium => TagSize::Medium,
            Self::Large => TagSize::Large,
        }
    }
}

fn row(name: &str, size: Size) -> Html {
    let outline = name == "outline";
    let style = if outline {
        TagStyle::Outline
    } else {
        TagStyle::Filled
    };
    let shape = if name == "square" {
        TagShape::Square
    } else {
        TagShape::Rounded
    };
    let tags: Vec<_> = [
        ("primary", "Tag", TagVariant::Primary),
        ("secondary", "Secondary", TagVariant::Secondary),
        ("danger", "Danger", TagVariant::Danger),
        ("success", "Success", TagVariant::Success),
        ("warning", "Warning", TagVariant::Warning),
        ("info", "Info", TagVariant::Info),
        ("custom", "Custom", TagVariant::Primary),
    ]
    .into_iter()
    .take(if matches!(name, "rounded" | "square") {
        6
    } else {
        7
    })
    .map(|(key, label, variant)| {
        let edges = if name == "rounded" {
            "example-pill"
        } else if name == "square" {
            "example-square"
        } else {
            "example-soft"
        };
        let palette = if outline { "outline" } else { "filled" };
        Tag::new(format!("tag-{name}-{key}"), label, variant)
            .with_appearance(style, shape)
            .with_size(size.tag_size())
            .with_utility_classes(format!(
                "kit-tag-chip {} {edges} example-{palette}-{key}",
                size.class(),
            ))
            .render()
    })
    .collect();
    foundation_ui_runtime::html! { <Stack class="example-wrap" axis="horizontal" spacing="8">{tags}</Stack> }
}

fn colors(size: Size) -> Html {
    let tags = [
        "Neutral", "Red", "Orange", "Amber", "Yellow", "Lime", "Green", "Emerald", "Teal", "Cyan",
        "Sky", "Blue", "Indigo", "Violet", "Purple", "Fuchsia", "Pink", "Rose",
    ]
    .map(|label| {
        let key = label.to_ascii_lowercase();
        Tag::new(format!("tag-color-{key}"), label, TagVariant::Primary)
            .with_size(size.tag_size())
            .with_utility_classes(format!(
                "kit-tag-chip {} example-soft example-color-{key}",
                size.class()
            ))
            .render()
    })
    .to_vec();
    foundation_ui_runtime::html! { <Stack axis="horizontal" class="example-colors" spacing="8">{tags}</Stack> }
}

pub(super) fn render<const SERVER: bool>(size: Size, menu: bool) -> Html {
    let mut trigger = Button::new(
        sample_actions::name("Tag", "size"),
        format!("Size: {}", size.label()),
        sample_actions::action::<SERVER, Visuals>(),
    )
    .with_value(sample_actions::value("Tag", "size"))
    .with_utility_classes("kit-alert-trigger");
    if SERVER {
        trigger = trigger.with_action_state();
    }
    let choices = Size::ALL
        .into_iter()
        .map(|choice| {
            let command = choice.command();
            let mut item = MenuCommand::new(
                sample_actions::name("Tag", command),
                choice.label(),
                sample_actions::action::<SERVER, Visuals>(),
                sample_actions::value("Tag", command),
            )
            .with_checked(choice == size)
            .with_utility_classes("kit-alert-choice");
            if SERVER {
                item = item.with_action_state();
            }
            MenuEntry::Command(item)
        })
        .collect();
    let size_menu = Menu::new("tag-size-menu", "Size", trigger, choices)
        .with_popup_id("tag-size-choices")
        .with_popup_anchor("tag-size")
        .with_popup_placement(MenuPopupPlacement::Dropdown)
        .with_popup_classes("kit-alert-menu popup-top-right popup-gap-4")
        .render(menu);
    let filled = section("tag-filled", "Default", "", row("filled", size));
    let outline = section("tag-outline", "Outline", "", row("outline", size));
    let rounded = section("tag-rounded", "Rounded", "", row("rounded", size));
    let square = section("tag-square", "Square", "", row("square", size));
    let palette = section("tag-colors", "Colors", "", colors(size));
    foundation_ui_runtime::html! {
        <Stack spacing="12" class="example-block">
            <Stack class="example-toolbar" axis="horizontal">{size_menu}</Stack>
            <Stack class="kit-tag-rows" spacing="12">{filled}{outline}{rounded}{square}{palette}</Stack>
        </Stack>
    }
}
