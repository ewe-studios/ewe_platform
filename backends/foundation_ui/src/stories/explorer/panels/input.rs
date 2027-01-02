//! Render the eighteen Kit `Input` sections and toolbar using `foundation_ui::components::TextInput` and `InputGroup`.

#[allow(dead_code)]
mod content;
#[allow(dead_code)]
mod layout;
#[allow(dead_code)]
mod menus;
#[allow(dead_code)]
mod tokens;

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};
use foundation_ui_wire::MountSurface;

use super::Site;
use crate::{
    components::{
        language::Label,
        messages::CLIPBOARD_VALUE_CLASS,
        overlays::{Popover, Tooltip, TooltipPlacement},
        visuals::Icon,
        Button, CancelButton, Checkbox, CheckboxSize, InlineTokenKind, InlineTokenRef, InputGroup,
        TextInput, TextInputSize,
    },
    shared::{
        input_format::{InputFormat, InputPurpose},
        phone_mask::PhoneMask,
        ui_base::CheckState,
    },
    stories::explorer::document::{input_error, with_state},
};

const METRICS: [&str; 7] = [
    "cpu.load",
    "cpu.temperature",
    "disk.cpu_wait",
    "disk.read_bytes",
    "memory.available",
    "memory.used",
    "network.received_bytes",
];

const COMPLETION_VARS: [(&str, &str); 8] = [
    ("EDITOR", "default editor"),
    ("HOME", "user home directory"),
    ("LANG", "locale identifier"),
    ("PATH", "executable search path"),
    ("PWD", "working directory"),
    ("SHELL", "login shell"),
    ("TERM", "terminal type"),
    ("USER", "current user name"),
];

const CONTENT_TYPES: [(&str, &str, InputPurpose, &str, &str, bool); 12] = [
    (
        "input-ct-name",
        "Name",
        InputPurpose::Name,
        "Full name",
        "Jane Doe",
        false,
    ),
    (
        "input-ct-username",
        "Username",
        InputPurpose::Username,
        "Username",
        "jane.doe",
        false,
    ),
    (
        "input-ct-password",
        "Password",
        InputPurpose::Password,
        "Current password",
        "current-password",
        true,
    ),
    (
        "input-ct-new-password",
        "New password",
        InputPurpose::NewPassword,
        "New password",
        "new-password",
        true,
    ),
    (
        "input-ct-otp",
        "One-time code",
        InputPurpose::OneTimeCode,
        "123456",
        "123456",
        false,
    ),
    (
        "input-ct-email",
        "Email",
        InputPurpose::Email,
        "Email address",
        "jane.doe@example.com",
        false,
    ),
    (
        "input-ct-phone",
        "Telephone",
        InputPurpose::Telephone,
        "Telephone number",
        "+1 415 555 0198",
        false,
    ),
    (
        "input-ct-url",
        "URL",
        InputPurpose::Url,
        "Website URL",
        "https://example.com",
        false,
    ),
    (
        "input-ct-card",
        "Credit card number",
        InputPurpose::CreditCardNumber,
        "Card number",
        "4242 4242 4242 4242",
        false,
    ),
    (
        "input-ct-exp",
        "Credit card expiration",
        InputPurpose::CreditCardExpiration,
        "MM/YY",
        "12/28",
        false,
    ),
    (
        "input-ct-cvc",
        "Credit card security code",
        InputPurpose::CreditCardSecurityCode,
        "CVC",
        "123",
        true,
    ),
    (
        "input-ct-postal",
        "Postal code",
        InputPurpose::PostalCode,
        "Postal code",
        "94107",
        false,
    ),
];

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum InputSizeChoice {
    XSmall,
    Small,
    #[default]
    Medium,
    Large,
}

impl InputSizeChoice {
    const ALL: [Self; 4] = [Self::XSmall, Self::Small, Self::Medium, Self::Large];

    const fn key(self) -> &'static str {
        match self {
            Self::XSmall => "xsmall",
            Self::Small => "small",
            Self::Medium => "medium",
            Self::Large => "large",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::XSmall => "XSmall",
            Self::Small => "Small",
            Self::Medium => "Medium",
            Self::Large => "Large",
        }
    }

    const fn input_size(self) -> TextInputSize {
        match self {
            Self::XSmall => TextInputSize::XSmall,
            Self::Small => TextInputSize::Small,
            Self::Medium => TextInputSize::Medium,
            Self::Large => TextInputSize::Large,
        }
    }

    fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|item| item.key() == key)
    }
}

#[derive(Debug)]
struct SingleTokenState {
    text: String,
    saved: Option<String>,
    readonly: bool,
    disabled: bool,
    status: Option<String>,
}

impl Default for SingleTokenState {
    fn default() -> Self {
        Self {
            text: String::from("Ask @alice to review [Image 1] 🙂"),
            saved: Some(String::from("Ask @alice to review [Image 1] 🙂")),
            readonly: false,
            disabled: false,
            status: None,
        }
    }
}

impl SingleTokenState {
    fn references(&self) -> Vec<InlineTokenRef> {
        let mut found = Vec::new();
        let mut cursor = 0;
        while cursor < self.text.len() {
            let mut next_match: Option<(InlineTokenKind, usize, usize)> = None;
            for kind in InlineTokenKind::ALL {
                let needle = kind.copied_text();
                if let Some(rel) = self.text[cursor..].find(needle) {
                    let start = cursor + rel;
                    let end = start + needle.len();
                    if next_match.is_none_or(|(_, best_start, _)| start < best_start) {
                        next_match = Some((kind, start, end));
                    }
                }
            }
            let Some((kind, start, end)) = next_match else {
                break;
            };
            found.push(InlineTokenRef {
                kind,
                range: start..end,
            });
            cursor = end;
        }
        found
    }

    fn insert(&mut self, kind: InlineTokenKind) {
        if self.readonly || self.disabled {
            return;
        }
        if self
            .text
            .chars()
            .next_back()
            .is_some_and(|ch| !ch.is_whitespace())
        {
            self.text.push(' ');
        }
        self.text.push_str(kind.copied_text());
        self.text.push(' ');
    }
}

