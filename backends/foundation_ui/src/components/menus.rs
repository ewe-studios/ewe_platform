//! Named menu commands, nested menus, and split buttons.

use alloc::{
    borrow::Cow,
    boxed::Box,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use foundation_ui_traits::{Html, HtmlText};

use super::{
    collections::text,
    navigation::{Separator, SeparatorAxis},
    overlays::{Popover, Tooltip},
    pickers::{DropdownMode, PickerPresentation},
    visuals::Icon,
    Button,
};

/// Placement of check marks inside rich menu rows.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MenuCheckSide {
    /// Hide check marks inside rich menu rows.
    #[default]
    None,
    /// Place check marks before the icon and label.
    Left,
    /// Place check marks after the flex spacer on the trailing edge.
    Right,
}

/// Layout of secondary detail text inside a rich menu command row.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuDetailLayout {
    /// Stack the detail text below the main label.
    Subtitle,
    /// Place the detail text beside the main label.
    Inline,
}

/// Leading icon configuration for a rich menu command row.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MenuIcon {
    /// Image asset source path.
    pub asset: Cow<'static, str>,
    /// Square width and height in logical pixels.
    pub size: u8,
}

/// Icon asset sources used by rich menu rows.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MenuIcons {
    /// Check mark icon for checked commands.
    pub check: Cow<'static, str>,
    /// Trailing icon for external link commands.
    pub external_link: Cow<'static, str>,
    /// Trailing arrow icon for submenu rows.
    pub submenu_arrow: Cow<'static, str>,
}

impl MenuIcons {
    /// Build standard menu icon paths under the given asset directory prefix.
    #[must_use]
    pub fn from_root(root: &str) -> Self {
        let root = root.trim_end_matches('/');
        Self {
            check: format!("{root}/check.svg").into(),
            external_link: format!("{root}/external-link.svg").into(),
            submenu_arrow: format!("{root}/chevron-right.svg").into(),
        }
    }
}

impl Default for MenuIcons {
    fn default() -> Self {
        Self {
            check: Cow::Borrowed("/explorer-media/check.svg"),
            external_link: Cow::Borrowed("/explorer-media/external-link.svg"),
            submenu_arrow: Cow::Borrowed("/explorer-media/chevron-right.svg"),
        }
    }
}

/// Popup placement preset for a rendered menu panel.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MenuPopupPlacement {
    /// Standard root popup anchored below its trigger.
    #[default]
    Default,
    /// Top-right aligned popup for compact lists.
    TopRight,
    /// Nested submenu branch anchored beside its parent item.
    Branch,
    /// Context menu popup anchored to a context trigger region.
    Context,
    /// Dropdown popup aligned to the trailing edge with a four-pixel gap.
    Dropdown,
}

/// Trigger interaction mode for a menu opener button or context region.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MenuTriggerMode {
    /// Standard button or tap opener using the `menu-trigger` class.
    #[default]
    Menu,
    /// Desktop context region opener using the `context-trigger` class.
    Context,
}

impl MenuTriggerMode {
    /// Return the trigger utility class for this mode.
    #[must_use]
    pub const fn trigger_class(self) -> &'static str {
        match self {
            Self::Menu => "menu-trigger",
            Self::Context => "context-trigger",
        }
    }

    /// Return the popup placement preset for this mode.
    #[must_use]
    pub const fn popup_placement(self) -> MenuPopupPlacement {
        match self {
            Self::Menu => MenuPopupPlacement::Default,
            Self::Context => MenuPopupPlacement::Context,
        }
    }
}

/// Host surface category that selects menu trigger classes and native projection.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MenuSurface {
    /// Web browser surface with click triggers and built-in popups.
    #[default]
    Web,
    /// Desktop surface with context triggers and native menu projection.
    Desktop,
    /// Mobile surface with tap triggers and built-in popups.
    Mobile,
}

impl MenuSurface {
    /// Return the context trigger mode for this surface.
    #[must_use]
    pub const fn context_trigger_mode(self) -> MenuTriggerMode {
        match self {
            Self::Desktop => MenuTriggerMode::Context,
            Self::Web | Self::Mobile => MenuTriggerMode::Menu,
        }
    }

    /// Return the default context region prompt text for this surface.
    #[must_use]
    pub const fn context_trigger_prompt(self) -> &'static str {
        match self {
            Self::Desktop => "Right-click here",
            Self::Mobile => "Tap to open menu",
            Self::Web => "Click to open menu",
        }
    }

    /// Return the context popup placement preset for this surface.
    #[must_use]
    pub const fn context_popup_placement(self) -> MenuPopupPlacement {
        self.context_trigger_mode().popup_placement()
    }

    /// Return whether root popups emit native menu projection markup on this surface.
    #[must_use]
    pub const fn uses_native_projection(self) -> bool {
        matches!(self, Self::Desktop)
    }

    /// Return Web anchored-popover classes so root and branch popups stay anchored and viewport-safe.
    #[must_use]
    pub const fn anchored_popup_classes(self, is_branch: bool) -> &'static str {
        match (self, is_branch) {
            (Self::Web, false) => "picker-popover popup-dropdown popup-gap-4",
            (Self::Web, true) => "picker-popover popup-gap-4",
            (Self::Desktop | Self::Mobile, _) => "",
        }
    }
}

impl MenuPopupPlacement {
    const fn classes(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::TopRight => "popup-top-right",
            Self::Branch => "menu-branch",
            Self::Context => "menu-context-popup",
            Self::Dropdown => "popup-top-right popup-dropdown popup-gap-4",
        }
    }
}

#[derive(Clone, Debug, Default)]
struct MenuCommandRich {
    icon: Option<MenuIcon>,
    detail: Option<(HtmlText, MenuDetailLayout)>,
    display_label: Option<HtmlText>,
    shortcut_hint: Option<HtmlText>,
    flags: u8,
}

impl MenuCommandRich {
    const DESTRUCTIVE: u8 = 1;
    const LINK: u8 = 2;
    const EXTERNAL_INDICATOR: u8 = 4;
    const SUBMENU_INDICATOR: u8 = 8;

    const fn has(&self, flag: u8) -> bool {
        self.flags & flag != 0
    }

    const fn set(&mut self, flag: u8, enabled: bool) {
        if enabled {
            self.flags |= flag;
        } else {
            self.flags &= !flag;
        }
    }
}

/// An application command that a menu may present.
#[derive(Clone, Debug)]
pub struct MenuCommand {
    name: Cow<'static, str>,
    label: HtmlText,
    action: Cow<'static, str>,
    value: Cow<'static, str>,
    enabled: bool,
    checked: Option<bool>,
    shortcut: Option<Cow<'static, str>>,
    attach_state: bool,
    utility_classes: Option<Cow<'static, str>>,
    content: Option<Box<Html>>,
    rich: Option<Box<MenuCommandRich>>,
}

