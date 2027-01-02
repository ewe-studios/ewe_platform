//! Public controls for entering and correcting values.

use alloc::{
    borrow::{Cow, ToOwned},
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::{
    num::NonZeroU64,
    ops::{Range, RangeInclusive},
};

use foundation_ui_traits::{Html, HtmlText};

use crate::shared::{
    input_format::CLEAR_FIELD,
    phone_mask::SELECT_ALL_INPUT_CLASS,
    whole_number::{WholeNumberError, WholeNumberFormat},
};

use super::{visuals::Icon, Button, TextInput, TextInputSize};

/// Bounds, step and digit rules for a whole number field.
#[derive(Clone, Debug)]
pub struct NumberInputRange {
    allowed: RangeInclusive<u64>,
    step: NonZeroU64,
    format: WholeNumberFormat,
}

impl NumberInputRange {
    /// Set the inclusive bounds, step size and locale format.
    #[must_use]
    pub const fn new(
        allowed: RangeInclusive<u64>,
        step: NonZeroU64,
        format: WholeNumberFormat,
    ) -> Self {
        Self {
            allowed,
            step,
            format,
        }
    }
}

/// A named numeric field with independent decrease and increase actions.
#[derive(Clone, Debug)]
pub struct NumberInput<R = NumberInputRange> {
    field: TextInput,
    range: R,
    decrease: Button,
    increase: Button,
    suffix: Option<Button>,
    suffix_element: Option<Html>,
    size: TextInputSize,
    appearance: bool,
    attach_state: bool,
    utility_classes: Option<Cow<'static, str>>,
    step_icons: Option<(Cow<'static, str>, Cow<'static, str>)>,
    step_labels: Option<(HtmlText, HtmlText)>,
    step_button_classes: Option<Cow<'static, str>>,
}

impl NumberInput {
    /// Use the field name to name both step actions.
    /// The step action receives the requested value as decimal digits.
    #[must_use]
    pub fn new(
        field: TextInput,
        range: NumberInputRange,
        step_action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self::build(field, range, step_action.into())
    }

    /// Require a complete draft within the configured range.
    ///
    /// # Errors
    /// Returns a format or range error. The draft remains available for correction.
    pub fn parse(&self, draft: &str) -> Result<u64, WholeNumberError> {
        self.range.format.parse(draft, self.range.allowed.clone())
    }

    /// Show the draft and enable only steps that change its accepted value.
    #[must_use]
    pub fn render(&self, draft: impl Into<HtmlText>) -> Html {
        let draft = draft.into();
        let (decrease, increase) = self.bounded_steps(draft.as_ref());
        self.render_values(draft, decrease, increase, true)
    }

    /// Render the numeric field and step buttons inside one shared frame.
    #[must_use]
    pub fn render_frame(&self, draft: impl Into<HtmlText>) -> Html {
        let draft = draft.into();
        let (decrease, increase) = self.bounded_steps(draft.as_ref());
        self.render_framed_values(draft, decrease, increase, true)
    }

    fn bounded_steps(&self, draft: &str) -> (Option<HtmlText>, Option<HtmlText>) {
        let current = self.parse(draft).ok();
        let step = self.range.step.get();
        let decrease = current
            .map(|value| value.saturating_sub(step).max(*self.range.allowed.start()))
            .filter(|candidate| Some(*candidate) != current)
            .map(|n| n.to_string().into());
        let increase = current
            .map(|value| value.saturating_add(step).min(*self.range.allowed.end()))
            .filter(|candidate| Some(*candidate) != current)
            .map(|n| n.to_string().into());
        (decrease, increase)
    }
}

impl NumberInput<()> {
    /// Let the application supply signed or fractional step values.
    #[must_use]
    pub fn managed(field: TextInput, step_action: impl Into<Cow<'static, str>>) -> Self {
        Self::build(field, (), step_action.into())
    }

    /// Show a draft and supply each available step as its own action value.
    /// A missing step disables its button. A disabled group accepts no edits or actions.
    #[must_use]
    pub fn render_steps(
        &self,
        draft: impl Into<HtmlText>,
        decrease: Option<HtmlText>,
        increase: Option<HtmlText>,
        enabled: bool,
    ) -> Html {
        self.render_values(draft.into(), decrease, increase, enabled)
    }

    /// Show a draft and step buttons inside one shared frame.
    #[must_use]
    pub fn render_steps_frame(
        &self,
        draft: impl Into<HtmlText>,
        decrease: Option<HtmlText>,
        increase: Option<HtmlText>,
        enabled: bool,
    ) -> Html {
        self.render_framed_values(draft.into(), decrease, increase, enabled)
    }
}

impl<R> NumberInput<R> {
    fn build(field: TextInput, range: R, action: Cow<'static, str>) -> Self {
        let decrease = Button::new(
            format!("{}-decrease", field.name()),
            "Decrease",
            action.clone(),
        );
        let increase = Button::new(format!("{}-increase", field.name()), "Increase", action);
        Self {
            field,
            range,
            decrease,
            increase,
            suffix: None,
            suffix_element: None,
            size: TextInputSize::Medium,
            appearance: true,
            attach_state: false,
            utility_classes: None,
            step_icons: None,
            step_labels: None,
            step_button_classes: None,
        }
    }

    /// Add a named action after the step buttons.
    #[must_use]
    pub fn with_suffix(mut self, button: Button) -> Self {
        self.suffix = Some(button);
        self
    }

    /// Add a rendered element inside the frame before the increase button.
    #[must_use]
    pub fn with_suffix_element(mut self, suffix: Html) -> Self {
        self.suffix_element = Some(suffix);
        self
    }

    /// Set the frame height scale using `TextInputSize`.
    #[must_use]
    pub const fn with_size(mut self, size: TextInputSize) -> Self {
        self.size = size;
        self
    }

    /// Control whether the framed control paints its default border and background.
    #[must_use]
    pub const fn with_appearance(mut self, appearance: bool) -> Self {
        self.appearance = appearance;
        self
    }

    /// Attach signed view state to the field and step button actions.
    #[must_use]
    pub const fn with_action_state(mut self) -> Self {
        self.attach_state = true;
        self
    }

    /// Append caller-owned utility classes to the shared frame.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Supply decrease and increase icon assets for framed step buttons.
    #[must_use]
    pub fn with_step_icons(
        mut self,
        decrease_asset: impl Into<Cow<'static, str>>,
        increase_asset: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.step_icons = Some((decrease_asset.into(), increase_asset.into()));
        self
    }

    /// Override the visible text labels rendered on the decrease and increase buttons.
    #[must_use]
    pub fn with_step_labels(
        mut self,
        decrease: impl Into<HtmlText>,
        increase: impl Into<HtmlText>,
    ) -> Self {
        self.step_labels = Some((decrease.into(), increase.into()));
        self
    }

    /// Apply caller-owned utility classes to the decrease and increase step buttons.
    #[must_use]
    pub fn with_step_button_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.step_button_classes = Some(classes.into());
        self
    }

    fn render_values(
        &self,
        draft: HtmlText,
        decrease: Option<HtmlText>,
        increase: Option<HtmlText>,
        enabled: bool,
    ) -> Html {
        let step = |button: &Button, label_override: Option<&HtmlText>, value: Option<HtmlText>| {
            let mut btn = button.clone();
            if let Some(classes) = &self.step_button_classes {
                btn = btn.with_utility_classes(classes.clone());
            }
            if self.attach_state {
                btn = btn.with_action_state();
            }
            let mut rendered = match value {
                Some(value) if enabled => btn.with_value(value).render(true),
                _ => btn.render(false),
            };
            if let Some(glyph) = label_override {
                if let Some(text_node) = rendered.children.first_mut() {
                    text_node.text = Some(glyph.clone());
                }
            }
            rendered
        };
        let mut attrs = vec![("axis".into(), "horizontal".into())];
        if let Some(classes) = self
            .utility_classes
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            attrs.push(("class".into(), classes.to_owned().into()));
        }
        let mut group = Html::view_element("Stack", attrs, false);
        group.children = vec![
            step(
                &self.decrease,
                self.step_labels.as_ref().map(|(dec, _)| dec),
                decrease,
            ),
            self.field.render_enabled(draft, enabled),
            step(
                &self.increase,
                self.step_labels.as_ref().map(|(_, inc)| inc),
                increase,
            ),
        ];
        if let Some(suffix) = &self.suffix {
            group.children.push(suffix.render(enabled));
        }
        group
    }

    #[allow(clippy::too_many_lines)]
    fn render_framed_values(
        &self,
        draft: HtmlText,
        decrease: Option<HtmlText>,
        increase: Option<HtmlText>,
        enabled: bool,
    ) -> Html {
        let size_class = match self.size {
            TextInputSize::XSmall => "number-input-xsmall",
            TextInputSize::Small => "number-input-small",
            TextInputSize::Medium => "number-input-medium",
            TextInputSize::Large => "number-input-large",
        };
        let frame_class = if self.appearance {
            "number-input-frame"
        } else {
            "number-input-frameless"
        };
        let mut classes = format!("number-input {frame_class} {size_class}");
        if !enabled {
            classes.push_str(" number-input-disabled");
        }
        if let Some(extra) = self
            .utility_classes
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            classes.push(' ');
            classes.push_str(extra);
        }

        let icon_px = match self.size {
            TextInputSize::XSmall => "12",
            TextInputSize::Small => "14",
            TextInputSize::Medium | TextInputSize::Large => "16",
        };
        let btn_size_class = match self.size {
            TextInputSize::XSmall | TextInputSize::Small => "number-input-btn-compact",
            TextInputSize::Medium | TextInputSize::Large => "number-input-btn-regular",
        };

        let render_step_button = |button: &Button,
                                  edge_class: &str,
                                  glyph: &'static str,
                                  asset: Option<Cow<'static, str>>,
                                  value: Option<HtmlText>| {
            let active = enabled && value.is_some();
            let mut btn = button.clone();
            if let Some(value) = value.filter(|_| enabled) {
                btn = btn.with_value(value);
            }
            if self.attach_state {
                btn = btn.with_action_state();
            }
            let mut btn_classes =
                format!("number-input-btn {edge_class} {btn_size_class} center-face");
            if enabled && !active {
                btn_classes.push_str(" number-input-btn-disabled");
            }
            btn = btn.with_utility_classes(btn_classes);
            if let Some(asset) = asset {
                let icon_class = if enabled && !active {
                    "icon-tint number-input-btn-icon number-input-btn-icon-disabled"
                } else {
                    "icon-tint number-input-btn-icon"
                };
                let mut icon = Icon::new(format!("{}-icon", button.name()), "")
                    .with_utility_classes(icon_class)
                    .render(asset);
                icon.attributes.extend([
                    ("width".into(), icon_px.into()),
                    ("height".into(), icon_px.into()),
                ]);
                btn.render_with_content(icon, active)
            } else {
                btn.with_face(glyph).render(active)
            }
        };

        let (dec_asset, inc_asset) = match &self.step_icons {
            Some((dec, inc)) => (Some(dec.clone()), Some(inc.clone())),
            None => (None, None),
        };
        let mut field = self
            .field
            .clone()
            .with_appearance(false)
            .with_center_aligned()
            .with_size(self.size)
            .with_utility_classes("number-input-control");
        if self.attach_state {
            field = field.with_action_state();
        }

        let mut frame = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-frame", self.field.name()).into()),
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("class".into(), classes.into()),
            ],
            false,
        );
        frame.children.push(render_step_button(
            &self.decrease,
            "number-input-decrease",
            "-",
            dec_asset,
            decrease,
        ));
        frame.children.push(field.render_enabled(draft, enabled));
        if let Some(suffix) = &self.suffix_element {
            frame.children.push(suffix.clone());
        } else if let Some(suffix) = &self.suffix {
            frame.children.push(suffix.render(enabled));
        }
        frame.children.push(render_step_button(
            &self.increase,
            "number-input-increase",
            "+",
            inc_asset,
            increase,
        ));
        frame
    }
}