#[allow(clippy::struct_excessive_bools)]
#[derive(Debug)]
pub(super) struct State {
    size: layout::Size,
    menus: menus::State,
    tokens: tokens::State,
    story_size: InputSizeChoice,
    size_open: bool,
    input1: String,
    input2: String,
    disabled_text: String,
    readonly_text: String,
    password: String,
    password_revealed: bool,
    content_values: [String; 12],
    content_revealed: [bool; 12],
    center_text: String,
    right_text: String,
    prefix1: String,
    both1: String,
    suffix1: String,
    complete: String,
    complete_disabled: String,
    currency: String,
    phone: String,
    pattern: String,
    validation: String,
    escape_text: String,
    custom_text: String,
    context_text: String,
    context_open: bool,
    context_status: Option<String>,
    color_text: String,
    single_tokens: SingleTokenState,
    metric: String,
    metric_open: bool,
    completion: String,
    completion_open: bool,
    completion_status: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            size: layout::Size::default(),
            menus: menus::State::default(),
            tokens: tokens::State::default(),
            story_size: InputSizeChoice::Medium,
            size_open: false,
            input1: String::from("Hello 世界，this is GPUI component, this is a long text."),
            input2: String::new(),
            disabled_text: String::from("This is disabled input"),
            readonly_text: String::from("This is read-only input"),
            password: String::from("this-is-password-中文🚀🎉"),
            password_revealed: false,
            content_values: CONTENT_TYPES.map(|(_, _, _, _, initial, _)| initial.to_owned()),
            content_revealed: [false; 12],
            center_text: String::from("Centered Text"),
            right_text: String::from("Right Aligned Text"),
            prefix1: String::new(),
            both1: String::new(),
            suffix1: String::new(),
            complete: String::from("jane.doe@example.com"),
            complete_disabled: String::from("disabled.account@example.com"),
            currency: String::new(),
            phone: String::new(),
            pattern: String::new(),
            validation: String::new(),
            escape_text: String::new(),
            custom_text: String::new(),
            context_text: String::new(),
            context_open: false,
            context_status: None,
            color_text: String::from("Custom text color input"),
            single_tokens: SingleTokenState::default(),
            metric: String::new(),
            metric_open: false,
            completion: String::new(),
            completion_open: false,
            completion_status: String::from("Enter submits when no menu is open."),
        }
    }
}

pub(super) fn title(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Input")
}

pub(super) fn field<const SERVER: bool>(
    name: &'static str,
    label: Cow<'static, str>,
    action: &str,
    size_class: &str,
) -> TextInput {
    let input = TextInput::new(name, label)
        .with_change(action.to_owned())
        .with_utility_classes(size_class.to_owned());
    if SERVER {
        input.with_action_state()
    } else {
        input
    }
}

pub(super) fn button<const SERVER: bool>(
    name: &'static str,
    label: Cow<'static, str>,
    action: &str,
) -> Button {
    let button = Button::new(name, label, action.to_owned());
    if SERVER {
        button.with_action_state()
    } else {
        button
    }
}

fn action_ref<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerSubmit, String>()
    } else {
        typed_action_reference::<LocalSubmit, String>()
    }
}

fn input_field<const SERVER: bool>(
    name: impl Into<Cow<'static, str>>,
    label: impl Into<foundation_ui_runtime::view::template_types::HtmlText>,
    size: TextInputSize,
    action: &str,
) -> TextInput {
    let field = TextInput::new(name, label)
        .with_size(size)
        .with_change(action.to_owned());
    if SERVER {
        field.with_action_state()
    } else {
        field
    }
}

fn icon_btn<const SERVER: bool>(
    id: impl Into<Cow<'static, str>>,
    label: &str,
    value: &str,
    asset: &str,
    classes: &str,
    action: &str,
    enabled: bool,
) -> Html {
    let id = id.into();
    let mut icon = Icon::new(format!("{id}-icon"), label.to_owned())
        .with_utility_classes("icon-tint kit-ig-btn-icon")
        .render(asset.to_owned());
    icon.attributes.extend([
        ("width".into(), "14".into()),
        ("height".into(), "14".into()),
    ]);
    let mut btn = Button::new(id, label.to_owned(), action.to_owned())
        .with_value(value.to_owned())
        .with_utility_classes(format!("kit-ig-icon-btn center-face {classes}"));
    if SERVER {
        btn = btn.with_action_state();
    }
    btn.render_with_content(icon, enabled)
}

fn clear_btn<const SERVER: bool>(
    id: &'static str,
    value: &'static str,
    action: &str,
    enabled: bool,
) -> Html {
    icon_btn::<SERVER>(
        id,
        "Clear",
        value,
        "/explorer-media/close.svg",
        "",
        action,
        enabled,
    )
}

fn info_btn<const SERVER: bool>(id: &'static str, action: &str, enabled: bool) -> Html {
    icon_btn::<SERVER>(
        id,
        "Info",
        &format!("info:{id}"),
        "/explorer-media/info.svg",
        "",
        action,
        enabled,
    )
}

fn text_btn<const SERVER: bool>(
    id: &str,
    label: &str,
    value: &str,
    classes: &str,
    action: &str,
    enabled: bool,
) -> Html {
    let mut btn = Button::new(id.to_owned(), label.to_owned(), action.to_owned())
        .with_value(value.to_owned())
        .with_utility_classes(classes.to_owned());
    if SERVER {
        btn = btn.with_action_state();
    }
    btn.render(enabled)
}

fn section(id: &str, title: &str, description: &str, body: Html) -> Html {
    let heading = format!("{id}-heading");
    let caption = format!("{id}-description");
    let frame = format!("{id}-frame");
    let title = title.to_owned();
    let description = description.to_owned();
    foundation_ui_runtime::html! {
        <Stack id={id.to_owned()} class="kit-section" spacing="0">
            <Text id={heading} class="kit-alert-section-title">{title}</Text>
            <Text id={caption} class="kit-alert-caption">{description}</Text>
            <Stack id={frame} class="kit-alert-frame" align="center" spacing="0">
                {body}
            </Stack>
        </Stack>
    }
}

fn narrow_col(items: Vec<Html>) -> Html {
    foundation_ui_runtime::html! {
        <Stack width="512" spacing="15" class="kit-input-col">{items}</Stack>
    }
}

fn render_toolbar<const SERVER: bool>(state: &State, action: &str) -> Html {
    let trigger = text_btn::<SERVER>(
        "input-story-size",
        &format!("Size: {}", state.story_size.label()),
        "size:toggle",
        "kit-textarea-size-trigger",
        action,
        true,
    );
    let menu = state
        .size_open
        .then(|| {
            let items = InputSizeChoice::ALL
                .into_iter()
                .map(|choice| {
                    let mut btn = Button::new(
                        format!("input-story-size-{}", choice.key()),
                        choice.label(),
                        action.to_owned(),
                    )
                    .with_value(format!("size:{}", choice.key()))
                    .with_utility_classes("picker-option menu-item")
                    .with_selected(choice == state.story_size);
                    if SERVER {
                        btn = btn.with_action_state();
                    }
                    btn.render(true)
                })
                .collect::<Vec<_>>();
            let mut popup = Popover::new("input-story-size-menu", "Select size")
                .with_anchor("input-story-size")
                .with_utility_classes("kit-textarea-size-menu");
            popup.open();
            popup.render(foundation_ui_runtime::html! {
                <Stack width="126" spacing="2">{items}</Stack>
            })
        })
        .flatten();
    foundation_ui_runtime::html! {
        <Stack class="kit-textarea-toolbar" align="end">
            <Stack>{trigger}{menu}</Stack>
        </Stack>
    }
}