impl MenuCommand {
    /// Define the element name, label, action, and stable application value.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
        value: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            action: action.into(),
            value: value.into(),
            enabled: true,
            checked: None,
            shortcut: None,
            attach_state: false,
            utility_classes: None,
            content: None,
            rich: None,
        }
    }

    /// Create a checkbox menu item with an initial checked state.
    #[must_use]
    pub fn checkbox(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
        value: impl Into<Cow<'static, str>>,
        checked: bool,
    ) -> Self {
        Self::new(name, label, action, value)
            .with_checked(checked)
            .with_utility_classes("menu-checkbox")
    }

    /// Create a radio menu item with an initial selected state.
    #[must_use]
    pub fn radio(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
        value: impl Into<Cow<'static, str>>,
        selected: bool,
    ) -> Self {
        Self::new(name, label, action, value)
            .with_checked(selected)
            .with_utility_classes("menu-radio")
    }

    fn rich_mut(&mut self) -> &mut MenuCommandRich {
        self.rich
            .get_or_insert_with(|| Box::new(MenuCommandRich::default()))
    }

    /// Control whether this command can run.
    #[must_use]
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Mark this command as a checked or unchecked choice.
    #[must_use]
    pub fn with_checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Assign a keyboard shortcut token such as `"primary-o"`.
    #[must_use]
    pub fn with_shortcut(mut self, shortcut: impl Into<Cow<'static, str>>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Attach signed state for a server-backed command.
    #[must_use]
    pub fn with_action_state(mut self) -> Self {
        self.attach_state = true;
        self
    }

    /// Append caller-owned utility classes to this command button.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Set custom visible content for plain menu rendering.
    #[must_use]
    pub fn with_content(mut self, content: Html) -> Self {
        self.content = Some(Box::new(content));
        self
    }

    /// Set a leading icon for rich menu rendering.
    #[must_use]
    pub fn with_icon(mut self, asset: impl Into<Cow<'static, str>>, size: u8) -> Self {
        self.rich_mut().icon = Some(MenuIcon {
            asset: asset.into(),
            size,
        });
        self
    }

    /// Set secondary detail text and layout for rich menu rendering.
    #[must_use]
    pub fn with_detail(mut self, detail: impl Into<HtmlText>, layout: MenuDetailLayout) -> Self {
        self.rich_mut().detail = Some((detail.into(), layout));
        self
    }

    /// Override the visible main label while keeping the accessible command label.
    #[must_use]
    pub fn with_display_label(mut self, label: impl Into<HtmlText>) -> Self {
        self.rich_mut().display_label = Some(label.into());
        self
    }

    /// Mark this command as a destructive action.
    #[must_use]
    pub fn with_destructive(mut self, destructive: bool) -> Self {
        self.rich_mut()
            .set(MenuCommandRich::DESTRUCTIVE, destructive);
        self
    }

    /// Mark this command as an external link entry.
    #[must_use]
    pub fn with_link(mut self, link: bool) -> Self {
        self.rich_mut().set(MenuCommandRich::LINK, link);
        self
    }

    /// Control whether a trailing external-link icon is shown in rich rendering.
    #[must_use]
    pub fn with_external_indicator(mut self, show: bool) -> Self {
        self.rich_mut()
            .set(MenuCommandRich::EXTERNAL_INDICATOR, show);
        self
    }

    /// Control whether a trailing submenu chevron and class are shown in rich rendering.
    #[must_use]
    pub fn with_submenu_indicator(mut self, show: bool) -> Self {
        self.rich_mut()
            .set(MenuCommandRich::SUBMENU_INDICATOR, show);
        self
    }

    /// Set a visible keyboard shortcut hint shown on the trailing edge in rich rendering.
    #[must_use]
    pub fn with_shortcut_hint(mut self, hint: impl Into<HtmlText>) -> Self {
        self.rich_mut().shortcut_hint = Some(hint.into());
        self
    }

    /// Return the element name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Return the display label.
    #[must_use]
    pub fn label(&self) -> &HtmlText {
        &self.label
    }

    /// Return the action reference.
    #[must_use]
    pub fn action(&self) -> &str {
        &self.action
    }

    /// Return the application value.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Return whether this command can run.
    #[must_use]
    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Return the optional checked state.
    #[must_use]
    pub const fn checked(&self) -> Option<bool> {
        self.checked
    }

    /// Return the optional keyboard shortcut token.
    #[must_use]
    pub fn shortcut(&self) -> Option<&str> {
        self.shortcut.as_deref()
    }

    /// Render the named command in a Foundation view.
    #[must_use]
    pub fn render(&self) -> Html {
        match &self.content {
            Some(content) => self.render_with_content((**content).clone()),
            None => self.button(true).render(self.enabled),
        }
    }

    /// Render the named command with custom visible content.
    #[must_use]
    pub fn render_with_content(&self, content: Html) -> Html {
        self.button(true).render_with_content(content, self.enabled)
    }

    /// Render a rich menu row with check marks, icons, details, links, arrows, and shortcut hints.
    #[must_use]
    pub fn render_rich(&self, check_side: MenuCheckSide, icons: &MenuIcons) -> Html {
        self.render_rich_entry(check_side, icons, false)
    }

    fn render_rich_entry(
        &self,
        check_side: MenuCheckSide,
        icons: &MenuIcons,
        native_projection: bool,
    ) -> Html {
        let rich = self.rich.as_deref();
        let ink = self.rich_ink(rich);
        let extra = Self::rich_extra_class(rich);
        let face = self.render_rich_face(rich, check_side, icons, ink);
        let mut classes = String::from("menu-item center-face kit-menu-row");
        if !extra.is_empty() {
            classes.push(' ');
            classes.push_str(extra);
        }
        if let Some(existing) = &self.utility_classes {
            if !existing.is_empty() {
                classes.push(' ');
                classes.push_str(existing);
            }
        }
        if let Some(shortcut) = &self.shortcut {
            if !shortcut.is_empty() {
                classes.push_str(" menu-shortcut-");
                classes.push_str(shortcut);
            }
        }
        let mut button = self.button(false).with_utility_classes(classes);
        if native_projection && self.checked == Some(true) {
            button = button.with_selected(true);
        }
        button.render_with_content(face, self.enabled)
    }

    fn rich_ink(&self, rich: Option<&MenuCommandRich>) -> &'static str {
        if !self.enabled {
            "kit-menu-muted"
        } else if rich.is_some_and(|r| r.has(MenuCommandRich::DESTRUCTIVE)) {
            "kit-menu-danger"
        } else {
            "kit-menu-ink"
        }
    }

    fn rich_extra_class(rich: Option<&MenuCommandRich>) -> &'static str {
        if rich.is_some_and(|r| r.has(MenuCommandRich::SUBMENU_INDICATOR)) {
            "menu-submenu"
        } else if rich.is_some_and(|r| r.has(MenuCommandRich::LINK)) {
            "external-link"
        } else if rich.is_some_and(|r| matches!(r.detail, Some((_, MenuDetailLayout::Subtitle)))) {
            "kit-menu-tall"
        } else {
            ""
        }
    }

    fn render_rich_face(
        &self,
        rich: Option<&MenuCommandRich>,
        check_side: MenuCheckSide,
        icons: &MenuIcons,
        ink: &'static str,
    ) -> Html {
        let mut children = Vec::new();
        let is_checked = self.checked == Some(true);
        if is_checked && check_side == MenuCheckSide::Left {
            children.push(menu_symbol(
                format!("{}-check", self.name),
                icons.check.clone(),
                14,
                "kit-menu-ink",
            ));
        }
        if let Some(icon) = rich.and_then(|r| r.icon.as_ref()) {
            children.push(menu_symbol(
                format!("{}-icon", self.name),
                icon.asset.clone(),
                icon.size,
                ink,
            ));
        }
        let main_label = rich
            .and_then(|r| r.display_label.as_ref())
            .unwrap_or(&self.label);
        children.push(self.render_caption(main_label, rich, ink));
        children.push(Html::view_element(
            "Stack",
            vec![("class".into(), "kit-combo-fill".into())],
            false,
        ));
        if is_checked && check_side == MenuCheckSide::Right {
            children.push(menu_symbol(
                format!("{}-check", self.name),
                icons.check.clone(),
                14,
                "kit-menu-ink",
            ));
        }
        if rich.is_some_and(|r| r.has(MenuCommandRich::EXTERNAL_INDICATOR)) {
            children.push(menu_symbol(
                format!("{}-external", self.name),
                icons.external_link.clone(),
                12,
                "kit-menu-muted",
            ));
        }
        if rich.is_some_and(|r| r.has(MenuCommandRich::SUBMENU_INDICATOR)) {
            children.push(menu_symbol(
                format!("{}-arrow", self.name),
                icons.submenu_arrow.clone(),
                14,
                "kit-menu-muted",
            ));
        }
        if let Some(hint) = rich.and_then(|r| r.shortcut_hint.as_ref()) {
            children.push(menu_text(
                format!("{}-shortcut", self.name),
                hint.clone(),
                "kit-menu-muted kit-menu-small",
            ));
        }
        let mut face = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), "6".into()),
                ("align".into(), "center".into()),
                ("class".into(), "kit-combo-face".into()),
            ],
            false,
        );
        face.children = children;
        face
    }

    fn render_caption(
        &self,
        main_label: &HtmlText,
        rich: Option<&MenuCommandRich>,
        ink: &'static str,
    ) -> Html {
        let title = menu_text(format!("{}-label", self.name), main_label.clone(), ink);
        let Some((detail_text, layout)) = rich.and_then(|r| r.detail.as_ref()) else {
            return title;
        };
        let detail = menu_text(
            format!("{}-detail", self.name),
            detail_text.clone(),
            "kit-menu-muted kit-menu-small",
        );
        let attributes = match layout {
            MenuDetailLayout::Subtitle => vec![("spacing".into(), "0".into())],
            MenuDetailLayout::Inline => vec![
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("spacing".into(), "4".into()),
            ],
        };
        let mut group = Html::view_element("Stack", attributes, false);
        group.children.extend([title, detail]);
        group
    }

    fn button(&self, include_selected: bool) -> Button {
        let mut classes = String::from("menu-item");
        if let Some(shortcut) = &self.shortcut {
            if !shortcut.is_empty() {
                classes.push_str(" menu-shortcut-");
                classes.push_str(shortcut);
            }
        }
        if let Some(extra) = &self.utility_classes {
            if !extra.is_empty() {
                classes.push(' ');
                classes.push_str(extra);
            }
        }
        let mut button = Button::new(self.name.clone(), self.label.clone(), self.action.clone())
            .with_utility_classes(classes)
            .with_value(self.value.clone());
        if include_selected {
            if let Some(checked) = self.checked {
                button = button.with_selected(checked);
            }
        }
        if self.attach_state {
            button = button.with_action_state();
        }
        button
    }
}

