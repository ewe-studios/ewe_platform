//! Render the four Kit `OtpInput` sections and toolbar using `foundation_ui::components::fields::OtpInput`.

use std::num::NonZeroUsize;

use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{typed_action_reference, RenderPlatform},
};

use super::{sample_actions, Site, Update};
use crate::{
    components::{
        fields::{OtpInput, OtpInputSize},
        overlays::Popover,
        Button, Checkbox, CheckboxSize,
    },
    shared::ui_base::CheckState,
    stories::explorer::document::{input_error, with_state},
};
use foundation_ui_runtime::view::template_types::Html;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RowId {
    Code,
    Single,
    Pairs,
    Custom,
}

impl RowId {
    fn from_name(name: &str) -> Option<Self> {
        match name {
            "otp-input-code" => Some(Self::Code),
            "otp-input-single" => Some(Self::Single),
            "otp-input-pairs" => Some(Self::Pairs),
            "otp-input-custom" => Some(Self::Custom),
            _ => None,
        }
    }

    const fn field_name(self) -> &'static str {
        match self {
            Self::Code => "otp-input-code",
            Self::Single => "otp-input-single",
            Self::Pairs => "otp-input-pairs",
            Self::Custom => "otp-input-custom",
        }
    }
}

#[derive(Debug)]
pub(in super::super) struct Gallery {
    size: OtpInputSize,
    size_open: bool,
    options_open: bool,
    masked: bool,
    focused_row: Option<RowId>,
    focus_input: Option<RowId>,
    code: String,
    last_completed: Option<String>,
    single: String,
    pairs: String,
    custom: String,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            size: OtpInputSize::Medium,
            size_open: false,
            options_open: false,
            masked: true,
            focused_row: None,
            focus_input: None,
            code: String::new(),
            last_completed: None,
            single: String::from("123456"),
            pairs: String::from("012345"),
            custom: String::from("6543"),
        }
    }
}

impl Gallery {
    pub(in super::super) fn reset(&mut self) {
        *self = Self::default();
    }

    fn build_row(&self, row: RowId, action: &str) -> OtpInput {
        match row {
            RowId::Code => OtpInput::new(
                "otp-input-code",
                "Default verification code",
                NonZeroUsize::new(6).expect("nonzero"),
                action.to_owned(),
            )
            .with_groups([3, 3])
            .with_size(self.size)
            .with_masked(self.masked)
            .with_value(&self.code),
            RowId::Single => OtpInput::new(
                "otp-input-single",
                "Single group code",
                NonZeroUsize::new(6).expect("nonzero"),
                action.to_owned(),
            )
            .with_groups([6])
            .with_size(self.size)
            .with_masked(self.masked)
            .with_value(&self.single),
            RowId::Pairs => OtpInput::new(
                "otp-input-pairs",
                "Three pairs code",
                NonZeroUsize::new(6).expect("nonzero"),
                action.to_owned(),
            )
            .with_groups([2, 2, 2])
            .with_size(self.size)
            .with_masked(self.masked)
            .with_value(&self.pairs),
            RowId::Custom => OtpInput::new(
                "otp-input-custom",
                "Custom size code",
                NonZeroUsize::new(4).expect("nonzero"),
                action.to_owned(),
            )
            .with_groups([4])
            .with_custom_cell_side(55)
            .with_masked(self.masked)
            .with_value(&self.custom),
        }
    }

    fn value_mut(&mut self, row: RowId) -> &mut String {
        match row {
            RowId::Code => &mut self.code,
            RowId::Single => &mut self.single,
            RowId::Pairs => &mut self.pairs,
            RowId::Custom => &mut self.custom,
        }
    }

    fn handle_tap(&mut self, command: &str) -> Result<Update, ErrorTrace<ActionError>> {
        if let Some(target) = command.strip_prefix("focus:") {
            let row =
                RowId::from_name(target).ok_or_else(|| input_error("Focus an editable OTP row"))?;
            self.focused_row = Some(row);
            self.focus_input = Some(row);
            self.size_open = false;
            self.options_open = false;
            return Ok(Update::Replace);
        }
        if let Some(size_key) = command.strip_prefix("size:") {
            if size_key == "toggle" {
                self.size_open = !self.size_open;
                self.options_open = false;
                return Ok(Update::Replace);
            }
            let size = OtpInputSize::ALL
                .into_iter()
                .find(|item| item.key() == size_key)
                .ok_or_else(|| input_error("Choose an OTP size"))?;
            self.size = size;
            self.size_open = false;
            return Ok(Update::Replace);
        }
        match command {
            "options:toggle" => {
                self.options_open = !self.options_open;
                self.size_open = false;
                Ok(Update::Replace)
            }
            "reset" => {
                self.reset();
                Ok(Update::Replace)
            }
            _ => Err(input_error("Choose an OtpInput action")),
        }
    }

