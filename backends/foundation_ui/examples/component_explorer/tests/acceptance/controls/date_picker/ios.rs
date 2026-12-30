//! Run the shared Date Picker executable specification against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    dsl::{Example, Start, Step},
    protocol::{Action, DatePickerPanel, Display, Picker, Size, Target, TimePart},
    spec::{date_picker_examples, DatePickerSpec},
};
use crate::support::ios::IosExplorerDriver;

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

const MAX_SCROLL_STEPS: usize = 8;

struct IosDatePicker<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosDatePicker<'_> {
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
}

impl DatePickerPanel for IosDatePicker<'_> {
    async fn act(&mut self, action: Action) -> Option<bool> {
        match action {
            Action::Enter(target) => {
                let id = target_name(target);
                let _ = self.scroll_to_element(&id).await;
                let Ok(state) = self.driver.read_element(&id).await else {
                    return Some(false);
                };
                if !state.exists || !state.enabled {
                    return Some(false);
                }
                self.driver
                    .tap(&id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
                let _ = self.driver.wait_settled().await;
                Some(true)
            }
            Action::Focus(target) => {
                let id = target_name(target);
                let _ = self.scroll_to_element(&id).await;
                let Ok(state) = self.driver.read_element(&id).await else {
                    return Some(false);
                };
                if !state.exists || !state.enabled {
                    return Some(false);
                }
                self.driver
                    .tap(&id)
                    .await
                    .unwrap_or_else(|error| panic!("Focus iOS {id}: {error}"));
                let _ = self.driver.wait_settled().await;
                Some(true)
            }
            Action::ClickDay(picker, date) => {
                let id = day_name(picker, date);
                let _ = self.scroll_to_element(&id).await;
                self.driver
                    .tap(&id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS day {id}: {error}"));
                let _ = self.driver.wait_settled().await;
                None
            }
            Action::Increment => {
                self.driver
                    .press_key("up")
                    .await
                    .expect("Press up on iOS DatePicker time segment");
                let _ = self.driver.wait_settled().await;
                None
            }
            Action::Escape => {
                self.driver
                    .press_key("escape")
                    .await
                    .expect("Press escape on iOS DatePicker popup");
                let _ = self.driver.wait_settled().await;
                None
            }
        }
    }

    async fn display(&mut self, display: Display) -> Option<String> {
        let id = match display {
            Display::Value(picker) => format!("{}-value", picker_name(picker)),
            Display::DateValue => "date-picker-value".to_owned(),
            Display::TimeValue => "date-picker-time-value".to_owned(),
        };
        let _ = self.scroll_to_element(&id).await;
        let state = self.driver.read_element(&id).await.ok()?;
        if !state.exists {
            return None;
        }
        let text = if state.label.trim().is_empty() {
            state.value.unwrap_or_default()
        } else {
            state.label
        };
        Some(text.trim().to_owned())
    }

    async fn expanded(&mut self, picker: Picker) -> Option<bool> {
        let prefix = picker_name(picker);
        let popup = format!("{prefix}-popup");
        let body = format!("{prefix}-popup-body");
        let prev = format!("{prefix}-prev");
        let states = self
            .driver
            .read_elements(&[&popup, &body, &prev])
            .await
            .unwrap_or_else(|error| panic!("Read iOS popup elements for {prefix}: {error}"));
        Some(states.iter().any(|state| state.exists))
    }

    async fn present(&mut self, target: Target) -> bool {
        match target {
            Target::Popup(picker) => {
                let prefix = picker_name(picker);
                let popup = format!("{prefix}-popup");
                let body = format!("{prefix}-popup-body");
                let prev = format!("{prefix}-prev");
                self.driver
                    .read_elements(&[&popup, &body, &prev])
                    .await
                    .is_ok_and(|states| states.iter().any(|state| state.exists))
            }
            other => {
                let id = target_name(other);
                let _ = self.scroll_to_element(&id).await;
                self.driver
                    .read_element(&id)
                    .await
                    .is_ok_and(|state| state.exists)
            }
        }
    }

    async fn focused(&mut self, target: Target) -> bool {
        let id = target_name(target);
        let _ = self.scroll_to_element(&id).await;
        self.driver
            .read_element(&id)
            .await
            .is_ok_and(|state| state.exists && state.enabled)
    }
}

fn run_ios_example(mode: VisualRenderMode, example: &Example, name: &str) {
    block_on_future_scoped(async {
        let mut driver = IosExplorerDriver::start(mode)
            .await
            .unwrap_or_else(|error| panic!("Start iOS Explorer ({mode:?}): {error}"));
        match example.start {
            Start::Detail => {
                driver
                    .open_panel("DatePicker")
                    .await
                    .expect("Open DatePicker panel on iOS");
            }
            Start::FilteredGallery => {
                driver
                    .type_text("component-search", "datepicker")
                    .await
                    .expect("Filter iOS catalog for DatePicker");
                driver
                    .wait_for_element(
                        "gallery-date-picker-range-open",
                        "DatePicker gallery preview",
                        |state| state.exists,
                    )
                    .await
                    .expect("Wait for DatePicker preview on iOS");
            }
        }
        let mut panel = IosDatePicker {
            driver: &mut driver,
        };
        DatePickerSpec::new(&mut panel)
            .act_and_observe(example, name)
            .await;
        driver.finish().await.expect("Finish iOS Explorer session");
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

macro_rules! register_ios_case {
    ($mode:expr, $example:ident, _) => {};
    ($mode:expr, $example:ident, $name:ident) => {
        #[valtron_test]
        fn $name() {
            run_ios_example($mode, &$example, stringify!($name));
        }
    };
}

macro_rules! register_ios_examples {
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

        mod server_rendered {
            use super::*;

            $($(register_ios_case!(VisualRenderMode::ServerRendered, $example, $name);)+)+
        }

        mod on_device {
            use super::*;

            $($(register_ios_case!(VisualRenderMode::OnDevice, $example, $name);)+)+
        }
    };
}

date_picker_examples!(register_ios_examples);
