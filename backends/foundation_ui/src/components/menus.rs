//! Named menu commands, nested menus, and split buttons.

use alloc::{borrow::Cow, boxed::Box, format, vec, vec::Vec};

use foundation_ui_traits::{Html, HtmlText};

use super::Button;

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
        }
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
        self.button().render(self.enabled)
    }

    /// Render the named command with custom visible content.
    #[must_use]
    pub fn render_with_content(&self, content: Html) -> Html {
        self.button().render_with_content(content, self.enabled)
    }

    fn button(&self) -> Button {
        let classes: Cow<'static, str> = match &self.shortcut {
            Some(shortcut) if !shortcut.is_empty() => {
                format!("menu-item menu-shortcut-{shortcut}").into()
            }
            _ => Cow::Borrowed("menu-item"),
        };
        let mut button = Button::new(self.name.clone(), self.label.clone(), self.action.clone())
            .with_utility_classes(classes)
            .with_value(self.value.clone());
        if let Some(checked) = self.checked {
            button = button.with_selected(checked);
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
    /// A nested menu and its current open state.
    Submenu(Menu, bool),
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
        }
    }

    /// Set custom visible content inside the menu trigger button.
    #[must_use]
    pub fn with_trigger_content(mut self, content: Html) -> Self {
        self.trigger_content = Some(Box::new(content));
        self
    }

    /// Set whether the menu can open and dispatch commands.
    #[must_use]
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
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
            let entries_id = format!("{}-entries", self.name);
            let anchor_class = format!(
                "menu-entries app-menu-popup popup-anchor-{}",
                self.trigger.name()
            );
            let mut entries = Html::view_element(
                "Stack",
                vec![
                    ("id".into(), entries_id.into()),
                    ("class".into(), anchor_class.into()),
                    (
                        "hidden".into(),
                        if expanded { "false" } else { "true" }.into(),
                    ),
                ],
                false,
            );
            entries
                .children
                .extend(self.entries.iter().map(|entry| match entry {
                    MenuEntry::Command(command) => command.render(),
                    MenuEntry::Separator => Html::view_element(
                        "Stack",
                        vec![("class".into(), "menu-separator".into())],
                        false,
                    ),
                    MenuEntry::Submenu(menu, sub_open) => {
                        menu.render_app_bar_submenu(*sub_open, bar_enabled)
                    }
                }));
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
            let entries_id = format!("{}-entries", self.name);
            let anchor_class = format!(
                "menu-entries app-menu-subpopup popup-anchor-{}",
                self.trigger.name()
            );
            let mut entries = Html::view_element(
                "Stack",
                vec![
                    ("id".into(), entries_id.into()),
                    ("class".into(), anchor_class.into()),
                    (
                        "hidden".into(),
                        if expanded { "false" } else { "true" }.into(),
                    ),
                ],
                false,
            );
            entries
                .children
                .extend(self.entries.iter().map(|entry| match entry {
                    MenuEntry::Command(command) => command.render(),
                    MenuEntry::Separator => Html::view_element(
                        "Stack",
                        vec![("class".into(), "menu-separator".into())],
                        false,
                    ),
                    MenuEntry::Submenu(menu, sub_open) => {
                        menu.render_app_bar_submenu(*sub_open, bar_enabled)
                    }
                }));
            view.children.push(entries);
        }
        view
    }

    fn render_entries(&self, open: bool, retain_commands: bool) -> Html {
        let available = self.enabled && !self.entries.is_empty();
        let expanded = open && available;
        let mut view = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("a11y_label".into(), self.label.clone()),
                ("class".into(), "menu".into()),
            ],
            false,
        );
        let trigger = self
            .trigger
            .clone()
            .append_class("menu-trigger")
            .with_selected(expanded);
        view.children.push(match &self.trigger_content {
            Some(content) => trigger.render_with_content((**content).clone(), available),
            None => trigger.render(available),
        });
        if available && (open || retain_commands) {
            let mut entries = Html::view_element(
                "Stack",
                vec![
                    ("class".into(), "menu-entries".into()),
                    ("hidden".into(), if open { "false" } else { "true" }.into()),
                ],
                false,
            );
            entries
                .children
                .extend(self.entries.iter().map(|entry| match entry {
                    MenuEntry::Command(command) => command.render(),
                    MenuEntry::Separator => Html::view_element(
                        "Stack",
                        vec![("class".into(), "menu-separator".into())],
                        false,
                    ),
                    MenuEntry::Submenu(menu, open) => menu.render_entries(*open, retain_commands),
                }));
            view.children.push(entries);
        }
        view
    }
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
        .items(menu.entries.iter().map(|entry| {
            match entry {
                MenuEntry::Separator => gpui::MenuItem::separator(),
                MenuEntry::Submenu(menu, _) => gpui::MenuItem::submenu(build_native_menu(menu)),
                MenuEntry::Command(command) => gpui::MenuItem::action(
                    command.label.to_string(),
                    NativeMenuCommand::new(
                        command.name.to_string(),
                        command.action.to_string(),
                        command.value.to_string(),
                    ),
                )
                .checked(command.checked.unwrap_or(false))
                .disabled(!command.enabled),
            }
        }))
}

/// A primary action and an independent menu trigger.
#[derive(Clone, Debug)]
pub struct DropdownButton {
    name: Cow<'static, str>,
    primary: Button,
    menu: Menu,
    enabled: bool,
}

impl DropdownButton {
    /// Set the split control name and its separately bound actions.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, primary: Button, menu: Menu) -> Self {
        Self {
            name: name.into(),
            primary,
            menu,
            enabled: true,
        }
    }

    /// Set whether either part of the split button can activate.
    #[must_use]
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Render the primary action and the separately controlled menu.
    #[must_use]
    pub fn render(&self, open: bool) -> Html {
        let mut control = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("axis".into(), "horizontal".into()),
                ("class".into(), "dropdown-button".into()),
            ],
            false,
        );
        let menu = if self.enabled {
            self.menu.render(open)
        } else {
            self.menu.clone().with_enabled(false).render(false)
        };
        control
            .children
            .extend([self.primary.render(self.enabled), menu]);
        control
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
        strip
            .children
            .extend(self.menus.iter().enumerate().map(|(index, menu)| {
                menu.render_app_bar_menu(self.is_open(index), self.enabled)
            }));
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
        self.enabled
            && self
                .menus
                .get(index)
                .is_some_and(Menu::is_available)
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
