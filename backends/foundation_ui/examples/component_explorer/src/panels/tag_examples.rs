//! Compare a single set of labels across fill, shape and size choices.
use super::super::examples::section;
use super::{b, Html, Tag, TagShape, TagStyle, TagVariant};
use foundation_ui::components::visuals::TagSize;

#[derive(Debug, Default, Clone, Copy)]
pub(super) enum Size {
    XSmall,
    Small,
    #[default]
    Medium,
    Large,
}

impl Size {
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
                "{} {edges} example-{palette}-{key} {}-{key}",
                size.class(),
                size.class()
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
            .with_utility_classes(format!("{} example-soft example-color-{key}", size.class()))
            .render()
    })
    .to_vec();
    foundation_ui_runtime::html! { <Stack axis="horizontal" class="example-colors" spacing="8">{tags}</Stack> }
}

pub(super) fn render<const SERVER: bool>(size: Size, menu: bool) -> Html {
    let caption = format!("Size: {size:?}");
    let button =
        super::sample_actions::with_class(b::<SERVER>("Tag", "size", caption), "kit-size-choice");
    let sizes = menu.then(|| {
        let choices = ["XSmall", "Small", "Medium", "Large"]
            .map(|label| {
                b::<SERVER>(
                    "Tag",
                    &format!("size-{}", label.to_ascii_lowercase()),
                    label,
                )
            })
            .to_vec();
        foundation_ui_runtime::html! {<Stack>{choices}</Stack>}
    });
    let filled = section("tag-filled", "Default", "", row("filled", size));
    let outline = section("tag-outline", "Outline", "", row("outline", size));
    let rounded = section("tag-rounded", "Rounded", "", row("rounded", size));
    let square = section("tag-square", "Square", "", row("square", size));
    let palette = section("tag-colors", "Colors", "", colors(size));
    foundation_ui_runtime::html! {
        <Stack spacing="8" class="example-block">
            <Stack class="example-toolbar" axis="horizontal"><Stack>{button}{sizes}</Stack></Stack>
            <Stack class="kit-rows">{filled}{outline}{rounded}{square}{palette}</Stack>
        </Stack>
    }
}