#[derive(Clone, Debug)]
enum InputGroupControl {
    SingleLine(TextInput),
    MultiLine(Textarea),
}

/// An editable field or textarea with inline and block addons in one shared frame.
#[derive(Clone, Debug)]
pub struct InputGroup {
    name: Cow<'static, str>,
    control: InputGroupControl,
    inline_start: Vec<Html>,
    inline_end: Vec<Html>,
    block_start: Option<Html>,
    block_end: Option<Html>,
    addons: Vec<Button>,
    select_all: Option<(Cow<'static, str>, HtmlText)>,
    size: Option<TextInputSize>,
    invalid: bool,
    utility_classes: Option<Cow<'static, str>>,
}

impl InputGroup {
    /// Name the group without changing the field name used for editing.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, field: TextInput) -> Self {
        Self {
            name: name.into(),
            control: InputGroupControl::SingleLine(field),
            inline_start: Vec::new(),
            inline_end: Vec::new(),
            block_start: None,
            block_end: None,
            addons: Vec::new(),
            select_all: None,
            size: None,
            invalid: false,
            utility_classes: None,
        }
    }

    /// Create a group around a multi-line `Textarea` control.
    #[must_use]
    pub fn textarea(name: impl Into<Cow<'static, str>>, textarea: Textarea) -> Self {
        Self {
            name: name.into(),
            control: InputGroupControl::MultiLine(textarea),
            inline_start: Vec::new(),
            inline_end: Vec::new(),
            block_start: None,
            block_end: None,
            addons: Vec::new(),
            select_all: None,
            size: None,
            invalid: false,
            utility_classes: None,
        }
    }

