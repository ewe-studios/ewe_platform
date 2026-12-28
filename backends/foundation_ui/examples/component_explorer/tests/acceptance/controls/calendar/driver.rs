use super::protocol::{CalendarPanel, Check, Example, Input, Item};
use crate::simulated_calendar::{center, click, narrow, open, reveal, scroll};
use foundation_ui_native::desktop::{HeadlessDesktop, px};
use std::future::{Future, ready};

pub(super) struct SimulatedCalendar(HeadlessDesktop);

impl SimulatedCalendar {
    pub(super) async fn setup(server: bool) -> Self {
        Self(open(server).await)
    }
}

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

fn text(desktop: &mut HeadlessDesktop, name: &str, expected: &str) {
    assert_eq!(
        desktop.named_text(name).as_deref(),
        Some(expected),
        "{name}"
    );
}

fn choices(desktop: &mut HeadlessDesktop, years: bool) {
    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let columns = if years { 5 } else { 3 };
    let mut centers = Vec::new();
    for i in 0..columns * 4 {
        let (item, label, active) = if years {
            let year = 2016 + u16::try_from(i).unwrap();
            (Item::PickYear(year), year.to_string(), year == 2026)
        } else {
            (
                Item::PickMonth(u8::try_from(i).unwrap() + 1),
                months[i].to_string(),
                i == 11,
            )
        };
        let name = item.name();
        text(desktop, &name, &label);
        assert_eq!(desktop.selected_flag(&name), Some(active), "{name}");
        centers.push(center(desktop, &name));
        if i % columns != 0 {
            assert_eq!(centers[i].y, centers[i - 1].y);
            assert!(centers[i].x > centers[i - 1].x);
        }
        if i >= columns {
            assert_eq!(centers[i].x, centers[i - columns].x);
            assert!(centers[i].y > centers[i - columns].y);
        }
    }
    assert!(desktop.named_bounds("calendar-single-2026-12-15").is_none());
    if years {
        for year in [2015, 2036] {
            assert!(desktop.named_bounds(&Item::PickYear(year).name()).is_none());
        }
    } else {
        assert!(desktop.named_bounds(&Item::PickMonth(13).name()).is_none());
        for arrow in [Item::Previous(Example::Single), Item::Next(Example::Single)] {
            assert!(!desktop.focus_named(&arrow.name()));
            assert!(!desktop.enter_named(&arrow.name()));
        }
        text(desktop, &Item::PickMonth(12).name(), "December");
    }
}