    pub(in super::super) fn render<const SERVER: bool>(&self, site: Site) -> Html {
        let action = action_ref::<SERVER>();
        let code_view = self.render_row_cells::<SERVER>(RowId::Code, &action);

        if matches!(site, Site::Preview) {
            return code_view;
        }

        let toolbar = self.render_toolbar::<SERVER>(&action);
        let report = self.last_completed.as_ref().map(|completed| {
            let text = format!("Value: {completed}");
            foundation_ui_runtime::html! {
                <Text id="otp-input-completed" class="kit-otp-report">{text}</Text>
            }
        });
        let default_sec = section(
            "otp-input-default",
            "Default",
            "Six cells with masking and value updates.",
            foundation_ui_runtime::html! {
                <Stack align="center" spacing="16" class="kit-otp-section-body">
                    {code_view}
                    {report}
                </Stack>
            },
        );

        let single_view = self.render_row_cells::<SERVER>(RowId::Single, &action);
        let pairs_view = self.render_row_cells::<SERVER>(RowId::Pairs, &action);
        let grouping_sec = section(
            "otp-input-grouping",
            "Grouping",
            "Cells can be shown as one or several groups.",
            foundation_ui_runtime::html! {
                <Stack align="center" spacing="16" class="kit-otp-section-body">
                    {single_view}
                    {pairs_view}
                </Stack>
            },
        );

        let custom_view = self.render_row_cells::<SERVER>(RowId::Custom, &action);
        let custom_sec = section(
            "otp-input-custom",
            "Custom size",
            "Custom cell dimensions.",
            foundation_ui_runtime::html! {
                <Stack align="center" spacing="0" class="kit-otp-section-body">
                    {custom_view}
                </Stack>
            },
        );

        let mut locked = OtpInput::new(
            "otp-input-locked",
            "Disabled code",
            NonZeroUsize::new(6).expect("nonzero"),
            action,
        )
        .with_groups([3, 3])
        .with_size(self.size)
        .with_masked(self.masked)
        .with_value("123456");
        locked.set_enabled(false);
        let mut locked_view = locked.render_cells(false, false);
        normalize_otp_cells(&mut locked_view);
        let disabled_sec = section(
            "otp-input-disabled",
            "Disabled",
            "Disabled input with a value.",
            foundation_ui_runtime::html! {
                <Stack align="center" spacing="0" class="kit-otp-section-body">
                    {locked_view}
                </Stack>
            },
        );

        foundation_ui_runtime::html! {
            <Stack class="kit-otp-page" spacing="20">
                {toolbar}
                <Stack class="kit-otp-sections" spacing="44">
                    {default_sec}
                    {grouping_sec}
                    {custom_sec}
                    {disabled_sec}
                </Stack>
            </Stack>
        }
    }

    fn render_row_cells<const SERVER: bool>(&self, row: RowId, action: &str) -> Html {
        let mut otp = self.build_row(row, action);
        if SERVER {
            otp = otp.with_action_state();
        }
        let mut rendered =
            otp.render_cells(self.focused_row == Some(row), self.focus_input == Some(row));
        normalize_otp_cells(&mut rendered);
        rendered
    }

    fn render_toolbar<const SERVER: bool>(&self, action: &str) -> Html {
        let size_btn = make_button::<SERVER>(
            "otp-input-size",
            &format!("Size: {}", self.size.label()),
            "size:toggle",
            "kit-otp-toolbar-btn joined-left",
            action,
        )
        .render(true);
        let options_btn = make_button::<SERVER>(
            "otp-input-options",
            "Options",
            "options:toggle",
            "kit-otp-toolbar-btn kit-otp-options-btn joined-right",
            action,
        )
        .render(true);

        let size_menu = self
            .size_open
            .then(|| {
                let items = OtpInputSize::ALL
                    .into_iter()
                    .map(|choice| {
                        make_button::<SERVER>(
                            &format!("otp-input-size-{}", choice.key()),
                            choice.label(),
                            &format!("size:{}", choice.key()),
                            "picker-option menu-item",
                            action,
                        )
                        .with_selected(choice == self.size)
                        .render(true)
                    })
                    .collect::<Vec<_>>();
                let mut popup = Popover::new("otp-input-size-menu", "Select size")
                    .with_anchor("otp-input-size")
                    .with_utility_classes("kit-otp-popup");
                popup.open();
                popup.render(foundation_ui_runtime::html! {
                    <Stack width="126" spacing="2">{items}</Stack>
                })
            })
            .flatten();

        let options_menu = self
            .options_open
            .then(|| {
                let mut masked =
                    Checkbox::new("otp-input-option-masked", "Masked", action.to_owned())
                        .with_size(CheckboxSize::Small)
                        .with_visible_label()
                        .with_utility_classes("kit-otp-option-check");
                if SERVER {
                    masked = masked.with_action_state();
                }
                let masked_node = masked.render(
                    if self.masked {
                        CheckState::Checked
                    } else {
                        CheckState::Unchecked
                    },
                    true,
                );
                let mut popup = Popover::new("otp-input-options-menu", "Options")
                    .with_anchor("otp-input-options")
                    .with_utility_classes("kit-otp-popup");
                popup.open();
                popup.render(foundation_ui_runtime::html! {
                    <Stack width="136" spacing="4" class="kit-otp-options-panel">
                        {masked_node}
                    </Stack>
                })
            })
            .flatten();

        foundation_ui_runtime::html! {
            <Stack class="kit-otp-toolbar" align="end">
                <Stack axis="horizontal" spacing="0" class="kit-otp-toolbar-group">
                    <Stack>{size_btn}{size_menu}</Stack>
                    <Stack>{options_btn}{options_menu}</Stack>
                </Stack>
            </Stack>
        }
    }
}

