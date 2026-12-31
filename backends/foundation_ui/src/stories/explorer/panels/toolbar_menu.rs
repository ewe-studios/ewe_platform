//! Thin shared helpers for Explorer story toolbar dropdown menus.

use std::borrow::Cow;

use foundation_ui_runtime::view::template_types::Html;

use crate::components::{
    menus::{MenuCheckSide, MenuCommand, MenuEntry, MenuIcons, ToolbarMenu},
    Button,
};

/// Asset root path for Explorer menu check and chevron icons.
pub(super) const EXPLORER_MEDIA_ROOT: &str = "/explorer-media";

/// Return the standard Explorer menu icon set.
pub(super) fn menu_icons() -> MenuIcons {
    MenuIcons::from_root(EXPLORER_MEDIA_ROOT)
}

/// Build a menu command that attaches server action state when `SERVER` is true.
pub(super) fn command<const SERVER: bool>(
    id: impl Into<Cow<'static, str>>,
    label: impl Into<Cow<'static, str>>,
    action: impl Into<Cow<'static, str>>,
    value: impl Into<Cow<'static, str>>,
    checked: bool,
) -> MenuCommand {
    let cmd = MenuCommand::new(id, label.into(), action, value).with_checked(checked);
    if SERVER {
        cmd.with_action_state()
    } else {
        cmd
    }
}

/// Build a rich floating toolbar menu with left check marks and Explorer icons.
pub(super) fn rich_menu(
    name: impl Into<Cow<'static, str>>,
    label: impl Into<Cow<'static, str>>,
    trigger: Button,
    popup_id: impl Into<Cow<'static, str>>,
    popup_classes: impl Into<Cow<'static, str>>,
    entries: Vec<MenuEntry>,
) -> ToolbarMenu {
    ToolbarMenu::new(name, label.into(), trigger, entries)
        .with_popup_id(popup_id)
        .with_popup_classes(popup_classes)
        .with_rich_items(MenuCheckSide::Left, menu_icons())
}

/// Build a standard alert-styled floating toolbar menu for Size or Options choices.
pub(super) fn alert_menu(
    name: impl Into<Cow<'static, str>>,
    label: impl Into<Cow<'static, str>>,
    trigger: Button,
    popup_id: impl Into<Cow<'static, str>>,
    entries: Vec<MenuEntry>,
) -> ToolbarMenu {
    ToolbarMenu::new(name, label.into(), trigger, entries)
        .with_popup_id(popup_id)
        .with_popup_classes("kit-alert-menu")
}

/// Wrap toolbar menu controls in the standard horizontal Explorer toolbar row.
pub(super) fn toolbar_row(children: Vec<Html>) -> Html {
    foundation_ui_runtime::html! {
        <Stack class="example-toolbar" axis="horizontal">{children}</Stack>
    }
}
