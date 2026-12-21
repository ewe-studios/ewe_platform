//! Map typed user actions and observations to the simulated desktop.

use foundation_ui_native::desktop::HeadlessDesktop;
use serde_json::Value as Json;
use std::future::{ready, Future};

use crate::simulated_input::{
    accessibility_nodes, accessibility_tree, open_input, open_quantity_correction,
};

use super::super::super::{
    dsl::Start,
    protocol::{
        Clear, Content, Field, InputPanel, InputRole, Key, MaskEvidence, MenuCommand, Readout,
        Size, Target, TokenAction, Value,
    },
};

pub(in crate::input) struct DesktopInput {
    host: HeadlessDesktop,
}

impl DesktopInput {
    pub(in crate::input) async fn open(
        server: bool,
        start: Start,
        viewport: Option<(f32, f32)>,
    ) -> Self {
        let host = match start {
            Start::Input | Start::InputAtReviewWidths => open_input(server, viewport).await,
            Start::QuantityCorrection => open_quantity_correction(server).await,
        };
        Self { host }
    }
}

fn content_name_and_label(field: Content) -> (&'static str, &'static str) {
    match field {
        Content::Name => ("input-content-name", "Name"),
        Content::Username => ("input-content-username", "Username"),
        Content::CurrentPassword => ("input-content-password", "Password"),
        Content::NewPassword => ("input-content-new-password", "New password"),
        Content::OneTimeCode => ("input-content-one-time-code", "One-time code"),
        Content::Email => ("input-content-email", "Email"),
        Content::Telephone => ("input-content-telephone", "Telephone"),
        Content::Url => ("input-content-url", "URL"),
        Content::Card => ("input-content-card", "Credit card number"),
        Content::Expiration => ("input-content-expiration", "Credit card expiration"),
        Content::SecurityCode => ("input-content-security-code", "Credit card security code"),
        Content::PostalCode => ("input-content-postal-code", "Postal code"),
    }
}

fn field_name(field: Field) -> &'static str {
    match field {
        Field::Message => "input-draft",
        Field::PreviewMessage => "gallery-input-draft",
        Field::Prefilled => "input-example",
        Field::Email => "input-email",
        Field::Phone => "input-phone",
        Field::Currency => "input-currency",
        Field::Pattern => "input-pattern",
        Field::Validation => "input-validation",
        Field::ReadOnly => "input-readonly",
        Field::Disabled => "input-disabled",
        Field::Password => "input-password",
        Field::Centered => "input-center",
        Field::RightAligned => "input-right",
        Field::Plain => "input-custom",
        Field::Colored => "input-color",
        Field::Search => "input-search",
        Field::FilteredSearch => "input-search-filtered",
        Field::ComposedSearch => "input-search-composed",
        Field::DisabledSearch => "input-search-disabled",
        Field::Context => "input-context",
        Field::Tokens => "input-token-editor",
        Field::List => "input-list",
        Field::Completion => "input-completion",
        Field::Customer => "customer-name",
        Field::Quantity => "order-quantity",
        Field::Content(content) => content_name_and_label(content).0,
    }
}

fn target_name(target: Target) -> &'static str {
    match target {
        Target::Input(field) => field_name(field),
        Target::Clear(Clear::Message) => "input-clear",
        Target::Clear(Clear::Prefilled) => "input-example-clear",
        Target::Clear(Clear::ComposedSearch) => "input-search-composed-clear",
        Target::Clear(Clear::DisabledSearch) => "input-search-disabled-clear",
        Target::RevealPassword => "input-password-reveal",
        Target::Reset => "input-reset",
        Target::Back => "panel-back",
        Target::Detail => "Input",
        Target::Size(Size::ExtraSmall) => "input-size-xsmall",
        Target::Size(Size::Small) => "input-size-small",
        Target::Size(Size::Medium) => "input-size-medium",
        Target::Size(Size::Large) => "input-size-large",
        Target::Context(MenuCommand::Custom) => "input-context-custom",
        Target::Context(MenuCommand::Copy) => "input-context-copy",
        Target::Context(MenuCommand::Paste) => "input-context-paste",
        Target::Token(TokenAction::Save) => "input-token-save",
        Target::Token(TokenAction::Restore) => "input-token-restore",
        Target::Token(TokenAction::ReadOnly) => "input-token-readonly",
        Target::Token(TokenAction::Disable) => "input-token-disabled",
        Target::FirstMatch => "input-list-match-0",
        Target::SecondMatch => "input-list-match-1",
        Target::FirstCompletion => "input-completion-choice-0",
    }
}

