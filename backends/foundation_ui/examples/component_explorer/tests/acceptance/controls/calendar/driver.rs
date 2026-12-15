use super::protocol::{CalendarPanel, Example, Input, Item, Key};
use crate::simulated_calendar::{center, click, narrow, reveal, scroll};
use foundation_ui_native::desktop::{px, HeadlessDesktop};

pub(super) struct SimulatedCalendar(HeadlessDesktop);

impl SimulatedCalendar {
    pub(super) async fn setup(server: bool) -> Self {
        Self(crate::explorer(server).await)
    }
}

impl Example {
    fn prefix(self) -> &'static str {
        match self {
            Self::Single => "calendar-single",
            Self::Multiple => "calendar-multiple",
            Self::Disabled => "calendar-disabled",
            Self::Travel => "calendar-days",
            Self::Preview => "gallery-calendar-days",
        }
    }
}

impl Item {
    fn name(self) -> String {
        match self {
            Self::Day(example, year, month, day) => {
                format!("{}-{year:04}-{month:02}-{day:02}", example.prefix())
            }
            Self::Month(example, month) => format!("{}-{month}", example.prefix()),
            Self::PickMonth(month) => format!("calendar-single-pick-month-{month}"),
            Self::PickYear(year) => format!("calendar-single-pick-year-{year}"),
            Self::Previous(example) => format!("{}-previous", example.prefix()),
            Self::Next(example) => format!("{}-next", example.prefix()),
            Self::Reset(Example::Single) => "calendar-reset-single".into(),
            Self::Reset(Example::Multiple) => "calendar-reset-multiple".into(),
            Self::Reset(Example::Disabled) => "calendar-reset-disabled".into(),
            Self::Reset(Example::Travel | Example::Preview) => "calendar-reset".into(),
            Self::Components => "catalog-components".into(),
            Self::Card => "Calendar".into(),
            Self::Back => "panel-back".into(),
            Self::Search => "component-search".into(),
            Self::MonthPicker => "calendar-single-month".into(),
            Self::YearPicker => "calendar-single-year".into(),
            Self::ExampleChooser => "calendar-example-single".into(),
        }
    }
}

impl CalendarPanel for SimulatedCalendar {
    async fn act(&mut self, input: Input) -> bool {
        let desktop = &mut self.0;
        match input {
            Input::Activate(item) => {
                let accepted = desktop.enter_named(&item.name());
                if accepted {
                    desktop.redraw();
                }
                accepted
            }
            Input::Focus(item) => desktop.focus_named(&item.name()),
            Input::Click(item) => {
                click(desktop, &item.name());
                true
            }
            Input::SearchForCalendar => {
                crate::type_into(desktop, "component-search", "calendar");
                true
            }
            Input::Key(key) => {
                desktop.press_key(match key {
                    Key::Left => "left",
                    Key::Right => "right",
                    Key::Enter => "enter",
                });
                if matches!(key, Key::Enter) {
                    desktop.redraw();
                }
                true
            }
            Input::NarrowWindow => {
                narrow(desktop);
                true
            }
            Input::Reveal(example) => {
                let heading = match example {
                    Example::Single => "calendar-single-heading",
                    Example::Multiple => "calendar-multiple-heading",
                    Example::Disabled => "calendar-disabled-heading",
                    Example::Travel | Example::Preview => "calendar-travel-heading",
                };
                reveal(desktop, heading);
                true
            }
            Input::ScrollPageDown
            | Input::ScrollPageUp
            | Input::ScrollOverFebruary
            | Input::ScrollToApril => {
                let (target, x, y) = match input {
                    Input::ScrollPageDown => ("calendar-single-2028-02-01", 0., -2000.),
                    Input::ScrollPageUp => ("calendar-days-2028-03-31", 0., 2000.),
                    Input::ScrollOverFebruary => ("calendar-multiple-2028-02-01", 0., -32.),
                    Input::ScrollToApril => ("calendar-multiple-2028-02-01", -900., 0.),
                    _ => unreachable!(),
                };
                let position = center(desktop, target);
                scroll(desktop, position, px(x), px(y));
                true
            }
            Input::HoverAprilDate => {
                desktop.pointer_hover(center(desktop, "calendar-multiple-2028-04-06"));
                true
            }
        }
    }

    async fn visible(&mut self, item: Item) -> bool {
        self.0.named_bounds(&item.name()).is_some()
    }

    async fn selected(&mut self, item: Item) -> Option<bool> {
        self.0.selected_flag(&item.name())
    }

    async fn focused(&mut self, item: Item) -> bool {
        self.0.focused_name().as_deref() == Some(item.name().as_str())
    }

    async fn text(&mut self, item: Item) -> Option<String> {
        self.0.named_text(&item.name())
    }

    async fn value(&mut self, item: Item) -> Option<String> {
        self.0.named_value(&item.name())
    }
}