#[allow(clippy::too_many_lines)]
fn render_upper_sections<const SERVER: bool>(
    state: &State,
    size: TextInputSize,
    action: &str,
) -> Vec<Html> {
    let mut default_group = InputGroup::new(
        "input-default-1-group",
        input_field::<SERVER>("input-default-1", "Default text", size, action).with_public_draft(),
    )
    .with_size(size)
    .with_utility_classes("kit-ig-frame");
    if !state.input1.is_empty() {
        default_group = default_group.with_inline_end(clear_btn::<SERVER>(
            "input-default-1-clear",
            "clear:input1",
            action,
            true,
        ));
    }
    let email_input = input_field::<SERVER>("input-default-2", "Email", size, action)
        .with_email_role()
        .with_placeholder("Enter text here...")
        .with_public_draft()
        .render(state.input2.clone());

    let disabled_input = TextInput::new("input-state-disabled", "Disabled input")
        .with_size(size)
        .with_utility_classes("kit-input-disabled")
        .render_enabled(state.disabled_text.clone(), false);
    let readonly_input = TextInput::new("input-state-readonly", "Read-only input")
        .with_size(size)
        .read_only()
        .render(state.readonly_text.clone());
    let eye_asset = if state.password_revealed {
        "/explorer-media/eye-off.svg"
    } else {
        "/explorer-media/eye.svg"
    };
    let mut pw_group = InputGroup::new(
        "input-state-password-group",
        input_field::<SERVER>("input-state-password", "Password", size, action)
            .with_placeholder("Enter your password...")
            .with_purpose(InputPurpose::Password)
            .masked(!state.password_revealed),
    )
    .with_size(size)
    .with_utility_classes("kit-ig-frame")
    .with_inline_end(icon_btn::<SERVER>(
        "input-state-password-toggle",
        "Toggle password visibility",
        "toggle:password",
        eye_asset,
        "",
        action,
        true,
    ));
    if !state.password.is_empty() {
        pw_group = pw_group.with_inline_end(clear_btn::<SERVER>(
            "input-state-password-clear",
            "clear:password",
            action,
            true,
        ));
    }

    let ct_rows = CONTENT_TYPES
        .iter()
        .enumerate()
        .map(|(ix, &(id, label, purpose, placeholder, _, mask_toggle))| {
            let label_node = Label::new(format!("{id}-label"), label)
                .with_utility_classes("kit-input-ct-label")
                .render();
            let control = if mask_toggle {
                let revealed = state.content_revealed[ix];
                let asset = if revealed {
                    "/explorer-media/eye-off.svg"
                } else {
                    "/explorer-media/eye.svg"
                };
                let mut field =
                    input_field::<SERVER>(id, label, size, action).with_placeholder(placeholder);
                if revealed {
                    // Keep the content-type role class while showing plain text.
                    field = field.with_utility_classes(purpose.class());
                } else {
                    field = field.with_purpose(purpose);
                }
                InputGroup::new(format!("{id}-group"), field)
                    .with_size(size)
                    .with_utility_classes("kit-ig-frame kit-input-ct-control")
                    .with_inline_end(icon_btn::<SERVER>(
                        format!("{id}-toggle"),
                        "Toggle password visibility",
                        &format!("toggle:ct:{ix}"),
                        asset,
                        "",
                        action,
                        true,
                    ))
                    .render_frame(state.content_values[ix].clone(), true)
            } else {
                input_field::<SERVER>(id, label, size, action)
                    .with_placeholder(placeholder)
                    .with_purpose(purpose)
                    .with_utility_classes("kit-input-ct-control")
                    .render(state.content_values[ix].clone())
            };
            foundation_ui_runtime::html! {
                <Stack axis="horizontal" align="center" spacing="12" class="kit-input-ct-row">
                    {label_node}
                    {control}
                </Stack>
            }
        })
        .collect::<Vec<_>>();

    let centered = input_field::<SERVER>("input-align-center", "Centered text", size, action)
        .with_placeholder("Enter text to test center layout...")
        .with_center_aligned()
        .with_utility_classes("kit-input-flex-1")
        .render(state.center_text.clone());
    let right = input_field::<SERVER>("input-align-right", "Right aligned text", size, action)
        .with_placeholder("Enter text to test right layout...")
        .with_right_aligned()
        .with_utility_classes("kit-input-flex-1")
        .render(state.right_text.clone());

    let align_row = foundation_ui_runtime::html! {
        <Stack width="512" axis="horizontal" align="center" spacing="16" class="kit-input-align-row">
            {centered}
            {right}
        </Stack>
    };

    vec![
        section(
            "input-default",
            "Default",
            "Text, email, and clearable inputs.",
            narrow_col(vec![
                default_group.render_frame(state.input1.clone(), true),
                email_input,
            ]),
        ),
        section(
            "input-states",
            "States",
            "Disabled, read-only and revealable password inputs.",
            narrow_col(vec![
                disabled_input,
                readonly_input,
                pw_group.render_frame(state.password.clone(), true),
            ]),
        ),
        section(
            "input-content-type",
            "Content type",
            "Content types adapt input behavior.",
            narrow_col(ct_rows),
        ),
        section(
            "input-alignment",
            "Alignment",
            "Align text to the center or end.",
            align_row,
        ),
    ]
}

