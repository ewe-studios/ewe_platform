//! Keep the application clipboard workflow separate from the two desktop examples.
use super::{
    field_action, sample_actions, Clipboard, Context, Document, Html, Interaction, Site, TextInput,
    CLIPBOARD,
};
use crate::components::visuals::Icon;
use foundation_ui_runtime::action::ActionResult;

const FIXED: &str = "masked :false";
const DEFAULT: &str = "clipboard-default-copy";
const SUFFIX: &str = "clipboard-copy";

#[derive(Debug, Default)]
pub(super) struct Gallery {
    input: Option<String>,
    copied: Option<String>,
}

impl Gallery {
    fn text(&self) -> &str {
        self.input.as_deref().unwrap_or("https://github.com")
    }

    pub(super) fn render<const SERVER: bool>(&self) -> Html {
        let first = section(
            "default",
            "Default",
            "Copies a value supplied by the application.",
            command::<SERVER>(true, FIXED),
        );
        let field = sample_actions::with_class(
            TextInput::new(CLIPBOARD, "Text to copy")
                .with_change(field_action::<SERVER>())
                .render(self.text().to_owned()),
            "clip-field",
        );
        let suffix = command::<SERVER>(false, self.text());
        let row = foundation_ui_runtime::html! {
            <Stack class="clip-row" spacing="0">{field}{suffix}</Stack>
        };
        let second = section(
            "input",
            "With Input",
            "Copies the field's current value.",
            row,
        );
        let hidden = self.copied.is_none();
        let message = self
            .copied
            .as_deref()
            .map_or_else(String::new, |value| format!("Copied value: {value}"));
        foundation_ui_runtime::html! {
            <Stack id="clipboard-gallery" class="clip-section" spacing="36">
                {first}{second}
                <Stack id="clipboard-notice" hidden={hidden} class="kit-confirm-toast clipboard-notification">
                    <Text id="clipboard-confirmation" class="kit-confirm-result">{message}</Text>
                </Stack>
            </Stack>
        }
    }
}

pub(super) fn change<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    event: &Interaction<T>,
) -> ActionResult {
    let site = Site::Detail;
    if matches!(event.event_name.as_str(), "change" | "input")
        && site.owns(document, CLIPBOARD, event)
    {
        document.panel_state.messages.clipboard_gallery.input = Some(event.input_value.clone());
        return site.refresh::<SERVER>(ctx, document, "Clipboard", &[CLIPBOARD, SUFFIX]);
    }
    let value = if site.owns(document, DEFAULT, event) {
        FIXED
    } else if site.owns(document, SUFFIX, event) {
        document.panel_state.messages.clipboard_gallery.text()
    } else {
        return Err(super::input_error("Choose a clipboard action"));
    };
    if !matches!(event.event_name.as_str(), "tap" | "click") || event.input_value != value {
        return Err(super::input_error("Copy the displayed value"));
    }
    document.panel_state.messages.clipboard_gallery.copied = Some(value.to_owned());
    site.refresh::<SERVER>(
        ctx,
        document,
        "Clipboard",
        &["clipboard-notice", "clipboard-confirmation"],
    )
}

fn command<const SERVER: bool>(fixed: bool, value: &str) -> Html {
    let (name, label, glyph, class) = if fixed {
        (
            DEFAULT,
            "Copy value",
            "clipboard-default-icon",
            "clip-fixed",
        )
    } else {
        (SUFFIX, "Copy", "clipboard-suffix-icon", "clip-suffix")
    };
    let mut icon = Icon::new(glyph, "")
        .with_utility_classes("decorative-icon icon-tint clip-ink")
        .render("/explorer-media/copy.svg");
    for key in ["width", "height"] {
        icon.attributes.push((key.into(), "12".into()));
    }
    let face = if fixed {
        foundation_ui_runtime::html! {
            <Stack axis="horizontal" align="center" spacing="4">
                {icon}<Text id="clipboard-default-label" class="clip-label">"Copy value"</Text>
            </Stack>
        }
    } else {
        icon
    };
    Clipboard::new(name, label, field_action::<SERVER>()).render_with_content(
        value.to_owned(),
        face,
        &format!("clip-action center-face {class}"),
    )
}

fn section(key: &str, title: &str, description: &str, content: Html) -> Html {
    let heading = format!("clipboard-{key}-title");
    let caption = format!("clipboard-{key}-description");
    let frame = format!("clipboard-{key}-frame");
    foundation_ui_runtime::html! {
        <Stack class="clip-section" spacing="0">
            <Text id={heading} class="clip-heading">{title}</Text>
            <Text id={caption} class="clip-description">{description}</Text>
            <Stack id={frame} class="clip-frame" align="center" spacing="0">{content}</Stack>
        </Stack>
    }
}