/// An item in a named menu.
#[derive(Clone, Debug)]
pub enum MenuEntry {
    /// An application command.
    Command(MenuCommand),
    /// A decorative divider.
    Separator,
    /// A decorative divider with an explicit stable element identifier.
    NamedSeparator(Cow<'static, str>),
    /// A passive section label inside a menu.
    Label {
        /// Stable element name for the label container.
        id: Cow<'static, str>,
        /// Visible label text.
        text: HtmlText,
    },
    /// A nested menu and its current open state.
    Submenu(Menu, bool),
    /// A custom rendered entry such as a radio option row inside a dropdown menu.
    Custom(Html),
}

impl MenuEntry {
    /// Create a decorative divider with an explicit stable element identifier.
    #[must_use]
    pub fn separator_with_id(id: impl Into<Cow<'static, str>>) -> Self {
        Self::NamedSeparator(id.into())
    }

    /// Create a checkbox menu entry with an initial checked state.
    #[must_use]
    pub fn checkbox(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
        value: impl Into<Cow<'static, str>>,
        checked: bool,
    ) -> Self {
        Self::Command(MenuCommand::checkbox(name, label, action, value, checked))
    }

    /// Create a radio menu entry with an initial selected state.
    #[must_use]
    pub fn radio(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
        value: impl Into<Cow<'static, str>>,
        selected: bool,
    ) -> Self {
        Self::Command(MenuCommand::radio(name, label, action, value, selected))
    }
}

#[derive(Clone, Debug, Default)]
struct MenuOptions {
    trigger_selected: Option<bool>,
    trigger_mode: MenuTriggerMode,
    container_classes: Option<Cow<'static, str>>,
    container_spacing: Option<Cow<'static, str>>,
    popup_id: Option<Cow<'static, str>>,
    entries_id: Option<Cow<'static, str>>,
    popup_anchor: Option<Cow<'static, str>>,
    popup_placement: MenuPopupPlacement,
    popup_classes: Option<Cow<'static, str>>,
    popup_spacing: Option<Cow<'static, str>>,
    check_side: MenuCheckSide,
    scroll_id: Option<Cow<'static, str>>,
    separator_prefix: Option<Cow<'static, str>>,
    icons: MenuIcons,
    rich_items: bool,
    native_projection: bool,
}

/// A menu with a separately named opener and named application commands.
#[derive(Clone, Debug)]
pub struct Menu {
    name: Cow<'static, str>,
    label: HtmlText,
    trigger: Button,
    trigger_content: Option<Box<Html>>,
    entries: Vec<MenuEntry>,
    enabled: bool,
    options: Option<Box<MenuOptions>>,
}

impl Menu {
    /// Define the menu name, its label, its trigger and its ordered entries.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        trigger: Button,
        entries: Vec<MenuEntry>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            trigger,
            trigger_content: None,
            entries,
            enabled: true,
            options: None,
        }
    }

    fn options_mut(&mut self) -> &mut MenuOptions {
        self.options
            .get_or_insert_with(|| Box::new(MenuOptions::default()))
    }

    /// Create a standalone menu popup panel with the given popup identifier and entries.
    #[must_use]
    pub fn popup(name: impl Into<Cow<'static, str>>, entries: Vec<MenuEntry>) -> Self {
        let name = name.into();
        let trigger = Button::passive(format!("{name}-trigger"), "");
        Self::new(name.clone(), "", trigger, entries)
            .with_popup_id(name)
            .with_popup_spacing("0")
    }

    /// Set custom visible content inside the menu trigger button.
    #[must_use]
    pub fn with_trigger_content(mut self, content: Html) -> Self {
        self.trigger_content = Some(Box::new(content));
        self
    }

    /// Override the selected state reported on the menu trigger button.
    #[must_use]
    pub fn with_trigger_selected(mut self, selected: bool) -> Self {
        self.options_mut().trigger_selected = Some(selected);
        self
    }

    /// Select the trigger interaction mode (`menu-trigger` or `context-trigger`).
    #[must_use]
    pub fn with_trigger_mode(mut self, mode: MenuTriggerMode) -> Self {
        self.options_mut().trigger_mode = mode;
        self
    }

    /// Emit native operating system menu projection markup on rich popups and submenus.
    #[must_use]
    pub fn with_native_projection(mut self, enabled: bool) -> Self {
        self.options_mut().native_projection = enabled;
        self
    }

    /// Set whether the menu can open and dispatch commands.
    #[must_use]
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Append utility classes to the outer menu container.
    #[must_use]
    pub fn with_container_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.options_mut().container_classes = Some(classes.into());
        self
    }

    /// Set the stack spacing attribute on the outer menu container.
    #[must_use]
    pub fn with_container_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        self.options_mut().container_spacing = Some(spacing.into());
        self
    }

    /// Set a stable element identifier for the popup entries container.
    #[must_use]
    pub fn with_popup_id(mut self, id: impl Into<Cow<'static, str>>) -> Self {
        self.options_mut().popup_id = Some(id.into());
        self
    }

    /// Set an explicit element identifier for the inner rich entries list stack.
    #[must_use]
    pub fn with_entries_id(mut self, id: impl Into<Cow<'static, str>>) -> Self {
        self.options_mut().entries_id = Some(id.into());
        self
    }

    /// Anchor the popup container to the named trigger or item element.
    #[must_use]
    pub fn with_popup_anchor(mut self, anchor: impl Into<Cow<'static, str>>) -> Self {
        self.options_mut().popup_anchor = Some(anchor.into());
        self
    }

    /// Select the popup placement preset classes.
    #[must_use]
    pub fn with_popup_placement(mut self, placement: MenuPopupPlacement) -> Self {
        self.options_mut().popup_placement = placement;
        self
    }

    /// Append utility classes to the popup entries container.
    #[must_use]
    pub fn with_popup_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.options_mut().popup_classes = Some(classes.into());
        self
    }

    /// Set the stack spacing attribute on the popup entries container.
    #[must_use]
    pub fn with_popup_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        self.options_mut().popup_spacing = Some(spacing.into());
        self
    }

    /// Configure check mark placement for rich menu rows.
    #[must_use]
    pub fn with_check_side(mut self, side: MenuCheckSide) -> Self {
        self.options_mut().check_side = side;
        self
    }

    /// Wrap popup entries inside a named scroll region for long menus.
    #[must_use]
    pub fn with_scrollable(mut self, scroll_id: impl Into<Cow<'static, str>>) -> Self {
        self.options_mut().scroll_id = Some(scroll_id.into());
        self
    }

    /// Prefix generated separator identifiers with the given base name.
    #[must_use]
    pub fn with_separator_prefix(mut self, prefix: impl Into<Cow<'static, str>>) -> Self {
        self.options_mut().separator_prefix = Some(prefix.into());
        self
    }

    /// Override the icon asset paths used by rich menu rows.
    #[must_use]
    pub fn with_icons(mut self, icons: MenuIcons) -> Self {
        self.options_mut().icons = icons;
        self
    }

    /// Render menu commands as rich Kit rows with icons, checks, details, and shortcuts.
    #[must_use]
    pub fn with_rich_items(mut self, rich: bool) -> Self {
        self.options_mut().rich_items = rich;
        self
    }

    /// Return the menu name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Return the display label.
    #[must_use]
    pub fn label(&self) -> &HtmlText {
        &self.label
    }

    /// Return whether the menu can open.
    #[must_use]
    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Return whether the menu is enabled and has at least one entry.
    #[must_use]
    pub fn is_available(&self) -> bool {
        self.enabled && !self.entries.is_empty()
    }

    /// Return the ordered menu entries.
    #[must_use]
    pub fn entries(&self) -> &[MenuEntry] {
        &self.entries
    }

    /// Render the trigger and show the available entries when the menu is open.
    #[must_use]
    pub fn render(&self, open: bool) -> Html {
        self.render_entries(open, false)
    }

    /// Render only the popup panel for this menu.
    #[must_use]
    pub fn render_popup(&self) -> Html {
        self.build_popup(true, false, false)
    }

    fn has_custom_popup(&self) -> bool {
        self.options.as_deref().is_some_and(|opts| {
            opts.popup_id.is_some()
                || opts.popup_anchor.is_some()
                || opts.popup_placement != MenuPopupPlacement::Default
                || opts.popup_classes.is_some()
                || opts.popup_spacing.is_some()
                || opts.scroll_id.is_some()
                || opts.separator_prefix.is_some()
                || opts.rich_items
                || opts.native_projection
        })
    }

    fn render_rich_submenu_trigger(&self, icons: &MenuIcons) -> Html {
        let name = self.trigger.name();
        let ink = if self.enabled {
            "kit-menu-ink"
        } else {
            "kit-menu-muted"
        };
        let mut face = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), "6".into()),
                ("align".into(), "center".into()),
                ("class".into(), "kit-combo-face".into()),
            ],
            false,
        );
        face.children.extend([
            menu_text(format!("{name}-label"), self.label.clone(), ink),
            Html::view_element(
                "Stack",
                vec![("class".into(), "kit-combo-fill".into())],
                false,
            ),
            menu_symbol(
                format!("{name}-arrow"),
                icons.submenu_arrow.clone(),
                14,
                "kit-menu-muted",
            ),
        ]);
        self.trigger
            .clone()
            .prepend_class("menu-item center-face kit-menu-row menu-submenu")
            .render_with_content(face, self.enabled)
    }

    fn render_popup_entries(
        &self,
        opts: Option<&MenuOptions>,
        retain_commands: bool,
        native_projection: bool,
    ) -> Vec<Html> {
        let rich = opts.is_some_and(|o| o.rich_items);
        let check_side = opts.map_or(MenuCheckSide::None, |o| o.check_side);
        let default_icons = MenuIcons::default();
        let icons = opts.map_or(&default_icons, |o| &o.icons);
        let sep_prefix = opts.and_then(|o| o.separator_prefix.as_deref());
        let retain = retain_commands || native_projection;
        let mut ordinal = 0usize;
        self.entries
            .iter()
            .map(|entry| match entry {
                MenuEntry::Command(command) => {
                    if rich {
                        command.render_rich_entry(check_side, icons, native_projection)
                    } else {
                        command.render()
                    }
                }
                MenuEntry::Separator => {
                    let id = if let Some(prefix) = sep_prefix {
                        let id = format!("{prefix}-{ordinal}");
                        ordinal += 1;
                        id
                    } else {
                        let id = format!("{}-separator-{ordinal}", self.name);
                        ordinal += 1;
                        id
                    };
                    let class = if sep_prefix.is_some() {
                        "kit-menu-rule"
                    } else {
                        "menu-separator"
                    };
                    Separator::new(id, SeparatorAxis::Horizontal, false)
                        .with_utility_classes(class)
                        .render(None)
                }
                MenuEntry::NamedSeparator(id) => {
                    let class = if sep_prefix.is_some() {
                        "kit-menu-rule"
                    } else {
                        "menu-separator"
                    };
                    Separator::new(id.clone(), SeparatorAxis::Horizontal, false)
                        .with_utility_classes(class)
                        .render(None)
                }
                MenuEntry::Label { id, text: label } => {
                    let mut container = Html::view_element(
                        "Stack",
                        vec![
                            ("id".into(), id.clone().into()),
                            ("class".into(), "kit-menu-caption".into()),
                        ],
                        false,
                    );
                    container.children.push(menu_text(
                        format!("{id}-label"),
                        label.clone(),
                        "kit-menu-muted kit-menu-small",
                    ));
                    container
                }
                MenuEntry::Submenu(menu, sub_open) => {
                    if rich {
                        let trigger_row = menu.render_rich_submenu_trigger(icons);
                        if retain || *sub_open {
                            let hidden_entries = menu.build_popup(*sub_open, retain, true);
                            let mut wrapper = Html::view_element(
                                "Stack",
                                vec![
                                    ("id".into(), menu.name.clone().into()),
                                    ("a11y_label".into(), menu.label.clone()),
                                    ("class".into(), "menu".into()),
                                ],
                                false,
                            );
                            wrapper.children.push(trigger_row);
                            wrapper.children.push(hidden_entries);
                            wrapper
                        } else {
                            trigger_row
                        }
                    } else {
                        menu.render_entries(*sub_open, retain)
                    }
                }
                MenuEntry::Custom(node) => node.clone(),
            })
            .collect()
    }

    fn build_popup(&self, open: bool, retain_commands: bool, include_hidden: bool) -> Html {
        let opts = self.options.as_deref();
        let native_projection = opts.is_some_and(|o| o.native_projection);
        let rendered_entries = self.render_popup_entries(opts, retain_commands, native_projection);
        let mut classes = String::from("menu-entries");
        if let Some(extra) = opts.and_then(|o| o.popup_classes.as_deref()) {
            if !extra.is_empty() {
                classes.push(' ');
                classes.push_str(extra);
            }
        }
        if native_projection && !classes.split_whitespace().any(|c| c == "native-dropdown") {
            classes.push_str(" native-dropdown");
        }
        let placement = opts.map_or("", |o| o.popup_placement.classes());
        if !placement.is_empty() {
            classes.push(' ');
            classes.push_str(placement);
        }

        let popup_id: Cow<'static, str> = opts
            .and_then(|o| o.popup_id.clone())
            .unwrap_or_else(|| format!("{}-entries", self.name).into());
        let mut popover = Popover::new(popup_id, self.label.clone()).with_utility_classes(classes);
        if let Some(anchor) = opts
            .and_then(|o| o.popup_anchor.as_deref())
            .filter(|anchor| !anchor.is_empty())
        {
            popover = popover.with_anchor(String::from(anchor));
        }
        popover.open();

        let body = if let Some(scroll_id) = opts.and_then(|o| o.scroll_id.as_ref()) {
            let mut list = Html::view_element(
                "Stack",
                vec![
                    ("id".into(), format!("{scroll_id}-entries").into()),
                    ("spacing".into(), "0".into()),
                    ("class".into(), "kit-combo-section".into()),
                ],
                false,
            );
            list.children = rendered_entries;
            let mut scroll = Html::view_element(
                "Scroll",
                vec![
                    ("id".into(), scroll_id.clone().into()),
                    (
                        "class".into(),
                        "kit-menu-scroll choice-fixed-results preserve-viewport reveal-tab-focus"
                            .into(),
                    ),
                ],
                false,
            );
            scroll.children.push(list);
            scroll
        } else if opts.is_some_and(|o| o.rich_items) {
            let mut attrs = vec![
                ("spacing".into(), "0".into()),
                ("class".into(), "kit-combo-section".into()),
            ];
            if let Some(entries_id) = opts.and_then(|o| o.entries_id.as_ref()) {
                attrs.push(("id".into(), entries_id.clone().into()));
            }
            let mut list = Html::view_element("Stack", attrs, false);
            list.children = rendered_entries;
            list
        } else {
            let mut list = Html::view_element("Stack", Vec::new(), false);
            list.children = rendered_entries;
            list
        };

        let mut popup = popover.render(body).expect("Open menu popover");
        if opts.and_then(|o| o.scroll_id.as_ref()).is_none() && !opts.is_some_and(|o| o.rich_items)
        {
            if let Some(inner) = popup.children.pop() {
                popup.children = inner.children;
            }
        }
        if include_hidden {
            popup
                .attributes
                .push(("hidden".into(), if open { "false" } else { "true" }.into()));
        }
        if let Some(spacing) = opts.and_then(|o| o.popup_spacing.as_ref()) {
            popup
                .attributes
                .push(("spacing".into(), spacing.clone().into()));
        }
        popup
    }

    fn render_app_bar_menu(&self, open: bool, bar_enabled: bool) -> Html {
        let available = bar_enabled && self.is_available();
        let expanded = open && available;
        let trigger_class = if expanded {
            "app-menu-trigger app-menu-trigger-active"
        } else {
            "app-menu-trigger app-menu-trigger-idle"
        };
        let mut view = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("a11y_label".into(), self.label.clone()),
                ("class".into(), "menu app-menu-group".into()),
            ],
            false,
        );
        view.children.push(
            self.trigger
                .clone()
                .append_class("menu-trigger")
                .append_class(trigger_class)
                .with_selected(expanded)
                .render(available),
        );
        if available {
            let mut sep_index = 0usize;
            let mut body = Html::view_element("Stack", Vec::new(), false);
            body.children.extend(self.entries.iter().map(|entry| {
                match entry {
                    MenuEntry::Command(command) => command.render(),
                    MenuEntry::Separator => {
                        let id = format!("{}-separator-{sep_index}", self.name);
                        sep_index += 1;
                        Separator::new(id, SeparatorAxis::Horizontal, false)
                            .with_utility_classes("menu-separator")
                            .render(None)
                    }
                    MenuEntry::NamedSeparator(id) => {
                        Separator::new(id.clone(), SeparatorAxis::Horizontal, false)
                            .with_utility_classes("menu-separator")
                            .render(None)
                    }
                    MenuEntry::Label { id, text: label } => {
                        let mut container = Html::view_element(
                            "Stack",
                            vec![
                                ("id".into(), id.clone().into()),
                                ("class".into(), "kit-menu-caption".into()),
                            ],
                            false,
                        );
                        container.children.push(menu_text(
                            format!("{id}-label"),
                            label.clone(),
                            "kit-menu-muted kit-menu-small",
                        ));
                        container
                    }
                    MenuEntry::Submenu(menu, sub_open) => {
                        menu.render_app_bar_submenu(*sub_open, bar_enabled)
                    }
                    MenuEntry::Custom(node) => node.clone(),
                }
            }));
            let mut popover = Popover::new(format!("{}-entries", self.name), self.label.clone())
                .with_anchor(String::from(self.trigger.name()))
                .with_utility_classes("menu-entries app-menu-popup");
            popover.open();
            let mut entries = popover.render(body).expect("Open app bar menu popover");
            if let Some(inner) = entries.children.pop() {
                entries.children = inner.children;
            }
            entries.attributes.push((
                "hidden".into(),
                if expanded { "false" } else { "true" }.into(),
            ));
            view.children.push(entries);
        }
        view
    }

    fn render_app_bar_submenu(&self, open: bool, bar_enabled: bool) -> Html {
        let available = bar_enabled && self.is_available();
        let expanded = open && available;
        let mut view = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("a11y_label".into(), self.label.clone()),
                ("class".into(), "menu app-menu-submenu".into()),
            ],
            false,
        );
        view.children.push(
            self.trigger
                .clone()
                .append_class("menu-item")
                .append_class("menu-submenu")
                .append_class("menu-trigger")
                .with_selected(expanded)
                .render(available),
        );
        if available {
            let mut sep_index = 0usize;
            let mut body = Html::view_element("Stack", Vec::new(), false);
            body.children.extend(self.entries.iter().map(|entry| {
                match entry {
                    MenuEntry::Command(command) => command.render(),
                    MenuEntry::Separator => {
                        let id = format!("{}-separator-{sep_index}", self.name);
                        sep_index += 1;
                        Separator::new(id, SeparatorAxis::Horizontal, false)
                            .with_utility_classes("menu-separator")
                            .render(None)
                    }
                    MenuEntry::NamedSeparator(id) => {
                        Separator::new(id.clone(), SeparatorAxis::Horizontal, false)
                            .with_utility_classes("menu-separator")
                            .render(None)
                    }
                    MenuEntry::Label { id, text: label } => {
                        let mut container = Html::view_element(
                            "Stack",
                            vec![
                                ("id".into(), id.clone().into()),
                                ("class".into(), "kit-menu-caption".into()),
                            ],
                            false,
                        );
                        container.children.push(menu_text(
                            format!("{id}-label"),
                            label.clone(),
                            "kit-menu-muted kit-menu-small",
                        ));
                        container
                    }
                    MenuEntry::Submenu(menu, sub_open) => {
                        menu.render_app_bar_submenu(*sub_open, bar_enabled)
                    }
                    MenuEntry::Custom(node) => node.clone(),
                }
            }));
            let mut popover = Popover::new(format!("{}-entries", self.name), self.label.clone())
                .with_anchor(String::from(self.trigger.name()))
                .with_utility_classes("menu-entries app-menu-subpopup");
            popover.open();
            let mut entries = popover.render(body).expect("Open app bar submenu popover");
            if let Some(inner) = entries.children.pop() {
                entries.children = inner.children;
            }
            entries.attributes.push((
                "hidden".into(),
                if expanded { "false" } else { "true" }.into(),
            ));
            view.children.push(entries);
        }
        view
    }

    fn render_entries(&self, open: bool, retain_commands: bool) -> Html {
        let available = self.enabled && !self.entries.is_empty();
        let expanded = open && available;
        let opts = self.options.as_deref();
        let container_class: Cow<'static, str> =
            match opts.and_then(|o| o.container_classes.as_deref()) {
                Some(extra) if !extra.is_empty() => format!("menu {extra}").into(),
                _ => Cow::Borrowed("menu"),
            };
        let mut attributes = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.label.clone()),
            ("class".into(), container_class.into()),
        ];
        if let Some(spacing) = opts.and_then(|o| o.container_spacing.as_ref()) {
            attributes.push(("spacing".into(), spacing.clone().into()));
        }
        let mut view = Html::view_element("Stack", attributes, false);
        let selected = opts.and_then(|o| o.trigger_selected).unwrap_or(expanded);
        let trigger_class = opts
            .map_or(MenuTriggerMode::Menu, |o| o.trigger_mode)
            .trigger_class();
        let trigger = self
            .trigger
            .clone()
            .append_class(trigger_class)
            .with_selected(selected);
        view.children.push(match &self.trigger_content {
            Some(content) => trigger.render_with_content((**content).clone(), available),
            None => trigger.render(available),
        });
        if available && (open || retain_commands) {
            let popup = if self.has_custom_popup() {
                self.build_popup(open, retain_commands, retain_commands)
            } else {
                self.build_popup(open, retain_commands, true)
            };
            view.children.push(popup);
        }
        view
    }
}