#[allow(clippy::too_many_lines)]
fn render_middle_sections<const SERVER: bool>(
    state: &State,
    size: TextInputSize,
    action: &str,
) -> Vec<Html> {
    let mut prefix_group = InputGroup::new(
        "input-prefix-group",
        input_field::<SERVER>("input-prefix", "Search some thing", size, action)
            .with_placeholder("Search some thing..."),
    )
    .with_size(size)
    .with_utility_classes("kit-ig-frame")
    .with_inline_start(InputGroup::addon_icon(
        "input-prefix-search-icon",
        "Search",
        "/explorer-media/search.svg",
        14,
    ));
    if !state.prefix1.is_empty() {
        prefix_group = prefix_group.with_inline_end(clear_btn::<SERVER>(
            "input-prefix-clear",
            "clear:prefix1",
            action,
            true,
        ));
    }

    let mut both_group = InputGroup::new(
        "input-both-group",
        input_field::<SERVER>("input-both", "Prefix and suffix", size, action)
            .with_placeholder("This input have prefix and suffix."),
    )
    .with_size(size)
    .with_utility_classes("kit-ig-frame")
    .with_inline_start(InputGroup::addon_icon(
        "input-both-search-icon",
        "Search",
        "/explorer-media/search.svg",
        14,
    ));
    if !state.both1.is_empty() {
        both_group = both_group.with_inline_end(clear_btn::<SERVER>(
            "input-both-clear",
            "clear:both1",
            action,
            true,
        ));
    }
    both_group = both_group.with_inline_end(info_btn::<SERVER>("input-both-info", action, true));

    let mut suffix_group = InputGroup::new(
        "input-suffix-group",
        input_field::<SERVER>("input-suffix", "Alphanumeric only", size, action)
            .with_placeholder("This input only support [a-zA-Z0-9] characters.")
            .with_format(InputFormat::AsciiAlphanumeric),
    )
    .with_size(size)
    .with_utility_classes("kit-ig-frame");
    if !state.suffix1.is_empty() {
        suffix_group = suffix_group.with_inline_end(clear_btn::<SERVER>(
            "input-suffix-clear",
            "clear:suffix1",
            action,
            true,
        ));
    }
    suffix_group =
        suffix_group.with_inline_end(info_btn::<SERVER>("input-suffix-info", action, true));

    let mut complete_group = InputGroup::new(
        "input-complete-group",
        input_field::<SERVER>("input-complete", "Search account", size, action)
            .with_placeholder("Search account..."),
    )
    .with_size(size)
    .with_utility_classes("kit-ig-frame")
    .with_inline_start(InputGroup::addon_icon(
        "input-complete-search-icon",
        "Search",
        "/explorer-media/search.svg",
        14,
    ));
    if !state.complete.is_empty() {
        complete_group = complete_group.with_inline_end(clear_btn::<SERVER>(
            "input-complete-clear",
            "clear:complete",
            action,
            true,
        ));
    }
    complete_group =
        complete_group.with_inline_end(info_btn::<SERVER>("input-complete-info", action, true));

    let complete_disabled_group = InputGroup::new(
        "input-complete-disabled-group",
        TextInput::new("input-complete-disabled", "Disabled account")
            .with_size(size)
            .with_placeholder("Search account..."),
    )
    .with_size(size)
    .with_utility_classes("kit-ig-frame")
    .with_inline_start(InputGroup::addon_icon(
        "input-complete-disabled-search-icon",
        "Search",
        "/explorer-media/search.svg",
        14,
    ))
    .with_inline_end(info_btn::<SERVER>(
        "input-complete-disabled-info",
        action,
        false,
    ));

    let currency_input = input_field::<SERVER>("input-currency", "Currency", size, action)
        .with_format(InputFormat::Decimal { fraction_digits: 3 })
        .render(state.currency.clone());
    let currency_readout = format!("Value: {:?}", state.currency);

    let phone_input = input_field::<SERVER>("input-phone", "Phone mask", size, action)
        .with_phone_mask()
        .with_placeholder("(___)-___-____")
        .render(state.phone.clone());
    let phone_formatted = format!("Value: {:?}", PhoneMask::format(&state.phone));
    let phone_raw = format!("Unmask Value: {:?}", state.phone);

    let mask_format = InputFormat::Pattern("AAA-###-AAA");
    let mask_input = input_field::<SERVER>("input-pattern", "Mask pattern", size, action)
        .with_format(mask_format)
        .with_placeholder("___-___-___")
        .render(state.pattern.clone());
    let mask_formatted = format!(
        "Value: {:?}",
        mask_format.display(&state.pattern).unwrap_or_default()
    );
    let mask_raw = format!("Unmask Value: {:?}", state.pattern);

    let validation_input = input_field::<SERVER>("input-validation", "Validation", size, action)
        .with_format(InputFormat::Float)
        .with_placeholder("validate to limit float number.")
        .render(state.validation.clone());

    let mut escape_group = InputGroup::new(
        "input-escape-group",
        input_field::<SERVER>("input-escape", "Clear on Escape", size, action)
            .with_placeholder("Enter text and clear it by pressing ESC")
            .with_clear_on_escape(),
    )
    .with_size(size)
    .with_utility_classes("kit-ig-frame");
    if !state.escape_text.is_empty() {
        escape_group = escape_group.with_inline_end(clear_btn::<SERVER>(
            "input-escape-clear",
            "clear:escape",
            action,
            true,
        ));
    }

    let currency_readout_node = foundation_ui_runtime::html! {
        <Text id="input-currency-value" class="kit-input-readout-center">{currency_readout}</Text>
    };
    let phone_readout_node = foundation_ui_runtime::html! {
        <Stack align="center" spacing="2" class="kit-input-readout-stack">
            <Text id="input-phone-value" class="kit-input-readout-center">{phone_formatted}</Text>
            <Text id="input-phone-unmask" class="kit-input-readout-center">{phone_raw}</Text>
        </Stack>
    };
    let mask_readout_node = foundation_ui_runtime::html! {
        <Stack align="center" spacing="2" class="kit-input-readout-stack">
            <Text id="input-pattern-value" class="kit-input-readout-center">{mask_formatted}</Text>
            <Text id="input-pattern-unmask" class="kit-input-readout-center">{mask_raw}</Text>
        </Stack>
    };

    vec![
        section(
            "input-prefix-suffix",
            "Prefix and suffix",
            "Add icons or actions inside the field.",
            narrow_col(vec![
                prefix_group.render_frame(state.prefix1.clone(), true),
                both_group.render_frame(state.both1.clone(), true),
                suffix_group.render_frame(state.suffix1.clone(), true),
            ]),
        ),
        section(
            "input-composed-states",
            "Composed states",
            "Composed inputs support disabled state.",
            narrow_col(vec![
                complete_group.render_frame(state.complete.clone(), true),
                complete_disabled_group.render_frame(state.complete_disabled.clone(), false),
            ]),
        ),
        section(
            "input-currency-sec",
            "Currency",
            "Format currency while retaining its value.",
            narrow_col(vec![currency_input, currency_readout_node]),
        ),
        section(
            "input-phone-sec",
            "Phone mask",
            "Expose formatted and raw phone values.",
            narrow_col(vec![phone_input, phone_readout_node]),
        ),
        section(
            "input-pattern-sec",
            "Mask pattern",
            "Combine letter and number placeholders.",
            narrow_col(vec![mask_input, mask_readout_node]),
        ),
        section(
            "input-validation-sec",
            "Validation",
            "Validate values while the user types.",
            narrow_col(vec![validation_input]),
        ),
        section(
            "input-escape-sec",
            "Clear on Escape",
            "Clear a value with its action or Escape.",
            narrow_col(vec![
                escape_group.render_frame(state.escape_text.clone(), true)
            ]),
        ),
    ]
}

