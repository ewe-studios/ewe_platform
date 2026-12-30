//! Run the shared Combobox executable specification against the live Web host.

use std::future::Future;

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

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
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

struct WebCombobox<'a> {
    page: &'a Page<'a>,
}

impl WebCombobox<'_> {
    fn wait_for_element(&self, id: &str, present: bool) {
        let condition = if present {
            format!("document.getElementById('{id}') !== null")
        } else {
            format!("document.getElementById('{id}') === null")
        };
        let description = if present {
            format!("element #{id} present")
        } else {
            format!("element #{id} absent")
        };
        block_on_future_scoped(
            self.page
                .wait_for_observation(&description, TIMEOUT, POLL, || {
                    self.page
                        .eval(&condition)
                        .map(|value| (value.as_bool() == Some(true)).then_some(()))
                }),
        )
        .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
    }

    fn verify_query(&self, picker: Picker, expected: &str) {
        let id = format!("{}-query", picker.prefix());
        let expected_json = serde_json::to_string(expected).unwrap();
        let script = format!("document.getElementById('{id}')?.value === {expected_json}");
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} value == {expected:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&script)
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| {
            let actual = self
                .page
                .eval(&format!("document.getElementById('{id}')?.value"));
            panic!("Expected #{id} value {expected:?} (observed {actual:?}): {error}");
        });
    }

    fn verify_rows(&self, picker: Picker, expected: &[&str]) {
        let prefix = picker.prefix();
        let expected_json = serde_json::to_string(expected).unwrap();
        let script = format!(
            r"(() => {{
                const expected = {expected_json};
                for (let i = 0; i < expected.length; i++) {{
                    const label = document.getElementById(`{prefix}-row-${{i}}-label`);
                    if (!label || label.textContent.trim() !== expected[i]) return false;
                }}
                return document.getElementById(`{prefix}-row-${{expected.length}}`) === null;
            }})()"
        );
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("{prefix} rows {expected:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&script)
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| {
            let observed = self.page.eval(&format!(
                r"(() => {{
                    const rows = [];
                    for (let i = 0; i < 20; i++) {{
                        const label = document.getElementById(`{prefix}-row-${{i}}-label`);
                        if (!label) break;
                        rows.push(label.textContent.trim());
                    }}
                    return rows;
                }})()"
            ));
            panic!("Expected {prefix} rows {expected:?} (observed {observed:?}): {error}");
        });
    }

    fn verify_row_disabled_state(&self, picker: Picker, index: usize, disabled: bool) {
        let id = format!("{}-row-{index}", picker.prefix());
        let script = if disabled {
            format!(
                "(() => {{ const el = document.getElementById('{id}'); return !!el && (el.disabled === true || el.getAttribute('aria-disabled') === 'true'); }})()"
            )
        } else {
            format!(
                "(() => {{ const el = document.getElementById('{id}'); return !!el && el.disabled !== true && el.getAttribute('aria-disabled') !== 'true'; }})()"
            )
        };
        let label = if disabled { "disabled" } else { "enabled" };
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} {label}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&script)
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} to be {label}: {error}"));
    }
}

