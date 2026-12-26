//! Render the five Spinner gallery sections and size selector matching the Kit reference.

use super::{Html, Samples, Site, sample_actions};
use crate::components::{
    menus::{Menu, MenuCommand, MenuEntry, MenuPopupPlacement},
    overlays::{Spinner, SpinnerEasing, SpinnerIcon, SpinnerSize},
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum Choice {
    XSmall,
    Small,
    #[default]
    Medium,
    Large,
}

impl Choice {
    const ALL: [Self; 4] = [Self::XSmall, Self::Small, Self::Medium, Self::Large];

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

    const fn spinner_size(self) -> SpinnerSize {
        match self {
            Self::XSmall => SpinnerSize::XSmall,
            Self::Small => SpinnerSize::Small,
            Self::Medium => SpinnerSize::Medium,
            Self::Large => SpinnerSize::Large,
        }
    }
}

#[derive(Debug, Default)]
pub(super) struct Examples {
    size: Choice,
    menu: bool,
}

impl Examples {
    pub(super) fn change(&mut self, command: &str) -> bool {
        match command {
            "size" => {
                self.menu = !self.menu;
                return true;
            }
            "size-xsmall" => self.size = Choice::XSmall,
            "size-small" => self.size = Choice::Small,
            "size-medium" => self.size = Choice::Medium,
            "size-large" => self.size = Choice::Large,
            "reset" => *self = Self::default(),
            _ => return false,
        }
        self.menu = false;
        true
    }

    pub(super) fn render<const SERVER: bool>(&self, site: Site) -> Html {
        let spinner_size = self.size.spinner_size();
        if matches!(site, Site::Preview) {
            // Keep preview cards static so offscreen cards do not drive redraws.
            let preview_spinner = Spinner::new("spinner-default-0", "Loading")
                .with_size(spinner_size)
                .with_color_class("kit-spinner-fg")
                .with_utility_classes("static-preview")
                .render();
            return foundation_ui_runtime::html! { <Stack align="center">{preview_spinner}</Stack> };
        }

        let default_spinner = Spinner::new("spinner-default-0", "Loading")
            .with_size(spinner_size)
            .with_color_class("kit-spinner-fg")
            .render();

        let trigger = sample_actions::button::<SERVER, Samples>(
            "Spinner",
            "size",
            format!("Size: {}", self.size.label()),
        )
        .with_utility_classes("kit-alert-trigger");
        let entries = Choice::ALL
            .into_iter()
            .map(|choice| {
                let command = choice.command();
                let mut item = MenuCommand::new(
                    format!("spinner-{command}"),
                    choice.label(),
                    sample_actions::action::<SERVER, Samples>(),
                    sample_actions::value("Spinner", command),
                )
                .with_checked(choice == self.size)
                .with_utility_classes("kit-alert-choice");
                if SERVER {
                    item = item.with_action_state();
                }
                MenuEntry::Command(item)
            })
            .collect();
        let size_menu = Menu::new("spinner-size-menu", "Size", trigger, entries)
            .with_popup_id("spinner-size-choices")
            .with_popup_anchor("spinner-size")
            .with_popup_placement(MenuPopupPlacement::Dropdown)
            .with_popup_classes("kit-alert-menu popup-top-right popup-gap-4")
            .render(self.menu);
        let sections = render_sections(spinner_size, default_spinner);

        foundation_ui_runtime::html! {
            <Stack spacing="12" class="kit-spinner-page">
                <Stack class="example-toolbar" axis="horizontal">
                    {size_menu}
                </Stack>
                {sections}
            </Stack>
        }
    }
}

fn render_sections(spinner_size: SpinnerSize, default_spinner: Html) -> Html {
    let default_sec = section(
        "spinner-default",
        "Default",
        "An indeterminate loading indicator.",
        vec![default_spinner],
    );

    let color_sec = section(
        "spinner-color",
        "Color",
        "Use a color that suits the surrounding status.",
        vec![
            Spinner::new("spinner-color-0", "Loading")
                .with_size(spinner_size)
                .with_color_class("kit-spinner-blue")
                .render(),
            Spinner::new("spinner-color-1", "Loading")
                .with_size(spinner_size)
                .with_color_class("kit-spinner-green")
                .render(),
        ],
    );

    let custom_sec = section(
        "spinner-custom-size",
        "Custom size",
        "A fixed pixel size is also supported.",
        vec![
            Spinner::new("spinner-custom-0", "Loading")
                .with_size(SpinnerSize::Custom(64))
                .with_color_class("kit-spinner-fg")
                .render(),
        ],
    );

    let icon_sec = section(
        "spinner-icon",
        "Icon",
        "Replace the default spinner glyph.",
        vec![
            Spinner::new("spinner-icon-0", "Loading")
                .with_size(spinner_size)
                .with_icon(SpinnerIcon::LoaderCircle)
                .with_color_class("kit-spinner-fg")
                .render(),
            Spinner::new("spinner-icon-1", "Loading")
                .with_size(spinner_size)
                .with_icon(SpinnerIcon::LoaderCircle)
                .with_color_class("kit-spinner-cyan")
                .render(),
        ],
    );

    let easing_sec = section(
        "spinner-easing",
        "Easing",
        "Customize the rotation timing curve.",
        vec![
            Spinner::new("spinner-easing-0", "Loading")
                .with_size(spinner_size)
                .with_icon(SpinnerIcon::Loader)
                .with_easing(SpinnerEasing::Linear)
                .with_color_class("kit-spinner-fg")
                .render(),
            Spinner::new("spinner-easing-1", "Loading")
                .with_size(spinner_size)
                .with_icon(SpinnerIcon::Loader)
                .with_easing(SpinnerEasing::BounceEaseInOut)
                .with_color_class("kit-spinner-fg")
                .render(),
            Spinner::new("spinner-easing-2", "Loading")
                .with_size(spinner_size)
                .with_icon(SpinnerIcon::Loader)
                .with_easing(SpinnerEasing::EaseOutQuint)
                .with_color_class("kit-spinner-fg")
                .render(),
        ],
    );

    foundation_ui_runtime::html! {
        <Stack class="kit-spinner-sections" spacing="36">
            {default_sec}
            {color_sec}
            {custom_sec}
            {icon_sec}
            {easing_sec}
        </Stack>
    }
}

fn section(id: &str, title: &str, description: &str, items: Vec<Html>) -> Html {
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
                <Stack axis="horizontal" align="center" spacing="8" class="example-wrap kit-spinner-row">
                    {items}
                </Stack>
            </Stack>
        </Stack>
    }
}
