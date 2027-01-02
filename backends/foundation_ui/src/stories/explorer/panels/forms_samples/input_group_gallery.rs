//! Render the twenty Kit `InputGroup` sections using `foundation_ui::components::InputGroup`.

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
        fields::FOCUS_ON_UPDATE_CLASS,
        messages::CLIPBOARD_VALUE_CLASS,
        navigation::GroupBox,
        overlays::{Popover, Spinner, SpinnerSize, Tooltip, TooltipPlacement},
        visuals::Icon,
        Button, FormField, InputGroup, Kbd, TextInput, TextInputSize, Textarea,
    },
    stories::explorer::document::{input_error, with_state},
};

const SEARCH_COMPONENTS: [&str; 12] = [
    "Button",
    "Input",
    "Textarea",
    "Input Group",
    "Select",
    "Combobox",
    "Checkbox",
    "Radio",
    "Slider",
    "Switch",
    "Calendar",
    "Color Picker",
];

const SCOPES: [&str; 3] = ["Documentation", "Blog posts", "Changelog"];
const COUNTRIES: [&str; 3] = ["+1", "+44", "+46"];
const SCRIPT_INITIAL: &str = "console.log('Hello, GPUI Kit!');";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum MenuKind {
    Filename,
    Scope,
    Country,
    AddressPopover,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum FocusTarget {
    Username,
    Chat,
}

const SIMPLE_IDS: [&str; 27] = [
    "input-group-align-start",
    "input-group-align-end",
    "input-group-align-block-start",
    "input-group-align-block-end",
    "input-group-icons-email",
    "input-group-icons-username",
    "input-group-icons-site",
    "input-group-text-website",
    "input-group-text-amount",
    "input-group-text-domain",
    "input-group-text-work",
    "input-group-buttons-password",
    "input-group-tooltip-password",
    "input-group-tooltip-email",
    "input-group-menu-filename",
    "input-group-menu-search",
    "input-group-menu-phone",
    "input-group-labeled-username",
    "input-group-labeled-email",
    "input-group-ta-plain",
    "input-group-ta-header",
    "input-group-contact-name",
    "input-group-contact-email",
    "input-group-size-xs",
    "input-group-size-sm",
    "input-group-size-md",
    "input-group-size-lg",
];

#[derive(Debug)]
pub(in super::super) struct Gallery {
    default_search: String,
    align_start: String,
    align_end: String,
    align_block_start: String,
    align_block_end: String,
    icons_email: String,
    icons_username: String,
    icons_site: String,
    text_website: String,
    text_favorite: bool,
    text_amount: String,
    text_domain: String,
    text_work: String,
    url_copied: bool,
    password_value: String,
    password_revealed: bool,
    tooltip_password: String,
    tooltip_email: String,
    menu_filename: String,
    menu_search: String,
    menu_scope: &'static str,
    menu_country: &'static str,
    menu_phone: String,
    open_menu: Option<MenuKind>,
    popover_host: String,
    labeled_username: String,
    focus_target: Option<FocusTarget>,
    labeled_email: String,
    project_name: String,
    shortcut_search: String,
    submitted_search: Option<String>,
    validation_email: String,
    ta_plain: String,
    ta_header: String,
    ta_counter: String,
    ta_invalid: String,
    script_text: String,
    script_runs: usize,
    comment_draft: String,
    comment_posted: Option<String>,
    autogrow_draft: String,
    autogrow_submitted: Option<String>,
    contact_name: String,
    contact_email: String,
    contact_saved: Option<String>,
    chat_draft: String,
    chat_attachment: Option<&'static str>,
    chat_receipt: Option<String>,
    size_xs: String,
    size_sm: String,
    size_md: String,
    size_lg: String,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            default_search: String::new(),
            align_start: String::new(),
            align_end: String::new(),
            align_block_start: String::new(),
            align_block_end: String::new(),
            icons_email: String::new(),
            icons_username: String::from("ada"),
            icons_site: String::from("gpui-kit.com"),
            text_website: String::from("gpui-kit.com"),
            text_favorite: false,
            text_amount: String::new(),
            text_domain: String::from("example"),
            text_work: String::new(),
            url_copied: false,
            password_value: String::new(),
            password_revealed: false,
            tooltip_password: String::new(),
            tooltip_email: String::new(),
            menu_filename: String::from("notes.txt"),
            menu_search: String::new(),
            menu_scope: SCOPES[0],
            menu_country: COUNTRIES[0],
            menu_phone: String::new(),
            open_menu: None,
            popover_host: String::from("gpui-kit.com"),
            labeled_username: String::new(),
            focus_target: None,
            labeled_email: String::new(),
            project_name: String::from("Input Group"),
            shortcut_search: String::new(),
            submitted_search: None,
            validation_email: String::new(),
            ta_plain: String::new(),
            ta_header: String::new(),
            ta_counter: String::new(),
            ta_invalid: String::new(),
            script_text: String::from(SCRIPT_INITIAL),
            script_runs: 0,
            comment_draft: String::new(),
            comment_posted: None,
            autogrow_draft: String::new(),
            autogrow_submitted: None,
            contact_name: String::from("Ada Lovelace"),
            contact_email: String::from("ada@example.com"),
            contact_saved: None,
            chat_draft: String::new(),
            chat_attachment: None,
            chat_receipt: None,
            size_xs: String::new(),
            size_sm: String::new(),
            size_md: String::new(),
            size_lg: String::new(),
        }
    }
}

impl Gallery {
    pub(in super::super) fn reset(&mut self) {
        *self = Self::default();
    }

    fn search_matches(&self) -> usize {
        if self.default_search.is_empty() {
            return SEARCH_COMPONENTS.len();
        }
        let needle = self.default_search.to_ascii_lowercase();
        SEARCH_COMPONENTS
            .iter()
            .filter(|item| item.to_ascii_lowercase().contains(&needle))
            .count()
    }

    fn email_invalid(&self) -> bool {
        let email = &self.validation_email;
        !(email.is_empty() || email.contains('@') && email.contains('.'))
    }

    fn handle_tap(&mut self, command: &str) -> Result<Update, ErrorTrace<ActionError>> {
        if let Some(rest) = command.strip_prefix("menu:") {
            if let Some(scope) = rest.strip_prefix("scope:").filter(|s| *s != "toggle") {
                let chosen = SCOPES
                    .into_iter()
                    .find(|item| *item == scope)
                    .ok_or_else(|| input_error("Choose a search scope"))?;
                self.menu_scope = chosen;
                self.open_menu = None;
                return Ok(Update::Replace);
            }
            if let Some(country) = rest.strip_prefix("country:").filter(|s| *s != "toggle") {
                let chosen = COUNTRIES
                    .into_iter()
                    .find(|item| *item == country)
                    .ok_or_else(|| input_error("Choose a country code"))?;
                self.menu_country = chosen;
                self.open_menu = None;
                return Ok(Update::Replace);
            }
            return self.handle_menu_tap(rest);
        }
        self.handle_composer_tap(command)
    }

    fn handle_menu_tap(&mut self, rest: &str) -> Result<Update, ErrorTrace<ActionError>> {
        match rest {
            "file:toggle" => {
                self.open_menu =
                    (self.open_menu != Some(MenuKind::Filename)).then_some(MenuKind::Filename);
                Ok(Update::Replace)
            }
            "file:copy" => {
                self.open_menu = None;
                Ok(Update::Replace)
            }
            "file:reset" => {
                self.menu_filename = String::from("notes.txt");
                self.open_menu = None;
                Ok(Update::Replace)
            }
            "file:clear" => {
                self.menu_filename.clear();
                self.open_menu = None;
                Ok(Update::Replace)
            }
            "scope:toggle" => {
                self.open_menu =
                    (self.open_menu != Some(MenuKind::Scope)).then_some(MenuKind::Scope);
                Ok(Update::Replace)
            }
            "country:toggle" => {
                self.open_menu =
                    (self.open_menu != Some(MenuKind::Country)).then_some(MenuKind::Country);
                Ok(Update::Replace)
            }
            _ => Err(input_error("Choose an InputGroup menu action")),
        }
    }

