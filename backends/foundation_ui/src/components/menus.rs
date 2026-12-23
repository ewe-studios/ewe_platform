//! Named menu commands, nested menus, and split buttons.

use alloc::{borrow::Cow, boxed::Box, vec, vec::Vec};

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

    /// Attach signed state for a server-backed command.
    #[must_use]
    pub fn with_action_state(mut self) -> Self {
        self.attach_state = true;
        self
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
        let mut button = Button::new(self.name.clone(), self.label.clone(), self.action.clone())
            .with_utility_classes("menu-item")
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

    /// Render the trigger and show the available entries when the menu is open.
    #[must_use]
    pub fn render(&self, open: bool) -> Html {
        self.render_entries(open, false)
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
