//! Run the shared Combobox executable specification against the live iOS Simulator.

use std::future::Future;

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use super::{
    dsl::{ComboboxSpec, Step},
    protocol::{Check, ComboboxPanel, Input, Picker},
    spec::{
        CLEAR_SEARCH_QUERY, FILTER_MIXED_CASE, FOOTER_ADD_UNIVERSITY, GROUPS_AND_DISABLED,
        MULTIPLE_SELECTION, OPEN_DEFAULT, REMOVE_BADGE, SEARCH_EMPTY_STATE, SELECT_FILTERED_OPTION,
    },
};
use crate::support::ios::IosExplorerDriver;

struct IosCombobox<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosCombobox<'_> {
    async fn wait_for_presence(&mut self, id: &str, present: bool) {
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

    async fn verify_row_disabled(&mut self, picker: Picker, index: usize) {
        let id = format!("{}-row-{index}", picker.prefix());
        let description = format!("iOS #{id} disabled");
        self.driver
            .wait_for_element(&id, &description, |state| state.exists && !state.enabled)
            .await
            .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
    }
}

impl ComboboxPanel for IosCombobox<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        async move {
            match input {
                Input::Open(picker) => {
                    let id = format!("{}-trigger", picker.prefix());
                    self.driver
                        .tap(&id)
                        .await
                        .unwrap_or_else(|error| panic!("Tap {id}: {error}"));
                }
                Input::Search(picker, query) => {
                    let id = format!("{}-query", picker.prefix());
                    self.wait_for_presence(&id, true).await;
                    self.driver
                        .type_text(&id, query)
                        .await
                        .unwrap_or_else(|error| panic!("Type into {id}: {error}"));
                }
                Input::ClearSearch(picker) => {
                    let id = format!("{}-query-clear", picker.prefix());
                    self.wait_for_presence(&id, true).await;
                    self.driver
                        .tap(&id)
                        .await
                        .unwrap_or_else(|error| panic!("Tap {id}: {error}"));
                }
                Input::SelectRow(picker, index) => {
                    let id = format!("{}-row-{index}", picker.prefix());
                    self.wait_for_presence(&id, true).await;
                    self.driver
                        .tap(&id)
                        .await
                        .unwrap_or_else(|error| panic!("Tap {id}: {error}"));
                }
                Input::RemoveFirstBadge => {
                    let id = "combobox-badges-close";
                    self.wait_for_presence(id, true).await;
                    self.driver
                        .tap(id)
                        .await
                        .unwrap_or_else(|error| panic!("Tap {id}: {error}"));
                }
                Input::ClickFooter(picker, suffix) => {
                    let id = format!("{}-{suffix}", picker.prefix());
                    self.wait_for_presence(&id, true).await;
                    self.driver
                        .tap(&id)
                        .await
                        .unwrap_or_else(|error| panic!("Tap {id}: {error}"));
                }
            }
        }
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        async move {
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
                Check::RowDisabled(picker, index) => self.verify_row_disabled(picker, index).await,
            }
        }
    }
}

fn run_ios_scenario(mode: VisualRenderMode, steps: &[Step]) {
    block_on_future_scoped(async {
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

#[valtron_test]
fn ios_server_open_combobox_shows_options() {
    run_ios_scenario(VisualRenderMode::ServerRendered, OPEN_DEFAULT);
}

#[valtron_test]
fn ios_server_filter_combobox_by_mixed_case_query() {
    run_ios_scenario(VisualRenderMode::ServerRendered, FILTER_MIXED_CASE);
}

#[valtron_test]
fn ios_server_clear_combobox_search_query() {
    run_ios_scenario(VisualRenderMode::ServerRendered, CLEAR_SEARCH_QUERY);
}

#[valtron_test]
fn ios_server_select_filtered_option_updates_trigger_and_report() {
    run_ios_scenario(VisualRenderMode::ServerRendered, SELECT_FILTERED_OPTION);
}

#[valtron_test]
fn ios_server_search_empty_state_hides_rows() {
    run_ios_scenario(VisualRenderMode::ServerRendered, SEARCH_EMPTY_STATE);
}

#[valtron_test]
fn ios_server_select_multiple_options_keeps_popup_open() {
    run_ios_scenario(VisualRenderMode::ServerRendered, MULTIPLE_SELECTION);
}

#[valtron_test]
fn ios_server_groups_and_disabled_items() {
    run_ios_scenario(VisualRenderMode::ServerRendered, GROUPS_AND_DISABLED);
}

#[valtron_test]
fn ios_server_remove_badge_updates_selection_and_report() {
    run_ios_scenario(VisualRenderMode::ServerRendered, REMOVE_BADGE);
}

#[valtron_test]
fn ios_server_footer_adds_typed_university() {
    run_ios_scenario(VisualRenderMode::ServerRendered, FOOTER_ADD_UNIVERSITY);
}

#[valtron_test]
fn ios_on_device_open_combobox_shows_options() {
    run_ios_scenario(VisualRenderMode::OnDevice, OPEN_DEFAULT);
}
