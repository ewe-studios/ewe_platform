//! Render the eight Kit `Textarea` sections and toolbar using `foundation_ui::components::Textarea`.

use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use super::{Site, Update};
use crate::{
    components::{
        overlays::{Popover, Tooltip, TooltipPlacement},
        visuals::Icon,
        Button, Checkbox, CheckboxSize, InlineTokenKind, InputGroup, TextInputSize, Textarea,
        TokenComposerState,
    },
    shared::ui_base::CheckState,
    stories::explorer::document::{input_error, with_state},
};

const NOTES_INITIAL: &str = "Hello 世界，this is GPUI component.\n\nThe GPUI Component is a collection of UI components for GPUI framework, including.\n\nButton, Input, Checkbox, Radio, Dropdown, Tab, and more...\n\nHere is an application that is built by using GPUI Component.\n\n> This application is still under development, not published yet.\n\n![image](https://github.com/user-attachments/assets/559a648d-19df-4b5a-b563-b78cc79c8894)\n\n![image](https://github.com/user-attachments/assets/5e06ad5d-7ea0-43db-8d13-86a240da4c8d)\n\n## Demo\n\nIf you want to see the demo, here is a some demo applications.\n";

const LONG_TEXT: &str = "This is a very long line of text to test if the horizontal scrolling function is working properly, and it should not wrap automatically but display a horizontal scrollbar.\nThe second line is also very long text, used to test the horizontal scrolling effect under multiple lines, and you can input more content to test.\nThe third line: Here you can input other long text content that requires horizontal scrolling.\n";

const AUTO_GROW_TEXT: &str = "Hello 世界 this is a very long line of text to test if the horizontal scrolling function is working properly, and it should not wrap automatically but display a horizontal scrollbar.\nThe second line is also very long text, used to test the horizontal scrolling effect under multiple lines, and you can input more content to test.\nThe third line: Here you can input other long text content that requires horizontal scrolling.\n";

const SPELL_TEXT: &str = "Teh words this spell checker does not know are underlined; right-click one for what it guesses.";

const AUTO_GROW_NO_WRAP_TEXT: &str = "Hello 世界，this is GPUI component.";

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum SizeChoice {
    XSmall,
    Small,
    #[default]
    Medium,
    Large,
}

impl SizeChoice {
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

#[derive(Clone, Debug)]
struct PastedImage {
    id: usize,
    name: String,
    format: &'static str,
    bytes: usize,
}

#[derive(Debug)]
pub(in super::super) struct Gallery {
    size: SizeChoice,
    size_open: bool,
    notes: String,
    notes_cursor: usize,
    no_wrap: String,
    auto_grow: String,
    spell_check: String,
    spell_menu_open: bool,
    auto_grow_no_wrap: String,
    chat_draft: String,
    chat_messages: Vec<String>,
    composer_draft: String,
    attachments: Vec<PastedImage>,
    next_attachment_id: usize,
    tokens: TokenComposerState,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            size: SizeChoice::Medium,
            size_open: false,
            notes: String::from(NOTES_INITIAL),
            notes_cursor: 0,
            no_wrap: String::from(LONG_TEXT),
            auto_grow: String::from(AUTO_GROW_TEXT),
            spell_check: String::from(SPELL_TEXT),
            spell_menu_open: false,
            auto_grow_no_wrap: String::from(AUTO_GROW_NO_WRAP_TEXT),
            chat_draft: String::new(),
            chat_messages: Vec::new(),
            composer_draft: String::new(),
            attachments: Vec::new(),
            next_attachment_id: 0,
            tokens: TokenComposerState::default(),
        }
    }
}

impl Gallery {
    pub(in super::super) fn reset(&mut self) {
        *self = Self::default();
    }

    fn apply_notes_edit(&mut self, next: String) {
        self.notes_cursor = infer_edit_end(&self.notes, &next);
        self.notes = next;
    }

