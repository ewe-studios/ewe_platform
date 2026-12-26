//! Simulated desktop driver for `AppMenuBar` acceptance scenarios.

use foundation_ui::gpui::NativeMenuCommand;
use foundation_ui_native::desktop::{HeadlessDesktop, px, size};
use gpui::{OwnedMenu, OwnedMenuItem};

use super::protocol::{ActiveHeadingStyle, Driver, MenuStructure, MenuSyncState};

pub(super) struct Desktop(HeadlessDesktop);

impl Desktop {
    pub(super) async fn gallery(server: bool) -> Self {
        let mut host = crate::explorer(server).await;
        host.redraw();
        Self(host)
    }

    fn click(&mut self, name: &str) {
        let point = self
            .0
            .named_bounds(name)
            .unwrap_or_else(|| panic!("Find {name}"))
            .center();
        self.0.pointer_click(point);
        self.0.redraw();
    }

    fn has_active_fill(&mut self, name: &str) -> bool {
        let Some(bounds) = self.0.named_bounds(name) else {
            return false;
        };
        let scaled = bounds.scale(self.0.scale_factor());
        self.0.painted_quads().iter().any(|quad| {
            quad.bounds == scaled
                && quad
                    .background
                    .as_solid()
                    .is_some_and(|color| color.a > 0.5)
        })
    }
}

fn find_system_item<'a>(menus: &'a [OwnedMenu], label: &str) -> Option<&'a OwnedMenuItem> {
    fn search<'a>(items: &'a [OwnedMenuItem], label: &str) -> Option<&'a OwnedMenuItem> {
        for item in items {
            match item {
                OwnedMenuItem::Action { name, .. } if name.as_str() == label => return Some(item),
                OwnedMenuItem::Submenu(sub) => {
                    if let Some(found) = search(&sub.items, label) {
                        return Some(found);
                    }
                }
                _ => {}
            }
        }
        None
    }
    menus.iter().find_map(|menu| search(&menu.items, label))
}

fn system_checked(menus: &[OwnedMenu], label: &str) -> bool {
    matches!(
        find_system_item(menus, label),
        Some(OwnedMenuItem::Action { checked: true, .. })
    )
}

fn system_action_ref(menus: &[OwnedMenu], label: &str) -> Option<String> {
    let Some(OwnedMenuItem::Action { action, .. }) = find_system_item(menus, label) else {
        return None;
    };
    (&**action as &dyn std::any::Any)
        .downcast_ref::<NativeMenuCommand>()
        .map(|cmd| cmd.reference().to_owned())
}

impl Driver for Desktop {
    fn focus_components_tab(&mut self) {
        assert!(self.0.focus_named("catalog-components"));
        self.0.redraw();
    }

    fn focused_name(&mut self) -> Option<String> {
        self.0.focused_name()
    }

    fn switch_to_stories(&mut self) {
        assert!(self.0.enter_named("catalog-stories"));
        self.0.redraw();
    }

    fn current_section_title(&mut self) -> Option<String> {
        self.0.named_text("catalog-section-title")
    }

    fn click_heading(&mut self, heading: &str) {
        self.click(&format!("app-menu-{heading}-trigger"));
    }

    fn press_key(&mut self, key: &str) {
        self.0.press_key(key);
        self.0.redraw();
    }

    fn open_submenu(&mut self, submenu: &str) {
        self.click(&format!("app-menu-{submenu}-trigger"));
    }

    fn click_item(&mut self, item: &str) {
        self.click(&format!("app-menu-{item}"));
    }

    fn is_menu_popup_visible(&self, group: &str) -> bool {
        self.0
            .named_bounds(&format!("app-menu-{group}-entries"))
            .is_some()
    }

    fn action_count(&self) -> usize {
        self.0.action_count()
    }

    fn take_link_requests(&self) -> Vec<String> {
        self.0.take_link_requests()
    }

    fn inspect_menu_sync(&mut self) -> MenuSyncState {
        let menus = self.0.system_menus();
        let system_light_checked = system_checked(&menus, "Light");
        let system_dark_checked = system_checked(&menus, "Dark");
        let system_en_checked = system_checked(&menus, "English");
        let system_zh_checked = system_checked(&menus, "简体中文");
        let system_fr_checked = system_checked(&menus, "Français");
        let dark_mode = self.0.is_dark();

        self.click_heading("application");
        self.open_submenu("appearance");
        let window_light_checked = self
            .0
            .selected_flag("app-menu-appearance-light")
            .unwrap_or(false);
        let window_dark_checked = self
            .0
            .selected_flag("app-menu-appearance-dark")
            .unwrap_or(false);
        self.open_submenu("language");
        let window_en_checked = self
            .0
            .selected_flag("app-menu-language-en")
            .unwrap_or(false);
        let window_zh_checked = self
            .0
            .selected_flag("app-menu-language-zh")
            .unwrap_or(false);
        let window_fr_checked = self
            .0
            .selected_flag("app-menu-language-fr")
            .unwrap_or(false);
        self.press_key("escape");

        MenuSyncState {
            window_light_checked,
            window_dark_checked,
            window_en_checked,
            window_zh_checked,
            window_fr_checked,
            system_light_checked,
            system_dark_checked,
            system_en_checked,
            system_zh_checked,
            system_fr_checked,
            dark_mode,
        }
    }

    fn inspect_structure(&mut self) -> MenuStructure {
        let menus = self.0.system_menus();
        let headings = menus.iter().map(|m| m.name.to_string()).collect();
        let documentation_disabled_in_system = matches!(
            find_system_item(&menus, "Documentation"),
            Some(OwnedMenuItem::Action { disabled: true, .. })
        );
        let open_ref = system_action_ref(&menus, "Open...");
        let open_web_ref = system_action_ref(&menus, "Open Website");
        let open_action_matches_open_website = open_ref.is_some() && open_ref == open_web_ref;

        self.click_heading("help");
        let documentation_enabled_in_window = self
            .0
            .named_enabled("app-menu-documentation")
            .unwrap_or(true);
        self.press_key("escape");

        MenuStructure {
            headings,
            documentation_enabled_in_window,
            documentation_disabled_in_system,
            open_action_matches_open_website,
        }
    }

    fn dispatch_disabled_documentation(&mut self) {
        let menus = self.0.system_menus();
        if let Some(OwnedMenuItem::Action { action, .. }) =
            find_system_item(&menus, "Documentation")
        {
            self.0.dispatch_action(action.boxed_clone());
            self.0.redraw();
        }
    }

    fn set_viewport_and_theme(&mut self, width: f32, dark: bool) {
        self.0.resize(size(px(width), px(900.0)));
        self.0.redraw();
        if self.0.is_dark() != dark {
            assert!(self.0.enter_named("catalog-theme"));
            self.0.redraw();
        }
        assert_eq!(self.0.is_dark(), dark);
    }

    fn inspect_edit_vs_application_style(&mut self) -> ActiveHeadingStyle {
        let active_has_fill = self.has_active_fill("app-menu-edit-trigger");
        let idle_has_fill = self.has_active_fill("app-menu-application-trigger");
        let active_expanded = self.is_menu_popup_visible("edit");
        let idle_expanded = self.is_menu_popup_visible("application");
        ActiveHeadingStyle {
            active_has_fill,
            idle_has_fill,
            active_expanded,
            idle_expanded,
        }
    }
}