    fn handle_composer_tap(&mut self, command: &str) -> Result<Update, ErrorTrace<ActionError>> {
        match command {
            "text:favorite" => self.text_favorite = !self.text_favorite,
            "buttons:copy-url" => self.url_copied = true,
            "buttons:toggle-password" => self.password_revealed = !self.password_revealed,
            "popover:toggle" => {
                self.open_menu = (self.open_menu != Some(MenuKind::AddressPopover))
                    .then_some(MenuKind::AddressPopover);
            }
            "labels:focus-username" => self.focus_target = Some(FocusTarget::Username),
            "actions:clear" => self.project_name.clear(),
            "actions:reset" => self.project_name = String::from("Input Group"),
            "actions:copy" | "script:copy" => return Ok(Update::None),
            "script:run" => self.script_runs += 1,
            "comment:cancel" => self.comment_draft.clear(),
            "comment:post" => {
                if !self.comment_draft.trim().is_empty() {
                    self.comment_posted = Some(format!("Posted: {}", self.comment_draft));
                }
            }
            "autogrow:submit" => {
                if !self.autogrow_draft.trim().is_empty() {
                    self.autogrow_submitted = Some(format!("Submitted: {}", self.autogrow_draft));
                }
            }
            "contact:save" => {
                self.contact_saved = Some(format!(
                    "Saved: {} — {}",
                    self.contact_name, self.contact_email
                ));
            }
            "chat:attach" => {
                self.chat_attachment = if self.chat_attachment.is_some() {
                    None
                } else {
                    Some("notes.txt")
                };
            }
            "chat:send" => {
                let chars = self.chat_draft.chars().count();
                if !self.chat_draft.trim().is_empty() && chars <= 280 {
                    self.chat_receipt = Some(format!("Sent: {}", self.chat_draft));
                    self.chat_draft.clear();
                    self.chat_attachment = None;
                    self.focus_target = Some(FocusTarget::Chat);
                }
            }
            "reset" => self.reset(),
            _ => return Err(input_error("Choose an InputGroup action")),
        }
        Ok(Update::Replace)
    }

    pub(in super::super) fn render<const SERVER: bool>(&self, site: Site) -> Html {
        let action = action_ref::<SERVER>();
        let default_group = self.render_default_group::<SERVER>(&action);
        if matches!(site, Site::Preview) {
            return default_group;
        }

        let mut sections = self.render_upper_sections::<SERVER>(&action, default_group);
        sections.extend(self.render_lower_sections::<SERVER>(&action));

        foundation_ui_runtime::html! {
            <Stack class="kit-ig-page" spacing="40">{sections}</Stack>
        }
    }

    fn render_upper_sections<const SERVER: bool>(
        &self,
        action: &str,
        default_group: Html,
    ) -> Vec<Html> {
        vec![
            section(
                "input-group-default",
                "Default",
                None,
                column(vec![default_group]),
            ),
            section(
                "input-group-alignment",
                "Alignment",
                Some("Place addons before, after, above, or below the control."),
                self.render_alignment::<SERVER>(action),
            ),
            section(
                "input-group-icons",
                "Icons",
                Some("Leading, paired, and multiple trailing icons."),
                self.render_icons::<SERVER>(action),
            ),
            section(
                "input-group-text",
                "Text",
                Some("Leading and trailing text share the input frame."),
                self.render_text::<SERVER>(action),
            ),
            section(
                "input-group-buttons",
                "Buttons",
                Some("Multiple native actions retain their own behavior and focus."),
                self.render_buttons::<SERVER>(action),
            ),
            section(
                "input-group-tooltips",
                "Tooltips",
                Some("Compact help triggers keep the explanation beside its field."),
                self.render_tooltips::<SERVER>(action),
            ),
            section(
                "input-group-menus",
                "Dropdown menus",
                Some("Menus act on the filename or choose the search scope and country code."),
                self.render_menus::<SERVER>(action),
            ),
            section(
                "input-group-popover",
                "Popover",
                Some("A native popover keeps contextual details attached to its trigger."),
                self.render_popover::<SERVER>(action),
            ),
            section(
                "input-group-labels",
                "Labels and descriptions",
                None,
                self.render_labels::<SERVER>(action),
            ),
            section(
                "input-group-actions",
                "Text and icon actions",
                Some("Use larger buttons for a clear text action; keep secondary actions compact."),
                self.render_text_actions::<SERVER>(action),
            ),
        ]
    }

    fn render_lower_sections<const SERVER: bool>(&self, action: &str) -> Vec<Html> {
        vec![
            section(
                "input-group-shortcut",
                "Keyboard shortcut and loading",
                None,
                self.render_shortcut_and_loading::<SERVER>(action),
            ),
            section(
                "input-group-spinners",
                "Spinner placement",
                Some("Progress can lead, trail, or sit next to status text."),
                Self::render_spinners(),
            ),
            section(
                "input-group-validation",
                "Validation and disabled",
                None,
                self.render_validation::<SERVER>(action),
            ),
            section(
                "input-group-ta-variants",
                "Textarea variants",
                None,
                self.render_ta_variants::<SERVER>(action),
            ),
            section(
                "input-group-ta-toolbars",
                "Textarea toolbars",
                None,
                self.render_ta_toolbars::<SERVER>(action),
            ),
            section(
                "input-group-comment",
                "Comment composer",
                Some("Cancel clears the draft; Post keeps the submitted text below the composer."),
                self.render_comment::<SERVER>(action),
            ),
            section(
                "input-group-autogrow",
                "Auto-growing textarea",
                Some(
                    "The textarea keeps its own typography; the footer holds a primary submit action.",
                ),
                self.render_autogrow::<SERVER>(action),
            ),
            section(
                "input-group-form",
                "Form composition",
                Some(
                    "Use Field and GroupBox to keep labels, descriptions, and the save action together.",
                ),
                self.render_form_composition::<SERVER>(action),
            ),
            section(
                "input-group-chat",
                "Chat textarea",
                Some("The retained textarea grows with the message; its actions remain below it."),
                self.render_chat::<SERVER>(action),
            ),
            section(
                "input-group-sizes",
                "Sizes",
                None,
                self.render_sizes::<SERVER>(action),
            ),
        ]
    }

    fn render_default_group<const SERVER: bool>(&self, action: &str) -> Html {
        let field = input::<SERVER>("input-group-default-search", "Search components", action)
            .with_placeholder("Search components...");
        let count = format!("{} results", self.search_matches());
        InputGroup::new("input-group-default-group", field)
            .with_size(TextInputSize::Medium)
            .with_utility_classes("kit-ig-frame")
            .with_inline_start(InputGroup::addon_icon(
                "input-group-default-search-icon",
                "Search",
                "/explorer-media/search.svg",
                16,
            ))
            .with_inline_end(InputGroup::addon_text("input-group-default-count", count))
            .render_frame(self.default_search.clone(), true)
    }