fn menu_text(id: String, label: HtmlText, class: &'static str) -> Html {
    let mut node = text(label);
    node.attributes
        .extend([("id".into(), id.into()), ("class".into(), class.into())]);
    node
}

fn menu_symbol(id: String, asset: Cow<'static, str>, size: u8, ink: &str) -> Html {
    let mut icon = Icon::new(id, "")
        .with_utility_classes(format!("icon-tint {ink}"))
        .render(asset);
    let dimension = size.to_string();
    icon.attributes.extend([
        ("width".into(), dimension.clone().into()),
        ("height".into(), dimension.into()),
    ]);
    icon
}

/// A system menu and its Foundation fallback, with one command definition.
#[derive(Clone, Debug)]
pub struct NativeMenu(Menu);

impl NativeMenu {
    /// Use the same menu definition for both surfaces.
    #[must_use]
    pub fn new(menu: Menu) -> Self {
        Self(menu)
    }

    /// Render the fallback and keep the named commands mounted for system activation.
    #[must_use]
    pub fn render(&self, open: bool) -> Html {
        self.0.render_entries(open, true)
    }

    /// Render only the popup panel with native operating system projection markup.
    #[must_use]
    pub fn render_popup(&self) -> Html {
        self.0.clone().with_native_projection(true).render_popup()
    }