    fn control_name(&self) -> &str {
        match &self.control {
            InputGroupControl::SingleLine(field) => field.name(),
            InputGroupControl::MultiLine(textarea) => textarea.name(),
        }
    }

    /// Append an action with its own name, label and binding.
    #[must_use]
    pub fn with_addon(mut self, button: Button) -> Self {
        self.addons.push(button);
        self
    }

    /// Clear this field and return focus to it on desktop.
    /// The supplied button action handles the same operation on other hosts.
    #[must_use]
    pub fn with_clear_action(mut self, button: Button) -> Self {
        let target = self.control_name().to_string();
        self.addons
            .push(button.with_value(target).append_class(CLEAR_FIELD));
        self
    }

    /// Add a desktop-local control that selects the named input's text.
    #[must_use]
    pub fn with_select_all(
        mut self,
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
    ) -> Self {
        self.select_all = Some((name.into(), label.into()));
        self
    }

    /// Append a leading inline addon before the input control.
    #[must_use]
    pub fn with_inline_start(mut self, addon: Html) -> Self {
        self.inline_start.push(addon);
        self
    }

    /// Append a trailing inline addon after the input control.
    #[must_use]
    pub fn with_inline_end(mut self, addon: Html) -> Self {
        self.inline_end.push(addon);
        self
    }

    /// Place a block addon above the input row inside the shared frame.
    #[must_use]
    pub fn with_block_start(mut self, addon: Html) -> Self {
        self.block_start = Some(addon);
        self
    }

    /// Place a block addon below the input row inside the shared frame.
    #[must_use]
    pub fn with_block_end(mut self, addon: Html) -> Self {
        self.block_end = Some(addon);
        self
    }