    fn handle_tap(&mut self, command: &str) -> Result<Update, ErrorTrace<ActionError>> {
        if let Some(size_key) = command.strip_prefix("size:") {
            if size_key == "toggle" {
                self.size_open = !self.size_open;
                return Ok(Update::Replace);
            }
            let size = SizeChoice::from_key(size_key)
                .ok_or_else(|| input_error("Choose a textarea size"))?;
            self.size = size;
            self.size_open = false;
            return Ok(Update::Replace);
        }
        if let Some(raw_id) = command.strip_prefix("composer:remove:") {
            let id = raw_id
                .parse::<usize>()
                .map_err(|_| input_error("Choose a pasted attachment"))?;
            self.attachments.retain(|item| item.id != id);
            return Ok(Update::Replace);
        }
        if let Some(kind_key) = command.strip_prefix("tokens:insert:") {
            let kind = match kind_key {
                "cmd" => InlineTokenKind::Command,
                "img" => InlineTokenKind::Image,
                "skill" => InlineTokenKind::Skill,
                "mention" => InlineTokenKind::Mention,
                _ => return Err(input_error("Choose a token kind")),
            };
            self.tokens.insert_token(kind, None);
            return Ok(Update::Replace);
        }
        if let Some(kind_key) = command.strip_prefix("tokens:chip:") {
            let kind = match kind_key {
                "command:commit-pr" => InlineTokenKind::Command,
                "image:1" => InlineTokenKind::Image,
                "skill:gpui-kit" => InlineTokenKind::Skill,
                "person:alice" => InlineTokenKind::Mention,
                _ => return Err(input_error("Choose a token reference")),
            };
            self.tokens.set_status(kind.click_status());
            return Ok(Update::Replace);
        }
        match command {
            "notes:insert" => {
                let (updated, next_pos) =
                    Textarea::insert_at(&self.notes, self.notes_cursor, "Hello 你好");
                self.notes = updated;
                self.notes_cursor = next_pos;
                Ok(Update::Replace)
            }
            "notes:replace" => {
                let (updated, next_pos) =
                    Textarea::replace_range(&self.notes, 0..self.notes.len(), "Hello 你好");
                self.notes = updated;
                self.notes_cursor = next_pos;
                Ok(Update::Replace)
            }
            "spell:open" => {
                self.spell_menu_open = !self.spell_menu_open;
                Ok(Update::Replace)
            }
            "spell:fix:the" => {
                if let Some(rest) = self.spell_check.strip_prefix("Teh") {
                    self.spell_check = format!("the{rest}");
                }
                self.spell_menu_open = false;
                Ok(Update::Replace)
            }
            "composer:paste-image" => {
                let id = self.next_attachment_id;
                self.next_attachment_id += 1;
                self.attachments.push(PastedImage {
                    id,
                    name: Textarea::next_attachment_name(id),
                    format: "PNG",
                    bytes: 4096 + id * 512,
                });
                Ok(Update::Replace)
            }
            "tokens:save" => {
                self.tokens.save_draft();
                Ok(Update::Replace)
            }
            "tokens:restore" => {
                self.tokens.restore_draft();
                Ok(Update::Replace)
            }
            "tokens:send" => {
                self.tokens.send();
                Ok(Update::Replace)
            }
            "reset" => {
                self.reset();
                Ok(Update::Replace)
            }
            _ => Err(input_error("Choose a Textarea gallery action")),
        }
    }

    pub(in super::super) fn render<const SERVER: bool>(&self, site: Site) -> Html {
        let action = action_ref::<SERVER>();
        if matches!(site, Site::Preview) {
            let preview = Textarea::new("textarea-notes", "Notes")
                .with_placeholder("Enter text here...")
                .with_change(action)
                .render(self.notes.clone(), true);
            return foundation_ui_runtime::html! { <Stack>{preview}</Stack> };
        }

        let toolbar = self.render_toolbar::<SERVER>(&action);
        let input_size = self.size.input_size();

        let notes_sec = self.render_notes::<SERVER>(&action, input_size);
        let no_wrap_sec = self.render_no_wrap::<SERVER>(&action, input_size);
        let auto_grow_sec = self.render_auto_grow::<SERVER>(&action, input_size);
        let spell_sec = self.render_spell_check::<SERVER>(&action, input_size);
        let grow_no_wrap_sec = self.render_grow_no_wrap::<SERVER>(&action, input_size);
        let chat_sec = self.render_chat::<SERVER>(&action, input_size);
        let composer_sec = self.render_composer::<SERVER>(&action, input_size);
        let tokens_sec = self.render_tokens::<SERVER>(&action);

        foundation_ui_runtime::html! {
            <Stack class="kit-textarea-page" spacing="18">
                {toolbar}
                <Stack class="kit-textarea-sections" spacing="42">
                    {notes_sec}
                    {no_wrap_sec}
                    {auto_grow_sec}
                    {spell_sec}
                    {grow_no_wrap_sec}
                    {chat_sec}
                    {composer_sec}
                    {tokens_sec}
                </Stack>
            </Stack>
        }
    }