    /// Render only the popup panel configured for the given host surface.
    #[must_use]
    pub fn render_popup_for_surface(&self, surface: MenuSurface) -> Html {
        self.0
            .clone()
            .with_native_projection(surface.uses_native_projection())
            .render_popup()
    }

    /// Render a context trigger region with the surface-appropriate trigger class and prompt.
    #[must_use]
    pub fn render_context_trigger(
        trigger: Button,
        label_id: impl Into<String>,
        surface: MenuSurface,
        label_classes: &'static str,
    ) -> Html {
        let prompt = surface.context_trigger_prompt();
        let label = menu_text(label_id.into(), prompt.into(), label_classes);
        let mut body = Html::view_element(
            "Stack",
            vec![
                ("align".into(), "center".into()),
                ("spacing".into(), "0".into()),
            ],
            false,
        );
        body.children.push(label);
        trigger
            .prepend_class(surface.context_trigger_mode().trigger_class())
            .render_with_content(body, true)
    }
}

#[cfg(all(
    feature = "gpui",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
impl NativeMenu {
    /// Convert the menu to items for the desktop application's system menu API.
    #[must_use]
    pub fn as_gpui_menu(&self) -> gpui::Menu {
        build_native_menu(&self.0)
    }
}

#[cfg(all(
    feature = "gpui",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
