//! Run the shared Date Picker executable specification against the live Web host.

use std::future::{ready, Future};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;
use foundation_ui::components::fields::CalendarDate;

use super::{
    dsl::{Example, Start, Step},
    protocol::{Action, DatePickerPanel, Display, Picker, Size, Target, TimePart},
    spec::{date_picker_examples, DatePickerSpec},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

const SETTLE_MS: u64 = 40;
const REACTIVE_TIMEOUT_MS: u64 = 4_000;

fn picker_name(picker: Picker) -> &'static str {
    match picker {
        Picker::Default => "date-picker-default",
        Picker::Filled => "date-picker-filled",
        Picker::Range => "date-picker-range",
        Picker::Interval => "date-picker-interval",
        Picker::Excluded => "date-picker-excluded",
        Picker::Custom => "date-picker-custom",
        Picker::Minute => "date-picker-minute",
        Picker::Seconds => "date-picker-seconds",
        Picker::Twelve => "date-picker-twelve",
        Picker::Birthday => "date-picker-birthday",
        Picker::Plain => "date-picker-plain",
        Picker::Preview => "gallery-date-picker-range",
    }
}

fn day_name(picker: Picker, date: &str) -> String {
    format!("{}-calendar-{date}", picker_name(picker))
}

fn target_name(target: Target) -> String {
    match target {
        Target::Open(picker) => format!("{}-open", picker_name(picker)),
        Target::Popup(picker) => format!("{}-popup", picker_name(picker)),
        Target::Day(picker, date) => day_name(picker, date),
        Target::Preset(picker, days) => format!("{}-last-{days}", picker_name(picker)),
        Target::Clear(picker) => format!("{}-clear", picker_name(picker)),
        Target::Prev(picker) => format!("{}-prev", picker_name(picker)),
        Target::Next(picker) => format!("{}-next", picker_name(picker)),
        Target::MonthView(picker) => format!("{}-month", picker_name(picker)),
        Target::PickMonth(picker, month) => format!("{}-pick-month-{month}", picker_name(picker)),
        Target::YearView(picker) => format!("{}-year", picker_name(picker)),
        Target::PickYear(picker, year) => format!("{}-pick-year-{year}", picker_name(picker)),
        Target::Time(picker, part) => {
            let part = match part {
                TimePart::Hour => "hour",
                TimePart::Minute => "minute",
                TimePart::Second => "second",
            };
            format!("{}-time-{part}", picker_name(picker))
        }
        Target::SizeMenu => "date-picker-size".to_owned(),
        Target::ChooseSize(size) => {
            let size = match size {
                Size::ExtraSmall => "xsmall",
                Size::Small => "small",
                Size::Medium => "medium",
                Size::Large => "large",
            };
            format!("date-picker-size-{size}")
        }
        Target::Detail => "DatePicker".to_owned(),
    }
}

struct WebDatePicker<'a> {
    page: &'a Page<'a>,
    focused_id: Option<String>,
}

impl WebDatePicker<'_> {
    fn settle(&self) {
        self.page
            .wait_for_reactive(SETTLE_MS, REACTIVE_TIMEOUT_MS)
            .expect("Wait for reactive frame to settle");
    }

    fn is_enabled(&self, id: &str) -> bool {
        self.page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return false; \
                    if (el.disabled === true || el.getAttribute('aria-disabled') === 'true') return false; \
                    return true; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false)
    }

    fn wait_for_element(&self, id: &str) {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("element #{id}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!("document.getElementById('{id}') !== null"))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Wait for element #{id}: {error}"));
    }

    fn arm_mutation_watch(&self) {
        let _ = self.page.eval(
            "(() => { \
                window.__eweDpMutated = false; \
                if (window.__eweDpObserver) { \
                    window.__eweDpObserver.disconnect(); \
                } \
                const root = document.getElementById('application') || document.body; \
                const obs = new MutationObserver((records) => { \
                    if (records.some((r) => !(r.type === 'attributes' && r.attributeName === 'value'))) { \
                        window.__eweDpMutated = true; \
                    } \
                }); \
                obs.observe(root, { childList: true, subtree: true, attributes: true, characterData: true }); \
                window.__eweDpObserver = obs; \
            })()",
        );
    }

    fn wait_for_mutation(&self, context: &str) {
        let _ =
            block_on_future_scoped(self.page.wait_for_observation(context, TIMEOUT, POLL, || {
                self.page
                    .eval("window.__eweDpMutated === true")
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            }));
        let _ = self.page.eval(
            "(() => { \
                if (window.__eweDpObserver) { \
                    window.__eweDpObserver.disconnect(); \
                    window.__eweDpObserver = null; \
                } \
            })()",
        );
        self.settle();
    }

    fn active_element_id(&self) -> Option<String> {
        self.page
            .eval("document.activeElement?.id || null")
            .ok()
            .and_then(|value| value.as_str().map(ToOwned::to_owned))
            .filter(|id| !id.is_empty())
    }
}

