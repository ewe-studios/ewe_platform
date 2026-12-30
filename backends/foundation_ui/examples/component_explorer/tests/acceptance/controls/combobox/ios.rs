//! Run the shared Combobox executable specification against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    dsl::{ComboboxSpec, Step},
    protocol::{Check, ComboboxPanel, Input, Picker},
    spec::{
        CHECK_ICON_CUSTOM_MARK, CLEAR_SEARCH_QUERY, COUNT_BADGE_AND_REPORT,
        CUSTOM_TRIGGER_AND_PILL, DISABLED_ITEMS_REJECT_SELECTION, FILTER_MIXED_CASE,
        FOOTER_ADD_UNIVERSITY, GROUPS_AND_DISABLED, ICONS_IN_OPTIONS_AND_TRIGGER,
        MAXIMUM_SELECTIONS_LIMIT, MULTIPLE_SELECTION, OPEN_DEFAULT,
        OVERFLOW_CHIPS_COLLAPSE_AND_PROMOTE, PINNED_ITEMS_STAY_CHECKED, REMOVE_BADGE,
        RICH_ITEMS_FEATURED_BADGE, SEARCH_EMPTY_STATE, SELECT_FILTERED_OPTION,
    },
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;

struct IosCombobox<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosCombobox<'_> {
    fn is_visible_element(state: &IosElementState) -> bool {
        state.exists
            && state.hittable
            && state
                .frame
                .is_some_and(|frame| frame.y >= 0.0 && frame.width > 0.0 && frame.height > 0.0)
    }

    async fn scroll_to_element(&mut self, id: &str) -> bool {
        if let Ok(state) = self.driver.read_element(id).await {
            if Self::is_visible_element(&state) {
                return true;
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let direction = match self.driver.read_element(id).await {
                Ok(state) if Self::is_visible_element(&state) => return true,
                Ok(state) if state.exists && state.frame.is_some_and(|frame| frame.y < 0.0) => {
                    "down"
                }
                _ => "up",
            };
            let _ = self.driver.scroll(direction, None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_visible_element(&state) {
                    return true;
                }
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let _ = self.driver.scroll("down", None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_visible_element(&state) {
                    return true;
                }
            }
        }
        self.driver
            .read_element(id)
            .await
            .is_ok_and(|state| state.exists)
    }

    async fn wait_for_presence(&mut self, id: &str, present: bool) {
        if present {
            let _ = self.scroll_to_element(id).await;
        }
        let description = if present {
            format!("iOS element #{id} present")
        } else {
            format!("iOS element #{id} absent")
        };
        self.driver
            .wait_for_element(id, &description, |state| state.exists == present)
            .await
            .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
    }

    async fn wait_for_text(&mut self, id: &str, expected: &str) {
        let _ = self.scroll_to_element(id).await;
        let description = format!("iOS element #{id} text == {expected:?}");
        self.driver
            .wait_for_element(id, &description, |state| {
                state.exists
                    && (state.label.trim() == expected
                        || state.value.as_deref().map(str::trim) == Some(expected))
            })
            .await
            .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
    }

    async fn verify_query(&mut self, picker: Picker, expected: &str) {
        let id = format!("{}-query", picker.prefix());
        let _ = self.scroll_to_element(&id).await;
        let description = format!("iOS #{id} value == {expected:?}");
        self.driver
            .wait_for_element(&id, &description, |state| {
                let observed = state.value.as_deref().unwrap_or_default();
                state.exists && observed == expected
            })
            .await
            .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
    }

    async fn verify_rows(&mut self, picker: Picker, expected: &[&str]) {
        let prefix = picker.prefix();
        if !expected.is_empty() {
            let _ = self.scroll_to_element(&format!("{prefix}-row-0")).await;
        }
        let mut ids: Vec<String> = (0..expected.len())
            .map(|index| format!("{prefix}-row-{index}"))
            .collect();
        ids.push(format!("{prefix}-row-{}", expected.len()));
        let id_refs: Vec<&str> = ids.iter().map(String::as_str).collect();
        let description = format!("iOS {prefix} rows {expected:?}");

        self.driver
            .wait_for_elements(&id_refs, &description, |states| {
                if states.len() != id_refs.len() {
                    return false;
                }
                let all_match = expected
                    .iter()
                    .enumerate()
                    .all(|(i, want)| states[i].exists && states[i].label.trim() == *want);
                let no_extra = !states[expected.len()].exists;
                all_match && no_extra
            })
            .await
            .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
    }

    async fn verify_row_enabled_state(&mut self, picker: Picker, index: usize, enabled: bool) {
        let id = format!("{}-row-{index}", picker.prefix());
        let _ = self.scroll_to_element(&id).await;
        let label = if enabled { "enabled" } else { "disabled" };
        let description = format!("iOS #{id} {label}");
        self.driver
            .wait_for_element(&id, &description, |state| {
                state.exists && state.enabled == enabled
            })
            .await
            .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
    }
}

impl ComboboxPanel for IosCombobox<'_> {
    async fn act(&mut self, input: Input) {
        match input {
            Input::Open(picker) => {
                let id = format!("{}-trigger", picker.prefix());
                let _ = self.scroll_to_element(&id).await;
                self.driver
                    .tap(&id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap {id}: {error}"));
            }
            Input::Search(picker, query) => {
                let id = format!("{}-query", picker.prefix());
                self.wait_for_presence(&id, true).await;
                let _ = self.scroll_to_element(&id).await;
                self.driver
                    .type_text(&id, query)
                    .await
                    .unwrap_or_else(|error| panic!("Type into {id}: {error}"));
            }
            Input::ClearSearch(picker) => {
                let id = format!("{}-query-clear", picker.prefix());
                self.wait_for_presence(&id, true).await;
                let _ = self.scroll_to_element(&id).await;
                self.driver
                    .tap(&id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap {id}: {error}"));
            }
            Input::SelectRow(picker, index) => {
                let id = format!("{}-row-{index}", picker.prefix());
                self.wait_for_presence(&id, true).await;
                let _ = self.scroll_to_element(&id).await;
                self.driver
                    .tap(&id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap {id}: {error}"));
            }
            Input::RemoveFirstBadge => {
                let id = "combobox-badges-close";
                self.wait_for_presence(id, true).await;
                let _ = self.scroll_to_element(id).await;
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap {id}: {error}"));
            }
            Input::ClickFooter(picker, suffix) => {
                let id = format!("{}-{suffix}", picker.prefix());
                self.wait_for_presence(&id, true).await;
                let _ = self.scroll_to_element(&id).await;
                self.driver
                    .tap(&id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap {id}: {error}"));
            }
        }
    }

    async fn verify(&mut self, check: Check) {
        match check {
            Check::PopupOpen(picker) => {
                self.wait_for_presence(&format!("{}-query", picker.prefix()), true)
                    .await;
            }
            Check::PopupClosed(picker) => {
                self.wait_for_presence(&format!("{}-query", picker.prefix()), false)
                    .await;
            }
            Check::Query(picker, expected) => self.verify_query(picker, expected).await,
            Check::Rows(picker, expected) => self.verify_rows(picker, expected).await,
            Check::EmptyState(picker) => {
                self.wait_for_presence(&format!("{}-empty-icon", picker.prefix()), true)
                    .await;
                self.wait_for_presence(&format!("{}-row-0", picker.prefix()), false)
                    .await;
            }
            Check::TriggerLabel(picker, expected) => {
                self.wait_for_text(&format!("{}-label", picker.prefix()), expected)
                    .await;
            }
            Check::ReportValue(report, expected) => {
                let (id, _) = report.id_and_key();
                self.wait_for_text(id, expected).await;
            }
            Check::RowDisabled(picker, index) => {
                self.verify_row_enabled_state(picker, index, false).await;
            }
            Check::RowEnabled(picker, index) => {
                self.verify_row_enabled_state(picker, index, true).await;
            }
            Check::RowChecked(picker, index, expected) => {
                let id = format!("{}-row-{index}-mark", picker.prefix());
                self.wait_for_presence(&id, expected).await;
            }
            Check::RowBadge(picker, index, expected) => {
                let id = format!("{}-row-{index}-badge", picker.prefix());
                match expected {
                    Some(text) => self.wait_for_text(&id, text).await,
                    None => self.wait_for_presence(&id, false).await,
                }
            }
            Check::ElementPresent(picker, suffix, present) => {
                let id = format!("{}-{suffix}", picker.prefix());
                self.wait_for_presence(&id, present).await;
            }
            Check::ElementText(picker, suffix, expected) => {
                let id = format!("{}-{suffix}", picker.prefix());
                self.wait_for_text(&id, expected).await;
            }
        }
    }
}

fn run_ios_scenario(mode: VisualRenderMode, steps: &[Step]) {
    block_on_future_scoped(async move {
        let mut driver = IosExplorerDriver::start(mode)
            .await
            .unwrap_or_else(|error| panic!("Start iOS Explorer ({mode:?}): {error}"));
        driver
            .open_panel("Combobox")
            .await
            .expect("Open Combobox panel on iOS");
        let mut panel = IosCombobox {
            driver: &mut driver,
        };
        ComboboxSpec::new(&mut panel).run(steps).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_combobox_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn open_combobox_shows_options() {
                run_ios_scenario($mode, OPEN_DEFAULT);
            }

            #[valtron_test]
            fn filter_combobox_by_mixed_case_query() {
                run_ios_scenario($mode, FILTER_MIXED_CASE);
            }

            #[valtron_test]
            fn clear_combobox_search_query() {
                run_ios_scenario($mode, CLEAR_SEARCH_QUERY);
            }

            #[valtron_test]
            fn select_filtered_option_updates_trigger_and_report() {
                run_ios_scenario($mode, SELECT_FILTERED_OPTION);
            }

            #[valtron_test]
            fn search_empty_state_hides_rows() {
                run_ios_scenario($mode, SEARCH_EMPTY_STATE);
            }

            #[valtron_test]
            fn select_multiple_options_keeps_popup_open() {
                run_ios_scenario($mode, MULTIPLE_SELECTION);
            }

            #[valtron_test]
            fn groups_and_disabled_items() {
                run_ios_scenario($mode, GROUPS_AND_DISABLED);
            }

            #[valtron_test]
            fn disabled_items_reject_selection() {
                run_ios_scenario($mode, DISABLED_ITEMS_REJECT_SELECTION);
            }

            #[valtron_test]
            fn icons_in_options_and_trigger() {
                run_ios_scenario($mode, ICONS_IN_OPTIONS_AND_TRIGGER);
            }

            #[valtron_test]
            fn custom_check_icon_marks_selected_row() {
                run_ios_scenario($mode, CHECK_ICON_CUSTOM_MARK);
            }

            #[valtron_test]
            fn custom_trigger_icon_and_pill_selection() {
                run_ios_scenario($mode, CUSTOM_TRIGGER_AND_PILL);
            }

            #[valtron_test]
            fn remove_badge_updates_selection_and_report() {
                run_ios_scenario($mode, REMOVE_BADGE);
            }

            #[valtron_test]
            fn footer_adds_typed_university() {
                run_ios_scenario($mode, FOOTER_ADD_UNIVERSITY);
            }

            #[valtron_test]
            fn maximum_selections_limit_enforced_and_released() {
                run_ios_scenario($mode, MAXIMUM_SELECTIONS_LIMIT);
            }

            #[valtron_test]
            fn pinned_items_stay_checked_and_locked() {
                run_ios_scenario($mode, PINNED_ITEMS_STAY_CHECKED);
            }

            #[valtron_test]
            fn rich_items_render_featured_badge() {
                run_ios_scenario($mode, RICH_ITEMS_FEATURED_BADGE);
            }

            #[valtron_test]
            fn overflow_chips_collapse_and_promote() {
                run_ios_scenario($mode, OVERFLOW_CHIPS_COLLAPSE_AND_PROMOTE);
            }

            #[valtron_test]
            fn count_badge_and_report_update() {
                run_ios_scenario($mode, COUNT_BADGE_AND_REPORT);
            }
        }
    };
}

ios_combobox_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_combobox_scenarios!(on_device, VisualRenderMode::OnDevice);
