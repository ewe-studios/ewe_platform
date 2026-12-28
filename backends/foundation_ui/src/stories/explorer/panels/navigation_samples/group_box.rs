//! Render the five `GroupBox` Kit parity examples with independent named state.

use super::{ActionError, ErrorTrace, Html, button, gesture_action};
use crate::{
    components::{
        Checkbox, Radio, RadioGroup, RadioSize, Switch, SwitchColor, SwitchSize,
        navigation::{GroupBox, GroupBoxVariant},
    },
    shared::ui_base::{CheckState, SwitchState},
};

const EMAIL_OPTIONS: [(&str, &str); 3] = [
    ("group-box-email-all", "All activity"),
    ("group-box-email-product", "Product updates"),
    ("group-box-email-account", "Account activity"),
];

const APPEARANCE_OPTIONS: [(&str, &str, &str); 3] = [
    ("group-box-appearance-light", "Light", "light"),
    ("group-box-appearance-dark", "Dark", "dark"),
    ("group-box-appearance-system", "System", "system"),
];

#[derive(Debug)]
pub(in crate::stories::explorer::panels) struct Gallery {
    email: [bool; 3],
    filled_private_profile: bool,
    filled_private_contributions: bool,
    without_title_private_profile: bool,
    appearance: &'static str,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            email: [false, false, false],
            filled_private_profile: true,
            filled_private_contributions: false,
            without_title_private_profile: true,
            appearance: "system",
        }
    }
}

impl Gallery {
    pub(in crate::stories::explorer::panels) fn change(
        &mut self,
        command: &str,
    ) -> Result<(), ErrorTrace<ActionError>> {
        match command {
            "save-preferences" | "save-contributions" => Ok(()),
            "appearance-light" => {
                self.appearance = "light";
                Ok(())
            }
            "appearance-dark" => {
                self.appearance = "dark";
                Ok(())
            }
            "appearance-system" => {
                self.appearance = "system";
                Ok(())
            }
            "reset" => {
                *self = Self::default();
                Ok(())
            }
            _ => Err(super::input_error("Choose a GroupBox control")),
        }
    }

    pub(in crate::stories::explorer::panels) fn set_toggle(
        &mut self,
        source: &str,
        checked: bool,
    ) -> Result<(), ErrorTrace<ActionError>> {
        if let Some(index) = EMAIL_OPTIONS.iter().position(|(id, _)| *id == source) {
            self.email[index] = checked;
            return Ok(());
        }
        match source {
            "group-box-filled-private-profile" => self.filled_private_profile = checked,
            "group-box-filled-private-contributions" => {
                self.filled_private_contributions = checked;
            }
            "group-box-without-title-private-profile" => {
                self.without_title_private_profile = checked;
            }
            _ => return Err(super::input_error("Choose a GroupBox option")),
        }
        Ok(())
    }

