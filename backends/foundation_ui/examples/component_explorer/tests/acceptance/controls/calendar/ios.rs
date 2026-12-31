//! Run the shared Calendar executable specification against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    dsl::Step,
    protocol::{CalendarPanel, Check, Example, Input, Item},
    spec::{calendar_scenarios, CalendarSpec},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;

fn example_prefix(example: Example) -> &'static str {
    match example {
        Example::Single => "calendar-single",
        Example::Multiple => "calendar-multiple",
        Example::Disabled => "calendar-disabled",
    }
}

fn item_name(item: Item) -> String {
    match item {
        Item::Day(example, year, month, day) => {
            format!("{}-{year:04}-{month:02}-{day:02}", example_prefix(example))
        }
        Item::PickMonth(month) => format!("calendar-single-pick-month-{month}"),
        Item::PickYear(year) => format!("calendar-single-pick-year-{year}"),
        Item::Previous(example) => format!("{}-previous", example_prefix(example)),
        Item::Next(example) => format!("{}-next", example_prefix(example)),
        Item::MonthPicker => "calendar-single-month".into(),
        Item::YearPicker => "calendar-single-year".into(),
    }
}

struct IosCalendar {
    driver: IosExplorerDriver,
}

impl IosCalendar {
    fn open(mode: VisualRenderMode) -> Self {
        block_on_future_scoped(async {
            let mut driver = IosExplorerDriver::start(mode)
                .await
                .unwrap_or_else(|error| panic!("Start iOS explorer ({}): {error}", mode.slug()));
            driver
                .open_panel("Calendar")
                .await
                .unwrap_or_else(|error| panic!("Open Calendar panel on iOS: {error}"));
            Self { driver }
        })
    }

    fn is_visible_element(state: &IosElementState) -> bool {
        state.exists
            && (state.hittable || !state.enabled)
            && state.frame.is_some_and(|frame| {
                frame.y >= 0.0
                    && frame.y < MAX_VIEWPORT_HEIGHT
                    && frame.width > 0.0
                    && frame.height > 0.0
            })
    }