    fn render_alignment<const SERVER: bool>(&self, action: &str) -> Html {
        let start = InputGroup::new(
            "input-group-align-start-group",
            input::<SERVER>("input-group-align-start", "Inline start", action)
                .with_placeholder("Search..."),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_start(InputGroup::addon_icon(
            "input-group-align-start-icon",
            "Search",
            "/explorer-media/search.svg",
            16,
        ))
        .render_frame(self.align_start.clone(), true);

        let end = InputGroup::new(
            "input-group-align-end-group",
            input::<SERVER>("input-group-align-end", "Inline end", action)
                .with_placeholder("Enter password")
                .masked(true),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_end(InputGroup::addon_icon(
            "input-group-align-end-icon",
            "EyeOff",
            "/explorer-media/eye-off.svg",
            16,
        ))
        .render_frame(self.align_end.clone(), true);

        let block_start = InputGroup::new(
            "input-group-align-block-start-group",
            input::<SERVER>("input-group-align-block-start", "Block start", action)
                .with_placeholder("Enter your full name"),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame kit-ig-block-frame")
        .with_block_start(foundation_ui_runtime::html! {
            <Text id="input-group-align-block-start-header" class="kit-ig-block-label">{"Full Name"}</Text>
        })
        .render_frame(self.align_block_start.clone(), true);

        let block_end = InputGroup::new(
            "input-group-align-block-end-group",
            input::<SERVER>("input-group-align-block-end", "Block end", action)
                .with_placeholder("0.00"),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame kit-ig-block-frame")
        .with_block_end(foundation_ui_runtime::html! {
            <Text id="input-group-align-block-end-footer" class="kit-ig-block-label">{"USD"}</Text>
        })
        .render_frame(self.align_block_end.clone(), true);

        column(vec![
            FormField::new("input-group-align-start-field", "Inline start")
                .with_helper("A leading search icon.")
                .render(start),
            FormField::new("input-group-align-end-field", "Inline end")
                .with_helper("A trailing icon with a masked input.")
                .render(end),
            FormField::new("input-group-align-block-start-field", "Block start")
                .with_helper("The header is inside the shared frame.")
                .render(block_start),
            FormField::new("input-group-align-block-end-field", "Block end")
                .with_helper("The unit sits below the single-line input.")
                .render(block_end),
        ])
    }

    fn render_icons<const SERVER: bool>(&self, action: &str) -> Html {
        let email = InputGroup::new(
            "input-group-icons-email-group",
            input::<SERVER>("input-group-icons-email", "Email", action)
                .with_placeholder("Enter your email"),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_start(InputGroup::addon_icon(
            "input-group-icons-email-icon",
            "Inbox",
            "/explorer-media/inbox.svg",
            16,
        ))
        .render_frame(self.icons_email.clone(), true);

        let username = InputGroup::new(
            "input-group-icons-username-group",
            input::<SERVER>("input-group-icons-username", "Username", action),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_start(InputGroup::addon_icon(
            "input-group-icons-user-icon",
            "User",
            "/explorer-media/user.svg",
            16,
        ))
        .with_inline_end(InputGroup::addon_icon(
            "input-group-icons-check-icon",
            "Check",
            "/explorer-media/check.svg",
            16,
        ))
        .render_frame(self.icons_username.clone(), true);

        let site = InputGroup::new(
            "input-group-icons-site-group",
            input::<SERVER>("input-group-icons-site", "Website", action),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_end(InputGroup::addon_icon(
            "input-group-icons-star-icon",
            "Star",
            "/explorer-media/star.svg",
            16,
        ))
        .with_inline_end(InputGroup::addon_icon(
            "input-group-icons-info-icon",
            "Info",
            "/explorer-media/info.svg",
            16,
        ))
        .render_frame(self.icons_site.clone(), true);

        column(vec![email, username, site])
    }

    fn render_text<const SERVER: bool>(&self, action: &str) -> Html {
        let star_asset = if self.text_favorite {
            "/explorer-media/star-fill.svg"
        } else {
            "/explorer-media/star.svg"
        };
        let fav_btn = icon_button::<SERVER>(
            "input-group-text-favorite",
            "Favorite",
            "text:favorite",
            star_asset,
            "kit-ig-icon-btn",
            action,
        );
        let row1 = InputGroup::new(
            "input-group-text-website-group",
            input::<SERVER>("input-group-text-website", "Website", action),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_start(InputGroup::addon_text("input-group-text-https", "https://"))
        .with_inline_end(fav_btn)
        .render_frame(self.text_website.clone(), true);

        let row2 = InputGroup::new(
            "input-group-text-amount-group",
            input::<SERVER>("input-group-text-amount", "Amount", action).with_placeholder("0.00"),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_start(InputGroup::addon_text("input-group-text-dollar", "$"))
        .with_inline_end(InputGroup::addon_text("input-group-text-usd", "USD"))
        .render_frame(self.text_amount.clone(), true);

        let row3 = InputGroup::new(
            "input-group-text-domain-group",
            input::<SERVER>("input-group-text-domain", "Domain", action),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_start(InputGroup::addon_text(
            "input-group-text-prefix",
            "https://",
        ))
        .with_inline_end(InputGroup::addon_text("input-group-text-suffix", ".com"))
        .render_frame(self.text_domain.clone(), true);

        let row4 = InputGroup::new(
            "input-group-text-work-group",
            input::<SERVER>("input-group-text-work", "Work username", action)
                .with_placeholder("Enter your username"),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_end(InputGroup::addon_text(
            "input-group-text-company",
            "@company.com",
        ))
        .render_frame(self.text_work.clone(), true);

        column(vec![row1, row2, row3, row4])
    }

    fn render_buttons<const SERVER: bool>(&self, action: &str) -> Html {
        let copy_asset = if self.url_copied {
            "/explorer-media/check.svg"
        } else {
            "/explorer-media/copy.svg"
        };
        let copy_icon = Icon::new("input-group-buttons-copy-icon", "Copy URL")
            .with_utility_classes("icon-tint kit-ig-btn-icon")
            .render(copy_asset);
        let mut copy_btn = Button::new("input-group-buttons-copy", "Copy URL", action.to_owned())
            .with_value("https://gpui-kit.com")
            .with_utility_classes(format!("kit-ig-icon-btn {CLIPBOARD_VALUE_CLASS}"));
        if SERVER {
            copy_btn = copy_btn.with_action_state();
        }
        let copy_btn = copy_btn.render_with_content(copy_icon, true);

        let doc_group = InputGroup::new(
            "input-group-buttons-url-group",
            TextInput::new("input-group-buttons-url", "Documentation URL")
                .read_only()
                .with_local_selection(),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_end(copy_btn)
        .with_select_all("input-group-buttons-select-all", "Select all")
        .render_frame("https://gpui-kit.com", true);

        let eye_asset = if self.password_revealed {
            "/explorer-media/eye-off.svg"
        } else {
            "/explorer-media/eye.svg"
        };
        let toggle_pw = icon_button::<SERVER>(
            "input-group-buttons-toggle-password",
            "Toggle password visibility",
            "buttons:toggle-password",
            eye_asset,
            "kit-ig-icon-btn",
            action,
        );
        let pw_group = InputGroup::new(
            "input-group-buttons-password-group",
            input::<SERVER>("input-group-buttons-password", "Password", action)
                .with_placeholder("Enter password")
                .masked(!self.password_revealed),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_end(toggle_pw)
        .render_frame(self.password_value.clone(), true);

        column(vec![doc_group, pw_group])
    }

    fn render_tooltips<const SERVER: bool>(&self, action: &str) -> Html {
        let info1 = Tooltip::new(
            "input-group-tooltip-password-help",
            "Use at least 8 characters.",
        )
        .with_placement(TooltipPlacement::TopCenter)
        .with_desktop_trigger()
        .render(Some(InputGroup::addon_icon(
            "input-group-tooltip-password-info",
            "Password help",
            "/explorer-media/info.svg",
            16,
        )));

        let row1 = InputGroup::new(
            "input-group-tooltip-password-group",
            input::<SERVER>("input-group-tooltip-password", "Password", action)
                .with_placeholder("Enter password")
                .masked(true),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_end(info1)
        .render_frame(self.tooltip_password.clone(), true);

        let info2 = Tooltip::new(
            "input-group-tooltip-email-help",
            "Used for notifications about this workspace.",
        )
        .with_placement(TooltipPlacement::TopCenter)
        .with_desktop_trigger()
        .render(Some(InputGroup::addon_icon(
            "input-group-tooltip-email-info",
            "Email help",
            "/explorer-media/info.svg",
            16,
        )));

        let row2 = InputGroup::new(
            "input-group-tooltip-email-group",
            input::<SERVER>("input-group-tooltip-email", "Email", action)
                .with_placeholder("Your email address"),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_end(info2)
        .render_frame(self.tooltip_email.clone(), true);

        column(vec![row1, row2])
    }

    fn render_menus<const SERVER: bool>(&self, action: &str) -> Html {
        let row1 = self.render_file_menu_row::<SERVER>(action);
        let row2 = self.render_scope_menu_row::<SERVER>(action);
        let row3 = self.render_country_menu_row::<SERVER>(action);
        column(vec![row1, row2, row3])
    }

    fn render_file_menu_row<const SERVER: bool>(&self, action: &str) -> Html {
        let file_btn = text_button::<SERVER>(
            "input-group-menu-file-trigger",
            "More",
            "menu:file:toggle",
            "kit-ig-compact-btn kit-ig-menu-trigger",
            action,
        )
        .render(true);
        let file_menu = (self.open_menu == Some(MenuKind::Filename))
            .then(|| {
                let mut copy_btn = Button::new(
                    "input-group-menu-file-copy",
                    "Copy filename",
                    action.to_owned(),
                )
                .with_value(self.menu_filename.clone())
                .with_utility_classes(format!(
                    "menu-item kit-menu-row kit-ig-menu-item {CLIPBOARD_VALUE_CLASS}"
                ));
                if SERVER {
                    copy_btn = copy_btn.with_action_state();
                }
                let reset_btn = text_button::<SERVER>(
                    "input-group-menu-file-reset",
                    "Reset filename",
                    "menu:file:reset",
                    "menu-item kit-menu-row kit-ig-menu-item",
                    action,
                )
                .render(true);
                let clear_btn = text_button::<SERVER>(
                    "input-group-menu-file-clear",
                    "Clear filename",
                    "menu:file:clear",
                    "menu-item kit-menu-row kit-ig-menu-item",
                    action,
                )
                .render(true);
                let mut popup = Popover::new("input-group-menu-file-popup", "Filename actions")
                    .with_anchor("input-group-menu-file-trigger")
                    .with_overlay_closable(true)
                    .with_escape_dismiss(true)
                    .with_utility_classes(
                        "kit-menu-popup kit-ig-menu-popup popup-dropdown popup-gap-4",
                    );
                popup.open();
                popup.render(foundation_ui_runtime::html! {
                    <Stack width="148" spacing="2" class="kit-ig-menu-list">
                        {copy_btn.render(true)}{reset_btn}{clear_btn}
                    </Stack>
                })
            })
            .flatten();
        InputGroup::new(
            "input-group-menu-filename-group",
            input::<SERVER>("input-group-menu-filename", "Filename", action)
                .with_placeholder("Enter file name"),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_end(foundation_ui_runtime::html! { <Stack>{file_btn}{file_menu}</Stack> })
        .render_frame(self.menu_filename.clone(), true)
    }

    fn render_scope_menu_row<const SERVER: bool>(&self, action: &str) -> Html {
        let scope_btn = caret_trigger::<SERVER>(
            "input-group-menu-scope-trigger",
            self.menu_scope,
            "menu:scope:toggle",
            action,
        );
        let scope_menu = (self.open_menu == Some(MenuKind::Scope))
            .then(|| {
                let items = SCOPES
                    .into_iter()
                    .enumerate()
                    .map(|(index, label)| {
                        text_button::<SERVER>(
                            &format!("input-group-menu-scope-{index}"),
                            label,
                            &format!("menu:scope:{label}"),
                            "menu-item kit-menu-row kit-menu-checkable kit-ig-menu-item",
                            action,
                        )
                        .with_selected(self.menu_scope == label)
                        .render(true)
                    })
                    .collect::<Vec<_>>();
                let mut popup = Popover::new("input-group-menu-scope-popup", "Search scope")
                    .with_anchor("input-group-menu-scope-trigger")
                    .with_overlay_closable(true)
                    .with_escape_dismiss(true)
                    .with_utility_classes(
                        "kit-menu-popup kit-ig-menu-popup popup-dropdown popup-gap-4",
                    );
                popup.open();
                popup.render(foundation_ui_runtime::html! {
                    <Stack width="148" spacing="2" class="kit-ig-menu-list">{items}</Stack>
                })
            })
            .flatten();
        InputGroup::new(
            "input-group-menu-search-group",
            input::<SERVER>("input-group-menu-search", "Search query", action)
                .with_placeholder("Enter search query"),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_end(foundation_ui_runtime::html! { <Stack>{scope_btn}{scope_menu}</Stack> })
        .render_frame(self.menu_search.clone(), true)
    }

    fn render_country_menu_row<const SERVER: bool>(&self, action: &str) -> Html {
        let country_btn = caret_trigger::<SERVER>(
            "input-group-menu-country-trigger",
            self.menu_country,
            "menu:country:toggle",
            action,
        );
        let country_menu = (self.open_menu == Some(MenuKind::Country))
            .then(|| {
                let items = COUNTRIES
                    .into_iter()
                    .enumerate()
                    .map(|(index, label)| {
                        text_button::<SERVER>(
                            &format!("input-group-menu-country-{index}"),
                            label,
                            &format!("menu:country:{label}"),
                            "menu-item kit-menu-row kit-menu-checkable kit-ig-menu-item",
                            action,
                        )
                        .with_selected(self.menu_country == label)
                        .render(true)
                    })
                    .collect::<Vec<_>>();
                let mut popup = Popover::new("input-group-menu-country-popup", "Country code")
                    .with_anchor("input-group-menu-country-trigger")
                    .with_overlay_closable(true)
                    .with_escape_dismiss(true)
                    .with_utility_classes(
                        "kit-menu-popup kit-ig-menu-popup-country popup-dropdown popup-gap-4",
                    );
                popup.open();
                popup.render(foundation_ui_runtime::html! {
                    <Stack width="120" spacing="2" class="kit-ig-menu-list">{items}</Stack>
                })
            })
            .flatten();
        InputGroup::new(
            "input-group-menu-phone-group",
            input::<SERVER>("input-group-menu-phone", "Phone number", action)
                .with_placeholder("Phone number"),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_start(
            foundation_ui_runtime::html! { <Stack>{country_btn}{country_menu}</Stack> },
        )
        .render_frame(self.menu_phone.clone(), true)
    }

    fn render_popover<const SERVER: bool>(&self, action: &str) -> Html {
        let info_btn = icon_button::<SERVER>(
            "input-group-popover-trigger",
            "Address details",
            "popover:toggle",
            "/explorer-media/info.svg",
            "kit-ig-icon-btn",
            action,
        );
        let popup = (self.open_menu == Some(MenuKind::AddressPopover)).then(|| {
            let full = format!("https://{}", self.popover_host);
            let mut panel = Popover::new("input-group-popover-panel", "Address details")
                .with_anchor("input-group-popover-trigger")
                .with_utility_classes("kit-ig-popover-panel");
            panel.open();
            panel.render(foundation_ui_runtime::html! {
                <Stack width="288" spacing="8" class="kit-ig-popover-body">
                    <Text id="input-group-popover-title" class="kit-ig-popover-title">{"Address details"}</Text>
                    <Text id="input-group-popover-address" class="kit-ig-popover-copy">{full}</Text>
                    <Text id="input-group-popover-note" class="kit-ig-popover-muted">{"The protocol prefix stays separate from the editable hostname."}</Text>
                </Stack>
            })
        }).flatten();
        let group = InputGroup::new(
            "input-group-popover-group",
            input::<SERVER>("input-group-popover-host", "Hostname", action),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_start(foundation_ui_runtime::html! { <Stack>{info_btn}{popup}</Stack> })
        .with_inline_start(InputGroup::addon_text(
            "input-group-popover-prefix",
            "https://",
        ))
        .render_frame(self.popover_host.clone(), true);
        column(vec![group])
    }

    fn render_labels<const SERVER: bool>(&self, action: &str) -> Html {
        let mut user_input = input::<SERVER>("input-group-labeled-username", "Username", action)
            .with_placeholder("username");
        if self.focus_target == Some(FocusTarget::Username) {
            user_input = user_input.with_utility_classes(FOCUS_ON_UPDATE_CLASS);
        }
        let at_btn = text_button::<SERVER>(
            "input-group-labeled-at",
            "@",
            "labels:focus-username",
            "kit-ig-addon-btn",
            action,
        )
        .render(true);
        let user_group = InputGroup::new("input-group-labeled-username-group", user_input)
            .with_size(TextInputSize::Medium)
            .with_utility_classes("kit-ig-frame")
            .with_inline_start(at_btn)
            .render_frame(self.labeled_username.clone(), true);
        let user_field = FormField::new("input-group-labeled-username-field", "Username")
            .with_helper("Clicking the @ addon focuses the input.")
            .render(user_group);

        let email_help = Tooltip::new(
            "input-group-labeled-email-help",
            "We'll use this address for workspace notifications.",
        )
        .with_placement(TooltipPlacement::TopCenter)
        .with_desktop_trigger()
        .render(Some(InputGroup::addon_icon(
            "input-group-labeled-email-info",
            "Email help",
            "/explorer-media/info.svg",
            16,
        )));
        let email_header = foundation_ui_runtime::html! {
            <Stack id="input-group-labeled-email-header" axis="horizontal" align="center" class="kit-ig-between">
                <Text id="input-group-labeled-email-label" class="form-field-label">{"Email"}</Text>
                {email_help}
            </Stack>
        };
        let email_field = InputGroup::new(
            "input-group-labeled-email-group",
            input::<SERVER>("input-group-labeled-email", "Email", action)
                .with_placeholder("you@example.com"),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame kit-ig-block-frame")
        .with_block_start(email_header)
        .render_frame(self.labeled_email.clone(), true);

        column(vec![user_field, email_field])
    }

    fn render_text_actions<const SERVER: bool>(&self, action: &str) -> Html {
        let clear = text_button::<SERVER>(
            "input-group-actions-clear",
            "Clear",
            "actions:clear",
            "kit-ig-compact-btn",
            action,
        )
        .render(true);
        let reset = text_button::<SERVER>(
            "input-group-actions-reset",
            "Reset",
            "actions:reset",
            "kit-ig-compact-btn kit-ig-secondary-btn",
            action,
        )
        .render(true);
        let copy_icon = Icon::new("input-group-actions-copy-icon", "Copy project name")
            .with_utility_classes("icon-tint kit-ig-btn-icon")
            .render("/explorer-media/copy.svg");
        let mut copy = Button::new(
            "input-group-actions-copy",
            "Copy project name",
            action.to_owned(),
        )
        .with_value(self.project_name.clone())
        .with_utility_classes(format!("kit-ig-icon-btn {CLIPBOARD_VALUE_CLASS}"));
        if SERVER {
            copy = copy.with_action_state();
        }
        let copy = copy.render_with_content(copy_icon, true);

        let footer = foundation_ui_runtime::html! {
            <Stack id="input-group-actions-footer" axis="horizontal" align="center" class="kit-ig-between">
                <Stack axis="horizontal" align="center" spacing="8">
                    {clear}{reset}
                </Stack>
                {copy}
            </Stack>
        };

        let group = InputGroup::new(
            "input-group-actions-group",
            input::<SERVER>("input-group-actions-project", "Project name", action)
                .with_placeholder("Enter a project name"),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame kit-ig-block-frame")
        .with_block_end(footer)
        .render_frame(self.project_name.clone(), true);

        column(vec![group])
    }

    fn render_shortcut_and_loading<const SERVER: bool>(&self, action: &str) -> Html {
        let mut search = input::<SERVER>("input-group-shortcut-search", "Search", action)
            .with_placeholder("Search…")
            .with_submit(action.to_owned());
        if SERVER {
            search = search.with_action_state();
        }
        let kbd = Kbd::new("input-group-shortcut-kbd", "Enter")
            .outlined()
            .with_utility_classes("kit-ig-kbd")
            .render();
        let row1 = InputGroup::new("input-group-shortcut-group", search)
            .with_size(TextInputSize::Medium)
            .with_utility_classes("kit-ig-frame")
            .with_inline_start(InputGroup::addon_icon(
                "input-group-shortcut-icon",
                "Search",
                "/explorer-media/search.svg",
                16,
            ))
            .with_inline_end(kbd)
            .render_frame(self.shortcut_search.clone(), true);

        let submitted = self.submitted_search.as_ref().map(|query| {
            let text = format!("Submitted search: {query}");
            foundation_ui_runtime::html! {
                <Text id="input-group-shortcut-result" class="kit-ig-caption">{text}</Text>
            }
        });

        let spinner = Spinner::new("input-group-loading-spinner", "Searching")
            .with_size(SpinnerSize::Small)
            .render();
        let row2 = InputGroup::new(
            "input-group-loading-group",
            TextInput::new("input-group-loading-search", "Search in progress").read_only(),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_start(spinner)
        .with_inline_end(InputGroup::addon_text(
            "input-group-loading-status",
            "Please wait…",
        ))
        .render_frame("Searching…", true);

        let mut items = vec![row1];
        if let Some(result) = submitted {
            items.push(result);
        }
        items.push(row2);
        column(items)
    }

    fn render_spinners() -> Html {
        let row1 = InputGroup::new(
            "input-group-spinner-1-group",
            TextInput::new("input-group-spinner-1", "Searching").read_only(),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_end(
            Spinner::new("input-group-spinner-1-icon", "Searching")
                .with_size(SpinnerSize::Small)
                .render(),
        )
        .render_frame("Searching…", true);

        let row2 = InputGroup::new(
            "input-group-spinner-2-group",
            TextInput::new("input-group-spinner-2", "Processing").read_only(),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_start(
            Spinner::new("input-group-spinner-2-icon", "Processing")
                .with_size(SpinnerSize::Small)
                .render(),
        )
        .render_frame("Processing…", true);

        let row3 = InputGroup::new(
            "input-group-spinner-3-group",
            TextInput::new("input-group-spinner-3", "Saving changes").read_only(),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_end(InputGroup::addon_text(
            "input-group-spinner-3-status",
            "Saving…",
        ))
        .with_inline_end(
            Spinner::new("input-group-spinner-3-icon", "Saving")
                .with_size(SpinnerSize::Small)
                .render(),
        )
        .render_frame("Saving changes…", true);

        column(vec![row1, row2, row3])
    }

    fn render_validation<const SERVER: bool>(&self, action: &str) -> Html {
        let invalid = self.email_invalid();
        let email_group = InputGroup::new(
            "input-group-validation-email-group",
            input::<SERVER>("input-group-validation-email", "Email address", action)
                .with_placeholder("you@example.com"),
        )
        .with_size(TextInputSize::Medium)
        .with_invalid(invalid)
        .with_utility_classes("kit-ig-frame")
        .with_inline_start(InputGroup::addon_icon(
            "input-group-validation-email-info",
            "Info",
            "/explorer-media/info.svg",
            16,
        ))
        .render_frame(self.validation_email.clone(), true);

        let email_msg = if invalid {
            "Enter an email address such as you@example.com."
        } else {
            "Validation comes from the application's field value."
        };
        let email_msg_class = if invalid {
            "kit-ig-error-text"
        } else {
            "kit-ig-caption"
        };
        let email_block = foundation_ui_runtime::html! {
            <Stack spacing="8" class="kit-ig-field-wrap">
                {email_group}
                <Text id="input-group-validation-email-message" class={email_msg_class}>{email_msg}</Text>
            </Stack>
        };

        let disabled_btn = text_button::<SERVER>(
            "input-group-disabled-search",
            "Search",
            "disabled:search",
            "kit-ig-compact-btn",
            action,
        )
        .render(false);
        let disabled_group = InputGroup::new(
            "input-group-disabled-group",
            TextInput::new("input-group-disabled-input", "Disabled input"),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_start(InputGroup::addon_icon(
            "input-group-disabled-icon",
            "Search",
            "/explorer-media/search.svg",
            16,
        ))
        .with_inline_end(disabled_btn)
        .render_frame("Unavailable", false);

        let disabled_invalid_group = InputGroup::new(
            "input-group-disabled-invalid-group",
            TextInput::new(
                "input-group-disabled-invalid-input",
                "Disabled invalid input",
            ),
        )
        .with_size(TextInputSize::Medium)
        .with_invalid(true)
        .with_utility_classes("kit-ig-frame")
        .render_frame("Invalid saved value", false);

        let disabled_invalid_block = foundation_ui_runtime::html! {
            <Stack spacing="8" class="kit-ig-field-wrap">
                {disabled_invalid_group}
                <Text id="input-group-disabled-invalid-message" class="kit-ig-error-text">{"The error remains visible while editing is unavailable."}</Text>
            </Stack>
        };

        column(vec![email_block, disabled_group, disabled_invalid_block])
    }

    fn render_ta_variants<const SERVER: bool>(&self, action: &str) -> Html {
        let plain = FormField::new("input-group-ta-plain-field", "Without addons")
            .with_helper("The text viewport owns wrapping and scrolling.")
            .render(
                InputGroup::textarea(
                    "input-group-ta-plain-group",
                    textarea::<SERVER>("input-group-ta-plain", "Plain textarea", action)
                        .with_placeholder("Enter your text here...")
                        .with_rows(3),
                )
                .with_utility_classes("kit-ig-frame kit-ig-ta-frame")
                .render_frame(self.ta_plain.clone(), true),
            );

        let header = InputGroup::textarea(
            "input-group-ta-header-group",
            textarea::<SERVER>("input-group-ta-header", "Question", action)
                .with_placeholder("Write your question...")
                .with_rows(3),
        )
        .with_utility_classes("kit-ig-frame kit-ig-ta-frame")
        .with_block_start(InputGroup::addon_text(
            "input-group-ta-header-label",
            "Ask, search, or chat...",
        ))
        .render_frame(self.ta_header.clone(), true);

        let remaining = 120isize - self.ta_counter.chars().count().cast_signed();
        let counter = InputGroup::textarea(
            "input-group-ta-counter-group",
            textarea::<SERVER>("input-group-ta-counter", "Message with limit", action)
                .with_placeholder("Enter your message")
                .with_rows(3),
        )
        .with_invalid(remaining < 0)
        .with_utility_classes("kit-ig-frame kit-ig-ta-frame")
        .with_block_end(InputGroup::addon_text(
            "input-group-ta-counter-footer",
            format!("{remaining} characters left"),
        ))
        .render_frame(self.ta_counter.clone(), true);

        let invalid = FormField::new("input-group-ta-invalid-field", "Invalid")
            .with_helper("Enter a summary to clear the error.")
            .render(
                InputGroup::textarea(
                    "input-group-ta-invalid-group",
                    textarea::<SERVER>("input-group-ta-invalid", "Summary", action)
                        .with_placeholder("Write a short summary...")
                        .with_rows(3),
                )
                .with_invalid(self.ta_invalid.trim().is_empty())
                .with_utility_classes("kit-ig-frame kit-ig-ta-frame")
                .render_frame(self.ta_invalid.clone(), true),
            );

        let post_disabled = text_button::<SERVER>(
            "input-group-ta-disabled-post",
            "Post",
            "ta:disabled:post",
            "kit-ig-compact-btn",
            action,
        )
        .render(false);
        let disabled = FormField::new("input-group-ta-disabled-field", "Disabled")
            .with_helper("Text and addon actions are unavailable.")
            .render(
                InputGroup::textarea(
                    "input-group-ta-disabled-group",
                    Textarea::new("input-group-ta-disabled", "Disabled textarea")
                        .with_placeholder("This textarea is disabled.")
                        .with_rows(3),
                )
                .with_utility_classes("kit-ig-frame kit-ig-ta-frame")
                .with_block_end(post_disabled)
                .render_frame("", false),
            );

        column(vec![plain, header, counter, invalid, disabled])
    }

    fn render_ta_toolbars<const SERVER: bool>(&self, action: &str) -> Html {
        let copy_icon = Icon::new("input-group-script-copy-icon", "Copy script")
            .with_utility_classes("icon-tint kit-ig-btn-icon")
            .render("/explorer-media/copy.svg");
        let mut copy_btn = Button::new("input-group-script-copy", "Copy script", action.to_owned())
            .with_value(self.script_text.clone())
            .with_utility_classes(format!("kit-ig-icon-btn {CLIPBOARD_VALUE_CLASS}"));
        if SERVER {
            copy_btn = copy_btn.with_action_state();
        }
        let copy_btn = copy_btn.render_with_content(copy_icon, true);

        let header = foundation_ui_runtime::html! {
            <Stack id="input-group-script-header" axis="horizontal" align="center" class="kit-ig-toolbar-bar kit-ig-toolbar-top">
                <Stack axis="horizontal" align="center" spacing="6">
                    {InputGroup::addon_icon("input-group-script-file-icon", "File", "/explorer-media/file.svg", 16)}
                    <Text id="input-group-script-filename" class="kit-ig-addon-label">{"script.js"}</Text>
                </Stack>
                {copy_btn}
            </Stack>
        };

        let run_btn = text_button::<SERVER>(
            "input-group-script-run",
            "Run",
            "script:run",
            "kit-ig-compact-btn kit-ig-secondary-btn",
            action,
        )
        .render(true);
        let run_count = format!("Run count: {}", self.script_runs);
        let footer = foundation_ui_runtime::html! {
            <Stack id="input-group-script-footer" axis="horizontal" align="center" class="kit-ig-toolbar-bar kit-ig-toolbar-bottom">
                <Text id="input-group-script-run-count" class="kit-ig-caption">{run_count}</Text>
                {run_btn}
            </Stack>
        };

        let group = InputGroup::textarea(
            "input-group-script-group",
            textarea::<SERVER>("input-group-script-editor", "Script text", action)
                .with_rows(4)
                .with_utility_classes("kit-ig-mono-ta"),
        )
        .with_utility_classes("kit-ig-frame kit-ig-ta-frame")
        .with_block_start(header)
        .with_block_end(footer)
        .render_frame(self.script_text.clone(), true);

        column(vec![group])
    }

    fn render_comment<const SERVER: bool>(&self, action: &str) -> Html {
        let count = format!("{} characters", self.comment_draft.chars().count());
        let has_text = !self.comment_draft.trim().is_empty();
        let cancel_btn = text_button::<SERVER>(
            "input-group-comment-cancel",
            "Cancel",
            "comment:cancel",
            "kit-ig-compact-btn kit-ig-secondary-btn",
            action,
        )
        .render(has_text);
        let post_btn = text_button::<SERVER>(
            "input-group-comment-post",
            "Post",
            "comment:post",
            "kit-ig-primary-btn",
            action,
        )
        .render(has_text);
        let footer = foundation_ui_runtime::html! {
            <Stack id="input-group-comment-footer" axis="horizontal" align="center" class="kit-ig-toolbar-bar kit-ig-toolbar-bottom">
                <Text id="input-group-comment-count" class="kit-ig-caption">{count}</Text>
                <Stack axis="horizontal" align="center" spacing="8">
                    {cancel_btn}{post_btn}
                </Stack>
            </Stack>
        };
        let group = InputGroup::textarea(
            "input-group-comment-group",
            textarea::<SERVER>("input-group-comment-editor", "Comment", action)
                .with_placeholder("Share your thoughts...")
                .with_rows(3),
        )
        .with_utility_classes("kit-ig-frame kit-ig-ta-frame")
        .with_block_end(footer)
        .render_frame(self.comment_draft.clone(), true);

        let mut items = vec![group];
        if let Some(posted) = &self.comment_posted {
            let text = posted.clone();
            items.push(foundation_ui_runtime::html! {
                <Text id="input-group-comment-posted" class="kit-ig-caption">{text}</Text>
            });
        }
        column(items)
    }

    fn render_autogrow<const SERVER: bool>(&self, action: &str) -> Html {
        let has_text = !self.autogrow_draft.trim().is_empty();
        let arrow = Icon::new("input-group-autogrow-arrow", "Submit")
            .with_utility_classes("icon-tint kit-ig-primary-btn-icon")
            .render("/explorer-media/arrow-up.svg");
        let face = foundation_ui_runtime::html! {
            <Stack axis="horizontal" align="center" spacing="4">
                {arrow}
                <Text class="kit-ig-primary-btn-text">{"Submit"}</Text>
            </Stack>
        };
        let mut submit_btn =
            Button::new("input-group-autogrow-submit", "Submit", action.to_owned())
                .with_value("autogrow:submit")
                .with_utility_classes("kit-ig-primary-btn");
        if SERVER {
            submit_btn = submit_btn.with_action_state();
        }
        let submit_btn = submit_btn.render_with_content(face, has_text);

        let footer = foundation_ui_runtime::html! {
            <Stack id="input-group-autogrow-footer" axis="horizontal" align="center" class="kit-ig-toolbar-bar kit-ig-toolbar-bottom">
                <Text id="input-group-autogrow-mode" class="kit-ig-caption">{"Plain text"}</Text>
                {submit_btn}
            </Stack>
        };
        let group = InputGroup::textarea(
            "input-group-autogrow-group",
            textarea::<SERVER>(
                "input-group-autogrow-editor",
                "Auto-growing textarea",
                action,
            )
            .with_placeholder("An automatically growing textarea...")
            .with_auto_grow(1, 8)
            .with_utility_classes("kit-ig-mono-ta"),
        )
        .with_utility_classes("kit-ig-frame kit-ig-ta-frame")
        .with_block_end(footer)
        .render_frame(self.autogrow_draft.clone(), true);

        let mut items = vec![group];
        if let Some(submitted) = &self.autogrow_submitted {
            let text = submitted.clone();
            items.push(foundation_ui_runtime::html! {
                <Text id="input-group-autogrow-submitted" class="kit-ig-caption">{text}</Text>
            });
        }
        column(items)
    }

    fn render_form_composition<const SERVER: bool>(&self, action: &str) -> Html {
        let name_group = InputGroup::new(
            "input-group-contact-name-group",
            input::<SERVER>("input-group-contact-name", "Display name", action),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .render_frame(self.contact_name.clone(), true);
        let name_field =
            FormField::new("input-group-contact-name-field", "Display name").render(name_group);

        let email_group = InputGroup::new(
            "input-group-contact-email-group",
            input::<SERVER>("input-group-contact-email", "Email", action),
        )
        .with_size(TextInputSize::Medium)
        .with_utility_classes("kit-ig-frame")
        .with_inline_start(InputGroup::addon_icon(
            "input-group-contact-email-icon",
            "Inbox",
            "/explorer-media/inbox.svg",
            16,
        ))
        .render_frame(self.contact_email.clone(), true);
        let email_field = FormField::new("input-group-contact-email-field", "Email")
            .with_helper("Shown in this example only.")
            .render(email_group);

        let save_btn = text_button::<SERVER>(
            "input-group-contact-save",
            "Save contact",
            "contact:save",
            "kit-ig-primary-btn",
            action,
        )
        .render(true);

        let footer = foundation_ui_runtime::html! {
            <Stack align="end" class="kit-ig-contact-footer">{save_btn}</Stack>
        };

        let box_node = GroupBox::new("input-group-contact-box", Some("Contact details".into()))
            .with_style("group-box kit-ig-group-box")
            .render(vec![name_field, email_field], Some(footer));

        let mut items = vec![box_node];
        if let Some(saved) = &self.contact_saved {
            let text = saved.clone();
            items.push(foundation_ui_runtime::html! {
                <Text id="input-group-contact-saved" class="kit-ig-caption">{text}</Text>
            });
        }
        column(items)
    }

    fn render_chat<const SERVER: bool>(&self, action: &str) -> Html {
        let chars = self.chat_draft.chars().count();
        let invalid = chars > 280;
        let can_send = !self.chat_draft.trim().is_empty() && !invalid;
        let count_text = format!("{chars}/280");
        let attachment = self.chat_attachment.map(|file_name| {
            foundation_ui_runtime::html! {
                <Stack id="input-group-chat-attachment" axis="horizontal" align="center" spacing="6" class="kit-ig-chat-pill">
                    {InputGroup::addon_icon("input-group-chat-file-icon", "File", "/explorer-media/file.svg", 14)}
                    <Text id="input-group-chat-file-name" class="kit-ig-caption">{file_name}</Text>
                </Stack>
            }
        });
        let attach_btn = icon_button::<SERVER>(
            "input-group-chat-attach",
            "Toggle sample attachment",
            "chat:attach",
            "/explorer-media/plus.svg",
            "kit-ig-icon-btn",
            action,
        );
        let attach_tipped = Tooltip::new("input-group-chat-attach-tip", "Toggle sample attachment")
            .with_placement(TooltipPlacement::TopCenter)
            .with_desktop_trigger()
            .render(Some(attach_btn));
        let send_btn = text_button::<SERVER>(
            "input-group-chat-send",
            "Send",
            "chat:send",
            "kit-ig-primary-btn",
            action,
        )
        .render(can_send);

        let footer = foundation_ui_runtime::html! {
            <Stack id="input-group-chat-footer" axis="horizontal" align="center" class="kit-ig-toolbar-bar kit-ig-toolbar-bottom">
                <Text id="input-group-chat-count" class="kit-ig-caption">{count_text}</Text>
                <Stack axis="horizontal" align="center" spacing="8">
                    {attach_tipped}{send_btn}
                </Stack>
            </Stack>
        };
        let mut editor = textarea::<SERVER>("input-group-chat-editor", "Message", action)
            .with_placeholder("Write a message…")
            .with_auto_grow(2, 6);
        if self.focus_target == Some(FocusTarget::Chat) {
            editor = editor.with_utility_classes(FOCUS_ON_UPDATE_CLASS);
        }
        let mut group = InputGroup::textarea("input-group-chat-group", editor)
            .with_invalid(invalid)
            .with_utility_classes("kit-ig-frame kit-ig-ta-frame")
            .with_block_end(footer);
        if let Some(pill) = attachment {
            group = group.with_block_start(pill);
        }
        let rendered = group.render_frame(self.chat_draft.clone(), true);
        let mut items = vec![rendered];
        if let Some(receipt) = &self.chat_receipt {
            let text = receipt.clone();
            items.push(foundation_ui_runtime::html! {
                <Text id="input-group-chat-receipt" class="kit-ig-caption">{text}</Text>
            });
        }
        column(items)
    }

    fn render_sizes<const SERVER: bool>(&self, action: &str) -> Html {
        let rows = [
            (
                "input-group-size-xs",
                "xs input",
                TextInputSize::XSmall,
                "kit-form-h-xs",
                &self.size_xs,
                12,
            ),
            (
                "input-group-size-sm",
                "sm input",
                TextInputSize::Small,
                "kit-form-h-sm",
                &self.size_sm,
                14,
            ),
            (
                "input-group-size-md",
                "md input",
                TextInputSize::Medium,
                "kit-form-h-md",
                &self.size_md,
                16,
            ),
            (
                "input-group-size-lg",
                "lg input",
                TextInputSize::Large,
                "kit-form-h-lg",
                &self.size_lg,
                18,
            ),
        ]
        .into_iter()
        .map(|(id, placeholder, size, height_cls, draft, icon_px)| {
            InputGroup::new(
                format!("{id}-group"),
                input::<SERVER>(id, placeholder, action)
                    .with_placeholder(placeholder)
                    .with_utility_classes(height_cls),
            )
            .with_size(size)
            .with_utility_classes(format!("kit-ig-frame {height_cls}"))
            .with_inline_start(InputGroup::addon_icon(
                format!("{id}-icon"),
                "Search",
                "/explorer-media/search.svg",
                icon_px,
            ))
            .render_frame(draft.clone(), true)
        })
        .collect::<Vec<_>>();
        column(rows)
    }
}

fn input<const SERVER: bool>(id: &'static str, label: &'static str, action: &str) -> TextInput {
    let field = TextInput::new(id, label).with_change(action.to_owned());
    if SERVER {
        field.with_action_state()
    } else {
        field
    }
}

fn textarea<const SERVER: bool>(id: &'static str, label: &'static str, action: &str) -> Textarea {
    let field = Textarea::new(id, label).with_change(action.to_owned());
    if SERVER {
        field.with_action_state()
    } else {
        field
    }
}

fn text_button<const SERVER: bool>(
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

fn icon_button<const SERVER: bool>(
    id: &str,
    label: &str,
    value: &str,
    asset: &str,
    classes: &str,
    action: &str,
) -> Html {
    let mut icon = Icon::new(format!("{id}-icon"), label.to_owned())
        .with_utility_classes("icon-tint kit-ig-btn-icon")
        .render(asset.to_owned());
    icon.attributes.extend([
        ("width".into(), "16".into()),
        ("height".into(), "16".into()),
    ]);
    text_button::<SERVER>(id, label, value, classes, action).render_with_content(icon, true)
}

fn caret_trigger<const SERVER: bool>(id: &str, label: &str, value: &str, action: &str) -> Html {
    let mut caret = Icon::new(format!("{id}-caret"), "ChevronDown")
        .with_utility_classes("icon-tint kit-ig-btn-icon kit-ig-menu-caret")
        .render("/explorer-media/chevron-down.svg");
    caret.attributes.extend([
        ("width".into(), "12".into()),
        ("height".into(), "12".into()),
    ]);
    let text = label.to_owned();
    let face = foundation_ui_runtime::html! {
        <Stack axis="horizontal" align="center" spacing="4">
            <Text id={format!("{id}-label")} class="kit-ig-addon-label kit-ig-menu-trigger-label">{text}</Text>
            {caret}
        </Stack>
    };
    text_button::<SERVER>(
        id,
        label,
        value,
        "kit-ig-compact-btn kit-ig-menu-trigger",
        action,
    )
    .render_with_content(face, true)
}

fn column(items: Vec<Html>) -> Html {
    foundation_ui_runtime::html! {
        <Stack width="384" spacing="16" class="kit-ig-column">{items}</Stack>
    }
}

fn section(id: &str, title: &str, description: Option<&str>, body: Html) -> Html {
    let section_id = id.to_owned();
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
        <Stack id={section_id} class="kit-section" spacing="0">
            <Text id={heading} class="kit-alert-section-title">{title}</Text>
            {caption}
            <Stack id={frame} class="kit-alert-frame" align="center" spacing="0">
                {body}
            </Stack>
        </Stack>
    }
}

struct LocalInputGroup;
struct ServerInputGroup;

#[foundation_ui_runtime::view_defaults(name = "explorer_input_group_action")]
impl RenderPlatform for LocalInputGroup {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action updates the mounted document synchronously"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        handle::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerInputGroup {
    type State = String;
    type Input = String;
    const NAME: &'static str = "explorer_input_group_action";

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
        typed_action_reference::<ServerInputGroup, String>()
    } else {
        typed_action_reference::<LocalInputGroup, String>()
    }
}

pub(in super::super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerInputGroup)
    } else {
        actions.register(LocalInputGroup)
    }
}

fn handle<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "InputGroup")?;
        if matches!(event.event_name.as_str(), "tap" | "click") {
            return handle_tap::<SERVER, _>(ctx, document, site, event);
        }
        document.panel_state.forms_samples.input_group.focus_target = None;

        if site.owns(document, "input-group-shortcut-search", event) {
            if event.event_name == "submit" {
                document
                    .panel_state
                    .forms_samples
                    .input_group
                    .submitted_search = Some(event.input_value.clone());
                return site.replace::<SERVER>(ctx, document, "InputGroup");
            }
            if matches!(event.event_name.as_str(), "input" | "change") {
                document
                    .panel_state
                    .forms_samples
                    .input_group
                    .shortcut_search
                    .clone_from(&event.input_value);
                return Ok(());
            }
        }
        if !matches!(event.event_name.as_str(), "input" | "change") {
            return Err(input_error("Edit or activate an InputGroup control"));
        }
        handle_change::<SERVER, _>(ctx, document, site, event)
    })?
}

fn handle_tap<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut crate::stories::explorer::document::Document,
    site: Site,
    event: &Interaction<T>,
) -> ActionResult {
    if site.owns(document, "input-group-buttons-copy", event) {
        document.panel_state.forms_samples.input_group.url_copied = true;
        return site.replace::<SERVER>(ctx, document, "InputGroup");
    }
    if site.owns(document, "input-group-menu-file-copy", event) {
        document.panel_state.forms_samples.input_group.open_menu = None;
        return site.replace::<SERVER>(ctx, document, "InputGroup");
    }
    if site.owns(document, "input-group-actions-copy", event)
        || site.owns(document, "input-group-script-copy", event)
    {
        return Ok(());
    }
    let state = &mut document.panel_state.forms_samples.input_group;
    state.focus_target = None;
    let update = state.handle_tap(&event.input_value)?;
    match update {
        Update::Replace => site.replace::<SERVER>(ctx, document, "InputGroup"),
        Update::Refresh(names) => site.refresh::<SERVER>(ctx, document, "InputGroup", names),
        Update::None => Ok(()),
    }
}

fn handle_change<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut crate::stories::explorer::document::Document,
    site: Site,
    event: &Interaction<T>,
) -> ActionResult {
    const REACTIVE_IDS: [&str; 10] = [
        "input-group-default-search",
        "input-group-validation-email",
        "input-group-comment-editor",
        "input-group-autogrow-editor",
        "input-group-chat-editor",
        "input-group-ta-counter",
        "input-group-ta-invalid",
        "input-group-script-editor",
        "input-group-popover-host",
        "input-group-actions-project",
    ];
    if let Some(id) = REACTIVE_IDS
        .into_iter()
        .find(|name| site.owns(document, name, event))
    {
        return apply_reactive_change::<SERVER>(ctx, document, site, id, event.input_value.clone());
    }
    let Some(idx) = SIMPLE_IDS
        .into_iter()
        .position(|id| site.owns(document, id, event))
    else {
        return Err(input_error("Use a named InputGroup control"));
    };
    let state = &mut document.panel_state.forms_samples.input_group;
    let slots: [&mut String; 27] = [
        &mut state.align_start,
        &mut state.align_end,
        &mut state.align_block_start,
        &mut state.align_block_end,
        &mut state.icons_email,
        &mut state.icons_username,
        &mut state.icons_site,
        &mut state.text_website,
        &mut state.text_amount,
        &mut state.text_domain,
        &mut state.text_work,
        &mut state.password_value,
        &mut state.tooltip_password,
        &mut state.tooltip_email,
        &mut state.menu_filename,
        &mut state.menu_search,
        &mut state.menu_phone,
        &mut state.labeled_username,
        &mut state.labeled_email,
        &mut state.ta_plain,
        &mut state.ta_header,
        &mut state.contact_name,
        &mut state.contact_email,
        &mut state.size_xs,
        &mut state.size_sm,
        &mut state.size_md,
        &mut state.size_lg,
    ];
    slots[idx].clone_from(&event.input_value);
    Ok(())
}

fn apply_reactive_change<const SERVER: bool>(
    ctx: &Context,
    document: &mut crate::stories::explorer::document::Document,
    site: Site,
    id: &str,
    value: String,
) -> ActionResult {
    let state = &mut document.panel_state.forms_samples.input_group;
    match id {
        "input-group-default-search" => {
            state.default_search = value;
            site.refresh::<SERVER>(ctx, document, "InputGroup", &["input-group-default-count"])
        }
        "input-group-validation-email" => {
            state.validation_email = value;
            site.replace::<SERVER>(ctx, document, "InputGroup")
        }
        "input-group-comment-editor" => {
            state.comment_draft = value;
            site.replace::<SERVER>(ctx, document, "InputGroup")
        }
        "input-group-autogrow-editor" => {
            state.autogrow_draft = value;
            site.replace::<SERVER>(ctx, document, "InputGroup")
        }
        "input-group-chat-editor" => {
            state.chat_draft = value;
            site.replace::<SERVER>(ctx, document, "InputGroup")
        }
        "input-group-ta-counter" => {
            state.ta_counter = value;
            site.refresh::<SERVER>(
                ctx,
                document,
                "InputGroup",
                &["input-group-ta-counter-footer"],
            )
        }
        "input-group-ta-invalid" => {
            state.ta_invalid = value;
            site.replace::<SERVER>(ctx, document, "InputGroup")
        }
        "input-group-script-editor" => {
            state.script_text = value;
            site.refresh::<SERVER>(ctx, document, "InputGroup", &["input-group-script-copy"])
        }
        "input-group-popover-host" => {
            state.popover_host = value;
            if state.open_menu == Some(MenuKind::AddressPopover) {
                site.refresh::<SERVER>(
                    ctx,
                    document,
                    "InputGroup",
                    &["input-group-popover-address"],
                )
            } else {
                Ok(())
            }
        }
        _ => {
            state.project_name = value;
            site.refresh::<SERVER>(ctx, document, "InputGroup", &["input-group-actions-copy"])
        }
    }
}