    /// Set the frame height scale using `TextInputSize`.
    #[must_use]
    pub const fn with_size(mut self, size: TextInputSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Mark the shared frame with invalid error styling.
    #[must_use]
    pub const fn with_invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Append caller-owned utility classes after the group classes.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Build a muted inline or block text addon for `InputGroup`.
    #[must_use]
    pub fn addon_text(id: impl Into<HtmlText>, content: impl Into<HtmlText>) -> Html {
        text_element_with_id(id.into(), "input-group-addon-text", content.into())
    }

    /// Build a decorative icon addon for `InputGroup`.
    #[must_use]
    pub fn addon_icon(
        id: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        asset: impl Into<HtmlText>,
        side_px: u32,
    ) -> Html {
        let mut icon = Icon::new(id, label)
            .with_utility_classes("icon-tint input-group-addon-icon")
            .render(asset);
        let side: HtmlText = side_px.to_string().into();
        icon.attributes.push(("width".into(), side.clone()));
        icon.attributes.push(("height".into(), side));
        icon
    }

    /// Render the field and its actions in one horizontal row.
    #[must_use]
    pub fn render(&self, draft: impl Into<HtmlText>, enabled: bool) -> Html {
        let mut group = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("axis".into(), "horizontal".into()),
            ],
            false,
        );
        group.children.extend(self.inline_start.iter().cloned());
        group
            .children
            .push(self.render_control(draft, enabled, false));
        if let Some(addon) = self.render_select_all(enabled) {
            group.children.push(addon);
        }
        group
            .children
            .extend(self.addons.iter().map(|addon| addon.render(enabled)));
        group.children.extend(self.inline_end.iter().cloned());
        group
    }

    /// Render the input or textarea with all inline and block addons in one shared frame.
    #[must_use]
    pub fn render_frame(&self, draft: impl Into<HtmlText>, enabled: bool) -> Html {
        let mut classes = String::from("input-group");
        if self.invalid {
            classes.push_str(" input-group-invalid");
        }
        if !enabled {
            classes.push_str(" input-group-disabled");
        }
        if self.block_start.is_some() || self.block_end.is_some() {
            classes.push_str(" input-group-has-blocks");
        }
        let size_class = self.size.map(|size| match size {
            TextInputSize::XSmall => "input-group-xsmall",
            TextInputSize::Small => "input-group-small",
            TextInputSize::Medium => "input-group-medium",
            TextInputSize::Large => "input-group-large",
        });
        if let Some(size_class) = size_class {
            classes.push(' ');
            classes.push_str(size_class);
        }
        if let Some(extra) = self
            .utility_classes
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            classes.push(' ');
            classes.push_str(extra);
        }
        let mut frame = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("class".into(), classes.into()),
            ],
            false,
        );
        if let Some(block_start) = &self.block_start {
            let mut block = block_start.clone();
            append_class_attr(&mut block, "input-group-block-start");
            frame.children.push(block);
        }
        let row_class = match (&self.control, size_class) {
            (InputGroupControl::SingleLine(_), Some(size_class)) => {
                format!("input-group-row {size_class}")
            }
            (InputGroupControl::SingleLine(_), None) => String::from("input-group-row"),
            (InputGroupControl::MultiLine(_), _) => {
                String::from("input-group-row input-group-row-multiline")
            }
        };
        let mut row = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("class".into(), row_class.into()),
            ],
            false,
        );
        row.children.extend(self.inline_start.iter().cloned());
        row.children.push(self.render_control(draft, enabled, true));
        if let Some(addon) = self.render_select_all(enabled) {
            row.children.push(addon);
        }
        row.children
            .extend(self.addons.iter().map(|addon| addon.render(enabled)));
        row.children.extend(self.inline_end.iter().cloned());
        frame.children.push(row);
        if let Some(block_end) = &self.block_end {
            let mut block = block_end.clone();
            append_class_attr(&mut block, "input-group-block-end");
            frame.children.push(block);
        }
        frame
    }

    fn render_control(&self, draft: impl Into<HtmlText>, enabled: bool, frameless: bool) -> Html {
        let extra = match (frameless, self.size) {
            (true, Some(TextInputSize::XSmall)) => "input-group-control input-group-xsmall",
            (true, _) => "input-group-control",
            (false, _) => "",
        };
        match &self.control {
            InputGroupControl::SingleLine(field) => {
                let mut field = if self.select_all.is_some() {
                    field.clone().with_local_selection()
                } else {
                    field.clone()
                };
                if frameless {
                    field = field.with_appearance(false);
                }
                if !extra.is_empty() {
                    field = field.with_utility_classes(extra);
                }
                field.render_enabled(draft, enabled)
            }
            InputGroupControl::MultiLine(textarea) => {
                let mut textarea = if self.select_all.is_some() {
                    textarea.clone().with_local_selection()
                } else {
                    textarea.clone()
                };
                if frameless {
                    textarea = textarea.with_appearance(false);
                }
                if !extra.is_empty() {
                    textarea = textarea.with_utility_classes(extra);
                }
                textarea.render(draft, enabled)
            }
        }
    }

    fn render_select_all(&self, enabled: bool) -> Option<Html> {
        let (name, label) = self.select_all.as_ref()?;
        Some(
            Button::passive(name.clone(), label.clone())
                .with_value(self.control_name().to_string())
                .with_utility_classes(format!("{SELECT_ALL_INPUT_CLASS} input-group-button"))
                .render(enabled),
        )
    }
}

/// Supported token kinds in an atomic inline token composer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InlineTokenKind {
    /// A slash command token (`/commit-pr`).
    Command,
    /// An image attachment token (`[Image 1]`).
    Image,
    /// A skill reference token (`$gpui-kit`).
    Skill,
    /// A person mention token (`@alice`).
    Mention,
}

impl InlineTokenKind {
    /// All four token kinds in toolbar insertion order.
    pub const ALL: [Self; 4] = [Self::Command, Self::Image, Self::Skill, Self::Mention];

    /// Return the stable identifier for this token kind.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Command => "command:commit-pr",
            Self::Image => "image:1",
            Self::Skill => "skill:gpui-kit",
            Self::Mention => "person:alice",
        }
    }

    /// Return the chip display text for this token kind.
    #[must_use]
    pub const fn display(self) -> &'static str {
        match self {
            Self::Command => "/commit-pr",
            Self::Image => "Image 1",
            Self::Skill => "gpui-kit",
            Self::Mention => "Alice",
        }
    }

    /// Return the underlying copied text for this token kind.
    #[must_use]
    pub const fn copied_text(self) -> &'static str {
        match self {
            Self::Command => "/commit-pr",
            Self::Image => "[Image 1]",
            Self::Skill => "$gpui-kit",
            Self::Mention => "@alice",
        }
    }

    /// Return the icon asset path for this token kind.
    #[must_use]
    pub const fn icon_asset(self) -> &'static str {
        match self {
            Self::Command => "/explorer-media/square-terminal.svg",
            Self::Image => "/explorer-media/image.svg",
            Self::Skill => "/explorer-media/sparkles.svg",
            Self::Mention => "/explorer-media/at-sign.svg",
        }
    }

    /// Return the action tooltip label for this token kind.
    #[must_use]
    pub const fn action_label(self) -> &'static str {
        match self {
            Self::Command => "Insert command",
            Self::Image => "Attach image",
            Self::Skill => "Insert skill",
            Self::Mention => "Mention someone",
        }
    }

    /// Return the status message shown when users activate this token chip.
    #[must_use]
    pub const fn click_status(self) -> &'static str {
        match self {
            Self::Command => "Would run /commit-pr",
            Self::Image => "Would preview Image 1",
            Self::Skill => "Would open the gpui-kit skill",
            Self::Mention => "Would open Alice's profile",
        }
    }
}

/// One resolved non-overlapping token reference inside a draft string.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InlineTokenRef {
    /// Token kind metadata.
    pub kind: InlineTokenKind,
    /// Byte offset range in the underlying text.
    pub range: Range<usize>,
}

/// State container for the atomic inline token composer workflow.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TokenComposerState {
    text: String,
    saved: Option<String>,
    readonly: bool,
    disabled: bool,
    status: Option<String>,
}

