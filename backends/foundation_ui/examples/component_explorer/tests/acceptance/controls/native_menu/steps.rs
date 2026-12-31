//! Provide Given, When, and Then steps for `NativeMenu` acceptance tests.

use super::protocol::{MenuItemView, MenuPopupView, NativeMenuDriver, Page};

pub(super) struct Steps<D> {
    driver: D,
    before: Page,
    now: Page,
    links: Vec<String>,
    keyboard_accepted: Option<bool>,
    intermediate: Page,
}

impl<D: NativeMenuDriver> Steps<D> {
    pub(super) fn new(driver: D) -> Self {
        Self {
            driver,
            before: Page::default(),
            now: Page::default(),
            links: Vec::new(),
            keyboard_accepted: None,
            intermediate: Page::default(),
        }
    }

    fn snapshot(&mut self) {
        self.now = self.driver.read();
    }

    fn labels(popup: &MenuPopupView) -> Vec<&str> {
        popup.rows.iter().map(|r| r.label.as_str()).collect()
    }

    fn row<'a>(popup: &'a MenuPopupView, label: &str) -> &'a MenuItemView {
        popup
            .rows
            .iter()
            .find(|r| r.label == label)
            .unwrap_or_else(|| panic!("Missing {label} in {:?}", Self::labels(popup)))
    }

    // ---- Given steps ----

    pub(super) fn given_component_gallery_open(&mut self) {
        self.before = self.driver.read();
    }

    pub(super) fn given_native_menu_open(&mut self) {
        self.driver.open_native_menu();
        self.before = self.driver.read();
    }

    pub(super) fn given_builder_menu_open(&mut self) {
        self.driver.open_native_menu();
        self.driver.right_click("nm-builder-trigger");
        self.before = self.driver.read();
    }

    pub(super) fn given_open_recent_expanded(&mut self) {
        self.driver.open_native_menu();
        self.driver.right_click("nm-builder-trigger");
        self.driver.hover("nm-item-open-recent");
        self.before = self.driver.read();
    }

    pub(super) fn given_dropdown_menu_open(&mut self) {
        self.driver.open_native_menu();
        self.driver.left_click("nm-dropdown-trigger");
        self.before = self.driver.read();
    }

    pub(super) fn given_dropdown_menu_open_with_word_wrap_clear(&mut self) {
        self.driver.open_native_menu();
        self.driver.right_click("nm-builder-trigger");
        self.driver.left_click("nm-item-word-wrap");
        self.driver.left_click("nm-dropdown-trigger");
        self.before = self.driver.read();
    }

    pub(super) fn given_sidebar_search_contains(&mut self, query: &str) {
        self.driver.open_native_menu();
        self.driver.search_sidebar(query);
        self.before = self.driver.read();
    }

    // ---- When steps ----

    pub(super) fn when_open_native_menu(&mut self) {
        self.driver.open_native_menu();
        self.snapshot();
    }

    pub(super) fn when_left_click(&mut self, id: &str) {
        self.driver.left_click(id);
        self.snapshot();
    }

    pub(super) fn when_right_click(&mut self, id: &str) {
        self.driver.right_click(id);
        self.snapshot();
    }

    pub(super) fn when_hover(&mut self, id: &str) {
        self.driver.hover(id);
        self.snapshot();
    }

    pub(super) fn when_choose_word_wrap_and_reopen_builder(&mut self) {
        self.driver.left_click("nm-item-word-wrap");
        self.links.extend(self.driver.take_link_requests());
        self.intermediate = self.driver.read();
        self.driver.right_click("nm-builder-trigger");
        self.snapshot();
    }

    pub(super) fn when_clear_in_builder_and_inspect_dropdown(&mut self) {
        self.driver.left_click("nm-item-word-wrap");
        self.links.extend(self.driver.take_link_requests());
        self.intermediate = self.driver.read();
        self.driver.left_click("nm-dropdown-trigger");
        self.snapshot();
    }

    pub(super) fn when_enable_in_dropdown_and_inspect_builder(&mut self) {
        self.driver.left_click("nm-item-word-wrap");
        self.links.extend(self.driver.take_link_requests());
        self.intermediate = self.driver.read();
        self.driver.right_click("nm-builder-trigger");
        self.snapshot();
    }

    pub(super) fn when_open_edit_expand_share_and_choose_email(&mut self) {
        self.driver.right_click("nm-items-trigger");
        self.intermediate = self.driver.read();
        self.driver.hover("nm-item-share");
        self.before = self.driver.read();
        self.driver.left_click("nm-item-email");
        self.links.extend(self.driver.take_link_requests());
        self.snapshot();
    }

    pub(super) fn when_open_menu_dismiss_and_inspect_builder(&mut self) {
        self.driver.left_click("nm-dropdown-trigger");
        self.intermediate = self.driver.read();
        self.driver.press_escape();
        self.links.extend(self.driver.take_link_requests());
        self.before = self.driver.read();
        self.driver.right_click("nm-builder-trigger");
        self.snapshot();
    }

    pub(super) fn when_choose_github(&mut self) {
        self.driver.left_click("nm-item-github");
        self.links.extend(self.driver.take_link_requests());
        self.snapshot();
    }

    pub(super) fn when_reject_disabled_from_keyboard_then_pointer(&mut self) {
        let accepted = self
            .driver
            .request_keyboard_activation("nm-item-disabled-item");
        self.keyboard_accepted = Some(accepted);
        self.intermediate = self.driver.read();
        self.links.extend(self.driver.take_link_requests());
        self.driver.try_click("nm-item-disabled-item");
        self.links.extend(self.driver.take_link_requests());
        self.snapshot();
    }

    pub(super) fn when_choose_native_menu_from_sidebar(&mut self) {
        self.driver.choose_native_menu_from_sidebar();
        self.snapshot();
    }

    pub(super) fn when_read_page(&mut self) {
        self.snapshot();
    }

    // ---- Then steps ----

    pub(super) fn then_closed_gallery_layout_matches_kit(&self) {
        assert_eq!(self.now.title, "NativeMenu");
        assert_eq!(self.now.builder_trigger_text, "Right-click here");
        assert_eq!(self.now.items_trigger_text, "Right-click here");
        assert_eq!(self.now.dropdown_trigger_text, "Open Menu");
        assert!(self.now.builder_trigger_bounds.width >= 500.0);
        assert!(self.now.builder_trigger_bounds.height >= 90.0);
        assert!(self.now.builder_trigger_bounds.right > self.now.builder_trigger_bounds.left);
        assert!(self.now.items_trigger_bounds.width >= 500.0);
        assert!(self.now.items_trigger_bounds.height >= 90.0);
        assert!(self
            .now
            .visible_texts
            .iter()
            .any(|text| text == "Builder API"));
        assert!(self.now.popups.is_empty(), "All menus must start closed");
    }

    pub(super) fn then_menu_stays_closed_and_panel_visible(&self) {
        assert!(
            self.now.popups.is_empty(),
            "Primary click must not open context menu"
        );
        assert_eq!(self.now.title, "NativeMenu");
    }

    pub(super) fn then_builder_menu_matches_kit_with_word_wrap_checked(&self) {
        assert_eq!(self.now.popups.len(), 1);
        let menu = &self.now.popups[0];
        if let Some([px, py]) = self.now.last_right_click {
            assert!((menu.bounds.left - px).abs() <= 8.0);
            assert!((menu.bounds.top - py).abs() <= 8.0);
        }
        assert_eq!(
            Self::labels(menu),
            [
                "Cut",
                "Copy",
                "Paste",
                "|",
                "Github",
                "Inbox",
                "Search (SVG bytes)",
                "|",
                "Disabled item",
                "Word Wrap",
                "|",
                "Open Recent",
                "|",
                "Select All",
            ]
        );
        assert_eq!(Self::row(menu, "Github").icon, "github.svg");
        assert_eq!(Self::row(menu, "Inbox").icon, "inbox.svg");
        assert_eq!(Self::row(menu, "Search (SVG bytes)").icon, "search.svg");
        assert_eq!(Self::row(menu, "Word Wrap").id, "nm-item-word-wrap");
        assert!(Self::row(menu, "Word Wrap").checked);
        assert!(!Self::row(menu, "Disabled item").enabled);
        assert_eq!(Self::row(menu, "Open Recent").arrow, "chevron-right.svg");
    }

    pub(super) fn then_word_wrap_cleared_without_report(&self) {
        assert!(
            self.intermediate.popups.is_empty(),
            "Menu must close after choosing Word Wrap"
        );
        assert!(self.links.is_empty(), "Word Wrap must open no link");
        assert_eq!(self.now.popups.len(), 1);
        assert!(!Self::row(&self.now.popups[0], "Word Wrap").checked);
    }

    pub(super) fn then_more_contains_project_c_and_d(&self) {
        assert_eq!(self.now.popups.len(), 3);
        assert_eq!(
            Self::labels(&self.now.popups[2]),
            ["project-c", "project-d"]
        );
        assert_eq!(
            Self::labels(&self.now.popups[0]).last().copied(),
            Some("Select All")
        );
    }

    pub(super) fn then_edit_menu_share_and_email_close_without_report(&self) {
        let edit = &self.intermediate.popups[0];
        assert_eq!(Self::labels(edit), ["Copy", "Paste", "|", "Share"]);
        for row in &edit.rows {
            assert_eq!(row.icon, "");
            assert!(!row.checked);
        }
        assert_eq!(
            self.intermediate.popups.len(),
            1,
            "Share submenu starts closed"
        );

        assert_eq!(self.before.popups.len(), 2);
        assert_eq!(Self::labels(&self.before.popups[1]), ["Email", "Message"]);

        assert!(self.now.popups.is_empty(), "Both menu levels must close");
        assert_eq!(self.links, Vec::<String>::new());
    }

    pub(super) fn then_dropdown_opens_dismisses_and_preserves_word_wrap(&self) {
        let opened = &self.intermediate.popups[0];
        assert!((opened.bounds.left - self.intermediate.dropdown_trigger_bounds.left).abs() <= 2.0);
        assert!(opened.bounds.top > self.intermediate.dropdown_trigger_bounds.bottom);
        assert!(Self::row(opened, "Word Wrap").checked);

        assert!(self.before.popups.is_empty(), "Escape must close Dropdown");
        assert_eq!(self.links, Vec::<String>::new());
        assert_eq!(self.before.title, "NativeMenu");

        assert!(Self::row(&self.now.popups[0], "Word Wrap").checked);
    }

    pub(super) fn then_headings_and_descriptions_match_kit(&self) {
        assert_eq!(
            self.now.description,
            "A menu rendered by the operating system. Unlike `PopupMenu`, it is drawn by the OS and can extend beyond the window bounds — useful for small windows."
        );
        assert_eq!(self.now.builder_heading, "Builder API");
        assert_eq!(
            self.now.builder_description,
            "Supports disabled items, checked states, and submenus."
        );
        assert_eq!(self.now.items_heading, "Menu Items");
        assert_eq!(
            self.now.items_description,
            "Existing GPUI menu definitions can be reused directly."
        );
        assert_eq!(self.now.dropdown_heading, "Dropdown");
        assert_eq!(
            self.now.dropdown_description,
            "A native menu can open from any anchored control."
        );
    }

    pub(super) fn then_dropdown_shows_word_wrap_clear(&self) {
        assert_eq!(self.intermediate.popups.len(), 0);
        assert_eq!(self.links, Vec::<String>::new());
        assert_eq!(self.now.popups.len(), 1);
        assert!(!Self::row(&self.now.popups[0], "Word Wrap").checked);
    }

    pub(super) fn then_builder_shows_word_wrap_checked(&self) {
        assert_eq!(self.intermediate.popups.len(), 0);
        assert_eq!(self.links, Vec::<String>::new());
        assert_eq!(self.now.popups.len(), 1);
        assert!(Self::row(&self.now.popups[0], "Word Wrap").checked);
    }

    pub(super) fn then_open_recent_shows_projects_and_more(&self) {
        assert_eq!(self.now.popups.len(), 2);
        assert_eq!(
            Self::labels(&self.now.popups[1]),
            ["project-a", "project-b", "|", "More"]
        );
        assert_eq!(
            Self::labels(&self.now.popups[0]).last().copied(),
            Some("Select All")
        );
    }

    pub(super) fn then_github_closes_and_requests_link_once(&self) {
        assert_eq!(self.now.popups.len(), 0);
        assert_eq!(self.links, vec!["https://github.com"]);
    }

    pub(super) fn then_disabled_item_rejected_from_keyboard_and_pointer(&self) {
        assert_eq!(self.keyboard_accepted, Some(false));
        assert_eq!(self.intermediate.popups.len(), 1);
        assert!(!Self::row(&self.intermediate.popups[0], "Disabled item").enabled);
        assert!(Self::row(&self.intermediate.popups[0], "Word Wrap").checked);

        assert_eq!(self.now.popups.len(), 1);
        assert!(!Self::row(&self.now.popups[0], "Disabled item").enabled);
        assert!(Self::row(&self.now.popups[0], "Word Wrap").checked);
        assert_eq!(self.links, Vec::<String>::new());
    }

    pub(super) fn then_exact_native_menu_title_is_open(&self) {
        assert_eq!(self.now.sidebar_highlighted, Some(true));
        assert_eq!(self.now.title, "NativeMenu");
        assert_eq!(self.now.status, "NativeMenu");
        assert_eq!(self.now.sidebar_search, "menu");
        assert_eq!(self.now.dropdown_trigger_text, "Open Menu");
    }
}