impl CalendarPanel for SimulatedCalendar {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let desktop = &mut self.0;
        match input {
            Input::Activate(item) => {
                let accepted = desktop.enter_named(&item.name());
                desktop.redraw();
                return ready(accepted);
            }
            Input::Focus(item) => return ready(desktop.focus_named(&item.name())),
            Input::Click(item) => click(desktop, &item.name()),
            Input::Key(key) => desktop.press_key(key),
            Input::NarrowWindow => narrow(desktop),
            Input::Reveal(example) => reveal(desktop, &format!("{}-heading", example.prefix())),
            Input::ScrollToFebruary => {
                let target = "calendar-multiple-february";
                let viewport = desktop.named_bounds("calendar-multiple-viewport").unwrap();
                let before = desktop.named_bounds(target).unwrap();
                assert!(before.right() > viewport.right());
                let others = ["calendar-single-heading", "calendar-disabled-heading"];
                let initial = others.map(|name| center(desktop, name));
                let position = center(desktop, "calendar-multiple-2026-12-01");
                scroll(desktop, position, px(-900.), px(0.));
                assert_eq!(initial, others.map(|name| center(desktop, name)));
                assert_eq!(before.top(), desktop.named_bounds(target).unwrap().top());
            }
            Input::Appearance { dark } => {
                if desktop.is_dark() != dark {
                    assert!(desktop.enter_named("catalog-theme"));
                    desktop.redraw();
                }
                assert_eq!(desktop.is_dark(), dark);
            }
            Input::Inspect => desktop.redraw(),
        }
        ready(true)
    }

    fn focused(&mut self, item: Item) -> impl Future<Output = bool> {
        ready(self.0.focused_name().as_deref() == Some(item.name().as_str()))
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        let d = &mut self.0;
        match check {
            Check::PageDescription => {
                text(
                    d,
                    "panel-description",
                    "A calendar to select a date or date range.",
                );
            }
            Check::SectionText => section_text(d),
            Check::SectionOrder => section_order(d),
            Check::GridGeometry(example) => geometry(d, example),
            Check::NoExtraControls => {
                for extra in [
                    "calendar-travel-heading",
                    "calendar-reset",
                    "calendar-reset-single",
                    "calendar-reset-multiple",
                    "calendar-reset-disabled",
                    "calendar-example-single",
                ] {
                    assert!(d.named_bounds(extra).is_none(), "{extra}");
                }
            }
            Check::Navigation => navigation(d),
            Check::Months(example, labels) => months(d, example, labels),
            Check::Selection(example, year, month, count, selected) => {
                for day in 1..=count {
                    let name = Item::Day(example, year, month, day).name();
                    assert_eq!(
                        d.selected_flag(&name),
                        Some(selected == Some(day)),
                        "{name}"
                    );
                }
                assert!(
                    d.named_bounds(&Item::Day(example, year, month, count + 1).name())
                        .is_none()
                );
            }
            Check::Week(days) => {
                let points = days.map(|item| {
                    let Item::Day(_, _, _, day) = item else {
                        unreachable!()
                    };
                    text(d, &item.name(), &day.to_string());
                    center(d, &item.name())
                });
                for pair in points.windows(2) {
                    assert_eq!(pair[0].y, pair[1].y);
                    assert_eq!(pair[1].x - pair[0].x, px(32.));
                }
                let tuesday = if matches!(days[0], Item::Day(_, 2026, _, _)) {
                    points[2]
                } else {
                    points[1]
                };
                assert_eq!(tuesday.x, center(d, "calendar-single-frame").x - px(32.));
            }
            Check::Today(example, selected) => today_face(d, example, selected),
            Check::Choices(years) => choices(d, years),
            Check::FebruaryInView => {
                let grid = d.named_bounds("calendar-multiple-february").unwrap();
                let viewport = d.named_bounds("calendar-multiple-viewport").unwrap();
                assert!(grid.left() >= viewport.left() && grid.right() <= viewport.right());
                let page = d.named_bounds("panel-detail-scroll").unwrap();
                assert!(grid.top() >= page.top() && grid.bottom() <= page.bottom());
            }
            Check::Blocked(item) => {
                assert!(!d.focus_named(&item.name()));
                assert!(!d.enter_named(&item.name()));
                assert_eq!(d.selected_flag(&item.name()), Some(false));
            }
        }
        ready(())
    }
}

fn section_text(d: &mut HeadlessDesktop) {
    use Example::*;
    text(d, "panel-title", "Calendar");
    for (example, title, description) in [
        (Single, "Single month", "Single-date selection."),
        (Multiple, "Multiple months", "Three months shown together."),
        (
            Disabled,
            "Disabled dates",
            "Recurring unavailable weekdays.",
        ),
    ] {
        let prefix = example.prefix();
        let heading = format!("{prefix}-heading");
        let caption = format!("{prefix}-description");
        text(d, &heading, title);
        text(d, &caption, description);
    }
}

fn section_order(d: &mut HeadlessDesktop) {
    use Example::*;
    let mut bottom = d.named_bounds("panel-description").unwrap().bottom();
    for example in [Single, Multiple, Disabled] {
        let prefix = example.prefix();
        let heading = format!("{prefix}-heading");
        let caption = format!("{prefix}-description");
        let h = d.named_bounds(&heading).unwrap();
        let c = d.named_bounds(&caption).unwrap();
        let frame = d.named_bounds(&format!("{prefix}-frame")).unwrap();
        assert!(bottom < h.top() && h.bottom() <= c.top() && c.bottom() < frame.top());
        assert_eq!(h.left(), c.left());
        assert_eq!(h.left(), frame.left());
        bottom = frame.bottom();
    }
}

fn geometry(d: &mut HeadlessDesktop, example: Example) {
    use Example::*;
    let prefix = example.prefix();
    let frame = d.named_bounds(&format!("{prefix}-frame")).unwrap();
    let wide = matches!(example, Multiple);
    let height = if wide { 332. } else { 286. };
    assert!(
        (frame.size.height - px(height)).abs() <= px(2.),
        "{prefix} {frame:?}"
    );
    let first = center(d, &Item::Day(example, 2026, 12, 1).name());
    let second = center(d, &Item::Day(example, 2026, 12, 2).name());
    let following = center(d, &Item::Day(example, 2026, 12, 8).name());
    assert_eq!(first.y, second.y);
    assert_eq!(first.x, following.x);
    assert_eq!(second.x - first.x, px(32.));
    assert_eq!(following.y - first.y, px(32.));
    if wide {
        let jan = center(d, "calendar-multiple-2027-01-01");
        let feb = center(d, "calendar-multiple-2027-02-01");
        assert_eq!(first.y - jan.y, px(16.));
        assert_eq!(first.y, feb.y);
        assert!((jan.x - frame.center().x - px(64.)).abs() <= px(2.));
        assert!((feb.x - first.x - px(448.)).abs() <= px(2.));
    } else {
        assert!((first.x - frame.center().x + px(32.)).abs() <= px(2.));
        assert!((first.y - frame.top() - px(112.)).abs() <= px(2.));
    }
}