impl Default for TokenComposerState {
    fn default() -> Self {
        Self {
            text: String::from(
                "/commit-pr for the token composer, then ask @alice to review [Image 1] against $gpui-kit 🙂\nSelect part of a reference, delete it, and undo.",
            ),
            saved: None,
            readonly: false,
            disabled: false,
            status: None,
        }
    }
}

impl TokenComposerState {
    /// Return the current composer text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Return true when a saved draft exists.
    #[must_use]
    pub const fn has_saved(&self) -> bool {
        self.saved.is_some()
    }

    /// Return true when the editor is read-only.
    #[must_use]
    pub const fn is_readonly(&self) -> bool {
        self.readonly
    }

    /// Return true when the editor is disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Return true when the Restore action can replace the current draft.
    #[must_use]
    pub const fn can_restore(&self) -> bool {
        self.saved.is_some() && !self.readonly && !self.disabled
    }

    /// Return the current status message, if any.
    #[must_use]
    pub fn status(&self) -> Option<&str> {
        self.status.as_deref()
    }

    /// Set the current status message.
    pub fn set_status(&mut self, status: impl Into<String>) {
        self.status = Some(status.into());
    }

    /// Toggle the read-only mode when enabled.
    pub const fn toggle_readonly(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        self.readonly = !self.readonly;
        true
    }

    /// Toggle the disabled mode.
    pub const fn toggle_disabled(&mut self) {
        self.disabled = !self.disabled;
    }

    /// Update the draft text when editing is allowed.
    pub fn set_text(&mut self, next: impl Into<String>) -> bool {
        if self.readonly || self.disabled {
            return false;
        }
        self.text = next.into();
        true
    }

