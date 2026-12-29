//! Run the shared Calendar executable specification against the live Web host.

use std::future::Future;

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;
use foundation_ui::components::fields::CalendarDate;

use super::{
    dsl::Step,
    protocol::{CalendarPanel, Check, Example, Input, Item},
    spec::{calendar_scenarios, CalendarSpec},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

impl Example {
    fn prefix(self) -> &'static str {
        match self {
            Self::Single => "calendar-single",
            Self::Multiple => "calendar-multiple",
            Self::Disabled => "calendar-disabled",
        }
    }
}

impl Item {
    fn name(self) -> String {
        match self {
            Self::Day(example, year, month, day) => {
                format!("{}-{year:04}-{month:02}-{day:02}", example.prefix())
            }
            Self::PickMonth(month) => format!("calendar-single-pick-month-{month}"),
            Self::PickYear(year) => format!("calendar-single-pick-year-{year}"),
            Self::Previous(example) => format!("{}-previous", example.prefix()),
            Self::Next(example) => format!("{}-next", example.prefix()),
            Self::MonthPicker => "calendar-single-month".into(),
            Self::YearPicker => "calendar-single-year".into(),
        }
    }
}

struct WebCalendar<'a> {
    page: &'a Page<'a>,
}

impl WebCalendar<'_> {
    fn is_enabled(&self, id: &str) -> bool {
        self.page
            .eval(&format!(
                "(() => {{ const el = document.getElementById('{id}'); return !!el && !el.disabled && el.getAttribute('aria-disabled') !== 'true'; }})()"
            ))
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    fn click_if_enabled(&self, id: &str) -> bool {
        let _ = block_on_future_scoped(self.page.wait_for_observation(
            &format!("element #{id}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!("document.getElementById('{id}') !== null"))
                    .map(|v| (v.as_bool() == Some(true)).then_some(()))
            },
        ));
        if !self.is_enabled(id) {
            return false;
        }
        click(self.page, id);
        true
    }

    fn verify_months(&self, example: Example, labels: &[&str]) {
        let prefix = example.prefix();
        let expected_json = serde_json::to_string(labels).unwrap();
        let script = format!(
            r"(() => {{
                const expected = {expected_json};
                const prefix = '{prefix}';
                const allMonths = ['january','february','march','april','may','june','july','august','september','october','november','december'];
                for (const label of expected) {{
                    const [month, year] = label.split(' ');
                    const region = `${{prefix}}-${{month.toLowerCase()}}`;
                    if (!document.getElementById(region)) return false;
                    if (expected.length === 1) {{
                        const m = document.getElementById(`${{prefix}}-month`);
                        const y = document.getElementById(`${{prefix}}-year`);
                        if (!m || m.textContent.trim() !== month) return false;
                        if (!y || y.textContent.trim() !== year) return false;
                    }} else {{
                        const t = document.getElementById(`${{region}}-title`);
                        if (!t || t.textContent.trim() !== label) return false;
                    }}
                }}
                for (const m of allMonths) {{
                    const present = expected.some(l => l.toLowerCase().startsWith(m));
                    const el = document.getElementById(`${{prefix}}-${{m}}`);
                    if (!present && el) return false;
                }}
                return true;
            }})()"
        );
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("{prefix} months {labels:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&script)
                    .map(|v| (v.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|e| panic!("Expected {prefix} months {labels:?}: {e}"));
    }

    fn verify_selection(
        &self,
        example: Example,
        year: u16,
        month: u8,
        count: u8,
        selected: Option<u8>,
    ) {
        let prefix = example.prefix();
        let selected_day = selected.unwrap_or(0_u8);
        let script = format!(
            r"(() => {{
                for (let d = 1; d <= {count}; d++) {{
                    const id = `{prefix}-{year:04}-{month:02}-${{String(d).padStart(2, '0')}}`;
                    const el = document.getElementById(id);
                    if (!el) return false;
                    const isSelected = el.getAttribute('aria-pressed') === 'true'
                        || el.classList.contains('calendar-selected');
                    if (isSelected !== (d === {selected_day})) return false;
                }}
                const extra = `{prefix}-{year:04}-{month:02}-${{String({count} + 1).padStart(2, '0')}}`;
                return document.getElementById(extra) === null;
            }})()"
        );
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("{prefix} selection {year}-{month:02} -> {selected:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&script)
                    .map(|v| (v.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|e| {
            panic!("Expected {prefix} selection {year}-{month:02} -> {selected:?}: {e}")
        });
    }

    fn verify_choices(&self, years: bool) {
        let script = if years {
            r"(() => {
                for (let i = 0; i < 20; i++) {
                    const y = 2016 + i;
                    const el = document.getElementById(`calendar-single-pick-year-${y}`);
                    if (!el || el.textContent.trim() !== String(y)) return false;
                    const active = el.getAttribute('aria-pressed') === 'true';
                    if (active !== (y === 2026)) return false;
                }
                return document.getElementById('calendar-single-2026-12-15') === null;
            })()"
        } else {
            r"(() => {
                const months = ['January','February','March','April','May','June','July','August','September','October','November','December'];
                for (let i = 0; i < 12; i++) {
                    const el = document.getElementById(`calendar-single-pick-month-${i + 1}`);
                    if (!el || el.textContent.trim() !== months[i]) return false;
                    const active = el.getAttribute('aria-pressed') === 'true';
                    if (active !== (i === 11)) return false;
                }
                return document.getElementById('calendar-single-2026-12-15') === null;
            })()"
        };
        block_on_future_scoped(self.page.wait_for_observation(
            if years { "year picker" } else { "month picker" },
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(script)
                    .map(|v| (v.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap();
    }
}

impl CalendarPanel for WebCalendar<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let accepted = match input {
            Input::Activate(item) | Input::Click(item) => {
                let clicked = self.click_if_enabled(&item.name());
                if clicked {
                    match item {
                        Item::PickYear(year) => {
                            read(self.page, "calendar-single-year", &year.to_string());
                        }
                        Item::MonthPicker => {
                            let _ = block_on_future_scoped(self.page.wait_for_observation(
                                "month picker grid",
                                TIMEOUT,
                                POLL,
                                || {
                                    self.page
                                        .eval("document.getElementById('calendar-single-pick-month-1') !== null")
                                        .map(|v| (v.as_bool() == Some(true)).then_some(()))
                                },
                            ));
                        }
                        Item::YearPicker => {
                            let _ = block_on_future_scoped(self.page.wait_for_observation(
                                "year picker grid",
                                TIMEOUT,
                                POLL,
                                || {
                                    self.page
                                        .eval("document.getElementById('calendar-single-pick-year-2026') !== null")
                                        .map(|v| (v.as_bool() == Some(true)).then_some(()))
                                },
                            ));
                        }
                        _ => {}
                    }
                }
                clicked
            }
            Input::Reveal(example) => {
                let heading = format!("{}-heading", example.prefix());
                let _ = self.page.locator(&format!("#{heading}")).scroll_into_view();
                true
            }
            Input::Inspect => true,
            _ => false,
        };
        std::future::ready(accepted)
    }

    fn focused(&mut self, item: Item) -> impl Future<Output = bool> {
        let id = item.name();
        let ok = self
            .page
            .eval(&format!("document.activeElement?.id === '{id}'"))
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        std::future::ready(ok)
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Months(example, labels) => self.verify_months(example, labels),
            Check::Selection(example, year, month, count, selected) => {
                self.verify_selection(example, year, month, count, selected);
            }
            Check::Choices(years) => self.verify_choices(years),
            Check::Blocked(item) => {
                let id = item.name();
                assert!(!self.is_enabled(&id), "{id} must be disabled");
            }
            Check::Week(days) => {
                for item in days {
                    let Item::Day(_, _, _, day) = item else {
                        unreachable!();
                    };
                    read(self.page, &item.name(), &day.to_string());
                }
            }
            Check::PageDescription => {
                read(
                    self.page,
                    "panel-description",
                    "A calendar to select a date or date range.",
                );
            }
            _ => {}
        }
        std::future::ready(())
    }
}

