//! Compare the project summary with different spacing and label positions.
use super::{
    input_error, sample_actions, ActionError, Ctx, DescriptionList, ErrorTrace, Html, Menu,
    MenuCommand, MenuEntry, NonZeroUsize, Update, Visuals,
};
use crate::components::visuals::DescriptionItem;

const KEY: &str = "DescriptionList";
const REPOSITORY: &str = "https://github.com/longbridge/gpui-kit";

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
enum Size {
    XSmall,
    Small,
    #[default]
    Medium,
    Large,
}
impl Size {
    fn style(self) -> &'static str {
        match self {
            Self::XSmall | Self::Small => "small",
            Self::Medium => "medium",
            Self::Large => "large",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Popup {
    #[default]
    Closed,
    Size,
    Options,
}

#[derive(Default, Debug)]
pub(super) struct Gallery {
    vertical: bool,
    plain: bool,
    size: Size,
    open: Popup,
}

impl Gallery {
    pub(super) fn change(&mut self, command: &str) -> Result<Update, ErrorTrace<ActionError>> {
        let toggle = |choice| {
            if self.open == choice {
                Popup::Closed
            } else {
                choice
            }
        };
        self.open = match command {
            "size" => toggle(Popup::Size),
            "options" => toggle(Popup::Options),
            "repository-value" => return Ok(Update::None),
            _ => {
                match (self.open, command) {
                    (Popup::Options, "vertical") => self.vertical = !self.vertical,
                    (Popup::Options, "bordered") => self.plain = !self.plain,
                    (Popup::Size, "size-xsmall") => self.size = Size::XSmall,
                    (Popup::Size, "size-small") => self.size = Size::Small,
                    (Popup::Size, "size-medium") => self.size = Size::Medium,
                    (Popup::Size, "size-large") => self.size = Size::Large,
                    _ => return Err(input_error("Choose a visible summary option")),
                }
                Popup::Closed
            }
        };
        Ok(Update::Replace)
    }
    fn menu<const SERVER: bool>(
        &self,
        kind: Popup,
        label: String,
        items: &[(&str, &str, bool)],
    ) -> Html {
        let (key, style) = if kind == Popup::Size {
            ("size", "description-size joined-left")
        } else {
            ("options", "description-options joined-right")
        };
        let trigger = sample_actions::button::<SERVER, Visuals>(KEY, key, label.clone())
            .with_utility_classes(format!(
                "kit-alert-trigger description-trigger center-face {style}"
            ));
        let choices = items
            .iter()
            .map(|&(command, title, checked)| {
                let item = MenuCommand::new(
                    sample_actions::name(KEY, command),
                    title.to_owned(),
                    sample_actions::action::<SERVER, Visuals>(),
                    sample_actions::value(KEY, command),
                )
                .with_checked(checked);
                MenuEntry::Command(if SERVER {
                    item.with_action_state()
                } else {
                    item
                })
            })
            .collect();
        let mut menu = Menu::new(
            format!("description-list-{key}-menu"),
            label,
            trigger,
            choices,
        )
        .render(self.open == kind);
        if let Some(entries) = menu.children.get_mut(1) {
            for entry in &mut entries.children {
                crate::stories::explorer::catalog::sample_class(entry, "accordion-option avatar-choice");
            }
            crate::stories::explorer::catalog::sample_class(
                entries,
                &format!("accordion-menu popup-anchor-description-list-{key} popup-top-right"),
            );
        }
        menu
    }
    pub(super) fn render<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let size_title = foundation_i18n::text!(ctx, "Size");
        let size = self.menu::<SERVER>(
            Popup::Size,
            format!("{size_title}: {:?}", self.size),
            &[
                ("size-xsmall", "XSmall", self.size == Size::XSmall),
                ("size-small", "Small", self.size == Size::Small),
                ("size-medium", "Medium", self.size == Size::Medium),
                ("size-large", "Large", self.size == Size::Large),
            ],
        );
        let options = self.menu::<SERVER>(
            Popup::Options,
            foundation_i18n::text!(ctx, "Options").to_string(),
            &[
                ("vertical", "Vertical", self.vertical),
                ("bordered", "Bordered", !self.plain),
            ],
        );
        let summary =
            DescriptionList::new("description-list-sample", NonZeroUsize::new(3).unwrap())
                .with_appearance(self.vertical, !self.plain)
                .render_content(&entries::<SERVER>(), self.size.style());
        foundation_ui_runtime::html! {
            <Stack id="description-list-demo" class="description-demo" align="center">
                <Stack axis="horizontal" class="description-toolbar">{size}{options}</Stack>
                {summary}
            </Stack>
        }
    }
}

fn field(key: &str, label: &'static str, span: usize, value: Html) -> DescriptionItem {
    DescriptionItem::Field {
        name: format!("description-list-{key}").into(),
        label: label.into(),
        span: NonZeroUsize::new(span).unwrap_or(NonZeroUsize::MIN),
        value,
    }
}
fn pair(key: &str, label: &'static str, text: &'static str) -> DescriptionItem {
    let name = format!("description-list-{key}-value");
    field(
        key,
        label,
        1,
        foundation_ui_runtime::html! {<Text id={name} class="description-text">{text}</Text>},
    )
}
fn entries<const SERVER: bool>() -> [DescriptionItem; 9] {
    let repository = sample_actions::button::<SERVER, Visuals>(KEY, "repository-value", REPOSITORY)
        .with_utility_classes("description-link external-link")
        .render(true);
    [
        pair("name", "Name", "GPUI Component"),
        field("description", "Description", 3, paragraphs()),
        pair("version", "Version", "0.1.0"),
        pair("license", "License", "Apache-2.0"),
        pair("author", "Author", "Longbridge"),
        DescriptionItem::Divider("description-list-separator".into()),
        field("repository", "Repository", 2, repository),
        pair("category", "Category", "UI, Desktop, Framework"),
        pair(
            "platform",
            "This is a long label for Platform",
            "macOS, Windows, Linux",
        ),
    ]
}
fn paragraphs() -> Html {
    let intro = "UI components for building fantastic desktop application by using GPUI.";
    let tools = concat!(
        "Contains a lot of useful UI components, such as **Button**, **Input**, ",
        "**Table**, **List**, **Select**, **DatePicker** ...",
    );
    let last = "You can easily create your native desktop application by using GPUI Component.";
    let parts = tools
        .split("**")
        .enumerate()
        .map(|(index, text)| {
            let class = if index % 2 == 1 {
                "label-strong"
            } else {
                "label-plain"
            };
            foundation_ui_runtime::html! {<Text class={class}>{text}</Text>}
        })
        .collect::<Vec<_>>();
    foundation_ui_runtime::html! {
        <Stack id="description-list-description-value" class="description-copy">
            <Text id="description-list-description-paragraph-1" class="description-text">{intro}</Text>
            <Stack id="description-list-description-paragraph-2" class="description-text label-highlighted">{parts}</Stack>
            <Text id="description-list-description-paragraph-3" class="description-text">{last}</Text>
        </Stack>
    }
}