    /// Resolve all non-overlapping registered tokens in document order, including duplicates.
    #[must_use]
    pub fn references(&self) -> Vec<InlineTokenRef> {
        let mut found = Vec::new();
        let mut cursor = 0;
        while cursor < self.text.len() {
            let mut next_match: Option<(InlineTokenKind, usize, usize)> = None;
            for kind in InlineTokenKind::ALL {
                let needle = kind.copied_text();
                if let Some(rel) = self.text[cursor..].find(needle) {
                    let start = cursor + rel;
                    let end = start + needle.len();
                    let earlier = next_match.is_none_or(|(_, best_start, _)| start < best_start);
                    if earlier {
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

    /// Insert a token with spacing rules: add a leading space after non-whitespace and always append one space.
    pub fn insert_token(&mut self, kind: InlineTokenKind, at: Option<usize>) -> bool {
        if self.readonly || self.disabled {
            return false;
        }
        let mut offset = at.unwrap_or(self.text.len()).min(self.text.len());
        while offset > 0 && !self.text.is_char_boundary(offset) {
            offset -= 1;
        }
        let needs_leading_space = self.text[..offset]
            .chars()
            .next_back()
            .is_some_and(|ch| !ch.is_whitespace());
        let mut snippet = String::new();
        if needs_leading_space {
            snippet.push(' ');
        }
        snippet.push_str(kind.copied_text());
        snippet.push(' ');
        self.text.insert_str(offset, &snippet);
        true
    }

    /// Save the current draft and report `"Draft saved"`.
    pub fn save_draft(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        self.saved = Some(self.text.clone());
        self.status = Some(String::from("Draft saved"));
        true
    }

    /// Restore the saved draft when neither read-only nor disabled.
    pub fn restore_draft(&mut self) -> bool {
        if !self.can_restore() {
            return false;
        }
        if let Some(saved) = &self.saved {
            self.text.clone_from(saved);
            self.status = Some(String::from("Draft restored"));
            return true;
        }
        false
    }

    /// Format the send status using the trimmed draft and reference count.
    pub fn send(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        let trimmed = self.text.trim();
        let escaped = trimmed
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n");
        let count = self.references().len();
        self.status = Some(format!("Sent \"{escaped}\" with {count} references"));
        true
    }
}

/// An editable draft that preserves newline characters.
#[derive(Clone, Debug)]
pub struct Textarea(TextInput);

impl Textarea {
    /// Set the field identity and its accessible name.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self(TextInput::new(name, label))
    }

    /// Return the stable name of this textarea.
    #[must_use]
    pub fn name(&self) -> &str {
        self.0.name()
    }

    /// Send accepted changes to the registered action.
    #[must_use]
    pub fn with_change(mut self, action: impl Into<Cow<'static, str>>) -> Self {
        self.0 = self.0.with_change(action);
        self
    }

    /// Send a submission on Enter. Without this action, Enter adds a newline.
    #[must_use]
    pub fn with_submit(mut self, action: impl Into<Cow<'static, str>>) -> Self {
        self.0 = self.0.with_submit(action);
        self
    }

    /// Show a hint when the textarea is empty.
    #[must_use]
    pub fn with_placeholder(mut self, hint: impl Into<HtmlText>) -> Self {
        self.0 = self.0.with_placeholder(hint);
        self
    }

    /// Set the typography and spacing scale using `TextInputSize`.
    #[must_use]
    pub fn with_size(mut self, size: TextInputSize) -> Self {
        self.0 = self.0.with_size(size);
        self
    }

    /// Control whether the textarea paints its default border and background.
    #[must_use]
    pub fn with_appearance(mut self, appearance: bool) -> Self {
        self.0 = self.0.with_appearance(appearance);
        self
    }

    /// Mark the textarea with invalid error styling.
    #[must_use]
    pub fn with_invalid(mut self, invalid: bool) -> Self {
        self.0 = self.0.with_invalid(invalid);
        self
    }

    /// Apply utility classes to the textarea element.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.0 = self.0.with_utility_classes(classes);
        self
    }

    /// Keep the desktop textarea focusable while rejecting edits.
    #[must_use]
    pub fn read_only(mut self) -> Self {
        self.0 = self.0.read_only();
        self
    }

    /// Enable selection, clipboard shortcuts and edit history on the desktop.
    #[must_use]
    pub fn with_local_selection(mut self) -> Self {
        self.0 = self.0.with_local_selection();
        self
    }

    /// Attach the signed state that applies to the textarea's action requests.
    #[must_use]
    pub fn with_action_state(mut self) -> Self {
        self.0 = self.0.with_action_state();
        self
    }

    /// Highlight one atomic token range at these byte offsets.
    #[must_use]
    pub fn with_atomic_range(mut self, range: Range<usize>) -> Self {
        self.0 = self.0.with_atomic_range(range);
        self
    }

    /// Highlight multiple non-overlapping atomic token ranges in document order.
    #[must_use]
    pub fn with_atomic_ranges(mut self, ranges: impl IntoIterator<Item = Range<usize>>) -> Self {
        self.0 = self.0.with_atomic_ranges(ranges);
        self
    }

    /// Bind the secondary mouse button and Shift+F10 to a named menu trigger on desktop.
    #[must_use]
    pub fn with_context_menu(mut self, trigger: &str) -> Self {
        self.0 = self.0.with_context_menu(trigger);
        self
    }

    /// Let a desktop readout show the draft while this textarea has focus.
    #[must_use]
    pub fn with_public_draft(mut self) -> Self {
        self.0 = self.0.with_public_draft();
        self
    }

    /// Set a fixed visible row count hint via a utility class.
    #[must_use]
    pub fn with_rows(mut self, rows: usize) -> Self {
        self.0 = self.0.with_utility_classes(format!("textarea-rows-{rows}"));
        self
    }

    /// Set automatic row growth limits via utility classes.
    #[must_use]
    pub fn with_auto_grow(mut self, min_rows: usize, max_rows: usize) -> Self {
        self.0 = self
            .0
            .with_utility_classes(format!("textarea-auto-grow-{min_rows}-{max_rows}"));
        self
    }

    /// Disable soft line wrapping via a utility class.
    #[must_use]
    pub fn with_no_wrap(mut self) -> Self {
        self.0 = self.0.with_utility_classes("textarea-no-wrap");
        self
    }

    /// Mark the textarea as spell-checked via a utility class.
    #[must_use]
    pub fn with_spell_check(mut self) -> Self {
        self.0 = self.0.with_utility_classes("textarea-spell-check");
        self
    }

    /// Paste into this textarea only after keyboard or pointer activation of this button.
    #[must_use]
    pub fn paste_action(&self, button: Button) -> Button {
        self.0.paste_action(button)
    }

    /// Compute the zero-based `(line, char_column)` position for a byte offset.
    #[must_use]
    pub fn line_column(text: &str, byte_offset: usize) -> (usize, usize) {
        let mut offset = byte_offset.min(text.len());
        while offset > 0 && !text.is_char_boundary(offset) {
            offset -= 1;
        }
        let prefix = &text[..offset];
        let line = prefix.bytes().filter(|byte| *byte == b'\n').count();
        let line_start = prefix.rfind('\n').map_or(0, |pos| pos + 1);
        let column = prefix[line_start..].chars().count();
        (line, column)
    }

    /// Insert `inserted` at `byte_offset` and return `(updated_text, next_byte_offset)`.
    #[must_use]
    pub fn insert_at(text: &str, byte_offset: usize, inserted: &str) -> (String, usize) {
        let mut offset = byte_offset.min(text.len());
        while offset > 0 && !text.is_char_boundary(offset) {
            offset -= 1;
        }
        let mut updated = String::with_capacity(text.len() + inserted.len());
        updated.push_str(&text[..offset]);
        updated.push_str(inserted);
        updated.push_str(&text[offset..]);
        (updated, offset + inserted.len())
    }

    /// Replace `range` with `replacement` and return `(updated_text, next_byte_offset)`.
    #[must_use]
    pub fn replace_range(text: &str, range: Range<usize>, replacement: &str) -> (String, usize) {
        let mut start = range.start.min(text.len());
        while start > 0 && !text.is_char_boundary(start) {
            start -= 1;
        }
        let mut end = range.end.min(text.len()).max(start);
        while end < text.len() && !text.is_char_boundary(end) {
            end += 1;
        }
        let mut updated = String::with_capacity(text.len() - (end - start) + replacement.len());
        updated.push_str(&text[..start]);
        updated.push_str(replacement);
        updated.push_str(&text[end..]);
        (updated, start + replacement.len())
    }

    /// Trim outer whitespace for chat submission, returning `None` when blank.
    #[must_use]
    pub fn trim_chat_message(draft: &str) -> Option<String> {
        let trimmed = draft.trim();
        (!trimmed.is_empty()).then(|| String::from(trimmed))
    }

    /// Format the ordered attachment filename for a pasted image index.
    #[must_use]
    pub fn next_attachment_name(index: usize) -> String {
        format!("pasted-image-{index}.png")
    }

    /// Keep the current draft and its line breaks in the named field.
    #[must_use]
    pub fn render(&self, draft: impl Into<HtmlText>, enabled: bool) -> Html {
        self.0.render_as("Textarea", draft, enabled)
    }
}

/// Where a form field places its visible label relative to its control.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FormLabelPlacement {
    /// Place the visible label before the control.
    #[default]
    Above,
    /// Place the visible label after the control.
    Below,
    /// Place the visible label beside the control in a horizontal row.
    Horizontal,
}

/// A named form field that pairs a visible label and supporting text with a control.
#[derive(Clone, Debug)]
pub struct FormField {
    name: Cow<'static, str>,
    label: HtmlText,
    label_placement: FormLabelPlacement,
    label_width: Option<u32>,
    required: bool,
    helper: Option<HtmlText>,
    error: Option<HtmlText>,
    error_icon: Option<Cow<'static, str>>,
    utility_classes: Option<Cow<'static, str>>,
    mobile: bool,
}

impl FormField {
    /// Define the field container identity and its visible label.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            label_placement: FormLabelPlacement::Above,
            label_width: None,
            required: false,
            helper: None,
            error: None,
            error_icon: None,
            utility_classes: None,
            mobile: false,
        }
    }

