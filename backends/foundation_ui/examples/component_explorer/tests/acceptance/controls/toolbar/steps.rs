//! Provide Given, When, and Then steps for Toolbar (Story 24) and `ToolbarGroup` (Story 25).

use super::protocol::{Arrow, Page, ToolbarDriver, ToolbarSize};

pub(super) struct Steps<D> {
    driver: D,
    before: Page,
    now: Page,
    visited_focus: Vec<Option<String>>,
    size_menu_snapshot: Page,
    small_snapshot: Page,
    restored_snapshot: Page,
    after_re_enable_market: Page,
    dark_wide: Page,
    dark_narrow: Page,
    light_narrow: Page,
}

impl<D: ToolbarDriver> Steps<D> {
    pub(super) fn new(driver: D) -> Self {
        Self {
            driver,
            before: Page::default(),
            now: Page::default(),
            visited_focus: Vec::new(),
            size_menu_snapshot: Page::default(),
            small_snapshot: Page::default(),
            restored_snapshot: Page::default(),
            after_re_enable_market: Page::default(),
            dark_wide: Page::default(),
            dark_narrow: Page::default(),
            light_narrow: Page::default(),
        }
    }

    fn snapshot(&mut self) {
        self.now = self.driver.read();
    }

    fn setup_populated_values(&mut self) {
        // Choose Georgia
        self.driver.click("toolbar-font-trigger");
        self.driver.click("toolbar-font-georgia");
        // Choose Hong Kong
        self.driver.click("toolbar-market-trigger");
        self.driver.click("toolbar-market-hk");
        // Filter and confirm Filled
        self.driver.click("toolbar-order-status-trigger");
        self.driver.type_into("toolbar-order-status-query", "fill");
        self.driver.press_enter();
        // Type AAPL into Search
        self.driver.type_into("toolbar-search", "AAPL");
    }

    // ---- Given steps ----

    pub(super) fn given_component_gallery_open(&mut self) {
        self.before = self.driver.read();
    }

    pub(super) fn given_toolbar_open(&mut self) {
        self.driver.open_toolbar();
        self.before = self.driver.read();
    }

    pub(super) fn given_new_has_focus(&mut self) {
        self.driver.open_toolbar();
        self.driver.focus("toolbar-new");
        self.before = self.driver.read();
    }

    pub(super) fn given_formatting_controls_are_clear(&mut self) {
        self.driver.open_toolbar();
        self.driver.click("toolbar-bold");
        self.before = self.driver.read();
    }

    pub(super) fn given_bold_and_italic_are_pressed(&mut self) {
        self.driver.open_toolbar();
        self.driver.click("toolbar-italic");
        self.before = self.driver.read();
    }

    pub(super) fn given_font_menu_is_open(&mut self) {
        self.driver.open_toolbar();
        self.driver.click("toolbar-font-trigger");
        self.before = self.driver.read();
    }

    pub(super) fn given_market_selector_is_open(&mut self) {
        self.driver.open_toolbar();
        self.driver.click("toolbar-market-trigger");
        self.before = self.driver.read();
    }

    pub(super) fn given_order_search_is_open(&mut self) {
        self.driver.open_toolbar();
        self.driver.click("toolbar-order-status-trigger");
        self.before = self.driver.read();
    }

    pub(super) fn given_filtered_order_option_is_active(&mut self) {
        self.driver.open_toolbar();
        self.driver.click("toolbar-order-status-trigger");
        self.driver.type_into("toolbar-order-status-query", "fill");
        self.before = self.driver.read();
    }

    pub(super) fn given_medium_with_populated_values(&mut self) {
        self.driver.open_toolbar();
        self.setup_populated_values();
        self.before = self.driver.read();
    }

    pub(super) fn given_disabled_with_populated_values(&mut self) {
        self.driver.open_toolbar();
        self.setup_populated_values();
        self.driver.open_size_menu();
        self.driver.toggle_disabled();
        self.before = self.driver.read();
    }

    pub(super) fn given_hong_kong_and_filled_selected(&mut self) {
        self.driver.open_toolbar();
        self.driver.click("toolbar-market-trigger");
        self.driver.click("toolbar-market-hk");
        self.driver.click("toolbar-order-status-trigger");
        self.driver.type_into("toolbar-order-status-query", "fill");
        self.driver.press_enter();
        self.before = self.driver.read();
    }