    fn render_toolbar<const SERVER: bool>(&self, action: &str) -> Html {
        let trigger = make_button::<SERVER>(
            "textarea-size",
            &format!("Size: {}", self.size.label()),
            "size:toggle",
            "kit-textarea-size-trigger",
            action,
        )
        .render(true);
        let menu = self
            .size_open
            .then(|| {
                let items = SizeChoice::ALL
                    .into_iter()
                    .map(|choice| {
                        make_button::<SERVER>(
                            &format!("textarea-size-{}", choice.key()),
                            choice.label(),
                            &format!("size:{}", choice.key()),
                            "picker-option menu-item",
                            action,
                        )
                        .with_selected(choice == self.size)
                        .render(true)
                    })
                    .collect::<Vec<_>>();
                let mut popup = Popover::new("textarea-size-menu", "Select size")
                    .with_anchor("textarea-size")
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

    fn render_notes<const SERVER: bool>(&self, action: &str, size: TextInputSize) -> Html {
        let (line, col) = Textarea::line_column(&self.notes, self.notes_cursor);
        let pos = format!("{line}:{col}");
        let mut field = Textarea::new("textarea-notes", "Textarea")
            .with_placeholder("Enter text here...")
            .with_size(size)
            .with_rows(10)
            .with_utility_classes("kit-textarea-field kit-textarea-notes")
            .with_change(action.to_owned());
        if SERVER {
            field = field.with_action_state();
        }
        let editor = field.render(self.notes.clone(), true);
        let insert_btn = make_button::<SERVER>(
            "textarea-notes-insert",
            "Insert Text",
            "notes:insert",
            "kit-textarea-small-btn",
            action,
        )
        .render(true);
        let replace_btn = make_button::<SERVER>(
            "textarea-notes-replace",
            "Replace Text",
            "notes:replace",
            "kit-textarea-small-btn",
            action,
        )
        .render(true);
        let col_stack = foundation_ui_runtime::html! {
            <Stack width="560" spacing="12" class="kit-textarea-col">
                {editor}
                <Stack id="textarea-notes-actions" axis="horizontal" align="center" class="kit-textarea-actions-row">
                    <Stack axis="horizontal" spacing="8" class="kit-textarea-btn-pair">
                        {insert_btn}{replace_btn}
                    </Stack>
                    <Text id="textarea-notes-position" class="kit-textarea-pos">{pos}</Text>
                </Stack>
            </Stack>
        };
        section("textarea-notes", "Textarea", None, col_stack)
    }

    fn render_no_wrap<const SERVER: bool>(&self, action: &str, size: TextInputSize) -> Html {
        let mut field = Textarea::new("textarea-no-wrap", "No Wrap")
            .with_size(size)
            .with_rows(6)
            .with_no_wrap()
            .with_utility_classes("kit-textarea-field kit-textarea-no-wrap-box")
            .with_change(action.to_owned());
        if SERVER {
            field = field.with_action_state();
        }
        let editor = field.render(self.no_wrap.clone(), true);
        section(
            "textarea-no-wrap",
            "No Wrap",
            None,
            foundation_ui_runtime::html! {
                <Stack width="560" class="kit-textarea-col">{editor}</Stack>
            },
        )
    }

    fn render_auto_grow<const SERVER: bool>(&self, action: &str, size: TextInputSize) -> Html {
        let mut field = Textarea::new("textarea-auto-grow", "Auto Grow")
            .with_placeholder("Enter text here...")
            .with_size(size)
            .with_auto_grow(1, 5)
            .with_utility_classes("kit-textarea-field kit-textarea-autogrow-box")
            .with_change(action.to_owned());
        if SERVER {
            field = field.with_action_state();
        }
        let editor = field.render(self.auto_grow.clone(), true);
        section(
            "textarea-auto-grow",
            "Auto Grow",
            None,
            foundation_ui_runtime::html! {
                <Stack width="560" class="kit-textarea-col">{editor}</Stack>
            },
        )
    }

    fn render_spell_check<const SERVER: bool>(&self, action: &str, size: TextInputSize) -> Html {
        let mut field = Textarea::new("textarea-spell-check", "Spell Check")
            .with_size(size)
            .with_auto_grow(2, 5)
            .with_spell_check()
            .with_context_menu("textarea-spell-trigger")
            .with_utility_classes("kit-textarea-field kit-textarea-spell-box")
            .with_change(action.to_owned());
        if SERVER {
            field = field.with_action_state();
        }
        let editor = field.render(self.spell_check.clone(), true);
        let trigger = make_button::<SERVER>(
            "textarea-spell-trigger",
            "Spelling suggestions",
            "spell:open",
            "kit-textarea-hidden-trigger",
            action,
        )
        .render(true);
        let menu = (self.spell_menu_open && self.spell_check.starts_with("Teh"))
            .then(|| {
                let suggestion = make_button::<SERVER>(
                    "textarea-spell-suggestion-0",
                    "the",
                    "spell:fix:the",
                    "menu-item",
                    action,
                )
                .render(true);
                let mut popup = Popover::new("textarea-spell-menu", "Spelling suggestions")
                    .with_anchor("textarea-spell-check");
                popup.open();
                popup.render(foundation_ui_runtime::html! {
                    <Stack width="120" spacing="2">{suggestion}</Stack>
                })
            })
            .flatten();
        section(
            "textarea-spell-check",
            "Spell Check",
            None,
            foundation_ui_runtime::html! {
                <Stack width="560" class="kit-textarea-col">{editor}{trigger}{menu}</Stack>
            },
        )
    }

    fn render_grow_no_wrap<const SERVER: bool>(&self, action: &str, size: TextInputSize) -> Html {
        let mut field = Textarea::new("textarea-auto-grow-no-wrap", "Auto Grow with No Wrap")
            .with_placeholder("Enter text here...")
            .with_size(size)
            .with_auto_grow(1, 5)
            .with_no_wrap()
            .with_utility_classes("kit-textarea-field kit-textarea-single-grow-box")
            .with_change(action.to_owned());
        if SERVER {
            field = field.with_action_state();
        }
        let editor = field.render(self.auto_grow_no_wrap.clone(), true);
        section(
            "textarea-auto-grow-no-wrap",
            "Auto Grow with No Wrap",
            None,
            foundation_ui_runtime::html! {
                <Stack width="560" class="kit-textarea-col">{editor}</Stack>
            },
        )
    }

    fn render_chat<const SERVER: bool>(&self, action: &str, size: TextInputSize) -> Html {
        let messages = (!self.chat_messages.is_empty()).then(|| {
            let rows = self
                .chat_messages
                .iter()
                .enumerate()
                .map(|(index, msg)| {
                    let msg = msg.clone();
                    foundation_ui_runtime::html! {
                        <Stack id={format!("textarea-chat-msg-{index}")} class="kit-textarea-chat-msg">
                            <Text id={format!("textarea-chat-msg-{index}-text")} class="kit-textarea-chat-msg-text">{msg}</Text>
                        </Stack>
                    }
                })
                .collect::<Vec<_>>();
            foundation_ui_runtime::html! {
                <Stack id="textarea-chat-messages" spacing="4" class="kit-textarea-chat-list">
                    {rows}
                </Stack>
            }
        });
        let mut field = Textarea::new("textarea-chat", "Submit on Enter (Chat)")
            .with_placeholder("Type a message, Enter to send, Shift+Enter for newline")
            .with_size(size)
            .with_auto_grow(1, 5)
            .with_utility_classes("kit-textarea-field kit-textarea-single-grow-box")
            .with_change(action.to_owned())
            .with_submit(action.to_owned());
        if SERVER {
            field = field.with_action_state();
        }
        let editor = field.render(self.chat_draft.clone(), true);
        let count = self.chat_messages.len().to_string();
        section(
            "textarea-chat",
            "Submit on Enter (Chat)",
            None,
            foundation_ui_runtime::html! {
                <Stack width="560" spacing="8" class="kit-textarea-col kit-textarea-chat-col">
                    {messages}
                    {editor}
                    <Text id="textarea-chat-count" class="kit-textarea-chat-count">{count}</Text>
                </Stack>
            },
        )
    }

    fn render_composer<const SERVER: bool>(&self, action: &str, size: TextInputSize) -> Html {
        let pills = (!self.attachments.is_empty()).then(|| {
            let items = self
                .attachments
                .iter()
                .map(|item| {
                    let file_icon = Icon::new(
                        format!("textarea-composer-attachment-icon-{}", item.id),
                        "FileText",
                    )
                    .with_utility_classes("icon-tint kit-textarea-pill-icon")
                    .render("/explorer-media/file-text.svg");
                    let close_icon = Icon::new(
                        format!("textarea-composer-attachment-close-icon-{}", item.id),
                        "Close",
                    )
                    .with_utility_classes("icon-tint kit-textarea-pill-close-icon")
                    .render("/explorer-media/close.svg");
                    let close_btn = make_button::<SERVER>(
                        &format!("textarea-composer-attachment-close-{}", item.id),
                        "Close",
                        &format!("composer:remove:{}", item.id),
                        "kit-textarea-pill-close",
                        action,
                    )
                    .render_with_content(close_icon, true);
                    let name = item.name.clone();
                    let detail = format!("{} - {} bytes", item.format, item.bytes);
                    let pill = foundation_ui_runtime::html! {
                        <Stack id={format!("textarea-composer-attachment-{}", item.id)} axis="horizontal" align="center" spacing="8" class="kit-textarea-pill">
                            {file_icon}
                            <Stack spacing="0" class="kit-textarea-pill-copy">
                                <Text id={format!("textarea-composer-attachment-name-{}", item.id)} class="kit-textarea-pill-name">{name}</Text>
                                <Text id={format!("textarea-composer-attachment-detail-{}", item.id)} class="kit-textarea-pill-detail">{detail.clone()}</Text>
                            </Stack>
                            {close_btn}
                        </Stack>
                    };
                    Tooltip::new(
                        format!("textarea-composer-attachment-tip-{}", item.id),
                        detail,
                    )
                    .with_placement(TooltipPlacement::TopCenter)
                    .with_desktop_trigger()
                    .render(Some(pill))
                })
                .collect::<Vec<_>>();
            foundation_ui_runtime::html! {
                <Stack id="textarea-composer-attachments" axis="horizontal" spacing="8" class="kit-textarea-pills">
                    {items}
                </Stack>
            }
        });
        let mut field = Textarea::new("textarea-composer", "Paste Images (Composer)")
            .with_placeholder("Paste a screenshot here, it becomes an attachment above")
            .with_size(size)
            .with_auto_grow(1, 5)
            .with_utility_classes("kit-textarea-field kit-textarea-single-grow-box")
            .with_change(action.to_owned());
        if SERVER {
            field = field.with_action_state();
        }
        let editor = field.render(self.composer_draft.clone(), true);
        section(
            "textarea-composer",
            "Paste Images (Composer)",
            Some("Paste a screenshot, it lands as an attachment pill above."),
            foundation_ui_runtime::html! {
                <Stack width="560" spacing="8" class="kit-textarea-col">
                    {pills}
                    {editor}
                </Stack>
            },
        )
    }

    fn render_tokens<const SERVER: bool>(&self, action: &str) -> Html {
        let refs = self.tokens.references();
        let tokens_box = self.render_tokens_box::<SERVER>(action, &refs);
        let controls = self.render_tokens_controls::<SERVER>(action);
        let readout = self.render_tokens_readout::<SERVER>(action, &refs);

        let body = foundation_ui_runtime::html! {
            <Stack spacing="16" class="kit-textarea-tokens-col">
                {tokens_box}
                {controls}
                {readout}
            </Stack>
        };
        section(
            "textarea-tokens",
            "Atomic inline tokens",
            Some("References keep their identity through selection, deletion and undo. Copy returns the underlying text."),
            body,
        )
    }

    fn render_tokens_box<const SERVER: bool>(
        &self,
        action: &str,
        refs: &[crate::components::InlineTokenRef],
    ) -> Html {
        let mut editor = Textarea::new("textarea-tokens", "Atomic inline tokens")
            .with_auto_grow(2, 6)
            .with_atomic_ranges(refs.iter().map(|item| item.range.clone()))
            .with_utility_classes("kit-textarea-tokens-editor")
            .with_change(action.to_owned());
        if self.tokens.is_readonly() {
            editor = editor.read_only();
        }
        if SERVER {
            editor = editor.with_action_state();
        }

        let toolbar_specs = [
            ("cmd", InlineTokenKind::Command, "textarea-tokens-cmd"),
            ("img", InlineTokenKind::Image, "textarea-tokens-img"),
            ("skill", InlineTokenKind::Skill, "textarea-tokens-skill"),
            (
                "mention",
                InlineTokenKind::Mention,
                "textarea-tokens-mention",
            ),
        ];
        let token_buttons = toolbar_specs
            .into_iter()
            .map(|(cmd, kind, id)| {
                let mut icon = Icon::new(format!("{id}-icon"), kind.action_label())
                    .with_utility_classes("icon-tint kit-textarea-token-btn-icon")
                    .render(kind.icon_asset());
                icon.attributes.extend([
                    ("width".into(), "16".into()),
                    ("height".into(), "16".into()),
                ]);
                let btn = make_button::<SERVER>(
                    id,
                    kind.action_label(),
                    &format!("tokens:insert:{cmd}"),
                    "kit-textarea-token-icon-btn",
                    action,
                )
                .render_with_content(
                    icon,
                    !self.tokens.is_disabled() && !self.tokens.is_readonly(),
                );
                Tooltip::new(format!("{id}-tip"), kind.action_label())
                    .with_placement(TooltipPlacement::TopCenter)
                    .with_desktop_trigger()
                    .render(Some(btn))
            })
            .collect::<Vec<_>>();

        let send_btn = make_button::<SERVER>(
            "textarea-tokens-send",
            "Send",
            "tokens:send",
            "kit-confirm-button kit-confirm-primary kit-textarea-send-btn",
            action,
        )
        .render(!self.tokens.is_disabled());

        let bar = foundation_ui_runtime::html! {
            <Stack id="textarea-tokens-bar" axis="horizontal" align="center" class="kit-textarea-tokens-bar">
                <Stack axis="horizontal" align="center" spacing="4" class="kit-textarea-tokens-icons">
                    {token_buttons}
                </Stack>
                {send_btn}
            </Stack>
        };
        InputGroup::textarea("textarea-tokens-group", editor)
            .with_utility_classes("kit-ig-frame kit-ig-ta-frame kit-textarea-tokens-box")
            .with_block_end(bar)
            .render_frame(self.tokens.text().to_owned(), !self.tokens.is_disabled())
    }

    fn render_tokens_controls<const SERVER: bool>(&self, action: &str) -> Html {
        let save_btn = make_button::<SERVER>(
            "textarea-tokens-save",
            "Save draft",
            "tokens:save",
            "kit-textarea-outline-btn kit-textarea-save-btn",
            action,
        )
        .render(!self.tokens.is_disabled());

        let restore_btn = make_button::<SERVER>(
            "textarea-tokens-restore",
            "Restore draft",
            "tokens:restore",
            "kit-textarea-outline-btn kit-textarea-restore-btn",
            action,
        )
        .render(self.tokens.can_restore());

        let mut readonly_box =
            Checkbox::new("textarea-tokens-readonly", "Readonly", action.to_owned())
                .with_size(CheckboxSize::Small)
                .with_visible_label()
                .with_utility_classes("kit-textarea-checkbox");
        if SERVER {
            readonly_box = readonly_box.with_action_state();
        }
        let readonly_node = readonly_box.render(
            if self.tokens.is_readonly() {
                CheckState::Checked
            } else {
                CheckState::Unchecked
            },
            !self.tokens.is_disabled(),
        );

        let mut disabled_box =
            Checkbox::new("textarea-tokens-disabled", "Disabled", action.to_owned())
                .with_size(CheckboxSize::Small)
                .with_visible_label()
                .with_utility_classes("kit-textarea-checkbox");
        if SERVER {
            disabled_box = disabled_box.with_action_state();
        }
        let disabled_node = disabled_box.render(
            if self.tokens.is_disabled() {
                CheckState::Checked
            } else {
                CheckState::Unchecked
            },
            true,
        );

        foundation_ui_runtime::html! {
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
        }
    }

    fn render_tokens_readout<const SERVER: bool>(
        &self,
        action: &str,
        refs: &[crate::components::InlineTokenRef],
    ) -> Html {
        let raw_text = self.tokens.text().to_owned();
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
                        format!("textarea-tokens-chip-{index}-icon"),
                        item.kind.display(),
                    )
                    .with_utility_classes("icon-tint kit-textarea-chip-icon")
                    .render(item.kind.icon_asset());
                    icon.attributes.extend([
                        ("width".into(), "14".into()),
                        ("height".into(), "14".into()),
                    ]);
                    let label = item.kind.display().to_owned();
                    let face = foundation_ui_runtime::html! {
                        <Stack axis="horizontal" align="center" spacing="4" class="kit-textarea-chip-face">
                            {icon}
                            <Text id={format!("textarea-tokens-chip-{index}-label")} class="kit-textarea-chip-text">{label}</Text>
                        </Stack>
                    };
                    make_button::<SERVER>(
                        &format!("textarea-tokens-chip-{index}"),
                        item.kind.display(),
                        &format!("tokens:chip:{}", item.kind.id()),
                        "kit-textarea-chip",
                        action,
                    )
                    .render_with_content(face, true)
                })
                .collect::<Vec<_>>();
            foundation_ui_runtime::html! {
                <Stack id="textarea-tokens-row-chips" axis="horizontal" align="start" spacing="8" class="kit-textarea-readout-row">
                    <Text id="textarea-tokens-chips-label" class="kit-textarea-readout-label">{"Tokens"}</Text>
                    <Stack id="textarea-tokens-chips" axis="horizontal" spacing="6" class="kit-textarea-chips-wrap">
                        {chips}
                    </Stack>
                </Stack>
            }
        });

        let status_row = self.tokens.status().map(|status| {
            let status = status.to_owned();
            foundation_ui_runtime::html! {
                <Stack id="textarea-tokens-row-status" axis="horizontal" align="start" spacing="8" class="kit-textarea-readout-row">
                    <Text id="textarea-tokens-status-label" class="kit-textarea-readout-label">{"Status"}</Text>
                    <Text id="textarea-tokens-status" class="kit-textarea-readout-value">{status}</Text>
                </Stack>
            }
        });

        foundation_ui_runtime::html! {
            <Stack spacing="4" class="kit-textarea-readout">
                <Stack id="textarea-tokens-row-text" axis="horizontal" align="start" spacing="8" class="kit-textarea-readout-row">
                    <Text id="textarea-tokens-text-label" class="kit-textarea-readout-label">{"Text"}</Text>
                    <Text id="textarea-tokens-text" class="kit-textarea-readout-value">{raw_text}</Text>
                </Stack>
                <Stack id="textarea-tokens-row-refs" axis="horizontal" align="start" spacing="8" class="kit-textarea-readout-row">
                    <Text id="textarea-tokens-refs-label" class="kit-textarea-readout-label">{"References"}</Text>
                    <Text id="textarea-tokens-refs" class="kit-textarea-readout-value">{refs_text}</Text>
                </Stack>
                {tokens_row}
                {status_row}
            </Stack>
        }
    }
}

