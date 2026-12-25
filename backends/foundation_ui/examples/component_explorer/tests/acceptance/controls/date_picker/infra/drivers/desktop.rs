//! Drive the Date Picker examples in either desktop delivery mode.

use foundation_ui_native::desktop::HeadlessDesktop;
use std::future::{ready, Future};

use super::super::super::{
    dsl::Start,
    protocol::{Action, DatePickerPanel, Display, Picker, Size, Target, TimePart},
};
use crate::simulated_date_picker::{activate, click, open_detail, open_preview};

pub(in crate::date_picker) struct DesktopDatePicker(HeadlessDesktop);

impl DesktopDatePicker {
    pub(in crate::date_picker) async fn setup(server: bool, start: Start) -> Self {
        Self(match start {
            Start::Detail => open_detail(server).await,
            Start::FilteredGallery => open_preview(server).await,
        })
    }
}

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

impl DatePickerPanel for DesktopDatePicker {
    fn act(&mut self, action: Action) -> impl Future<Output = Option<bool>> {
        match action {
            Action::Enter(target) => {
                return ready(Some(activate(&mut self.0, &target_name(target))))
            }
            Action::Focus(target) => return ready(Some(self.0.focus_named(&target_name(target)))),
            Action::ClickDay(picker, date) => click(&mut self.0, &day_name(picker, date)),
            Action::Increment | Action::Escape => {
                let key = match action {
                    Action::Increment => "up",
                    _ => "escape",
                };
                self.0.press_key(key);
                self.0.redraw();
            }
        }
        ready(None)
    }

    fn display(&mut self, display: Display) -> impl Future<Output = Option<String>> {
        let name = match display {
            Display::Value(picker) => format!("{}-value", picker_name(picker)),
            Display::DateValue => "date-picker-value".to_owned(),
            Display::TimeValue => "date-picker-time-value".to_owned(),
        };
        ready(self.0.named_text(&name))
    }

    fn expanded(&mut self, picker: Picker) -> impl Future<Output = Option<bool>> {
        ready(self.0.named_expanded(&target_name(Target::Open(picker))))
    }

    fn present(&mut self, target: Target) -> impl Future<Output = bool> {
        ready(self.0.named_bounds(&target_name(target)).is_some())
    }

    fn focused(&mut self, target: Target) -> impl Future<Output = bool> {
        ready(self.0.focused_name().as_deref() == Some(target_name(target).as_str()))
    }

    fn can_focus(&mut self, target: Target) -> impl Future<Output = bool> {
        ready(self.0.focus_named(&target_name(target)))
    }
}