    /// Place the visible label above, below, or beside the wrapped control.
    #[must_use]
    pub const fn with_label_placement(mut self, placement: FormLabelPlacement) -> Self {
        self.label_placement = placement;
        self
    }

    /// Reserve a fixed label width in logical pixels for horizontal label placement.
    #[must_use]
    pub const fn with_label_width(mut self, width: u32) -> Self {
        self.label_width = Some(width);
        self
    }

    /// Mark the field with a required indicator asterisk beside its label.
    #[must_use]
    pub const fn with_required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Show optional helper text after the control.
    #[must_use]
    pub fn with_helper(mut self, helper: impl Into<HtmlText>) -> Self {
        self.helper = Some(helper.into());
        self
    }

    /// Show optional validation error text after the control.
    #[must_use]
    pub fn with_error(mut self, error: impl Into<HtmlText>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Show an error icon asset beside validation error text.
    #[must_use]
    pub fn with_error_icon(mut self, asset: impl Into<Cow<'static, str>>) -> Self {
        self.error_icon = Some(asset.into());
        self
    }

    /// Append caller-owned utility classes after the field class.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Stack horizontal labels above controls on narrow mobile viewports.
    #[must_use]
    pub const fn with_mobile_layout(mut self, mobile: bool) -> Self {
        self.mobile = mobile;
        self
    }

    /// Render the field container around the supplied control.
    #[must_use]
    pub fn render(&self, control: Html) -> Html {
        let effective_placement =
            if self.mobile && matches!(self.label_placement, FormLabelPlacement::Horizontal) {
                FormLabelPlacement::Above
            } else {
                self.label_placement
            };
        let mut classes = String::from("form-field");
        if self.error.is_some() {
            classes.push_str(" form-field-invalid");
        }
        if matches!(effective_placement, FormLabelPlacement::Horizontal) {
            classes.push_str(" form-field-horizontal");
        }
        if let Some(extra) = self
            .utility_classes
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            classes.push(' ');
            classes.push_str(extra);
        }
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("class".into(), classes.into()),
            ],
            false,
        );
        let label_node = self.render_label_node();
        let error_node = self.render_error_node();

        match effective_placement {
            FormLabelPlacement::Above => {
                container.children.push(label_node);
                container.children.push(control);
                self.push_supporting_text(&mut container.children, error_node);
            }
            FormLabelPlacement::Below => {
                container.children.push(control);
                container.children.push(label_node);
                self.push_supporting_text(&mut container.children, error_node);
            }
            FormLabelPlacement::Horizontal => {
                container
                    .children
                    .push(self.render_horizontal_row(label_node, control, error_node));
            }
        }
        container
    }

    fn render_label_node(&self) -> Html {
        let label = text_element(
            format!("{}-label", self.name),
            "form-field-label",
            self.label.clone(),
        );
        if !self.required {
            return label;
        }
        let mut row = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-label-row", self.name).into()),
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("class".into(), "form-field-label-row".into()),
            ],
            false,
        );
        row.children.push(label);
        row.children.push(text_element(
            format!("{}-required", self.name),
            "form-field-required",
            HtmlText::from("*"),
        ));
        row
    }

    fn render_error_node(&self) -> Option<Html> {
        let error = self.error.as_ref()?;
        let error_text = text_element(
            format!("{}-error", self.name),
            "form-field-error",
            error.clone(),
        );
        let Some(asset) = &self.error_icon else {
            return Some(error_text);
        };
        let mut row = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-error-row", self.name).into()),
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("class".into(), "form-field-error-row".into()),
            ],
            false,
        );
        let mut icon = Icon::new(format!("{}-error-icon", self.name), "Error")
            .with_utility_classes("icon-tint form-field-error-icon")
            .render(asset.clone());
        icon.attributes.push(("width".into(), "14".into()));
        icon.attributes.push(("height".into(), "14".into()));
        row.children.push(icon);
        row.children.push(error_text);
        Some(row)
    }

    fn push_supporting_text(&self, children: &mut Vec<Html>, error_node: Option<Html>) {
        if let Some(error) = error_node {
            children.push(error);
        } else if let Some(helper) = &self.helper {
            children.push(text_element(
                format!("{}-helper", self.name),
                "form-field-helper",
                helper.clone(),
            ));
        }
    }

    fn render_horizontal_row(
        &self,
        label_node: Html,
        control: Html,
        error_node: Option<Html>,
    ) -> Html {
        let mut label_slot = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-label-slot", self.name).into()),
                ("class".into(), "form-field-label-col".into()),
            ],
            false,
        );
        if let Some(width) = self.label_width {
            label_slot
                .attributes
                .push(("width".into(), width.to_string().into()));
        }
        if !self.label.is_empty() {
            label_slot.children.push(label_node);
        }
        let mut control_col = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-control-col", self.name).into()),
                ("class".into(), "form-field-control-col".into()),
            ],
            false,
        );
        control_col.children.push(control);
        self.push_supporting_text(&mut control_col.children, error_node);
        let mut row = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("align".into(), "start".into()),
                ("class".into(), "form-field-horizontal-row".into()),
            ],
            false,
        );
        row.children.push(label_slot);
        row.children.push(control_col);
        row
    }
}

/// A named form container that groups rendered fields and actions in one or more columns.
#[derive(Clone, Debug)]
pub struct Form {
    name: Cow<'static, str>,
    columns: u16,
    size: Option<TextInputSize>,
    fields: Vec<(u16, Html)>,
    footer: Option<Html>,
    utility_classes: Option<Cow<'static, str>>,
    mobile: bool,
}

