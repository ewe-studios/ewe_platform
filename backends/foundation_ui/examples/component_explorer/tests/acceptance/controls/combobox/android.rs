//! Run the shared Combobox executable specification on Android in both render modes.

use std::future::Future;

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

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
use crate::support::android::AndroidExplorerDriver;

struct AndroidCombobox {
    driver: AndroidExplorerDriver,
}

impl AndroidCombobox {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Combobox")
            .unwrap_or_else(|error| panic!("Open Combobox panel on Android: {error}"));
        Self { driver }
    }

    fn verify_rows(&self, picker: Picker, expected: &[&str]) {
        let prefix = picker.prefix();
        self.driver
            .wait_for(&format!("{prefix} rows == {expected:?}"), |hierarchy| {
                for (index, expected_label) in expected.iter().enumerate() {
                    let label_id = format!("{prefix}-row-{index}-label");
                    let row_id = format!("{prefix}-row-{index}");
                    let actual = hierarchy
                        .by_id(&label_id)
                        .or_else(|| hierarchy.by_id(&row_id))
                        .map(|node| node.effective_text().trim());
                    if actual != Some(*expected_label) {
                        return None;
                    }
                }
                let extra_id = format!("{prefix}-row-{}", expected.len());
                hierarchy.by_id(&extra_id).is_none().then_some(())
            })
            .unwrap_or_else(|error| panic!("Verify {prefix} rows {expected:?}: {error}"));
    }
}

