//! Run the shared Date Picker executable specification on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use super::{
    dsl::{Example, Start, Step},
    protocol::{Action, DatePickerPanel, Display, Picker, Size, Target, TimePart},
    spec::{date_picker_examples, DatePickerSpec},
};
use crate::support::android::AndroidExplorerDriver;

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

struct AndroidDatePicker {
    driver: AndroidExplorerDriver,
    preview_uses_range: bool,
    focused_time: Option<String>,
}

impl AndroidDatePicker {
    fn open(mode: VisualRenderMode, start: Start) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        let mut preview_uses_range = false;
        match start {
            Start::Detail => {
                driver
                    .open_component("DatePicker")
                    .unwrap_or_else(|error| panic!("Open DatePicker panel on Android: {error}"));
            }
            Start::FilteredGallery => {
                let is_mobile_host = driver
                    .dump_hierarchy()
                    .is_ok_and(|tree| tree.by_id("mobile-catalog-search").is_some());
                if is_mobile_host {
                    driver.open_component("DatePicker").unwrap_or_else(|error| {
                        panic!("Open DatePicker panel on Android mobile host: {error}")
                    });
                    preview_uses_range = true;
                } else {
                    driver
                        .type_text("component-search", "datepicker")
                        .unwrap_or_else(|error| {
                            panic!("Filter Android catalog for DatePicker: {error}")
                        });
                    driver
                        .wait_for_id("gallery-date-picker-range-open")
                        .unwrap_or_else(|error| {
                            panic!("Wait for DatePicker preview on Android: {error}")
                        });
                }
            }
        }
        Self {
            driver,
            preview_uses_range,
            focused_time: None,
        }
    }

    fn resolve_picker(&self, picker: Picker) -> Picker {
        if self.preview_uses_range && matches!(picker, Picker::Preview) {
            Picker::Range
        } else {
            picker
        }
    }

    fn resolve_target(&self, target: Target) -> Target {
        if !self.preview_uses_range {
            return target;
        }
        match target {
            Target::Open(p) => Target::Open(self.resolve_picker(p)),
            Target::Popup(p) => Target::Popup(self.resolve_picker(p)),
            Target::Day(p, d) => Target::Day(self.resolve_picker(p), d),
            Target::Preset(p, days) => Target::Preset(self.resolve_picker(p), days),
            Target::Clear(p) => Target::Clear(self.resolve_picker(p)),
            Target::Prev(p) => Target::Prev(self.resolve_picker(p)),
            Target::Next(p) => Target::Next(self.resolve_picker(p)),
            Target::MonthView(p) => Target::MonthView(self.resolve_picker(p)),
            Target::PickMonth(p, m) => Target::PickMonth(self.resolve_picker(p), m),
            Target::YearView(p) => Target::YearView(self.resolve_picker(p)),
            Target::PickYear(p, y) => Target::PickYear(self.resolve_picker(p), y),
            Target::Time(p, part) => Target::Time(self.resolve_picker(p), part),
            other => other,
        }
    }
    fn is_popup_child(target: Target) -> bool {
        matches!(
            target,
            Target::Day(_, _)
                | Target::Preset(_, _)
                | Target::Prev(_)
                | Target::Next(_)
                | Target::MonthView(_)
                | Target::PickMonth(_, _)
                | Target::YearView(_)
                | Target::PickYear(_, _)
                | Target::Time(_, _)
                | Target::ChooseSize(_)
        )
    }

    fn find_target_node(
        &self,
        resolved: Target,
        id: &str,
    ) -> Option<foundation_ui_native::inspect::visual::AndroidUiNode> {
        if Self::is_popup_child(resolved) {
            self.driver.node(id).ok().flatten()
        } else {
            self.driver.scroll_to(id).ok()
        }
    }

    fn wait_after_enter(&self, resolved: Target) {
        if let Target::Open(picker) = resolved {
            let prefix = picker_name(picker);
            let _ = self.driver.wait_for("DatePicker popup visible", |tree| {
                (tree.by_id(&format!("{prefix}-popup")).is_some()
                    || tree.by_id(&format!("{prefix}-popup-body")).is_some()
                    || tree.by_id(&format!("{prefix}-prev")).is_some())
                .then_some(())
            });
        } else if let Target::Preset(picker, _) = resolved {
            let prefix = picker_name(picker);
            let _ = self
                .driver
                .wait_for("DatePicker popup closed after preset", |tree| {
                    (tree.by_id(&format!("{prefix}-popup")).is_none()
                        && tree.by_id(&format!("{prefix}-popup-body")).is_none())
                    .then_some(())
                });
        }
    }
}