#[allow(clippy::too_many_lines)]
fn render_lower_sections<const SERVER: bool>(
    state: &State,
    size: TextInputSize,
    action: &str,
) -> Vec<Html> {
    let focused_readout = TextInput::focused_value("input-focused-value", "Value: None");

    let custom_input =
        input_field::<SERVER>("input-custom-field", "Custom appearance", size, action)
            .with_appearance(false)
            .with_placeholder("Custom Input use monospace, 0123456789.")
            .with_utility_classes("kit-input-custom-field")
            .render(state.custom_text.clone());

    let context_field = input_field::<SERVER>("input-context-field", "Context menu", size, action)
        .with_placeholder("Input with custom context menu...")
        .with_context_menu("input-context-open");
    let context_node = context_field.render(state.context_text.clone());
    let context_trigger = text_btn::<SERVER>(
        "input-context-open",
        "Custom menu",
        "context:toggle",
        "kit-textarea-hidden-trigger",
        action,
        true,
    );
    let context_menu = state
        .context_open
        .then(|| {
            let custom = text_btn::<SERVER>(
                "input-context-custom",
                "Custom Action",
                "context:custom",
                "menu-item",
                action,
                true,
            );
            let copy = Button::new("input-context-copy", "Copy", action.to_owned())
                .with_value(state.context_text.clone())
                .with_utility_classes(format!("menu-item {CLIPBOARD_VALUE_CLASS}"))
                .render(!state.context_text.is_empty());
            let paste = context_field
                .paste_action(
                    Button::new("input-context-paste", "Paste", action.to_owned())
                        .with_utility_classes("menu-item"),
                )
                .render(true);
            let close = CancelButton::new("input-context-close", "Cancel", action.to_owned())
                .with_value("context:close")
                .with_utility_classes("menu-item")
                .render(true);
            let mut popup = Popover::new("input-context-popup", "Context menu")
                .with_anchor("input-context-field");
            popup.open();
            popup.render(foundation_ui_runtime::html! {
                <Stack width="188" spacing="2">{custom}{copy}{paste}{close}</Stack>
            })
        })
        .flatten();
    let context_status = state.context_status.as_ref().map(|status| {
        let status = status.clone();
        foundation_ui_runtime::html! {
            <Text id="input-context-status" class="kit-ig-caption">{status}</Text>
        }
    });

    let color_input = input_field::<SERVER>("input-color-field", "Text color", size, action)
        .with_placeholder("Type something...")
        .with_utility_classes("kit-input-color-text")
        .render(state.color_text.clone());

    let tokens_sec = render_single_tokens::<SERVER>(&state.single_tokens, size, action);

    let metric_input = input_field::<SERVER>("input-metric-field", "Metric list", size, action)
        .with_placeholder("Metric, such as cpu.load")
        .with_submit(action.to_owned())
        .render(state.metric.clone());
    let metric_menu = state
        .metric_open
        .then(|| {
            let query = state.metric.to_ascii_lowercase();
            let items = METRICS
                .into_iter()
                .filter(|item| item.contains(&query) && *item != query)
                .enumerate()
                .map(|(ix, item)| {
                    text_btn::<SERVER>(
                        &format!("input-metric-item-{ix}"),
                        item,
                        &format!("metric:{item}"),
                        "menu-item",
                        action,
                        true,
                    )
                })
                .collect::<Vec<_>>();
            (!items.is_empty())
                .then(|| {
                    let mut popup = Popover::new("input-metric-popup", "Metric suggestions")
                        .with_anchor("input-metric-field");
                    popup.open();
                    popup.render(foundation_ui_runtime::html! {
                        <Stack width="512" spacing="2">{items}</Stack>
                    })
                })
                .flatten()
        })
        .flatten();

    let completion_input = input_field::<SERVER>(
        "input-completion-field",
        "Variable completion",
        size,
        action,
    )
    .with_placeholder("Type $ to complete a variable")
    .with_submit(action.to_owned())
    .render(state.completion.clone());
    let completion_menu = state
        .completion_open
        .then(|| {
            let query = state
                .completion
                .rsplit_once('$')
                .map_or_default(|(_, q)| q.to_ascii_lowercase());
            let items = COMPLETION_VARS
                .into_iter()
                .filter(|(name, _)| name.to_ascii_lowercase().contains(&query))
                .enumerate()
                .map(|(ix, (name, desc))| {
                    text_btn::<SERVER>(
                        &format!("input-completion-item-{ix}"),
                        &format!("{name}  {desc}"),
                        &format!("complete:{name}"),
                        "menu-item",
                        action,
                        true,
                    )
                })
                .collect::<Vec<_>>();
            (!items.is_empty())
                .then(|| {
                    let mut popup = Popover::new("input-completion-popup", "Variable completion")
                        .with_anchor("input-completion-field");
                    popup.open();
                    popup.render(foundation_ui_runtime::html! {
                        <Stack width="288" spacing="2">{items}</Stack>
                    })
                })
                .flatten()
        })
        .flatten();
    let completion_status = state.completion_status.clone();

    let focused_box = foundation_ui_runtime::html! {
        <Stack width="512" align="center" class="kit-input-col">
            {focused_readout}
        </Stack>
    };
    let custom_box = foundation_ui_runtime::html! {
        <Stack class="kit-input-custom-box">{custom_input}</Stack>
    };
    let context_box = foundation_ui_runtime::html! {
        <Stack class="kit-input-col" spacing="6">
            {context_node}
            {context_trigger}
            {context_menu}
            {context_status}
        </Stack>
    };
    let metric_box = foundation_ui_runtime::html! {
        <Stack class="kit-input-col" spacing="4">{metric_input}{metric_menu}</Stack>
    };
    let completion_box = foundation_ui_runtime::html! {
        <Stack class="kit-input-col" spacing="8">
            {completion_input}
            {completion_menu}
            <Text id="input-completion-status" class="kit-ig-caption">{completion_status}</Text>
        </Stack>
    };

    vec![
        section(
            "input-focused-sec",
            "Focused value",
            "Read the value of the focused input.",
            focused_box,
        ),
        section(
            "input-custom-sec",
            "Custom appearance",
            "Remove the default field appearance.",
            narrow_col(vec![custom_box]),
        ),
        section(
            "input-context-sec",
            "Context menu",
            "Add actions to the editing menu.",
            narrow_col(vec![context_box]),
        ),
        section(
            "input-color-sec",
            "Text color",
            "Apply a semantic text color.",
            narrow_col(vec![color_input]),
        ),
        tokens_sec,
        section(
            "input-list-sec",
            "List",
            "A list under the field helps type a value without limiting it: any text is accepted. The list searches as you type, here with a simulated remote search. Down and Up highlight a row, Enter accepts it, and Enter with none highlighted submits the text.",
            narrow_col(vec![metric_box]),
        ),
        section(
            "input-completion-sec",
            "Completion",
            "The application owns the candidates, the menu and the keys it captures; type $ to complete a variable.",
            narrow_col(vec![completion_box]),
        ),
    ]
}