impl ComboboxPanel for AndroidCombobox {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Open(picker) => {
                let trigger_id = format!("{}-trigger", picker.prefix());
                let _ = self.driver.scroll_to(&trigger_id);
                self.driver
                    .tap(&trigger_id)
                    .unwrap_or_else(|error| panic!("Tap {trigger_id}: {error}"));
            }
            Input::Search(picker, query) => {
                let query_id = format!("{}-query", picker.prefix());
                self.driver
                    .wait_for_id(&query_id)
                    .unwrap_or_else(|error| panic!("Wait for {query_id}: {error}"));
                self.driver
                    .type_text(&query_id, query)
                    .unwrap_or_else(|error| panic!("Type {query:?} into {query_id}: {error}"));
            }
            Input::ClearSearch(picker) => {
                let clear_id = format!("{}-query-clear", picker.prefix());
                self.driver
                    .wait_for_id(&clear_id)
                    .unwrap_or_else(|error| panic!("Wait for {clear_id}: {error}"));
                self.driver
                    .tap(&clear_id)
                    .unwrap_or_else(|error| panic!("Tap {clear_id}: {error}"));
            }
            Input::SelectRow(picker, index) => {
                let row_id = format!("{}-row-{index}", picker.prefix());
                let _ = self.driver.scroll_to(&row_id);
                self.driver
                    .tap(&row_id)
                    .unwrap_or_else(|error| panic!("Tap {row_id}: {error}"));
            }
            Input::RemoveFirstBadge => {
                let id = "combobox-badges-close";
                let _ = self.driver.scroll_to(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap {id}: {error}"));
            }
            Input::ClickFooter(picker, suffix) => {
                let id = format!("{}-{suffix}", picker.prefix());
                self.driver
                    .tap(&id)
                    .unwrap_or_else(|error| panic!("Tap {id}: {error}"));
            }
        }
        std::future::ready(())
    }

    #[allow(clippy::too_many_lines)]
    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::PopupOpen(picker) => {
                let query_id = format!("{}-query", picker.prefix());
                self.driver
                    .wait_for_id(&query_id)
                    .unwrap_or_else(|error| panic!("Wait for popup query {query_id}: {error}"));
            }
            Check::PopupClosed(picker) => {
                let query_id = format!("{}-query", picker.prefix());
                self.driver
                    .wait_for_id_absent(&query_id)
                    .unwrap_or_else(|error| panic!("Wait for popup {query_id} closed: {error}"));
            }
            Check::Query(picker, expected) => {
                let query_id = format!("{}-query", picker.prefix());
                self.driver
                    .wait_for(&format!("{query_id} == {expected:?}"), |hierarchy| {
                        let node = hierarchy.by_id(&query_id)?;
                        // Empty EditText may report placeholder text or empty string; match exact text.
                        (node.text == expected).then_some(())
                    })
                    .unwrap_or_else(|error| {
                        panic!("Verify {query_id} value {expected:?}: {error}")
                    });
            }
            Check::Rows(picker, expected) => self.verify_rows(picker, expected),
            Check::EmptyState(picker) => {
                let empty_id = format!("{}-empty-icon", picker.prefix());
                let row0_id = format!("{}-row-0", picker.prefix());
                self.driver
                    .wait_for_id(&empty_id)
                    .unwrap_or_else(|error| panic!("Wait for empty state {empty_id}: {error}"));
                self.driver
                    .wait_for_id_absent(&row0_id)
                    .unwrap_or_else(|error| panic!("Wait for {row0_id} absent: {error}"));
            }
            Check::TriggerLabel(picker, expected) => {
                let label_id = format!("{}-label", picker.prefix());
                self.driver
                    .scroll_to(&label_id)
                    .unwrap_or_else(|error| panic!("Scroll to {label_id}: {error}"));
                self.driver
                    .wait_for_text(&label_id, expected)
                    .unwrap_or_else(|error| panic!("Verify {label_id} == {expected:?}: {error}"));
            }
            Check::ReportValue(report, expected) => {
                let (id, _) = report.id_and_key();
                self.driver
                    .scroll_to(id)
                    .unwrap_or_else(|error| panic!("Scroll to {id}: {error}"));
                self.driver
                    .wait_for_text(id, expected)
                    .unwrap_or_else(|error| panic!("Verify {id} == {expected:?}: {error}"));
            }
            Check::RowDisabled(picker, index) => {
                let row_id = format!("{}-row-{index}", picker.prefix());
                let _ = self.driver.scroll_to(&row_id);
                self.driver
                    .wait_for(&format!("{row_id} disabled"), |hierarchy| {
                        hierarchy
                            .by_id(&row_id)
                            .is_some_and(AndroidUiNode::is_disabled)
                            .then_some(())
                    })
                    .unwrap_or_else(|error| panic!("Verify {row_id} disabled: {error}"));
            }
            Check::RowEnabled(picker, index) => {
                let row_id = format!("{}-row-{index}", picker.prefix());
                let _ = self.driver.scroll_to(&row_id);
                self.driver
                    .wait_for(&format!("{row_id} enabled"), |hierarchy| {
                        hierarchy
                            .by_id(&row_id)
                            .is_some_and(|node| !node.is_disabled())
                            .then_some(())
                    })
                    .unwrap_or_else(|error| panic!("Verify {row_id} enabled: {error}"));
            }
            Check::RowChecked(picker, index, expected) => {
                let row_id = format!("{}-row-{index}", picker.prefix());
                let _ = self.driver.scroll_to(&row_id);
                let mark_id = format!("{}-row-{index}-mark", picker.prefix());
                if expected {
                    self.driver
                        .wait_for_id(&mark_id)
                        .unwrap_or_else(|error| panic!("Verify {mark_id} present: {error}"));
                } else {
                    self.driver
                        .wait_for_id_absent(&mark_id)
                        .unwrap_or_else(|error| panic!("Verify {mark_id} absent: {error}"));
                }
            }
            Check::RowBadge(picker, index, expected) => {
                let row_id = format!("{}-row-{index}", picker.prefix());
                let _ = self.driver.scroll_to(&row_id);
                let badge_id = format!("{}-row-{index}-badge", picker.prefix());
                match expected {
                    Some(text) => {
                        self.driver
                            .wait_for_text(&badge_id, text)
                            .unwrap_or_else(|error| {
                                panic!("Verify {badge_id} == {text:?}: {error}")
                            });
                    }
                    None => {
                        self.driver
                            .wait_for_id_absent(&badge_id)
                            .unwrap_or_else(|error| panic!("Verify {badge_id} absent: {error}"));
                    }
                }
            }
            Check::ElementPresent(picker, suffix, present) => {
                let id = format!("{}-{suffix}", picker.prefix());
                if present {
                    self.driver
                        .wait_for_id(&id)
                        .unwrap_or_else(|error| panic!("Verify {id} present: {error}"));
                } else {
                    self.driver
                        .wait_for_id_absent(&id)
                        .unwrap_or_else(|error| panic!("Verify {id} absent: {error}"));
                }
            }
            Check::ElementText(picker, suffix, expected) => {
                let id = format!("{}-{suffix}", picker.prefix());
                self.driver
                    .wait_for_text(&id, expected)
                    .unwrap_or_else(|error| panic!("Verify {id} == {expected:?}: {error}"));
            }
        }
        std::future::ready(())
    }
}