fn readout_name(readout: Readout) -> &'static str {
    match readout {
        Readout::MessageStatus => "input-status",
        Readout::MessageCount => "input-submission-count",
        Readout::FocusedValue => "input-focused-value",
        Readout::PhoneDigits => "input-phone-raw",
        Readout::FormattedPhone => "input-phone-formatted",
        Readout::FormattedCurrency => "input-currency-formatted",
        Readout::PatternCode => "input-pattern-raw",
        Readout::FormattedPattern => "input-pattern-formatted",
        Readout::QuantityFeedback => "quantity-feedback",
        Readout::AcceptedOrders => "accepted-order-count",
        Readout::OrderReceipt => "order-receipt",
        Readout::ContextStatus => "input-context-status",
        Readout::References => "input-token-references",
        Readout::SubmittedList => "input-list-submitted",
        Readout::SubmittedCompletion => "input-completion-submitted",
    }
}

fn label(field: Field) -> &'static str {
    match field {
        Field::Email => "Email",
        Field::Content(content) => content_name_and_label(content).1,
        _ => panic!("No accessibility label is configured for {field:?}"),
    }
}

fn role_name(role: InputRole) -> &'static str {
    match role {
        InputRole::Text => "TextInput",
        InputRole::Password => "PasswordInput",
        InputRole::Email => "EmailInput",
        InputRole::Phone => "PhoneNumberInput",
        InputRole::Url => "UrlInput",
    }
}

fn contains_text(value: &Json, text: &str) -> bool {
    match value {
        Json::String(value) => value.contains(text),
        Json::Array(values) => values.iter().any(|value| contains_text(value, text)),
        Json::Object(values) => values.values().any(|value| contains_text(value, text)),
        _ => false,
    }
}

impl InputPanel for DesktopInput {
    fn focus(&mut self, target: Target) -> impl Future<Output = bool> {
        ready(self.host.focus_named(target_name(target)))
    }

    fn activate(&mut self, target: Target) -> impl Future<Output = bool> {
        let accepted = self.host.enter_named(target_name(target));
        if matches!(target, Target::Clear(Clear::Message)) {
            self.host.redraw();
        }
        ready(accepted)
    }

    async fn click(&mut self, target: Target) {
        let center = self
            .host
            .named_bounds(target_name(target))
            .unwrap_or_else(|| panic!("Find the pointer target {target:?}"))
            .center();
        self.host.pointer_press(center);
        self.host.pointer_release(center);
        self.host.redraw();
    }

    fn press(&mut self, key: Key) -> impl Future<Output = ()> {
        let mut character = [0; 4];
        let name = match key {
            Key::Character(' ') => "space",
            Key::Character(key) => key.encode_utf8(&mut character),
            Key::Escape => "escape",
            Key::Backspace => "backspace",
            Key::Enter => "enter",
            Key::Delete => "delete",
            Key::Down => "down",
            Key::Up => "up",
            Key::OpenContextMenu => "shift-f10",
            Key::ExtendSelectionLeft => "shift-left",
            Key::Copy if cfg!(target_os = "macos") => "cmd-c",
            Key::Copy => "ctrl-c",
            Key::Undo if cfg!(target_os = "macos") => "cmd-z",
            Key::Undo => "ctrl-z",
        };
        self.host.press_key(name);
        if matches!(key, Key::Escape) {
            self.host.redraw();
        }
        ready(())
    }

    fn value(&mut self, value: Value) -> impl Future<Output = Option<String>> {
        ready(match value {
            Value::Draft(field) => self.host.draft_value(field_name(field)),
            Value::Text(readout) => self.host.named_text(readout_name(readout)),
            Value::Clipboard => self.host.clipboard_text(),
        })
    }

    fn focused(&mut self, target: Target) -> impl Future<Output = bool> {
        ready(self.host.focused_name().as_deref() == Some(target_name(target)))
    }

    fn visible(&mut self, target: Target) -> impl Future<Output = bool> {
        ready(self.host.named_bounds(target_name(target)).is_some())
    }

    fn selected(&mut self, target: Target) -> impl Future<Output = Option<bool>> {
        ready(self.host.selected_flag(target_name(target)))
    }

    fn announces_role(&mut self, field: Field, role: InputRole) -> impl Future<Output = bool> {
        ready(accessibility_nodes(&self.host).values().any(|node| {
            node["aria"]["label"] == label(field) && node["aria"]["role"] == role_name(role)
        }))
    }

    fn mask(&mut self, field: Field, private_text: &str) -> impl Future<Output = MaskEvidence> {
        let nodes = accessibility_nodes(&self.host);
        let text_is_exposed = nodes
            .values()
            .any(|node| contains_text(&node["aria"], private_text));
        let target = nodes
            .values()
            .find(|node| {
                node["aria"]["label"] == label(field)
                    && node["aria"]["role"] == role_name(InputRole::Password)
            })
            .unwrap_or_else(|| panic!("Find masked field {field:?}"));
        ready(MaskEvidence {
            value: target["aria"]["value"]
                .as_str()
                .expect("Read the mask")
                .to_owned(),
            text_is_exposed,
        })
    }

    fn announces_text(&mut self, text: &str) -> impl Future<Output = bool> {
        ready(accessibility_tree(&self.host).contains(text))
    }
}