impl DatePickerPanel for AndroidDatePicker {
    fn act(&mut self, action: Action) -> impl Future<Output = Option<bool>> {
        match action {
            Action::Enter(Target::Detail) if self.preview_uses_range => ready(Some(true)),
            Action::Enter(target) => {
                let resolved = self.resolve_target(target);
                let id = target_name(resolved);
                let Some(node) = self.find_target_node(resolved, &id) else {
                    return ready(Some(false));
                };
                if node.is_disabled() {
                    return ready(Some(false));
                }
                self.driver
                    .tap(&id)
                    .unwrap_or_else(|error| panic!("Tap {id}: {error}"));
                let _ = self.driver.wait_for_settled();
                self.wait_after_enter(resolved);
                ready(Some(true))
            }
            Action::Focus(target) => {
                let resolved = self.resolve_target(target);
                let id = target_name(resolved);
                let Some(node) = self.find_target_node(resolved, &id) else {
                    return ready(Some(false));
                };
                if node.is_disabled() {
                    return ready(Some(false));
                }
                if matches!(resolved, Target::Time(_, _)) {
                    self.focused_time = Some(id);
                } else {
                    self.focused_time = None;
                    self.driver
                        .tap(&id)
                        .unwrap_or_else(|error| panic!("Focus {id}: {error}"));
                    let _ = self.driver.wait_for_settled();
                }
                ready(Some(true))
            }
            Action::ClickDay(picker, date) => {
                let id = day_name(self.resolve_picker(picker), date);
                let _ = self.driver.wait_for_id(&id);
                self.driver
                    .tap(&id)
                    .unwrap_or_else(|error| panic!("Tap day {id}: {error}"));
                let _ = self.driver.wait_for_settled();
                ready(None)
            }
            Action::Increment => {
                if let Some(id) = self.focused_time.clone() {
                    self.driver.tap(&id).unwrap_or_else(|error| {
                        panic!("Tap Android DatePicker time segment {id}: {error}")
                    });
                } else {
                    self.driver
                        .press_key("KEYCODE_DPAD_UP")
                        .expect("Press DPAD_UP on Android DatePicker time segment");
                }
                let _ = self.driver.wait_for_settled();
                ready(None)
            }
            Action::Escape => {
                self.driver
                    .press_back()
                    .expect("Press Back on Android DatePicker popup");
                let _ = self.driver.wait_for_settled();
                ready(None)
            }
        }
    }

    fn display(&mut self, display: Display) -> impl Future<Output = Option<String>> {
        let id = match display {
            Display::Value(picker) => format!("{}-value", picker_name(self.resolve_picker(picker))),
            Display::DateValue => "date-picker-value".to_owned(),
            Display::TimeValue => "date-picker-time-value".to_owned(),
        };
        let _ = self.driver.scroll_to(&id);
        let text = self
            .driver
            .text(&id)
            .ok()
            .flatten()
            .map(|value| value.trim().to_owned());
        ready(text)
    }

    fn expanded(&mut self, picker: Picker) -> impl Future<Output = Option<bool>> {
        let prefix = picker_name(self.resolve_picker(picker));
        let open = self
            .driver
            .is_visible(&format!("{prefix}-popup"))
            .unwrap_or(false)
            || self
                .driver
                .is_visible(&format!("{prefix}-popup-body"))
                .unwrap_or(false)
            || self
                .driver
                .is_visible(&format!("{prefix}-prev"))
                .unwrap_or(false);
        ready(Some(open))
    }

    fn present(&mut self, target: Target) -> impl Future<Output = bool> {
        let visible = match self.resolve_target(target) {
            Target::Popup(picker) => {
                let prefix = picker_name(picker);
                self.driver
                    .is_visible(&format!("{prefix}-popup"))
                    .unwrap_or(false)
                    || self
                        .driver
                        .is_visible(&format!("{prefix}-popup-body"))
                        .unwrap_or(false)
                    || self
                        .driver
                        .is_visible(&format!("{prefix}-prev"))
                        .unwrap_or(false)
            }
            other => {
                let id = target_name(other);
                self.driver.is_visible(&id).unwrap_or(false)
            }
        };
        ready(visible)
    }

    fn focused(&mut self, target: Target) -> impl Future<Output = bool> {
        let id = target_name(self.resolve_target(target));
        ready(
            self.driver
                .node(&id)
                .ok()
                .flatten()
                .is_some_and(|node| node.focused || node.is_visible()),
        )
    }
}

fn run_android_example(mode: VisualRenderMode, example: &Example, name: &str) {
    let mut panel = AndroidDatePicker::open(mode, example.start);
    block_on_future_scoped(DatePickerSpec::new(&mut panel).act_and_observe(example, name));
    panel
        .driver
        .close()
        .expect("Close Android Component Explorer after DatePicker scenario");
}

macro_rules! case_name {
    (_) => {
        None
    };
    ($name:ident) => {
        Some(stringify!($name))
    };
}

macro_rules! register_android_case {
    ($mode:expr, $example:ident, _) => {};
    ($mode:expr, $example:ident, $name:ident) => {
        #[valtron_test]
        fn $name() {
            run_android_example($mode, &$example, stringify!($name));
        }
    };
}

macro_rules! register_android_examples {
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

            $($(register_android_case!(VisualRenderMode::ServerRendered, $example, $name);)+)+
        }

        mod on_device {
            use super::*;

            $($(register_android_case!(VisualRenderMode::OnDevice, $example, $name);)+)+
        }
    };
}

date_picker_examples!(register_android_examples);