    pub(super) fn given_sidebar_search_contains(&mut self, query: &str) {
        self.driver.open_toolbar();
        self.driver.search_sidebar(query);
        self.before = self.driver.read();
    }

    pub(super) fn given_bold_active_and_georgia_selected(&mut self) {
        self.driver.open_toolbar();
        self.driver.click("toolbar-font-trigger");
        self.driver.click("toolbar-font-georgia");
        self.before = self.driver.read();
    }

    // ---- When steps ----

    pub(super) fn when_open_toolbar(&mut self) {
        self.driver.open_toolbar();
        // Exercise no-op commands to verify they leave all values unchanged.
        for id in [
            "toolbar-new",
            "toolbar-save",
            "toolbar-undo",
            "toolbar-redo",
            "toolbar-refresh",
            "toolbar-configure-columns",
        ] {
            self.driver.click(id);
        }
        self.snapshot();
    }

    pub(super) fn when_move_arrow_across_row(&mut self, arrow: Arrow) {
        self.visited_focus.clear();
        for _ in 0..8 {
            self.driver.press_arrow(arrow);
            let page = self.driver.read();
            self.visited_focus.push(page.focused.clone());
            self.now = page;
        }
    }

    pub(super) fn when_toggle(&mut self, id: &str) {
        self.driver.click(id);
        self.snapshot();
    }

    pub(super) fn when_choose_font(&mut self, id: &str) {
        self.driver.click(id);
        self.snapshot();
    }

    pub(super) fn when_choose_market(&mut self, id: &str) {
        self.driver.click(id);
        self.snapshot();
    }

    pub(super) fn when_open_market(&mut self) {
        self.driver.click("toolbar-market-trigger");
        self.snapshot();
    }

    pub(super) fn when_search_order_status(&mut self, query: &str) {
        self.driver.type_into("toolbar-order-status-query", query);
        self.snapshot();
    }

    pub(super) fn when_confirm_with_enter(&mut self) {
        self.driver.press_enter();
        self.snapshot();
    }

    pub(super) fn when_choose_xsmall_and_follow_up_sizes(&mut self) {
        self.driver.open_size_menu();
        self.size_menu_snapshot = self.driver.read();
        self.driver.choose_size(ToolbarSize::XSmall);
        self.driver.open_size_menu();
        self.now = self.driver.read();

        // Follow-up check: Small, then restore Medium.
        self.driver.choose_size(ToolbarSize::Small);
        self.driver.open_size_menu();
        self.small_snapshot = self.driver.read();

        self.driver.choose_size(ToolbarSize::Medium);
        self.restored_snapshot = self.driver.read();
    }

    pub(super) fn when_try_disabled_interactions_and_re_enable(&mut self) {
        self.driver.try_click("toolbar-market-trigger");
        self.driver.try_click("toolbar-font-trigger");
        self.driver.try_click("toolbar-order-status-trigger");
        self.driver.try_click("toolbar-bold");
        self.driver.try_click("toolbar-italic");
        self.driver.try_click("toolbar-underline");
        self.driver.try_type_into("toolbar-search", "MSFT");
        self.snapshot();

        // Follow-up check: clear Disabled and open Market to confirm original order.
        self.driver.open_size_menu();
        self.driver.toggle_disabled();
        self.driver.click("toolbar-market-trigger");
        self.after_re_enable_market = self.driver.read();
    }

    pub(super) fn when_read_page(&mut self) {
        self.snapshot();
    }

    pub(super) fn when_type_toolbar_search(&mut self, query: &str) {
        self.driver.type_into("toolbar-search", query);
        self.snapshot();
    }

    pub(super) fn when_choose_toolbar_from_sidebar(&mut self) {
        self.driver.choose_toolbar_from_sidebar();
        self.snapshot();
    }

    pub(super) fn when_inspect_group_boundaries_across_themes_and_widths(&mut self) {
        self.snapshot();
        self.driver.resize(820.0, 1399.0);
        self.light_narrow = self.driver.read();
        self.driver.resize(1141.0, 1399.0);
        self.driver.toggle_dark_theme();
        self.dark_wide = self.driver.read();
        self.driver.resize(820.0, 1399.0);
        self.dark_narrow = self.driver.read();
    }