fn normalize_otp_cells(node: &mut Html) {
    let has_cell_class = node.attributes.iter().any(|(name, value)| {
        name.name() == Some("class")
            && value
                .as_ref()
                .split_ascii_whitespace()
                .any(|item| item == "kit-otp-cell")
    });
    if node.tag.as_ref().and_then(|tag| tag.name()) == Some("Button") && has_cell_class {
        sample_actions::add_classes(node, "center-face");
    }
    for child in &mut node.children {
        normalize_otp_cells(child);
    }
}

fn section(id: &str, title: &str, description: &str, body: Html) -> Html {
    let heading = format!("{id}-heading");
    let caption = format!("{id}-description");
    let frame = format!("{id}-frame");
    let title = title.to_owned();
    let description = description.to_owned();
    foundation_ui_runtime::html! {
        <Stack class="kit-combo-section" spacing="0">
            <Text id={heading} class="kit-combo-heading">{title}</Text>
            <Text id={caption} class="kit-combo-description">{description}</Text>
            <Stack id={frame} class="kit-combo-frame kit-otp-frame" align="center" spacing="0">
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

struct LocalOtpInput;
struct ServerOtpInput;

#[foundation_ui_runtime::view_defaults(name = "explorer_otp_input_action")]
impl RenderPlatform for LocalOtpInput {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action updates the mounted document synchronously"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        handle::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerOtpInput {
    type State = String;
    type Input = String;
    const NAME: &'static str = "explorer_otp_input_action";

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
        typed_action_reference::<ServerOtpInput, String>()
    } else {
        typed_action_reference::<LocalOtpInput, String>()
    }
}

pub(in super::super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerOtpInput)
    } else {
        actions.register(LocalOtpInput)
    }
}

fn handle<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "OtpInput")?;
        document.panel_state.forms_samples.otp_input.focus_input = None;

        if matches!(event.event_name.as_str(), "tap" | "click") {
            let update = document
                .panel_state
                .forms_samples
                .otp_input
                .handle_tap(&event.input_value)?;
            return match update {
                Update::Replace => site.replace::<SERVER>(ctx, document, "OtpInput"),
                Update::Refresh(names) => site.refresh::<SERVER>(ctx, document, "OtpInput", names),
                Update::None => Ok(()),
            };
        }

        if site.owns(document, "otp-input-option-masked", event) && event.event_name == "change" {
            let state = &mut document.panel_state.forms_samples.otp_input;
            state.masked = !state.masked;
            state.options_open = false;
            return site.replace::<SERVER>(ctx, document, "OtpInput");
        }

        let row = [RowId::Code, RowId::Single, RowId::Pairs, RowId::Custom]
            .into_iter()
            .find(|row| site.owns(document, row.field_name(), event));

        if let Some(row) = row {
            if event.event_name != "change" {
                return Err(input_error("Edit an enabled OTP field"));
            }
            let action = action_ref::<SERVER>();
            let state = &mut document.panel_state.forms_samples.otp_input;
            let mut otp = state.build_row(row, &action);
            state.focused_row = Some(row);
            if let Some(completed) = otp.accept_keystroke(&event.input_value) {
                let next_value = otp.value().to_owned();
                *state.value_mut(row) = next_value;
                if row == RowId::Code {
                    if let Some(code) = completed {
                        state.last_completed = Some(code);
                    }
                }
            }
            state.focus_input = Some(row);
            return site.replace::<SERVER>(ctx, document, "OtpInput");
        }

        Err(input_error("Use a named OtpInput control"))
    })?
}