#[allow(clippy::too_many_lines)]
fn render_single_tokens<const SERVER: bool>(
    tokens: &SingleTokenState,
    size: TextInputSize,
    action: &str,
) -> Html {
    let refs = tokens.references();
    let mut editor = input_field::<SERVER>("input-single-tokens", "Message", size, action)
        .with_atomic_ranges(refs.iter().map(|item| item.range.clone()));
    if tokens.readonly {
        editor = editor.read_only();
    }

    let toolbar_specs = [
        ("cmd", InlineTokenKind::Command, "input-single-tokens-cmd"),
        ("img", InlineTokenKind::Image, "input-single-tokens-img"),
        ("skill", InlineTokenKind::Skill, "input-single-tokens-skill"),
        (
            "mention",
            InlineTokenKind::Mention,
            "input-single-tokens-mention",
        ),
    ];
    let mut group = InputGroup::new("input-single-tokens-group", editor)
        .with_size(size)
        .with_utility_classes("kit-ig-frame");
    for (cmd, kind, id) in toolbar_specs {
        let btn = icon_btn::<SERVER>(
            id,
            kind.action_label(),
            &format!("tokens:insert:{cmd}"),
            kind.icon_asset(),
            "kit-textarea-token-icon-btn",
            action,
            !tokens.disabled && !tokens.readonly,
        );
        let tipped = Tooltip::new(format!("{id}-tip"), kind.action_label())
            .with_placement(TooltipPlacement::TopCenter)
            .with_desktop_trigger()
            .render(Some(btn));
        group = group.with_inline_end(tipped);
    }
    group = group.with_inline_end(text_btn::<SERVER>(
        "input-single-tokens-send",
        "Send",
        "tokens:send",
        "kit-confirm-button kit-confirm-primary kit-textarea-send-btn",
        action,
        !tokens.disabled,
    ));
    let composer = group.render_frame(tokens.text.clone(), !tokens.disabled);

    let save_btn = text_btn::<SERVER>(
        "input-single-tokens-save",
        "Save draft",
        "tokens:save",
        "kit-textarea-outline-btn",
        action,
        !tokens.disabled,
    );
    let restore_btn = text_btn::<SERVER>(
        "input-single-tokens-restore",
        "Restore draft",
        "tokens:restore",
        "kit-textarea-outline-btn",
        action,
        tokens.saved.is_some() && !tokens.readonly && !tokens.disabled,
    );
    let mut readonly_box = Checkbox::new(
        "input-single-tokens-readonly",
        "Readonly",
        action.to_owned(),
    )
    .with_size(CheckboxSize::Small)
    .with_visible_label()
    .with_utility_classes("kit-textarea-checkbox");
    let mut disabled_box = Checkbox::new(
        "input-single-tokens-disabled",
        "Disabled",
        action.to_owned(),
    )
    .with_size(CheckboxSize::Small)
    .with_visible_label()
    .with_utility_classes("kit-textarea-checkbox");
    if SERVER {
        readonly_box = readonly_box.with_action_state();
        disabled_box = disabled_box.with_action_state();
    }
    let readonly_node = readonly_box.render(
        if tokens.readonly {
            CheckState::Checked
        } else {
            CheckState::Unchecked
        },
        !tokens.disabled,
    );
    let disabled_node = disabled_box.render(
        if tokens.disabled {
            CheckState::Checked
        } else {
            CheckState::Unchecked
        },
        true,
    );

    let raw_text = tokens.text.clone();
    let refs_text = refs
        .iter()
        .map(|item| {
            format!(
                "{} {}..{}",
                item.kind.id(),
                item.range.start,
                item.range.end
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    let tokens_row = (!refs.is_empty()).then(|| {
        let chips = refs
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let mut icon = Icon::new(
                    format!("input-single-tokens-chip-{index}-icon"),
                    item.kind.display(),
                )
                .with_utility_classes("icon-tint kit-textarea-chip-icon")
                .render(item.kind.icon_asset());
                icon.attributes
                    .extend([("width".into(), "14".into()), ("height".into(), "14".into())]);
                let label = item.kind.display().to_owned();
                let face = foundation_ui_runtime::html! {
                    <Stack axis="horizontal" align="center" spacing="4" class="kit-textarea-chip-face">
                        {icon}
                        <Text id={format!("input-single-tokens-chip-{index}-label")} class="kit-textarea-chip-text">{label}</Text>
                    </Stack>
                };
                let mut btn = Button::new(
                    format!("input-single-tokens-chip-{index}"),
                    item.kind.display(),
                    action.to_owned(),
                )
                .with_value(format!("tokens:chip:{}", item.kind.id()))
                .with_utility_classes("kit-textarea-chip center-face");
                if SERVER {
                    btn = btn.with_action_state();
                }
                btn.render_with_content(face, true)
            })
            .collect::<Vec<_>>();
        foundation_ui_runtime::html! {
            <Stack id="input-single-tokens-row-chips" axis="horizontal" align="center" spacing="8" class="kit-textarea-readout-row">
                <Text id="input-single-tokens-chips-label" class="kit-textarea-readout-label">{"Tokens"}</Text>
                <Stack id="input-single-tokens-chips" axis="horizontal" spacing="6" class="kit-textarea-chips-wrap">
                    {chips}
                </Stack>
            </Stack>
        }
    });
    let status_row = tokens.status.as_ref().map(|status| {
        let status = status.clone();
        foundation_ui_runtime::html! {
            <Stack id="input-single-tokens-row-status" axis="horizontal" align="center" spacing="8" class="kit-textarea-readout-row">
                <Text id="input-single-tokens-status-label" class="kit-textarea-readout-label">{"Status"}</Text>
                <Text id="input-single-tokens-status" class="kit-textarea-readout-value">{status}</Text>
            </Stack>
        }
    });

    section(
        "input-tokens-sec",
        "Atomic inline tokens",
        "References keep their identity through selection, deletion and undo. Copy returns the underlying text.",
        foundation_ui_runtime::html! {
            <Stack spacing="16" class="kit-textarea-tokens-col">
                {composer}
                <Stack axis="horizontal" align="center" spacing="24" class="kit-textarea-tokens-controls">
                    <Stack axis="horizontal" align="center" spacing="8">
                        {save_btn}
                        {restore_btn}
                    </Stack>
                    <Stack axis="horizontal" align="center" spacing="16">
                        {readonly_node}
                        {disabled_node}
                    </Stack>
                </Stack>
                <Stack spacing="4" class="kit-textarea-readout">
                    <Stack id="input-single-tokens-row-text" axis="horizontal" align="center" spacing="8" class="kit-textarea-readout-row">
                        <Text id="input-single-tokens-text-label" class="kit-textarea-readout-label">{"Text"}</Text>
                        <Text id="input-single-tokens-text" class="kit-textarea-readout-value">{raw_text}</Text>
                    </Stack>
                    <Stack id="input-single-tokens-row-refs" axis="horizontal" align="center" spacing="8" class="kit-textarea-readout-row">
                        <Text id="input-single-tokens-refs-label" class="kit-textarea-readout-label">{"References"}</Text>
                        <Text id="input-single-tokens-refs" class="kit-textarea-readout-value">{refs_text}</Text>
                    </Stack>
                    {tokens_row}
                    {status_row}
                </Stack>
            </Stack>
        },
    )
}

pub(super) fn render<const SERVER: bool>(
    state: &State,
    ctx: &Ctx,
    site: Site,
    _surface: MountSurface,
) -> Html {
    let action = action_ref::<SERVER>();
    if matches!(site, Site::Preview) {
        let preview = input_field::<SERVER>(
            "input-preview",
            foundation_i18n::text!(ctx, "Message draft"),
            TextInputSize::Medium,
            &action,
        )
        .with_placeholder(foundation_i18n::text!(ctx, "Enter text here..."))
        .render(state.input2.clone());
        return foundation_ui_runtime::html! { <Stack>{preview}</Stack> };
    }

    let input_size = state.story_size.input_size();
    let toolbar = render_toolbar::<SERVER>(state, &action);
    let mut sections = render_upper_sections::<SERVER>(state, input_size, &action);
    sections.extend(render_middle_sections::<SERVER>(state, input_size, &action));
    sections.extend(render_lower_sections::<SERVER>(state, input_size, &action));

    foundation_ui_runtime::html! {
        <Stack id="input-sample" class="kit-input-page" spacing="12">
            {toolbar}
            <Stack class="kit-input-sections" spacing="36">{sections}</Stack>
        </Stack>
    }
}

fn handle_tap<const SERVER: bool>(
    ctx: &Context,
    document: &mut crate::stories::explorer::document::Document,
    site: Site,
    value: &str,
) -> ActionResult {
    let state = &mut document.panel_state.input;
    if let Some(size_key) = value.strip_prefix("size:") {
        if size_key == "toggle" {
            state.size_open = !state.size_open;
            return site.replace::<SERVER>(ctx, document, "Input");
        }
        let chosen = InputSizeChoice::from_key(size_key)
            .ok_or_else(|| input_error("Choose an input size"))?;
        state.story_size = chosen;
        state.size_open = false;
        return site.replace::<SERVER>(ctx, document, "Input");
    }
    if let Some(rest) = value.strip_prefix("clear:") {
        match rest {
            "input1" => state.input1.clear(),
            "password" => state.password.clear(),
            "prefix1" => state.prefix1.clear(),
            "both1" => state.both1.clear(),
            "suffix1" => state.suffix1.clear(),
            "complete" => state.complete.clear(),
            "escape" => state.escape_text.clear(),
            _ => return Err(input_error("Clear a named input field")),
        }
        return site.replace::<SERVER>(ctx, document, "Input");
    }
    if let Some(ix_str) = value.strip_prefix("toggle:ct:") {
        let ix: usize = ix_str
            .parse()
            .map_err(|_| input_error("Toggle a content type mask"))?;
        if let Some(flag) = state.content_revealed.get_mut(ix) {
            *flag = !*flag;
            return site.replace::<SERVER>(ctx, document, "Input");
        }
        return Err(input_error("Toggle a content type mask"));
    }
    if let Some(kind_key) = value.strip_prefix("tokens:insert:") {
        let kind = match kind_key {
            "cmd" => InlineTokenKind::Command,
            "img" => InlineTokenKind::Image,
            "skill" => InlineTokenKind::Skill,
            "mention" => InlineTokenKind::Mention,
            _ => return Err(input_error("Choose a token kind")),
        };
        state.single_tokens.insert(kind);
        return site.replace::<SERVER>(ctx, document, "Input");
    }
    if let Some(id) = value.strip_prefix("tokens:chip:") {
        let kind = match id {
            "command:commit-pr" => InlineTokenKind::Command,
            "image:1" => InlineTokenKind::Image,
            "skill:gpui-kit" => InlineTokenKind::Skill,
            "person:alice" => InlineTokenKind::Mention,
            _ => return Err(input_error("Choose a token reference")),
        };
        state.single_tokens.status = Some(kind.click_status().to_owned());
        return site.replace::<SERVER>(ctx, document, "Input");
    }
    if let Some(metric) = value.strip_prefix("metric:") {
        metric.clone_into(&mut state.metric);
        state.metric_open = false;
        return site.replace::<SERVER>(ctx, document, "Input");
    }
    if let Some(var_name) = value.strip_prefix("complete:") {
        if let Some((prefix, _)) = state.completion.rsplit_once('$') {
            state.completion = format!("{prefix}${var_name} ");
        } else {
            state.completion = format!("${var_name} ");
        }
        state.completion_open = false;
        state.completion_status = format!("Completed ${var_name}");
        return site.replace::<SERVER>(ctx, document, "Input");
    }
    match value {
        "toggle:password" => state.password_revealed = !state.password_revealed,
        "context:toggle" => state.context_open = !state.context_open,
        "context:close" => state.context_open = false,
        "context:custom" => {
            state.context_status = Some(format!("Selected: {}", state.context_text));
            state.context_open = false;
        }
        "tokens:save" if !state.single_tokens.disabled => {
            state.single_tokens.saved = Some(state.single_tokens.text.clone());
            state.single_tokens.status = Some(String::from("Draft saved"));
        }
        "tokens:restore" if !state.single_tokens.disabled && !state.single_tokens.readonly => {
            if let Some(saved) = &state.single_tokens.saved {
                state.single_tokens.text.clone_from(saved);
                state.single_tokens.status = Some(String::from("Draft restored"));
            }
        }
        "tokens:send" if !state.single_tokens.disabled => {
            let trimmed = state.single_tokens.text.trim();
            let count = state.single_tokens.references().len();
            state.single_tokens.status = Some(format!("Sent {trimmed:?} with {count} references"));
        }
        _ if value.starts_with("info:") => return Ok(()),
        _ => return Err(input_error("Use a named Input action")),
    }
    site.replace::<SERVER>(ctx, document, "Input")
}

#[allow(clippy::too_many_lines)]
fn submit<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Input")?;
        if matches!(event.event_name.as_str(), "tap" | "click") {
            if site.owns(document, "input-context-copy", event) {
                document.panel_state.input.context_open = false;
                return site.replace::<SERVER>(ctx, document, "Input");
            }
            return handle_tap::<SERVER>(ctx, document, site, &event.input_value);
        }

        if site.owns(document, "input-single-tokens-readonly", event)
            && event.event_name == "change"
        {
            let tokens = &mut document.panel_state.input.single_tokens;
            if !tokens.disabled {
                tokens.readonly = !tokens.readonly;
            }
            return site.replace::<SERVER>(ctx, document, "Input");
        }
        if site.owns(document, "input-single-tokens-disabled", event)
            && event.event_name == "change"
        {
            let tokens = &mut document.panel_state.input.single_tokens;
            tokens.disabled = !tokens.disabled;
            return site.replace::<SERVER>(ctx, document, "Input");
        }

        if !matches!(event.event_name.as_str(), "change" | "input" | "submit") {
            return Err(input_error("Edit or submit an Input field"));
        }

        if let Some(ix) = CONTENT_TYPES
            .iter()
            .position(|(id, _, _, _, _, _)| site.owns(document, id, event))
        {
            document.panel_state.input.content_values[ix].clone_from(&event.input_value);
            return Ok(());
        }

        let value = event.input_value.clone();
        if site.owns(document, "input-default-1", event) {
            let state = &mut document.panel_state.input;
            let had_text = !state.input1.is_empty();
            state.input1 = value;
            if had_text == state.input1.is_empty() {
                return site.replace::<SERVER>(ctx, document, "Input");
            }
            return Ok(());
        }
        if site.owns(document, "input-default-2", event)
            || site.owns(document, "input-preview", event)
        {
            document.panel_state.input.input2 = value;
            return Ok(());
        }
        if site.owns(document, "input-state-password", event) {
            let state = &mut document.panel_state.input;
            let had_text = !state.password.is_empty();
            state.password = value;
            if had_text == state.password.is_empty() {
                return site.replace::<SERVER>(ctx, document, "Input");
            }
            return Ok(());
        }
        if site.owns(document, "input-align-center", event) {
            document.panel_state.input.center_text = value;
            return Ok(());
        }
        if site.owns(document, "input-align-right", event) {
            document.panel_state.input.right_text = value;
            return Ok(());
        }
        if site.owns(document, "input-prefix", event) {
            document.panel_state.input.prefix1 = value;
            return site.replace::<SERVER>(ctx, document, "Input");
        }
        if site.owns(document, "input-both", event) {
            document.panel_state.input.both1 = value;
            return site.replace::<SERVER>(ctx, document, "Input");
        }
        if site.owns(document, "input-suffix", event) {
            if InputFormat::AsciiAlphanumeric.display(&value).is_none() {
                return site.refresh::<SERVER>(ctx, document, "Input", &["input-suffix"]);
            }
            document.panel_state.input.suffix1 = value;
            return site.replace::<SERVER>(ctx, document, "Input");
        }
        if site.owns(document, "input-complete", event) {
            document.panel_state.input.complete = value;
            return site.replace::<SERVER>(ctx, document, "Input");
        }
        if site.owns(document, "input-currency", event) {
            let fmt = InputFormat::Decimal { fraction_digits: 3 };
            if fmt.display(&value).is_none() {
                return site.refresh::<SERVER>(ctx, document, "Input", &["input-currency"]);
            }
            document.panel_state.input.currency = value;
            return site.refresh::<SERVER>(ctx, document, "Input", &["input-currency-value"]);
        }
        if site.owns(document, "input-phone", event) {
            document.panel_state.input.phone = PhoneMask::raw(&value);
            return site.refresh::<SERVER>(
                ctx,
                document,
                "Input",
                &["input-phone", "input-phone-value", "input-phone-unmask"],
            );
        }
        if site.owns(document, "input-pattern", event) {
            let fmt = InputFormat::Pattern("AAA-###-AAA");
            if fmt.display(&value).is_none() {
                return site.refresh::<SERVER>(ctx, document, "Input", &["input-pattern"]);
            }
            document.panel_state.input.pattern = value;
            return site.refresh::<SERVER>(
                ctx,
                document,
                "Input",
                &["input-pattern-value", "input-pattern-unmask"],
            );
        }
        if site.owns(document, "input-validation", event) {
            if InputFormat::Float.display(&value).is_none() {
                return site.refresh::<SERVER>(ctx, document, "Input", &["input-validation"]);
            }
            document.panel_state.input.validation = value;
            return Ok(());
        }
        if site.owns(document, "input-escape", event) {
            let state = &mut document.panel_state.input;
            let had_text = !state.escape_text.is_empty();
            state.escape_text = value;
            if had_text == state.escape_text.is_empty() {
                return site.replace::<SERVER>(ctx, document, "Input");
            }
            return Ok(());
        }
        if site.owns(document, "input-custom-field", event) {
            document.panel_state.input.custom_text = value;
            return Ok(());
        }
        if site.owns(document, "input-context-field", event) {
            document.panel_state.input.context_text = value;
            return Ok(());
        }
        if site.owns(document, "input-color-field", event) {
            document.panel_state.input.color_text = value;
            return Ok(());
        }
        if site.owns(document, "input-single-tokens", event) {
            let state = &mut document.panel_state.input;
            if !state.single_tokens.readonly && !state.single_tokens.disabled {
                let before_refs = !state.single_tokens.references().is_empty();
                state.single_tokens.text = value;
                let after_refs = !state.single_tokens.references().is_empty();
                if before_refs != after_refs || !after_refs {
                    return site.replace::<SERVER>(ctx, document, "Input");
                }
                return site.refresh::<SERVER>(
                    ctx,
                    document,
                    "Input",
                    &[
                        "input-single-tokens-text",
                        "input-single-tokens-refs",
                        "input-single-tokens-row-chips",
                    ],
                );
            }
            return Ok(());
        }
        if site.owns(document, "input-metric-field", event) {
            let state = &mut document.panel_state.input;
            state.metric = value;
            state.metric_open = event.event_name != "submit" && !state.metric.is_empty();
            return site.replace::<SERVER>(ctx, document, "Input");
        }
        if site.owns(document, "input-completion-field", event) {
            let state = &mut document.panel_state.input;
            if event.event_name == "submit" {
                state.completion_open = false;
                state.completion_status = format!("Submitted {value:?}");
            } else {
                state.completion = value;
                state.completion_open = state.completion.contains('$');
            }
            return site.replace::<SERVER>(ctx, document, "Input");
        }

        Err(input_error("Edit or submit an Input field"))
    })?
}

struct LocalSubmit;
struct ServerSubmit;

#[foundation_ui_runtime::view_defaults(name = "submit_explorer_input")]
impl RenderPlatform for LocalSubmit {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        submit::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerSubmit {
    type State = String;
    type Input = String;
    const NAME: &'static str = "submit_explorer_input";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        submit::<true, _>(ctx, &event.state, &event)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerSubmit)
    } else {
        actions.register(LocalSubmit)
    }
}