fn infer_edit_end(before: &str, after: &str) -> usize {
    let prefix = before
        .char_indices()
        .zip(after.char_indices())
        .take_while(|((_, a), (_, b))| a == b)
        .last()
        .map_or(0, |(_, (idx, ch))| idx + ch.len_utf8());
    let mut suffix_before = before.len();
    let mut suffix_after = after.len();
    while suffix_before > prefix && suffix_after > prefix {
        let Some(prev_b) = before[prefix..suffix_before].chars().next_back() else {
            break;
        };
        let Some(prev_a) = after[prefix..suffix_after].chars().next_back() else {
            break;
        };
        if prev_b != prev_a {
            break;
        }
        suffix_before -= prev_b.len_utf8();
        suffix_after -= prev_a.len_utf8();
    }
    suffix_after
}

fn section(id: &str, title: &str, description: Option<&str>, body: Html) -> Html {
    let heading = format!("{id}-heading");
    let frame = format!("{id}-frame");
    let caption = description.map(|text| {
        let description_id = format!("{id}-description");
        let text = text.to_owned();
        foundation_ui_runtime::html! {
            <Text id={description_id} class="kit-alert-caption">{text}</Text>
        }
    });
    let title = title.to_owned();
    foundation_ui_runtime::html! {
        <Stack class="kit-section" spacing="0">
            <Text id={heading} class="kit-alert-section-title">{title}</Text>
            {caption}
            <Stack id={frame} class="kit-alert-frame" align="center" spacing="0">
                {body}
            </Stack>
        </Stack>
    }
}