    // ---- Then steps ----

    pub(super) fn then_default_and_mixed_rows_match_kit(&self) {
        assert!(self.now.new_cmd.present, "New command must be visible");
        assert!(self.now.save_cmd.present, "Save command must be visible");
        assert!(self.now.undo_cmd.present, "Undo command must be visible");
        assert!(self.now.redo_cmd.present, "Redo command must be visible");
        assert!(self.now.bold.present, "Bold toggle must be visible");
        assert!(self.now.italic.present, "Italic toggle must be visible");
        assert!(
            self.now.underline.present,
            "Underline toggle must be visible"
        );

        // Distinct icons for each command.
        assert_eq!(
            self.now.new_icon.as_deref(),
            Some("/explorer-media/plus.svg")
        );
        assert_eq!(
            self.now.save_icon.as_deref(),
            Some("/explorer-media/save.svg")
        );
        assert_eq!(
            self.now.undo_icon.as_deref(),
            Some("/explorer-media/undo-2.svg")
        );
        assert_eq!(
            self.now.redo_icon.as_deref(),
            Some("/explorer-media/redo-2.svg")
        );
        assert_eq!(
            self.now.search_icon.as_deref(),
            Some("/explorer-media/search.svg")
        );
        assert_eq!(
            self.now.refresh_icon.as_deref(),
            Some("/explorer-media/rotate-cw.svg")
        );
        assert_eq!(
            self.now.configure_icon.as_deref(),
            Some("/explorer-media/settings-2.svg")
        );

        // Three vertical dividers in Default row, none in Mixed controls, no visible group captions.
        assert_eq!(
            self.now.dividers.len(),
            3,
            "Expected three vertical dividers"
        );
        for divider in &self.now.dividers {
            assert!(
                (divider.bounds.width - 1.0).abs() <= 0.5,
                "Divider width should be 1px, got {}",
                divider.bounds.width
            );
            assert!(
                (divider.bounds.height - 20.0).abs() <= 0.5,
                "Divider height should be 20px, got {}",
                divider.bounds.height
            );
        }
        assert_eq!(
            self.now.mixed_dividers, 0,
            "Mixed controls must have no dividers"
        );
        for hidden_name in ["Document", "History", "Formatting", "Bold on", "Bold off"] {
            assert!(
                !self
                    .now
                    .default_visible_texts
                    .iter()
                    .any(|t| t == hidden_name),
                "Group name or status line {hidden_name:?} must not be visible"
            );
        }

        // Mixed controls row follows below Default row.
        assert!(
            self.now.mixed_bar.bounds.top > self.now.default_bar.bounds.bottom,
            "Mixed controls must appear in a separate row below Default"
        );
        assert!(self.now.search_input.present, "Search must be present");
        assert_eq!(self.now.market_label, "All markets");
        assert!(
            self.now.order_trigger.present,
            "Order status must be present"
        );
        assert!(self.now.refresh_cmd.present, "Refresh must be present");
        assert!(
            self.now.configure_cmd.present,
            "Configure columns must be present"
        );

        // No-op commands leave default values unchanged.
        assert_eq!(self.now.bold.checked, Some(true));
        assert_eq!(self.now.italic.checked, Some(false));
        assert_eq!(self.now.underline.checked, Some(false));
        assert_eq!(self.now.font_label, "Inter");
        assert_eq!(self.now.market_label, "All markets");
        assert_eq!(self.now.order_label, "Order status");
    }

    pub(super) fn then_right_arrows_visited_all_controls_without_activation(&self) {
        let expected: Vec<Option<String>> = [
            "toolbar-save",
            "toolbar-undo",
            "toolbar-redo",
            "toolbar-bold",
            "toolbar-italic",
            "toolbar-underline",
            "toolbar-font-trigger",
            "toolbar-new",
        ]
        .into_iter()
        .map(|s| Some(s.to_owned()))
        .collect();
        assert_eq!(self.visited_focus, expected);
        assert_eq!(self.now.bold.checked, self.before.bold.checked);
        assert_eq!(self.now.italic.checked, self.before.italic.checked);
        assert_eq!(self.now.underline.checked, self.before.underline.checked);
        assert!(
            !self.now.font_menu_open,
            "Arrow navigation must not open Font"
        );
    }