fn build_native_menu(menu: &Menu) -> gpui::Menu {
    use crate::gpui::NativeMenuCommand;

    gpui::Menu::new(menu.label.to_string())
        .disabled(!menu.enabled || menu.entries.is_empty())
        .items(menu.entries.iter().filter_map(|entry| {
            match entry {
                MenuEntry::Separator | MenuEntry::NamedSeparator(_) => {
                    Some(gpui::MenuItem::separator())
                }
                MenuEntry::Label { .. } | MenuEntry::Custom(_) => None,
                MenuEntry::Submenu(menu, _) => {
                    Some(gpui::MenuItem::submenu(build_native_menu(menu)))
                }
                MenuEntry::Command(command) => Some(
                    gpui::MenuItem::action(
                        command.label.to_string(),
                        NativeMenuCommand::new(
                            command.name.to_string(),
                            command.action.to_string(),
                            command.value.to_string(),
                        ),
                    )
                    .checked(command.checked.unwrap_or(false))
                    .disabled(!command.enabled),
                ),
            }
        }))
}

/// A primary action and an independent menu trigger.
#[derive(Clone, Debug)]
pub struct DropdownButton {
    name: Cow<'static, str>,
    primary: Button,
    primary_content: Option<Box<Html>>,
    primary_tooltip: Option<(Cow<'static, str>, HtmlText)>,
    menu: Menu,
    enabled: bool,
    utility_classes: Option<Cow<'static, str>>,
    joined: bool,
    presentation: PickerPresentation,
}

/// Alias for [`DropdownButton`] using the custom built-in popup surface.
pub type InBuiltDropdown = DropdownButton;

/// Alias for [`DropdownButton`] targeting native operating system menus.
pub type NativeDropdown = DropdownButton;

impl DropdownButton {
    /// Set the split control name and its separately bound actions.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, primary: Button, menu: Menu) -> Self {
        Self {
            name: name.into(),
            primary,
            primary_content: None,
            primary_tooltip: None,
            menu,
            enabled: true,
            utility_classes: None,
            joined: false,
            presentation: PickerPresentation::BuiltIn,
        }
    }