fn make_button<const SERVER: bool>(
    id: &str,
    label: &str,
    value: &str,
    classes: &str,
    action: &str,
) -> Button {
    let btn = Button::new(id.to_owned(), label.to_owned(), action.to_owned())
        .with_value(value.to_owned())
        .with_utility_classes(classes.to_owned());
    if SERVER {
        btn.with_action_state()
    } else {
        btn
    }
}

struct LocalTextarea;
struct ServerTextarea;

#[foundation_ui_runtime::view_defaults(name = "explorer_textarea_action")]
impl RenderPlatform for LocalTextarea {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action updates the mounted document synchronously"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        handle::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerTextarea {
    type State = String;
    type Input = String;
    const NAME: &'static str = "explorer_textarea_action";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action updates the mounted document synchronously"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        handle::<true, _>(ctx, &event.state, &event)
    }
}

fn action_ref<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerTextarea, String>()
    } else {
        typed_action_reference::<LocalTextarea, String>()
    }
}

pub(in super::super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerTextarea)
    } else {
        actions.register(LocalTextarea)
    }
}

fn handle<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Textarea")?;
        if matches!(event.event_name.as_str(), "tap" | "click") {
            let update = document
                .panel_state
                .forms_samples
                .textarea
                .handle_tap(&event.input_value)?;
            return match update {
                Update::Replace => site.replace::<SERVER>(ctx, document, "Textarea"),
                Update::Refresh(names) => site.refresh::<SERVER>(ctx, document, "Textarea", names),
                Update::None => Ok(()),
            };
        }
        handle_field_event::<SERVER, _>(ctx, document, site, event)
    })?
}