    pub(super) fn then_left_arrows_visited_all_controls_without_activation(&self) {
        let expected: Vec<Option<String>> = [
            "toolbar-font-trigger",
            "toolbar-underline",
            "toolbar-italic",
            "toolbar-bold",
            "toolbar-redo",
            "toolbar-undo",
            "toolbar-save",
            "toolbar-new",
        ]
        .into_iter()
        .map(|s| Some(s.to_owned()))
        .collect();
        assert_eq!(self.visited_focus, expected);
        assert_eq!(self.now.bold.checked, self.before.bold.checked);
        assert_eq!(self.now.italic.checked, self.before.italic.checked);
        assert_eq!(self.now.underline.checked, self.before.underline.checked);
        assert!(
            !self.now.font_menu_open,
            "Arrow navigation must not open Font"
        );
    }

    pub(super) fn then_only_bold_is_pressed_and_font_stays_inter(&self) {
        assert_eq!(self.before.bold.checked, Some(false));
        assert_eq!(self.now.bold.checked, Some(true));
        assert_eq!(self.now.italic.checked, Some(false));
        assert_eq!(self.now.underline.checked, Some(false));
        assert_eq!(self.now.font_label, "Inter");
    }

    pub(super) fn then_georgia_replaces_inter_and_menu_closes(&self) {
        let choices: Vec<&str> = self
            .before
            .font_options
            .iter()
            .map(|(_, label)| label.as_str())
            .collect();
        assert_eq!(choices, vec!["Inter", "SF Pro", "Helvetica", "Georgia"]);
        assert!(
            !self.now.font_menu_open,
            "Font menu must close after choice"
        );
        assert_eq!(self.now.font_label, "Georgia");
        assert_eq!(self.now.font_picker.value.as_deref(), Some("georgia"));
    }

    pub(super) fn then_market_is_hong_kong_and_other_controls_stay_unchanged(&self) {
        assert_eq!(self.now.market_label, "Hong Kong");
        assert_eq!(self.now.market_picker.value.as_deref(), Some("hk"));
        assert!(!self.now.market_menu_open);
        assert_eq!(self.now.bold.checked, Some(true));
        assert_eq!(self.now.order_label, "Order status");
        assert_eq!(self.now.order_picker.value, None);
    }

    pub(super) fn then_order_search_shows_only_filled(&self) {
        let initial: Vec<&str> = self
            .before
            .order_options
            .iter()
            .map(|(_, label)| label.as_str())
            .collect();
        assert_eq!(initial, vec!["Open", "In progress", "Filled", "Cancelled"]);
        let filtered: Vec<&str> = self
            .now
            .order_options
            .iter()
            .map(|(_, label)| label.as_str())
            .collect();
        assert_eq!(filtered, vec!["Filled"]);
    }

    pub(super) fn then_filled_confirmed_and_market_unchanged(&self) {
        assert!(!self.now.order_menu_open, "Order status popup must close");
        assert_eq!(self.now.order_label, "Filled");
        assert_eq!(self.now.order_picker.value.as_deref(), Some("filled"));
        assert_eq!(self.now.market_label, "All markets");
    }