impl DatePickerPanel for WebDatePicker<'_> {
    fn act(&mut self, action: Action) -> impl Future<Output = Option<bool>> {
        match action {
            Action::Enter(target) => {
                let id = target_name(target);
                self.wait_for_element(&id);
                if !self.is_enabled(&id) {
                    return ready(Some(false));
                }
                self.arm_mutation_watch();
                click(self.page, &id);
                if matches!(target, Target::Detail) {
                    read(self.page, "panel-title", "DatePicker");
                    self.settle();
                } else {
                    self.wait_for_mutation(&format!("activate #{id}"));
                }
                self.focused_id = self.active_element_id();
                ready(Some(true))
            }
            Action::Focus(target) => {
                let id = target_name(target);
                if !self.is_enabled(&id) {
                    return ready(Some(false));
                }
                let ok = self
                    .page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('{id}'); \
                            if (!el) return false; \
                            el.scrollIntoView({{ block: 'nearest' }}); \
                            el.focus(); \
                            return document.activeElement?.id === '{id}'; \
                        }})()"
                    ))
                    .ok()
                    .and_then(|value| value.as_bool())
                    .unwrap_or(false);
                if ok {
                    self.focused_id = Some(id);
                }
                ready(Some(ok))
            }
            Action::ClickDay(picker, date) => {
                let id = day_name(picker, date);
                self.wait_for_element(&id);
                self.arm_mutation_watch();
                click(self.page, &id);
                self.wait_for_mutation(&format!("click day #{id}"));
                self.focused_id = self.active_element_id();
                ready(None)
            }
            Action::Increment => {
                let target_id = self
                    .active_element_id()
                    .or_else(|| self.focused_id.clone())
                    .expect("Increment requires a focused time segment");
                self.arm_mutation_watch();
                self.page
                    .locator(&format!("#{target_id}"))
                    .press("ArrowUp")
                    .expect("Press ArrowUp on focused time segment");
                self.wait_for_mutation(&format!("increment #{target_id}"));
                self.focused_id = self.active_element_id();
                ready(None)
            }
            Action::Escape => {
                let target_selector = self
                    .active_element_id()
                    .or_else(|| self.focused_id.clone())
                    .map_or_else(|| "body".to_owned(), |id| format!("#{id}"));
                self.arm_mutation_watch();
                self.page
                    .locator(&target_selector)
                    .press("Escape")
                    .expect("Press Escape on active DatePicker surface");
                self.wait_for_mutation("escape date picker popup");
                self.focused_id = self.active_element_id();
                ready(None)
            }
        }
    }

    fn display(&mut self, display: Display) -> impl Future<Output = Option<String>> {
        let id = match display {
            Display::Value(picker) => format!("{}-value", picker_name(picker)),
            Display::DateValue => "date-picker-value".to_owned(),
            Display::TimeValue => "date-picker-time-value".to_owned(),
        };
        let text = self
            .page
            .eval(&format!(
                "document.getElementById('{id}')?.textContent?.trim() ?? null"
            ))
            .ok()
            .and_then(|value| value.as_str().map(ToOwned::to_owned));
        ready(text)
    }

    fn expanded(&mut self, picker: Picker) -> impl Future<Output = Option<bool>> {
        let id = target_name(Target::Open(picker));
        let value = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return null; \
                    const raw = el.getAttribute('aria-expanded') \
                        ?? el.getAttribute('expanded') \
                        ?? el.dataset.expanded; \
                    if (raw === 'true') return true; \
                    if (raw === 'false') return false; \
                    return null; \
                }})()"
            ))
            .ok()
            .and_then(|raw| raw.as_bool());
        ready(value)
    }

    fn present(&mut self, target: Target) -> impl Future<Output = bool> {
        let id = target_name(target);
        let found = self
            .page
            .eval(&format!("document.getElementById('{id}') !== null"))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        ready(found)
    }

    fn focused(&mut self, target: Target) -> impl Future<Output = bool> {
        let id = target_name(target);
        let is_focused = self.active_element_id().as_deref() == Some(id.as_str());
        ready(is_focused)
    }
}

fn run_web_example(example: &Example, name: &str) {
    let ctx = foundation_core::env::host();
    ctx.store(component_explorer::CalendarToday(
        CalendarDate::new(2026, 12, 16).expect("Valid test date"),
    ));
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        match example.start {
            Start::Detail => {
                click(page, "DatePicker");
                read(page, "panel-title", "DatePicker");
            }
            Start::FilteredGallery => {
                let search = page.locator("#component-search");
                search.scroll_into_view().unwrap();
                search.fill("datepicker").unwrap();
                block_on_future_scoped(page.wait_for_observation(
                    "filtered DatePicker preview",
                    TIMEOUT,
                    POLL,
                    || {
                        page.eval(
                            "document.getElementById('gallery-date-picker-range-open') !== null",
                        )
                        .map(|value| (value.as_bool() == Some(true)).then_some(()))
                    },
                ))
                .expect("Wait for DatePicker gallery preview");
            }
        }
        let mut driver = WebDatePicker {
            page,
            focused_id: None,
        };
        block_on_future_scoped(DatePickerSpec::new(&mut driver).act_and_observe(example, name));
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

macro_rules! register_web_case {
    ($example:ident, _) => {};
    ($example:ident, $name:ident) => {
        #[test]
        fn $name() {
            run_web_example(&$example, stringify!($name));
        }
    };
}

macro_rules! register_web_examples {
    ($($example:ident($start:ident, $initial:expr) { $($name:tt => $action:expr, $then:expr,)+ })+) => {
        $(
            const $example: Example = Example {
                start: Start::$start,
                initial: &$initial,
                steps: &[$(Step {
                    name: case_name!($name),
                    action: $action,
                    then: &$then,
                },)+],
            };
        )+

        $($(register_web_case!($example, $name);)+)+
    };
}

date_picker_examples!(register_web_examples);
