//! Run the shared Combobox executable specification on Android in both render modes.

use std::future::Future;

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

use super::{
    dsl::{ComboboxSpec, Step},
    protocol::{Check, ComboboxPanel, Input, Picker},
    spec::{
        CLEAR_SEARCH_QUERY, FILTER_MIXED_CASE, FOOTER_ADD_UNIVERSITY, GROUPS_AND_DISABLED,
        MULTIPLE_SELECTION, OPEN_DEFAULT, REMOVE_BADGE, SEARCH_EMPTY_STATE, SELECT_FILTERED_OPTION,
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
                self.driver
                    .tap(&row_id)
                    .unwrap_or_else(|error| panic!("Tap {row_id}: {error}"));
            }
            Input::RemoveFirstBadge => {
                let id = "combobox-badges-close";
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
                self.driver
                    .scroll_to(&row_id)
                    .unwrap_or_else(|error| panic!("Scroll to {row_id}: {error}"));
                self.driver
                    .wait_for(&format!("{row_id} disabled"), |hierarchy| {
                        hierarchy
                            .by_id(&row_id)
                            .is_some_and(AndroidUiNode::is_disabled)
                            .then_some(())
                    })
                    .unwrap_or_else(|error| panic!("Verify {row_id} disabled: {error}"));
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
            #[ignore = "Requires a live Android emulator or device with Component Explorer installed"]
            fn open_combobox_shows_options() {
                run_android_scenario($mode, OPEN_DEFAULT);
            }

            #[valtron_test]
            #[ignore = "Requires a live Android emulator or device with Component Explorer installed"]
            fn filter_combobox_by_mixed_case_query() {
                run_android_scenario($mode, FILTER_MIXED_CASE);
            }

            #[valtron_test]
            #[ignore = "Requires a live Android emulator or device with Component Explorer installed"]
            fn clear_combobox_search_query() {
                run_android_scenario($mode, CLEAR_SEARCH_QUERY);
            }

            #[valtron_test]
            #[ignore = "Requires a live Android emulator or device with Component Explorer installed"]
            fn select_filtered_option_updates_trigger_and_report() {
                run_android_scenario($mode, SELECT_FILTERED_OPTION);
            }

            #[valtron_test]
            #[ignore = "Requires a live Android emulator or device with Component Explorer installed"]
            fn search_empty_state_hides_rows() {
                run_android_scenario($mode, SEARCH_EMPTY_STATE);
            }

            #[valtron_test]
            #[ignore = "Requires a live Android emulator or device with Component Explorer installed"]
            fn select_multiple_options_keeps_popup_open() {
                run_android_scenario($mode, MULTIPLE_SELECTION);
            }

            #[valtron_test]
            #[ignore = "Requires a live Android emulator or device with Component Explorer installed"]
            fn groups_and_disabled_items() {
                run_android_scenario($mode, GROUPS_AND_DISABLED);
            }

            #[valtron_test]
            #[ignore = "Requires a live Android emulator or device with Component Explorer installed"]
            fn remove_badge_updates_selection_and_report() {
                run_android_scenario($mode, REMOVE_BADGE);
            }

            #[valtron_test]
            #[ignore = "Requires a live Android emulator or device with Component Explorer installed"]
            fn footer_adds_typed_university() {
                run_android_scenario($mode, FOOTER_ADD_UNIVERSITY);
            }
        }
    };
}

android_combobox_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_combobox_scenarios!(on_device, VisualRenderMode::OnDevice);