    pub(super) fn then_xsmall_shrinks_rows_and_preserves_values_with_follow_ups(&self) {
        // Verify menu item order: XSmall, Small, Medium, divider, Disabled.
        let ids: Vec<&str> = self
            .size_menu_snapshot
            .size_menu_items
            .iter()
            .map(|(id, _)| id.as_str())
            .collect();
        assert_eq!(
            ids,
            vec![
                "toolbar-size-xsmall",
                "toolbar-size-small",
                "toolbar-size-medium",
                "toolbar-option-disabled",
            ]
        );
        assert!(self.size_menu_snapshot.size_menu_has_divider);

        // XSmall shrinks rows and triggers and preserves values.
        assert_eq!(self.now.size_trigger.text, "Size: XSmall");
        assert!(
            self.now.default_bar.bounds.height < self.before.default_bar.bounds.height,
            "Default bar must shrink at XSmall"
        );
        assert!(
            self.now.mixed_bar.bounds.height < self.before.mixed_bar.bounds.height,
            "Mixed bar must shrink at XSmall"
        );
        assert!(
            self.now.font_trigger.bounds.height < self.before.font_trigger.bounds.height,
            "Font trigger must shrink at XSmall"
        );
        assert_eq!(self.now.font_label, "Georgia");
        assert_eq!(self.now.market_label, "Hong Kong");
        assert_eq!(self.now.order_label, "Filled");
        assert_eq!(self.now.search_input.value.as_deref(), Some("AAPL"));

        // Only XSmall checked, Disabled clear.
        for (id, face) in &self.now.size_menu_items {
            let expected = id == "toolbar-size-xsmall";
            assert_eq!(
                face.selected,
                Some(expected),
                "Expected selected={expected} for {id} at XSmall"
            );
        }

        // Follow-up: Small label and mark.
        assert_eq!(self.small_snapshot.size_trigger.text, "Size: Small");
        for (id, face) in &self.small_snapshot.size_menu_items {
            let expected = id == "toolbar-size-small";
            assert_eq!(
                face.selected,
                Some(expected),
                "Expected selected={expected} for {id} at Small"
            );
        }

        // Follow-up: Restored Medium matches original heights and values.
        assert_eq!(self.restored_snapshot.size_trigger.text, "Size: Medium");
        assert!(
            (self.restored_snapshot.default_bar.bounds.height
                - self.before.default_bar.bounds.height)
                .abs()
                <= 0.5
        );
        assert!(
            (self.restored_snapshot.mixed_bar.bounds.height - self.before.mixed_bar.bounds.height)
                .abs()
                <= 0.5
        );
        assert_eq!(self.restored_snapshot.font_label, "Georgia");
        assert_eq!(self.restored_snapshot.market_label, "Hong Kong");
        assert_eq!(self.restored_snapshot.order_label, "Filled");
        assert_eq!(
            self.restored_snapshot.search_input.value.as_deref(),
            Some("AAPL")
        );
    }

    pub(super) fn then_disabled_rejects_all_changes_and_re_enable_restores_market(&self) {
        assert!(!self.now.market_menu_open);
        assert!(!self.now.font_menu_open);
        assert!(!self.now.order_menu_open);
        assert_eq!(self.now.font_label, "Georgia");
        assert_eq!(self.now.market_label, "Hong Kong");
        assert_eq!(self.now.order_label, "Filled");
        assert_eq!(self.now.search_input.value.as_deref(), Some("AAPL"));
        assert_eq!(self.now.bold.checked, Some(true));
        assert_eq!(self.now.italic.checked, Some(false));
        assert_eq!(self.now.underline.checked, Some(false));

        // Follow-up: after clearing Disabled, Market opens with all 4 choices in original order.
        assert!(self.after_re_enable_market.market_menu_open);
        let choices: Vec<&str> = self
            .after_re_enable_market
            .market_options
            .iter()
            .map(|(_, label)| label.as_str())
            .collect();
        assert_eq!(
            choices,
            vec!["All markets", "US market", "Hong Kong", "Singapore"]
        );
    }

    pub(super) fn then_headings_and_descriptions_match_kit(&self) {
        assert_eq!(
            self.now.description,
            "Groups commands and controls into one keyboard-navigable row."
        );
        assert_eq!(self.now.default_heading, "Default");
        assert_eq!(
            self.now.default_description,
            "Keep document, history, and formatting commands in one compact editor toolbar."
        );
        assert_eq!(self.now.mixed_heading, "Mixed controls");
        assert_eq!(
            self.now.mixed_description,
            "Select and Combobox inherit the same density while preserving their own popup behavior."
        );
    }

    pub(super) fn then_default_selections_match_kit(&self) {
        assert_eq!(self.now.bold.checked, Some(true));
        assert_eq!(self.now.italic.checked, Some(false));
        assert_eq!(self.now.underline.checked, Some(false));
        assert_eq!(self.now.font_label, "Inter");
        assert_eq!(self.now.market_label, "All markets");
        assert_eq!(self.now.order_label, "Order status");
        assert_eq!(self.now.order_picker.value, None);
        assert_eq!(self.now.search_input.placeholder.as_deref(), Some("Search"));
        assert_eq!(self.now.size_trigger.text, "Size: Medium");
    }