    async fn scroll_to_element(&mut self, id: &str) -> Option<IosElementState> {
        if let Ok(state) = self.driver.read_element(id).await {
            if Self::is_visible_element(&state) {
                return Some(state);
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let direction = match self.driver.read_element(id).await {
                Ok(state) if Self::is_visible_element(&state) => return Some(state),
                Ok(state) if state.exists && state.frame.is_some_and(|frame| frame.y < 0.0) => {
                    "down"
                }
                _ => "up",
            };
            let _ = self.driver.scroll(direction, None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_visible_element(&state) {
                    return Some(state);
                }
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let _ = self.driver.scroll("down", None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_visible_element(&state) {
                    return Some(state);
                }
            }
        }
        None
    }

    async fn text_of(&mut self, id: &str) -> String {
        let state = self
            .scroll_to_element(id)
            .await
            .unwrap_or_else(|| panic!("Locate iOS element {id} within viewport"));
        let raw = if !state.label.is_empty() {
            state.label
        } else {
            state.value.unwrap_or_default()
        };
        assert!(!raw.is_empty(), "Read text for iOS element {id}");
        raw.trim().to_owned()
    }
}

impl CalendarPanel for IosCalendar {
    async fn act(&mut self, input: Input) -> bool {
        match input {
            Input::Activate(item) | Input::Click(item) => {
                let id = item_name(item);
                let Some(state) = self.scroll_to_element(&id).await else {
                    return false;
                };
                if !state.exists || !state.enabled || !state.hittable {
                    return false;
                }
                self.driver
                    .tap(&id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
                let _ = self.driver.wait_settled().await;
                true
            }
            Input::Reveal(example) => {
                let id = format!("{}-heading", example_prefix(example));
                assert!(
                    self.scroll_to_element(&id).await.is_some(),
                    "Reveal iOS {id} within viewport"
                );
                true
            }
            Input::ScrollToFebruary => {
                assert!(
                    self.scroll_to_element("calendar-multiple-february")
                        .await
                        .is_some(),
                    "Scroll calendar-multiple-february into iOS viewport"
                );
                true
            }
            Input::Appearance { dark } => {
                let state = self
                    .scroll_to_element("ewe-appearance-toggle")
                    .await
                    .unwrap_or_else(|| panic!("Locate iOS ewe-appearance-toggle within viewport"));
                let currently_dark = state.label.to_ascii_lowercase().contains("light");
                if currently_dark != dark {
                    self.driver
                        .tap("ewe-appearance-toggle")
                        .await
                        .unwrap_or_else(|error| panic!("Tap iOS ewe-appearance-toggle: {error}"));
                    let _ = self.driver.wait_settled().await;
                }
                true
            }
            Input::NarrowWindow | Input::Inspect => true,
            _ => false,
        }
    }

    async fn focused(&mut self, item: Item) -> bool {
        self.driver
            .read_element(&item_name(item))
            .await
            .is_ok_and(|state| state.exists && state.hittable)
    }

    async fn verify(&mut self, check: Check) {
        match check {
            Check::PageDescription => {
                assert_eq!(
                    self.text_of("panel-description").await,
                    "A calendar to select a date or date range."
                );
            }
            Check::Months(example, labels) => {
                let prefix = example_prefix(example);
                let frame_id = format!("{prefix}-frame");
                assert!(
                    self.scroll_to_element(&frame_id).await.is_some(),
                    "{frame_id} must scroll into iOS viewport"
                );
                for label in labels {
                    let (month, year) = label.split_once(' ').expect("Month Year label");
                    let region = format!("{prefix}-{}", month.to_ascii_lowercase());
                    let state = self
                        .scroll_to_element(&region)
                        .await
                        .unwrap_or_else(|| panic!("{region} must be visible in iOS viewport"));
                    assert!(state.exists, "{region} must exist");
                    if labels.len() == 1 {
                        assert_eq!(self.text_of(&format!("{prefix}-month")).await, month);
                        assert_eq!(self.text_of(&format!("{prefix}-year")).await, year);
                    } else {
                        assert_eq!(self.text_of(&format!("{region}-title")).await, *label);
                    }
                }
            }
            Check::Selection(example, year, month, count, selected) => {
                for day in 1..=count {
                    let id = item_name(Item::Day(example, year, month, day));
                    let state = self
                        .driver
                        .read_element(&id)
                        .await
                        .unwrap_or_else(|error| panic!("Read iOS {id}: {error}"));
                    assert!(state.exists, "{id} must exist");
                    assert_eq!(state.selected, selected == Some(day), "{id} selected");
                }
            }
            Check::Choices(years) => {
                let count = if years { 20 } else { 12 };
                for i in 0..count {
                    let (item, active) = if years {
                        let year = 2016 + u16::try_from(i).unwrap();
                        (Item::PickYear(year), year == 2026)
                    } else {
                        (Item::PickMonth(u8::try_from(i).unwrap() + 1), i == 11)
                    };
                    let id = item_name(item);
                    let state = self
                        .scroll_to_element(&id)
                        .await
                        .unwrap_or_else(|| panic!("{id} must be visible in iOS viewport"));
                    assert!(state.exists, "{id} must exist");
                    assert_eq!(state.selected, active, "{id} active");
                }
            }
            Check::Week(days) => {
                for item in days {
                    let Item::Day(_, _, _, day) = item else {
                        unreachable!()
                    };
                    assert_eq!(self.text_of(&item_name(item)).await, day.to_string());
                }
            }
            Check::Blocked(item) => {
                let id = item_name(item);
                let state = self
                    .scroll_to_element(&id)
                    .await
                    .unwrap_or_else(|| panic!("Blocked day {id} must be visible in iOS viewport"));
                assert!(!state.enabled, "{id} must be disabled");
                assert!(!state.selected, "{id} must stay unselected");
            }
            _ => {}
        }
    }
}

fn run_ios_scenario(mode: VisualRenderMode, steps: &[Step], name: &str) {
    let mut panel = IosCalendar::open(mode);
    block_on_future_scoped(async {
        CalendarSpec::new(&mut panel)
            .act_and_observe(steps, name)
            .await;
        let _ = panel.driver.finish().await;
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

macro_rules! ios_case {
    ($mode:expr, $group:ident, $name:ident) => {
        #[valtron_test]
        fn $name() {
            run_ios_scenario($mode, $group, stringify!($name));
        }
    };
}

macro_rules! register_mode {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            ios_case!($mode, OPEN, open_calendar);
            ios_case!($mode, SINGLE, select_december_fifteen);
            ios_case!($mode, PAGING, next_crosses_year);
            ios_case!($mode, PAGING, previous_restores_december);
            ios_case!($mode, WIDE, advance_three_months_by_one);
            ios_case!($mode, WIDE, select_multiple_month_day);
            ios_case!($mode, RECURRING, select_available_tuesday);
            ios_case!($mode, RECURRING, reject_wednesday);
            ios_case!($mode, MONTHS, show_twelve_months);
            ios_case!($mode, MONTHS, choose_february);
            ios_case!($mode, YEARS, show_twenty_years);
            ios_case!($mode, YEARS, choose_year_2028);
            ios_case!($mode, LEAP, select_leap_day);
        }
    };
}

register_mode!(server_rendered, VisualRenderMode::ServerRendered);
register_mode!(on_device, VisualRenderMode::OnDevice);