    pub(in crate::stories::explorer::panels) fn owned_controls() -> &'static [&'static str] {
        &[
            "group-box-email-all",
            "group-box-email-product",
            "group-box-email-account",
            "group-box-filled-private-profile",
            "group-box-filled-private-contributions",
            "group-box-without-title-private-profile",
        ]
    }

    pub(in crate::stories::explorer::panels) fn render<const SERVER: bool>(
        &self,
        detail: bool,
    ) -> Html {
        let default_box = self.render_default::<SERVER>();
        if !detail {
            return foundation_ui_runtime::html! {
                <Stack id="group-box-preview" class="kit-gb-preview">{default_box}</Stack>
            };
        }
        let filled = self.render_filled::<SERVER>();
        let outlined = self.render_outlined::<SERVER>();
        let without_title = self.render_without_title::<SERVER>();
        let custom = render_custom();
        foundation_ui_runtime::html! {
            <Stack id="group-box-demo" class="kit-gb-page" spacing="46">
                {section("default", "Default", default_box)}
                {section("filled", "Filled", filled)}
                {section("outlined", "Outlined", outlined)}
                {section("without-title", "Without Title", without_title)}
                {section("custom", "Custom Style", custom)}
            </Stack>
        }
    }

    fn render_default<const SERVER: bool>(&self) -> Html {
        let mut items: Vec<Html> = EMAIL_OPTIONS
            .iter()
            .enumerate()
            .map(|(index, &(id, label))| {
                let checkbox = Checkbox::new(id, label, gesture_action::<SERVER>())
                    .with_utility_classes("kit-checkbox checkbox-show-label kit-gb-checkbox")
                    .with_visible_label();
                let checkbox = if SERVER {
                    checkbox.with_action_state()
                } else {
                    checkbox
                };
                checkbox.render(
                    if self.email[index] {
                        CheckState::Checked
                    } else {
                        CheckState::Unchecked
                    },
                    true,
                )
            })
            .collect();
        let save = button::<SERVER>("GroupBox", "save-preferences", "Save preferences")
            .with_utility_classes("kit-gb-primary-btn center-face")
            .render(true);
        items.push(save);
        GroupBox::new("group-box-default", Some("Email notifications".into()))
            .with_variant(GroupBoxVariant::Default)
            .with_style("group-box kit-gb-outer kit-gb-gap-default")
            .with_title_id("group-box-default-title")
            .with_title_classes("kit-gb-title")
            .with_content_id("group-box-default-content")
            .with_content_classes("kit-gb-content-default")
            .render(items, None)
    }

    fn render_filled<const SERVER: bool>(&self) -> Html {
        let profile = switch::<SERVER>(
            "group-box-filled-private-profile",
            "Make profile private and hide activity",
            self.filled_private_profile,
        );
        let contributions = switch::<SERVER>(
            "group-box-filled-private-contributions",
            "Include private contributions on my profile",
            self.filled_private_contributions,
        );
        let save = button::<SERVER>("GroupBox", "save-contributions", "Save")
            .with_utility_classes("kit-gb-primary-btn center-face")
            .render(true);
        let footer = foundation_ui_runtime::html! {
            <Text id="group-box-filled-footer" class="kit-gb-footer">Private contributions never reveal repository names.</Text>
        };
        GroupBox::new("group-box-filled", Some("Contributions & activity".into()))
            .with_variant(GroupBoxVariant::Filled)
            .with_style("group-box kit-gb-outer kit-gb-gap-box")
            .with_title_id("group-box-filled-title")
            .with_title_classes("kit-gb-title")
            .with_content_id("group-box-filled-content")
            .with_content_classes("kit-gb-content-filled")
            .render(vec![profile, contributions, save], Some(footer))
    }

    fn render_outlined<const SERVER: bool>(&self) -> Html {
        let mut group = RadioGroup::new("group-box-appearance", "Appearance");
        for &(id, label, value) in &APPEARANCE_OPTIONS {
            let cmd = format!("appearance-{value}");
            let radio = Radio::new(
                id,
                label,
                super::sample_actions::value("GroupBox", &cmd),
                super::sample_actions::action::<SERVER, super::Navigation>(),
            )
            .with_size(RadioSize::Medium)
            .with_utility_classes("kit-gb-radio")
            .with_property_updates();
            let radio = if SERVER {
                radio.with_action_state()
            } else {
                radio
            };
            group = group.with_option(radio, true);
        }
        let selected_value =
            super::sample_actions::value("GroupBox", &format!("appearance-{}", self.appearance));
        let radios = group.render(&selected_value, true);
        let radios = super::sample_actions::with_class(radios, "kit-gb-radio-group");
        GroupBox::new("group-box-outlined", Some("Appearance".into()))
            .with_variant(GroupBoxVariant::Outlined)
            .with_style("group-box kit-gb-outer kit-gb-gap-box")
            .with_title_id("group-box-outlined-title")
            .with_title_classes("kit-gb-title")
            .with_content_id("group-box-outlined-content")
            .with_content_classes("kit-gb-content-outlined")
            .render(vec![radios], None)
    }

    fn render_without_title<const SERVER: bool>(&self) -> Html {
        let profile = switch::<SERVER>(
            "group-box-without-title-private-profile",
            "Make profile private and hide activity",
            self.without_title_private_profile,
        );
        GroupBox::new("group-box-without-title", None)
            .with_variant(GroupBoxVariant::Outlined)
            .with_style("group-box kit-gb-outer")
            .with_content_id("group-box-without-title-content")
            .with_content_classes("kit-gb-content-outlined")
            .render(vec![profile], None)
    }
}

fn render_custom() -> Html {
    let body = foundation_ui_runtime::html! {
        <Stack id="group-box-custom-body" class="kit-gb-custom-text label-highlighted" axis="horizontal">
            <Text class="label-plain">{"You can use "}</Text>
            <Text class="label-strong">title_style</Text>
            <Text class="label-plain">{" to customize the style of the title. And any style in "}</Text>
            <Text class="label-strong">GroupBox</Text>
            <Text class="label-plain">{" will apply to the content container."}</Text>
        </Stack>
    };
    GroupBox::new("group-box-custom", Some("This is a custom style".into()))
        .with_variant(GroupBoxVariant::Outlined)
        .with_style("group-box kit-gb-custom-outer")
        .with_title_id("group-box-custom-title")
        .with_title_classes("kit-gb-custom-title")
        .with_content_id("group-box-custom-content")
        .with_content_classes("kit-gb-custom-content")
        .render(vec![body], None)
}

fn section(key: &str, title: &str, content: Html) -> Html {
    let heading_id = format!("group-box-{key}-heading");
    let frame_id = format!("group-box-{key}-frame");
    foundation_ui_runtime::html! {
        <Stack class="kit-gb-section" spacing="12">
            <Text id={heading_id} class="kit-gb-section-title">{title}</Text>
            <Stack id={frame_id} class="kit-gb-frame" align="center">{content}</Stack>
        </Stack>
    }
}

fn switch<const SERVER: bool>(name: &'static str, label: &'static str, checked: bool) -> Html {
    let control = Switch::new(name, label, gesture_action::<SERVER>())
        .with_size(SwitchSize::Medium)
        .with_color(SwitchColor::Neutral);
    let control = if SERVER {
        control.with_action_state()
    } else {
        control
    };
    super::sample_actions::with_class(
        control.render(SwitchState {
            checked,
            enabled: true,
        }),
        "kit-gb-switch",
    )
}