    /// Create a split dropdown button explicitly configured for the built-in popup surface.
    #[must_use]
    pub fn in_built(name: impl Into<Cow<'static, str>>, primary: Button, menu: Menu) -> Self {
        Self::new(name, primary, menu).with_presentation(PickerPresentation::BuiltIn)
    }

    /// Create a split dropdown button configured for native operating system menu binding.
    #[must_use]
    pub fn native(name: impl Into<Cow<'static, str>>, primary: Button, menu: Menu) -> Self {
        Self::new(name, primary, menu).with_presentation(PickerPresentation::Native)
    }

    /// Select built-in popup rendering or native operating system menu binding.
    #[must_use]
    pub const fn with_presentation(mut self, presentation: PickerPresentation) -> Self {
        self.presentation = presentation;
        self
    }

    /// Alias for [`Self::with_presentation`] using [`DropdownMode`].
    #[must_use]
    pub const fn with_mode(self, mode: DropdownMode) -> Self {
        self.with_presentation(mode)
    }

    /// Return the configured dropdown presentation mode.
    #[must_use]
    pub const fn presentation(&self) -> PickerPresentation {
        self.presentation
    }

    /// Set whether either part of the split button can activate.
    #[must_use]
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Append utility classes to the split button container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Join the primary button and menu trigger with zero spacing and center alignment.
    #[must_use]
    pub const fn with_joined(mut self, joined: bool) -> Self {
        self.joined = joined;
        self
    }

    /// Set custom visible content inside the primary action button.
    #[must_use]
    pub fn with_primary_content(mut self, content: Html) -> Self {
        self.primary_content = Some(Box::new(content));
        self
    }

    /// Attach a hover tooltip to the primary action button.
    #[must_use]
    pub fn with_primary_tooltip(
        mut self,
        id: impl Into<Cow<'static, str>>,
        tooltip: impl Into<HtmlText>,
    ) -> Self {
        self.primary_tooltip = Some((id.into(), tooltip.into()));
        self
    }

    /// Render the primary action and the separately controlled menu.
    #[must_use]
    pub fn render(&self, open: bool) -> Html {
        let mut class = String::from("dropdown-button");
        if matches!(self.presentation, PickerPresentation::Native) {
            class.push_str(" native-dropdown");
        }
        if let Some(extra) = self.utility_classes.as_deref().filter(|s| !s.is_empty()) {
            class.push(' ');
            class.push_str(extra);
        }
        let mut attributes = vec![
            ("id".into(), self.name.clone().into()),
            ("axis".into(), "horizontal".into()),
            ("class".into(), class.into()),
        ];
        if self.joined {
            attributes.push(("spacing".into(), "0".into()));
            attributes.push(("align".into(), "center".into()));
        }
        let mut control = Html::view_element("Stack", attributes, false);
        let primary_button = match &self.primary_content {
            Some(content) => self
                .primary
                .render_with_content((**content).clone(), self.enabled),
            None => self.primary.render(self.enabled),
        };
        let primary = match &self.primary_tooltip {
            Some((tip_id, tip_text)) => Tooltip::new(tip_id.clone(), tip_text.clone())
                .with_desktop_trigger()
                .render(Some(primary_button)),
            None => primary_button,
        };
        let menu = if self.enabled {
            self.menu.render(open)
        } else {
            self.menu.clone().with_enabled(false).render(false)
        };
        control.children.extend([primary, menu]);
        control
    }
}

/// Controlled open state for one or more floating toolbar menus.
///
/// At most one toolbar menu in a group stays open at a time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ToolbarMenuState<K = &'static str> {
    open: Option<K>,
}

impl<K> Default for ToolbarMenuState<K> {
    fn default() -> Self {
        Self { open: None }
    }
}

impl<K: Copy + Eq> ToolbarMenuState<K> {
    /// Create a toolbar menu state with all menus closed.
    #[must_use]
    pub const fn new() -> Self {
        Self { open: None }
    }

    /// Return the currently open menu key, if any.
    #[must_use]
    pub const fn open(&self) -> Option<K> {
        self.open
    }

    /// Return true when the named menu is currently open.
    #[must_use]
    pub fn is_open(&self, key: K) -> bool {
        self.open == Some(key)
    }

    /// Return true when any menu in this group is currently open.
    #[must_use]
    pub const fn is_any_open(&self) -> bool {
        self.open.is_some()
    }

    /// Toggle `key`, closing any other open menu, and return whether `key` is now open.
    pub fn toggle(&mut self, key: K) -> bool {
        if self.open == Some(key) {
            self.open = None;
            false
        } else {
            self.open = Some(key);
            true
        }
    }

    /// Set the open menu key explicitly.
    pub fn set_open(&mut self, key: Option<K>) {
        self.open = key;
    }

    /// Close any open menu and return true when a menu was open.
    pub fn close(&mut self) -> bool {
        self.open.take().is_some()
    }
}

/// A floating toolbar dropdown menu anchored to its trigger button.
///
/// Wraps [`Menu`] with automatic trigger anchoring and dropdown placement defaults
/// so toolbars do not hand-build `menu-entries` and `popup-anchor-*` stacks.
#[derive(Clone, Debug)]
pub struct ToolbarMenu {
    menu: Menu,
}

