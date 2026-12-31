//! Shared action configuration and `Html` builders for `DiffView` and `DiffToolbar`.

use alloc::{
    borrow::{Cow, ToOwned},
    format,
    string::String,
    vec::Vec,
};

use foundation_ui_traits::{Html, HtmlText};

use super::Side;
use crate::components::{
    menus::{MenuCommand, MenuEntry},
    visuals::Icon,
    Button,
};

/// Action names, identifier prefix, and asset paths for a `DiffView` and `DiffToolbar`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffActionConfig {
    /// Prefix applied to all rendered element identifiers (defaults to `"diff"`).
    pub id_prefix: Cow<'static, str>,
    /// Action name dispatched by buttons and menu commands.
    pub command_action: Cow<'static, str>,
    /// Optional prefix prepended to command values (for example `"Diff/"`).
    pub command_value_prefix: Cow<'static, str>,
    /// Action name dispatched by search input, switches, and clipboard controls.
    pub field_action: Cow<'static, str>,
    /// Attach receiving view state to interactive controls when true.
    pub attach_state: bool,
    /// Asset root path used for icons such as chevrons and warnings.
    pub icon_root: Cow<'static, str>,
}

impl Default for DiffActionConfig {
    fn default() -> Self {
        Self {
            id_prefix: Cow::Borrowed("diff"),
            command_action: Cow::Borrowed(""),
            command_value_prefix: Cow::Borrowed(""),
            field_action: Cow::Borrowed(""),
            attach_state: false,
            icon_root: Cow::Borrowed("/explorer-media"),
        }
    }
}

impl DiffActionConfig {
    /// Create an action configuration with explicit command and field action names.
    #[must_use]
    pub fn new(
        command_action: impl Into<Cow<'static, str>>,
        field_action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            command_action: command_action.into(),
            field_action: field_action.into(),
            ..Self::default()
        }
    }

    /// Override the element identifier prefix.
    #[must_use]
    pub fn with_id_prefix(mut self, prefix: impl Into<Cow<'static, str>>) -> Self {
        self.id_prefix = prefix.into();
        self
    }

    /// Set a prefix prepended to command values on tap and menu commands.
    #[must_use]
    pub fn with_command_value_prefix(mut self, prefix: impl Into<Cow<'static, str>>) -> Self {
        self.command_value_prefix = prefix.into();
        self
    }

    /// Attach receiving view state to controls when true.
    #[must_use]
    pub const fn with_attach_state(mut self, attach: bool) -> Self {
        self.attach_state = attach;
        self
    }

    /// Override the icon asset root path.
    #[must_use]
    pub fn with_icon_root(mut self, root: impl Into<Cow<'static, str>>) -> Self {
        self.icon_root = root.into();
        self
    }

    /// Build a prefixed element identifier for `suffix`.
    #[must_use]
    pub fn id(&self, suffix: &str) -> String {
        format!("{}-{suffix}", self.id_prefix)
    }

    /// Build the command value string for `command`.
    #[must_use]
    pub fn command_value(&self, command: &str) -> String {
        format!("{}{command}", self.command_value_prefix)
    }

    /// Build a full icon asset path under `icon_root`.
    #[must_use]
    pub fn icon_path(&self, file: &str) -> String {
        format!("{}/{file}", self.icon_root.trim_end_matches('/'))
    }

    /// Create a command [`Button`] wired with this configuration.
    #[must_use]
    pub fn button(&self, command: &str, label: impl Into<HtmlText>) -> Button {
        let button = Button::new(self.id(command), label, self.command_action.clone())
            .with_value(self.command_value(command));
        if self.attach_state {
            button.with_action_state()
        } else {
            button
        }
    }

    /// Create a [`MenuEntry::Command`] wired with this configuration.
    #[must_use]
    pub fn menu_command(
        &self,
        command: &str,
        label: impl Into<HtmlText>,
        checked: Option<bool>,
    ) -> MenuEntry {
        let mut cmd = MenuCommand::new(
            self.id(command),
            label,
            self.command_action.clone(),
            self.command_value(command),
        );
        if let Some(state) = checked {
            cmd = cmd.with_checked(state);
        }
        if self.attach_state {
            cmd = cmd.with_action_state();
        }
        MenuEntry::Command(cmd)
    }
}

/// Optional warning marker attached to a specific source line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffWarning {
    /// Zero-based file index.
    pub file: usize,
    /// Source side carrying the warning.
    pub side: Side,
    /// One-based line number carrying the warning.
    pub line: usize,
    /// Command suffix dispatched when the warning marker is activated.
    pub command: Cow<'static, str>,
    /// Accessible tooltip label for the warning button.
    pub label: HtmlText,
}

/// Optional element identifier override for a specific hunk row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffLineIdOverride {
    /// Zero-based file index.
    pub file: usize,
    /// Zero-based hunk index.
    pub hunk: usize,
    /// Zero-based row index inside the hunk.
    pub row: usize,
    /// Source side matched by this override.
    pub side: Side,
    /// Explicit element identifier to emit.
    pub id: Cow<'static, str>,
}

/// Build a `Stack` element with explicit attributes and children.
pub(super) fn stack(
    attrs: impl IntoIterator<Item = (&'static str, HtmlText)>,
    children: Vec<Html>,
) -> Html {
    let attributes = attrs.into_iter().map(|(k, v)| (k.into(), v)).collect();
    let mut node = Html::view_element("Stack", attributes, false);
    node.children = children;
    node
}

/// Build a `Text` element with optional id, optional class, and text content.
pub(super) fn text_node(
    id: Option<String>,
    class: Option<HtmlText>,
    content: impl Into<HtmlText>,
) -> Html {
    let mut attributes = Vec::new();
    if let Some(id) = id {
        attributes.push(("id".into(), id.into()));
    }
    if let Some(class) = class {
        attributes.push(("class".into(), class));
    }
    let mut node = Html::view_element("Text", attributes, false);
    let mut leaf = Html::new();
    leaf.text = Some(content.into());
    node.children.push(leaf);
    node
}

/// Build an empty spacer `Stack` with explicit width and/or height.
pub(super) fn spacer(width: Option<&'static str>, height: Option<&'static str>) -> Html {
    let mut attrs = Vec::new();
    if let Some(w) = width {
        attrs.push(("width".into(), w.into()));
    }
    if let Some(h) = height {
        attrs.push(("height".into(), h.into()));
    }
    Html::view_element("Stack", attrs, false)
}

/// Build a flex filler `Stack` (`class="kit-combo-fill"`).
pub(super) fn filler() -> Html {
    Html::view_element(
        "Stack",
        alloc::vec![("class".into(), "kit-combo-fill".into())],
        false,
    )
}

/// Build an `Icon` image with explicit pixel dimensions.
pub(super) fn sized_icon(
    id: String,
    alt: impl Into<HtmlText>,
    classes: &str,
    src: String,
    size: &'static str,
) -> Html {
    let mut icon = Icon::new(id, alt)
        .with_utility_classes(classes.to_owned())
        .render(src);
    icon.attributes.extend([
        ("width".into(), size.into()),
        ("height".into(), size.into()),
    ]);
    icon
}