fn run_android_scenario(mode: VisualRenderMode, steps: &[Step]) {
    let mut combobox = AndroidCombobox::open(mode);
    block_on_future_scoped(ComboboxSpec::new(&mut combobox).run(steps));
    combobox
        .driver
        .close()
        .expect("Close Android Component Explorer after scenario");
}

macro_rules! android_combobox_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn open_combobox_shows_options() {
                run_android_scenario($mode, OPEN_DEFAULT);
            }

            #[valtron_test]
            fn filter_combobox_by_mixed_case_query() {
                run_android_scenario($mode, FILTER_MIXED_CASE);
            }

            #[valtron_test]
            fn clear_combobox_search_query() {
                run_android_scenario($mode, CLEAR_SEARCH_QUERY);
            }

            #[valtron_test]
            fn select_filtered_option_updates_trigger_and_report() {
                run_android_scenario($mode, SELECT_FILTERED_OPTION);
            }

            #[valtron_test]
            fn search_empty_state_hides_rows() {
                run_android_scenario($mode, SEARCH_EMPTY_STATE);
            }

            #[valtron_test]
            fn select_multiple_options_keeps_popup_open() {
                run_android_scenario($mode, MULTIPLE_SELECTION);
            }

            #[valtron_test]
            fn groups_and_disabled_items() {
                run_android_scenario($mode, GROUPS_AND_DISABLED);
            }

            #[valtron_test]
            fn disabled_items_reject_selection() {
                run_android_scenario($mode, DISABLED_ITEMS_REJECT_SELECTION);
            }

            #[valtron_test]
            fn icons_in_options_and_trigger() {
                run_android_scenario($mode, ICONS_IN_OPTIONS_AND_TRIGGER);
            }

            #[valtron_test]
            fn custom_check_icon_marks_selected_row() {
                run_android_scenario($mode, CHECK_ICON_CUSTOM_MARK);
            }

            #[valtron_test]
            fn custom_trigger_icon_and_pill_selection() {
                run_android_scenario($mode, CUSTOM_TRIGGER_AND_PILL);
            }

            #[valtron_test]
            fn remove_badge_updates_selection_and_report() {
                run_android_scenario($mode, REMOVE_BADGE);
            }

            #[valtron_test]
            fn footer_adds_typed_university() {
                run_android_scenario($mode, FOOTER_ADD_UNIVERSITY);
            }

            #[valtron_test]
            fn maximum_selections_limit_enforced_and_released() {
                run_android_scenario($mode, MAXIMUM_SELECTIONS_LIMIT);
            }

            #[valtron_test]
            fn pinned_items_stay_checked_and_locked() {
                run_android_scenario($mode, PINNED_ITEMS_STAY_CHECKED);
            }

            #[valtron_test]
            fn rich_items_render_featured_badge() {
                run_android_scenario($mode, RICH_ITEMS_FEATURED_BADGE);
            }

            #[valtron_test]
            fn overflow_chips_collapse_and_promote() {
                run_android_scenario($mode, OVERFLOW_CHIPS_COLLAPSE_AND_PROMOTE);
            }

            #[valtron_test]
            fn count_badge_and_report_update() {
                run_android_scenario($mode, COUNT_BADGE_AND_REPORT);
            }
        }
    };
}

android_combobox_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_combobox_scenarios!(on_device, VisualRenderMode::OnDevice);