impl ToolbarMenu {
    /// Create a floating toolbar menu anchored to `trigger` with dropdown placement.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        trigger: Button,
        entries: Vec<MenuEntry>,
    ) -> Self {
        let anchor = String::from(trigger.name());
        let menu = Menu::new(name, label, trigger, entries)
            .with_popup_anchor(anchor)
            .with_popup_placement(MenuPopupPlacement::Dropdown);
        Self { menu }
    }

    /// Set a stable element identifier for the popup entries container.
    #[must_use]
    pub fn with_popup_id(mut self, id: impl Into<Cow<'static, str>>) -> Self {
        self.menu = self.menu.with_popup_id(id);
        self
    }

    /// Override the element identifier that anchors the floating popup.
    #[must_use]
    pub fn with_popup_anchor(mut self, anchor: impl Into<Cow<'static, str>>) -> Self {
        self.menu = self.menu.with_popup_anchor(anchor);
        self
    }

    /// Override the popup placement preset.
    #[must_use]
    pub fn with_popup_placement(mut self, placement: MenuPopupPlacement) -> Self {
        self.menu = self.menu.with_popup_placement(placement);
        self
    }

    /// Append utility classes to the popup entries container.
    #[must_use]
    pub fn with_popup_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.menu = self.menu.with_popup_classes(classes);
        self
    }

    /// Set the stack spacing attribute on the popup entries container.
    #[must_use]
    pub fn with_popup_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        self.menu = self.menu.with_popup_spacing(spacing);
        self
    }

    /// Append utility classes to the outer menu container.
    #[must_use]
    pub fn with_container_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.menu = self.menu.with_container_classes(classes);
        self
    }

    /// Set the stack spacing attribute on the outer menu container.
    #[must_use]
    pub fn with_container_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        self.menu = self.menu.with_container_spacing(spacing);
        self
    }

    /// Set custom visible content inside the trigger button.
    #[must_use]
    pub fn with_trigger_content(mut self, content: Html) -> Self {
        self.menu = self.menu.with_trigger_content(content);
        self
    }

    /// Override the selected state reported on the trigger button.
    #[must_use]
    pub fn with_trigger_selected(mut self, selected: bool) -> Self {
        self.menu = self.menu.with_trigger_selected(selected);
        self
    }

    /// Enable rich menu rows with the given check mark placement and icons.
    #[must_use]
    pub fn with_rich_items(mut self, check_side: MenuCheckSide, icons: MenuIcons) -> Self {
        self.menu = self
            .menu
            .with_rich_items(true)
            .with_check_side(check_side)
            .with_icons(icons);
        self
    }

    /// Set whether the toolbar menu can open and dispatch commands.
    #[must_use]
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.menu = self.menu.with_enabled(enabled);
        self
    }

    /// Return the underlying [`Menu`] configuration.
    #[must_use]
    pub fn into_menu(self) -> Menu {
        self.menu
    }

    /// Render the trigger button and, when open, the anchored floating popup.
    #[must_use]
    pub fn render(&self, open: bool) -> Html {
        self.menu.render(open)
    }

    /// Render only the anchored floating popup panel.
    #[must_use]
    pub fn render_popup(&self) -> Html {
        self.menu.render_popup()
    }
}

/// Top-level application menu bar that keeps at most one menu open.
#[derive(Clone, Debug)]
pub struct AppMenuBar {
    name: Cow<'static, str>,
    label: HtmlText,
    menus: Vec<Menu>,
    active: Option<usize>,
    enabled: bool,
}

impl AppMenuBar {
    /// Define the menu bar name, its accessible label, and its top-level menus.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        menus: Vec<Menu>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            menus,
            active: None,
            enabled: true,
        }
    }

    /// Set the open top-level menu index when that menu can open.
    #[must_use]
    pub fn with_active(mut self, active: Option<usize>) -> Self {
        self.active = active.filter(|&index| self.can_open(index));
        self
    }

    /// Control whether the menu bar can open menus.
    #[must_use]
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        if !enabled {
            self.active = None;
        }
        self
    }

    /// Return the menu bar element name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Return the accessible label.
    #[must_use]
    pub fn label(&self) -> &HtmlText {
        &self.label
    }

    /// Return the ordered top-level menus.
    #[must_use]
    pub fn menus(&self) -> &[Menu] {
        &self.menus
    }

    /// Return whether the menu bar is enabled.
    #[must_use]
    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Return the index of the open top-level menu, if any.
    #[must_use]
    pub const fn active(&self) -> Option<usize> {
        self.active
    }

    /// Return the name of the open top-level menu, if any.
    #[must_use]
    pub fn active_name(&self) -> Option<&str> {
        self.active
            .and_then(|index| self.menus.get(index))
            .map(Menu::name)
    }

    /// Return whether the top-level menu at `index` is open.
    #[must_use]
    pub fn is_open(&self, index: usize) -> bool {
        self.active == Some(index)
    }

    /// Return whether the top-level menu with `name` is open.
    #[must_use]
    pub fn is_menu_open(&self, name: &str) -> bool {
        self.active_name() == Some(name)
    }

    /// Open the top-level menu at `index` and close any other open menu.
    pub fn open(&mut self, index: usize) -> bool {
        if self.can_open(index) {
            self.active = Some(index);
            true
        } else {
            false
        }
    }

    /// Open the top-level menu with `name` and close any other open menu.
    pub fn open_named(&mut self, name: &str) -> bool {
        let Some(index) = self.menus.iter().position(|menu| menu.name() == name) else {
            return false;
        };
        self.open(index)
    }

    /// Toggle the top-level menu at `index`.
    pub fn toggle(&mut self, index: usize) -> bool {
        if self.active == Some(index) {
            self.active = None;
            false
        } else {
            self.open(index)
        }
    }

    /// Close the open top-level menu without running an item action.
    pub fn close(&mut self) -> bool {
        self.active.take().is_some()
    }

    /// Handle Escape by closing the open top-level menu without running an item action.
    pub fn escape(&mut self) -> bool {
        self.close()
    }

    /// Move right to the next available top-level menu when a menu is open.
    pub fn move_right(&mut self) -> Option<usize> {
        self.step(true)
    }

    /// Move left to the previous available top-level menu when a menu is open.
    pub fn move_left(&mut self) -> Option<usize> {
        self.step(false)
    }

    /// Render the horizontally scrollable window menu bar and its top-level menus.
    #[must_use]
    pub fn render(&self) -> Html {
        let strip_id = format!("{}-strip", self.name);
        let mut strip = Html::view_element(
            "Stack",
            vec![
                ("id".into(), strip_id.into()),
                ("axis".into(), "horizontal".into()),
                ("class".into(), "app-menu-bar-strip".into()),
            ],
            false,
        );
        strip.children.extend(
            self.menus
                .iter()
                .enumerate()
                .map(|(index, menu)| menu.render_app_bar_menu(self.is_open(index), self.enabled)),
        );
        let mut bar = Html::view_element(
            "Scroll",
            vec![
                ("id".into(), self.name.clone().into()),
                ("a11y_label".into(), self.label.clone()),
                ("class".into(), "app-menu-bar".into()),
            ],
            false,
        );
        bar.children.push(strip);
        bar
    }

    fn can_open(&self, index: usize) -> bool {
        self.enabled && self.menus.get(index).is_some_and(Menu::is_available)
    }

    fn step(&mut self, forward: bool) -> Option<usize> {
        let current = self.active?;
        let len = self.menus.len();
        if len == 0 {
            self.active = None;
            return None;
        }
        for offset in 1..=len {
            let candidate = if forward {
                (current + offset) % len
            } else {
                (current + len - (offset % len)) % len
            };
            if self.can_open(candidate) {
                self.active = Some(candidate);
                return Some(candidate);
            }
        }
        self.active = None;
        None
    }
}

#[cfg(all(
    feature = "gpui",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
impl AppMenuBar {
    /// Convert all top-level menus to items for the desktop application's system menu API.
    #[must_use]
    pub fn as_gpui_menus(&self) -> Vec<gpui::Menu> {
        self.menus
            .iter()
            .map(|menu| {
                if self.enabled {
                    build_native_menu(menu)
                } else {
                    build_native_menu(&menu.clone().with_enabled(false))
                }
            })
            .collect()
    }
}