fn handle_field_event<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut crate::stories::explorer::document::Document,
    site: Site,
    event: &Interaction<T>,
) -> ActionResult {
    let field_id = [
        "textarea-tokens-readonly",
        "textarea-tokens-disabled",
        "textarea-notes",
        "textarea-no-wrap",
        "textarea-auto-grow",
        "textarea-spell-check",
        "textarea-auto-grow-no-wrap",
        "textarea-chat",
        "textarea-composer",
        "textarea-tokens",
    ]
    .into_iter()
    .find(|id| site.owns(document, id, event))
    .ok_or_else(|| input_error("Use a named Textarea gallery control"))?;

    let state = &mut document.panel_state.forms_samples.textarea;
    match field_id {
        "textarea-tokens-readonly" if event.event_name == "change" => {
            state.tokens.toggle_readonly();
            site.replace::<SERVER>(ctx, document, "Textarea")
        }
        "textarea-tokens-disabled" if event.event_name == "change" => {
            state.tokens.toggle_disabled();
            site.replace::<SERVER>(ctx, document, "Textarea")
        }
        "textarea-notes" if matches!(event.event_name.as_str(), "input" | "change") => {
            state.apply_notes_edit(event.input_value.clone());
            site.refresh::<SERVER>(ctx, document, "Textarea", &["textarea-notes-position"])
        }
        "textarea-no-wrap" if matches!(event.event_name.as_str(), "input" | "change") => {
            state.no_wrap.clone_from(&event.input_value);
            Ok(())
        }
        "textarea-auto-grow" if matches!(event.event_name.as_str(), "input" | "change") => {
            state.auto_grow.clone_from(&event.input_value);
            Ok(())
        }
        "textarea-spell-check" if matches!(event.event_name.as_str(), "input" | "change") => {
            state.spell_check.clone_from(&event.input_value);
            Ok(())
        }
        "textarea-auto-grow-no-wrap" if matches!(event.event_name.as_str(), "input" | "change") => {
            state.auto_grow_no_wrap.clone_from(&event.input_value);
            Ok(())
        }
        "textarea-chat" if event.event_name == "submit" => {
            if let Some(message) = Textarea::trim_chat_message(&event.input_value) {
                state.chat_messages.push(message);
            }
            state.chat_draft.clear();
            site.replace::<SERVER>(ctx, document, "Textarea")
        }
        "textarea-chat" if matches!(event.event_name.as_str(), "input" | "change") => {
            state.chat_draft.clone_from(&event.input_value);
            Ok(())
        }
        "textarea-composer" if matches!(event.event_name.as_str(), "input" | "change") => {
            state.composer_draft.clone_from(&event.input_value);
            Ok(())
        }
        "textarea-tokens" if matches!(event.event_name.as_str(), "input" | "change") => {
            if state.tokens.set_text(event.input_value.clone()) {
                site.refresh::<SERVER>(
                    ctx,
                    document,
                    "Textarea",
                    &[
                        "textarea-tokens-text",
                        "textarea-tokens-refs",
                        "textarea-tokens-row-chips",
                    ],
                )
            } else {
                Ok(())
            }
        }
        _ => Err(input_error("Use a named Textarea gallery control")),
    }
}