fn navigation(d: &mut HeadlessDesktop) {
    use Example::*;
    for example in [Single, Multiple, Disabled] {
        let prev = Item::Previous(example).name();
        let next = Item::Next(example).name();
        let left = center(d, &prev);
        let right = center(d, &next);
        let frame = d
            .named_bounds(&format!("{}-frame", example.prefix()))
            .unwrap();
        let half = if matches!(example, Multiple) {
            343.
        } else {
            95.
        };
        assert_eq!(left.y, right.y);
        assert!((frame.center().x - left.x - px(half)).abs() <= px(2.));
        assert!((right.x - frame.center().x - px(half)).abs() <= px(2.));
        for (button, file) in [(prev, "chevron-left.svg"), (next, "chevron-right.svg")] {
            let icon = format!("{button}-icon");
            let source = d.image_source(&icon).expect("Read calendar chevron");
            assert_eq!(source.rsplit('/').next(), Some(file));
            let bounds = d.named_bounds(&icon).unwrap();
            assert_eq!(bounds.size, gpui::size(px(16.), px(16.)));
            assert_eq!(bounds.center(), center(d, &button));
        }
    }
}

fn months(d: &mut HeadlessDesktop, example: Example, labels: &[&str]) {
    let prefix = example.prefix();
    let mut last = None;
    for label in labels {
        let (month, year) = label.split_once(' ').unwrap();
        let region = format!("{prefix}-{}", month.to_ascii_lowercase());
        if labels.len() == 1 {
            text(d, &format!("{prefix}-month"), month);
            text(d, &format!("{prefix}-year"), year);
        } else {
            text(d, &format!("{region}-title"), label);
        }
        let bounds = d.named_bounds(&region).unwrap();
        if let Some(right) = last {
            assert!(right <= bounds.left());
        }
        last = Some(bounds.right());
    }
    for month in [
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
    ] {
        if !labels
            .iter()
            .any(|s| s.to_ascii_lowercase().starts_with(month))
        {
            assert!(
                d.named_bounds(&format!("{prefix}-{month}")).is_none(),
                "{prefix} {month}"
            );
        }
    }
}

fn today_face(d: &mut HeadlessDesktop, example: Example, selected: Option<u8>) {
    use Example::*;
    reveal(d, &format!("{}-heading", example.prefix()));
    // Kit default-theme.json supplies the accent and primary color pairs.
    let (accent, primary) = if d.is_dark() {
        ((0x22_2222, "#fafafa"), (0xfa_fafa, "#171717"))
    } else {
        ((0xf5_f5f5, "#171717"), (0x17_1717, "#fafafa"))
    };
    let scale = d.scale_factor();
    let quads = d.painted_quads();
    let [ordinary, previous, today] = [14, 15, 16].map(|day| {
        let name = Item::Day(example, 2026, 12, day).name();
        let bounds = d.named_bounds(&name).unwrap().scale(scale);
        let face = quads
            .iter()
            .rev()
            .find(|q| {
                q.bounds.contains(&bounds.center())
                    && q.content_mask.bounds.contains(&bounds.center())
                    && !q.background.is_transparent()
            })
            .unwrap_or_else(|| panic!("Read background for {name}"));
        let active = selected == Some(day);
        assert_eq!(d.selected_flag(&name), Some(active), "{name}");
        if active || day == 16 {
            let (fill, ink) = if active { primary } else { accent };
            let opacity = if matches!(example, Disabled) && day == 16 {
                0.5
            } else {
                1.
            };
            let expected: gpui::Background = gpui::rgb(fill).into();
            assert_eq!(face.bounds, bounds, "Fill the day cell for {name}");
            assert!(
                face.background == expected.opacity(opacity),
                "{name} needs #{fill:06x} at opacity {opacity}"
            );
            let color = d
                .named_text_color(&name)
                .unwrap_or_else(|| panic!("Read text color for {name}"));
            assert_eq!(color.to_ascii_lowercase(), ink, "{name}");
        }
        face.background
    });
    assert_ne!(today, ordinary, "Today in {example:?}");
    assert_ne!(today, previous);
    assert_eq!(previous != ordinary, selected == Some(15));
}