fn run_web_scenario(steps: &[Step], name: &str) {
    let ctx = foundation_core::env::host();
    ctx.store(component_explorer::CalendarToday(
        CalendarDate::new(2026, 12, 16).unwrap(),
    ));
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "Calendar");
        read(page, "panel-title", "Calendar");
        let mut driver = WebCalendar { page };
        block_on_future_scoped(CalendarSpec::new(&mut driver).act_and_observe(steps, name));
    });
}

macro_rules! case_name {
    (_) => {
        None
    };
    ($name:ident) => {
        Some(stringify!($name))
    };
}

macro_rules! define_groups {
    ($($group:ident { $($name:tt => $action:expr, $observations:expr,)+ })+) => {
        $(
            #[allow(dead_code)]
            const $group: &[Step] = &[$(Step {
                name: case_name!($name),
                input: $action,
                observations: &$observations,
            },)+];
        )+
    };
}

calendar_scenarios!(define_groups);

macro_rules! web_case {
    ($group:ident, $name:ident) => {
        #[test]
        fn $name() {
            run_web_scenario($group, stringify!($name));
        }
    };
}

web_case!(OPEN, open_calendar);
web_case!(SINGLE, select_december_fifteen);
web_case!(PAGING, next_crosses_year);
web_case!(PAGING, previous_restores_december);
web_case!(WIDE, advance_three_months_by_one);
web_case!(WIDE, select_multiple_month_day);
web_case!(RECURRING, select_available_tuesday);
web_case!(RECURRING, reject_wednesday);
web_case!(MONTHS, show_twelve_months);
web_case!(MONTHS, choose_february);
web_case!(YEARS, show_twenty_years);
web_case!(YEARS, choose_year_2028);
web_case!(LEAP, select_leap_day);