impl ComboboxPanel for WebCombobox<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Open(picker) => {
                click(self.page, &format!("{}-trigger", picker.prefix()));
            }
            Input::Search(picker, query) => {
                let id = format!("{}-query", picker.prefix());
                self.wait_for_element(&id, true);
                let field = self.page.locator(&format!("#{id}"));
                field.scroll_into_view().unwrap();
                field.fill(query).unwrap();
            }
            Input::ClearSearch(picker) => {
                let id = format!("{}-query-clear", picker.prefix());
                self.wait_for_element(&id, true);
                click(self.page, &id);
            }
            Input::SelectRow(picker, index) => {
                let id = format!("{}-row-{index}", picker.prefix());
                self.wait_for_element(&id, true);
                click(self.page, &id);
            }
            Input::RemoveFirstBadge => {
                let id = "combobox-badges-close";
                self.wait_for_element(id, true);
                click(self.page, id);
            }
            Input::ClickFooter(picker, suffix) => {
                let id = format!("{}-{suffix}", picker.prefix());
                self.wait_for_element(&id, true);
                click(self.page, &id);
            }
        }
        std::future::ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::PopupOpen(picker) => {
                self.wait_for_element(&format!("{}-popup", picker.prefix()), true);
                self.wait_for_element(&format!("{}-query", picker.prefix()), true);
            }
            Check::PopupClosed(picker) => {
                self.wait_for_element(&format!("{}-popup", picker.prefix()), false);
            }
            Check::Query(picker, expected) => self.verify_query(picker, expected),
            Check::Rows(picker, expected) => self.verify_rows(picker, expected),
            Check::EmptyState(picker) => {
                self.wait_for_element(&format!("{}-empty-icon", picker.prefix()), true);
                self.wait_for_element(&format!("{}-row-0", picker.prefix()), false);
            }
            Check::TriggerLabel(picker, expected) => {
                read(self.page, &format!("{}-label", picker.prefix()), expected);
            }
            Check::ReportValue(report, expected) => {
                let (id, _) = report.id_and_key();
                read(self.page, id, expected);
            }
            Check::RowDisabled(picker, index) => {
                self.verify_row_disabled_state(picker, index, true);
            }
            Check::RowEnabled(picker, index) => {
                self.verify_row_disabled_state(picker, index, false);
            }
            Check::RowChecked(picker, index, expected) => {
                let id = format!("{}-row-{index}-mark", picker.prefix());
                self.wait_for_element(&id, expected);
            }
            Check::RowBadge(picker, index, expected) => {
                let id = format!("{}-row-{index}-badge", picker.prefix());
                match expected {
                    Some(text) => read(self.page, &id, text),
                    None => self.wait_for_element(&id, false),
                }
            }
            Check::ElementPresent(picker, suffix, present) => {
                let id = format!("{}-{suffix}", picker.prefix());
                self.wait_for_element(&id, present);
            }
            Check::ElementText(picker, suffix, expected) => {
                let id = format!("{}-{suffix}", picker.prefix());
                read(self.page, &id, expected);
            }
        }
        std::future::ready(())
    }
}

fn run_web_scenario(steps: &[Step]) {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "Combobox");
        read(page, "panel-title", "Combobox");
        let mut driver = WebCombobox { page };
        block_on_future_scoped(ComboboxSpec::new(&mut driver).run(steps));
    });
}

#[test]
fn open_combobox_shows_options() {
    run_web_scenario(OPEN_DEFAULT);
}

#[test]
fn filter_combobox_by_mixed_case_query() {
    run_web_scenario(FILTER_MIXED_CASE);
}

#[test]
fn clear_combobox_search_query() {
    run_web_scenario(CLEAR_SEARCH_QUERY);
}

#[test]
fn select_filtered_option_updates_trigger_and_report() {
    run_web_scenario(SELECT_FILTERED_OPTION);
}

#[test]
fn search_empty_state_hides_rows() {
    run_web_scenario(SEARCH_EMPTY_STATE);
}

#[test]
fn select_multiple_options_keeps_popup_open() {
    run_web_scenario(MULTIPLE_SELECTION);
}

#[test]
fn groups_and_disabled_items() {
    run_web_scenario(GROUPS_AND_DISABLED);
}

#[test]
fn disabled_items_reject_selection() {
    run_web_scenario(DISABLED_ITEMS_REJECT_SELECTION);
}

#[test]
fn icons_in_options_and_trigger() {
    run_web_scenario(ICONS_IN_OPTIONS_AND_TRIGGER);
}

#[test]
fn custom_check_icon_marks_selected_row() {
    run_web_scenario(CHECK_ICON_CUSTOM_MARK);
}

#[test]
fn custom_trigger_icon_and_pill_selection() {
    run_web_scenario(CUSTOM_TRIGGER_AND_PILL);
}

#[test]
fn remove_badge_updates_selection_and_report() {
    run_web_scenario(REMOVE_BADGE);
}

#[test]
fn footer_adds_typed_university() {
    run_web_scenario(FOOTER_ADD_UNIVERSITY);
}

#[test]
fn maximum_selections_limit_enforced_and_released() {
    run_web_scenario(MAXIMUM_SELECTIONS_LIMIT);
}

#[test]
fn pinned_items_stay_checked_and_locked() {
    run_web_scenario(PINNED_ITEMS_STAY_CHECKED);
}

#[test]
fn rich_items_render_featured_badge() {
    run_web_scenario(RICH_ITEMS_FEATURED_BADGE);
}

#[test]
fn overflow_chips_collapse_and_promote() {
    run_web_scenario(OVERFLOW_CHIPS_COLLAPSE_AND_PROMOTE);
}

#[test]
fn count_badge_and_report_update() {
    run_web_scenario(COUNT_BADGE_AND_REPORT);
}