    pub(super) fn then_all_formatting_toggles_are_clear(&self) {
        assert_eq!(self.now.bold.checked, Some(false));
        assert_eq!(self.now.italic.checked, Some(false));
        assert_eq!(self.now.underline.checked, Some(false));
    }

    pub(super) fn then_bold_and_italic_pressed_underline_clear(&self) {
        assert_eq!(self.now.bold.checked, Some(true));
        assert_eq!(self.now.italic.checked, Some(true));
        assert_eq!(self.now.underline.checked, Some(false));
    }

    pub(super) fn then_all_three_pressed_and_font_unchanged(&self) {
        assert_eq!(self.now.bold.checked, Some(true));
        assert_eq!(self.now.italic.checked, Some(true));
        assert_eq!(self.now.underline.checked, Some(true));
        assert_eq!(self.now.font_label, "Inter");
    }

    pub(super) fn then_market_choices_appear_in_order(&self) {
        assert!(self.now.market_menu_open);
        let choices: Vec<&str> = self
            .now
            .market_options
            .iter()
            .map(|(_, label)| label.as_str())
            .collect();
        assert_eq!(
            choices,
            vec!["All markets", "US market", "Hong Kong", "Singapore"]
        );
    }

    pub(super) fn then_search_aapl_stays_separate_from_pickers(&self) {
        assert_eq!(self.now.search_input.value.as_deref(), Some("AAPL"));
        assert_eq!(self.now.market_label, "Hong Kong");
        assert_eq!(self.now.order_label, "Filled");
    }

    pub(super) fn then_exact_toolbar_title_is_open_with_bar_filter(&self) {
        assert_eq!(self.now.sidebar_highlighted, Some(true));
        assert_eq!(self.now.title, "Toolbar");
        assert_eq!(self.now.status, "Toolbar");
        assert_eq!(self.now.sidebar_search, "bar");
        assert!(self.now.default_bar.present);
    }

    // ---- Story 25 (ToolbarGroup) Then steps ----

    pub(super) fn then_italic_pressed_and_bold_stays_clear(&self) {
        assert_eq!(self.before.bold.checked, Some(false));
        assert_eq!(self.before.italic.checked, Some(false));
        assert_eq!(self.now.italic.checked, Some(true));
        assert_eq!(self.now.bold.checked, Some(false));
    }

    pub(super) fn then_document_contains_new_and_save_with_visible_gap_before_history(&self) {
        for (label, page) in [
            ("light wide", &self.now),
            ("light narrow", &self.light_narrow),
            ("dark wide", &self.dark_wide),
            ("dark narrow", &self.dark_narrow),
        ] {
            assert!(
                page.group_document.bounds.contains(&page.new_cmd.bounds),
                "{label}: New must stay inside Document group"
            );
            assert!(
                page.group_document.bounds.contains(&page.save_cmd.bounds),
                "{label}: Save must stay inside Document group"
            );
            assert!(
                page.group_history.bounds.contains(&page.undo_cmd.bounds),
                "{label}: Undo must stay inside History group"
            );
            assert!(
                page.group_history.bounds.contains(&page.redo_cmd.bounds),
                "{label}: Redo must stay inside History group"
            );
            let gap = page.group_history.bounds.left - page.group_document.bounds.right;
            assert!(
                gap > 0.0,
                "{label}: Expected visible gap before History, got {gap}"
            );
        }
        assert!(self.dark_wide.dark, "Dark theme must be active");
    }

    pub(super) fn then_italic_remains_pressed_after_clearing_bold(&self) {
        assert_eq!(self.before.bold.checked, Some(true));
        assert_eq!(self.before.italic.checked, Some(true));
        assert_eq!(self.now.bold.checked, Some(false));
        assert_eq!(self.now.italic.checked, Some(true));
    }

    pub(super) fn then_bold_and_underline_active_italic_clear_font_georgia(&self) {
        assert_eq!(self.now.bold.checked, Some(true));
        assert_eq!(self.now.underline.checked, Some(true));
        assert_eq!(self.now.italic.checked, Some(false));
        assert_eq!(self.now.font_label, "Georgia");
        assert_ne!(
            self.now.bold.fill, self.now.italic.fill,
            "Active Bold must have a distinct fill from idle Italic"
        );
        assert_eq!(
            self.now.bold.fill, self.now.underline.fill,
            "Active Bold and Underline must share active treatment"
        );
    }
}