impl Form {
    /// Define the form container identity.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>) -> Self {
        Self {
            name: name.into(),
            columns: 1,
            size: None,
            fields: Vec::new(),
            footer: None,
            utility_classes: None,
            mobile: false,
        }
    }

    /// Set the column count for form layout. Values below 2 use a single column.
    #[must_use]
    pub const fn with_columns(mut self, columns: u16) -> Self {
        self.columns = columns;
        self
    }

    /// Set the field spacing scale using `TextInputSize`.
    #[must_use]
    pub const fn with_size(mut self, size: TextInputSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Append one rendered field or action node to the form.
    #[must_use]
    pub fn with_field(mut self, field: Html) -> Self {
        self.fields.push((1, field));
        self
    }

    /// Append one rendered field that spans all columns of a multi-column form.
    #[must_use]
    pub fn with_full_width_field(mut self, field: Html) -> Self {
        self.fields.push((self.columns.max(2), field));
        self
    }

    /// Append multiple rendered field or action nodes in order.
    #[must_use]
    pub fn with_fields(mut self, fields: impl IntoIterator<Item = Html>) -> Self {
        self.fields
            .extend(fields.into_iter().map(|field| (1, field)));
        self
    }

    /// Set a full-width footer row after all fields.
    #[must_use]
    pub fn with_footer(mut self, footer: Html) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Append caller-owned utility classes after the form class.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Collapse multi-column rows to one column on narrow mobile viewports.
    #[must_use]
    pub const fn with_mobile_layout(mut self, mobile: bool) -> Self {
        self.mobile = mobile;
        self
    }

    /// Render the form container with all added children in order.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut classes = String::from("form");
        let cols = if self.mobile {
            1
        } else {
            usize::from(self.columns.max(1))
        };
        if cols >= 2 {
            classes.push_str(" form-multi-column");
        }
        if let Some(size) = self.size {
            classes.push(' ');
            classes.push_str(match size {
                TextInputSize::XSmall => "form-xsmall",
                TextInputSize::Small => "form-small",
                TextInputSize::Medium => "form-medium",
                TextInputSize::Large => "form-large",
            });
        }
        if let Some(extra) = self
            .utility_classes
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            classes.push(' ');
            classes.push_str(extra);
        }
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("class".into(), classes.into()),
            ],
            false,
        );
        if cols <= 1 {
            container
                .children
                .extend(self.fields.iter().map(|(_, field)| field.clone()));
            if let Some(footer) = &self.footer {
                container
                    .children
                    .push(render_form_footer(&self.name, footer));
            }
            return container;
        }
        let mut row_items: Vec<Html> = Vec::new();
        let mut row_index = 0usize;
        for (span, field) in &self.fields {
            if usize::from(*span) >= cols {
                if !row_items.is_empty() {
                    container.children.push(pack_form_row(
                        &self.name,
                        row_index,
                        cols,
                        core::mem::take(&mut row_items),
                    ));
                    row_index += 1;
                }
                let mut full = Html::view_element(
                    "Stack",
                    vec![
                        ("id".into(), format!("{}-row-{row_index}", self.name).into()),
                        ("class".into(), "form-row-full".into()),
                    ],
                    false,
                );
                full.children.push(field.clone());
                container.children.push(full);
                row_index += 1;
            } else {
                row_items.push(field.clone());
                if row_items.len() == cols {
                    container.children.push(pack_form_row(
                        &self.name,
                        row_index,
                        cols,
                        core::mem::take(&mut row_items),
                    ));
                    row_index += 1;
                }
            }
        }
        if !row_items.is_empty() {
            container
                .children
                .push(pack_form_row(&self.name, row_index, cols, row_items));
        }
        if let Some(footer) = &self.footer {
            container
                .children
                .push(render_form_footer(&self.name, footer));
        }
        container
    }
}

fn render_form_footer(form_name: &str, footer: &Html) -> Html {
    let mut row = Html::view_element(
        "Stack",
        vec![
            ("id".into(), format!("{form_name}-footer").into()),
            ("axis".into(), "horizontal".into()),
            ("align".into(), "center".into()),
            ("class".into(), "form-footer".into()),
        ],
        false,
    );
    row.children.push(footer.clone());
    row
}

fn pack_form_row(form_name: &str, row_index: usize, cols: usize, items: Vec<Html>) -> Html {
    let mut row = Html::view_element(
        "Stack",
        vec![
            ("id".into(), format!("{form_name}-row-{row_index}").into()),
            ("axis".into(), "horizontal".into()),
            ("align".into(), "start".into()),
            ("class".into(), "form-row".into()),
        ],
        false,
    );
    for item in items {
        let mut cell =
            Html::view_element("Stack", vec![("class".into(), "form-col".into())], false);
        cell.children.push(item);
        row.children.push(cell);
    }
    while row.children.len() < cols {
        row.children.push(Html::view_element(
            "Stack",
            vec![("class".into(), "form-col".into())],
            false,
        ));
    }
    row
}

fn append_class_attr(node: &mut Html, class: &str) {
    if let Some((_, value)) = node
        .attributes
        .iter_mut()
        .find(|(name, _)| name.name() == Some("class"))
    {
        let existing = value.as_ref();
        if !existing.split_ascii_whitespace().any(|item| item == class) {
            *value = if existing.is_empty() {
                class.to_owned().into()
            } else {
                format!("{existing} {class}").into()
            };
        }
    } else {
        node.attributes
            .push(("class".into(), class.to_owned().into()));
    }
}

fn text_element(id: String, class: &'static str, content: HtmlText) -> Html {
    text_element_with_id(id.into(), class, content)
}

fn text_element_with_id(id: HtmlText, class: &'static str, content: HtmlText) -> Html {
    let mut node = Html::view_element(
        "Text",
        vec![("id".into(), id), ("class".into(), class.into())],
        false,
    );
    let mut value = Html::new();
    value.text = Some(content);
    node.children.push(value);
    node
}
