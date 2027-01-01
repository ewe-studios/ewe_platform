//! Run the shared Calendar executable specification against the live Android host.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidBounds, VisualRenderMode};

use super::{
    dsl::Step,
    protocol::{CalendarPanel, Check, Example, Input, Item},
    spec::{calendar_scenarios, CalendarSpec},
};
use crate::support::android::AndroidExplorerDriver;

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

struct AndroidCalendar {
    driver: AndroidExplorerDriver,
}

impl AndroidCalendar {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Calendar")
            .unwrap_or_else(|error| panic!("Open Calendar panel on Android: {error}"));
        Self { driver }
    }

    fn ensure_visible(&self, id: &str) -> AndroidBounds {
        let mut node = self
            .driver
            .scroll_to(id)
            .unwrap_or_else(|error| panic!("Scroll to Android {id}: {error}"));
        for _ in 0..3 {
            if node.bounds.top >= 0 && node.bounds.bottom < 2240 {
                break;
            }
            let dy = if node.bounds.top < 0 {
                -((340 - node.bounds.top).clamp(160, 800))
            } else {
                (node.bounds.top - 340).clamp(160, 800)
            };
            let _ = self.driver.ui().swipe(540, 1400, 540, 1400 - dy, 650);
            let _ = self.driver.wait_for_settled();
            if let Ok(Some(updated)) = self.driver.node(id) {
                if updated.is_visible() {
                    node = updated;
                }
            }
        }
        assert!(
            node.bounds.top >= 0 && node.bounds.bottom <= 2400,
            "Android element {id} clipped vertically: {:?}",
            node.bounds
        );
        node.bounds
    }

    fn text_of(&self, id: &str) -> String {
        self.ensure_visible(id);
        self.driver
            .text(id)
            .ok()
            .flatten()
            .unwrap_or_else(|| panic!("Read text for Android element {id}"))
            .trim()
            .to_owned()
    }

    fn verify_months(&self, example: Example, labels: &[&str]) {
        let prefix = example_prefix(example);
        self.ensure_visible(&format!("{prefix}-frame"));
        for label in labels {
            let (month, year) = label.split_once(' ').expect("Month Year label");
            let region = format!("{prefix}-{}", month.to_ascii_lowercase());
            self.ensure_visible(&region);
            if labels.len() == 1 {
                assert_eq!(self.text_of(&format!("{prefix}-month")), month);
                assert_eq!(self.text_of(&format!("{prefix}-year")), year);
            } else {
                let title_id = format!("{region}-title");
                let title_bounds = self.ensure_visible(&title_id);
                assert_eq!(self.text_of(&title_id), *label);
                assert!(
                    title_bounds.height() < 90,
                    "{title_id} must render on one line (height={}px)",
                    title_bounds.height()
                );
            }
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
                    !self
                        .driver
                        .is_visible(&format!("{prefix}-{month}"))
                        .unwrap_or(false),
                    "{prefix}-{month} must not be present"
                );
            }
        }
    }

    fn verify_grid_geometry(&self, example: Example) {
        let prefix = example_prefix(example);
        let frame = self.ensure_visible(&format!("{prefix}-frame"));
        assert!(
            frame.left >= 0 && frame.right <= 1080,
            "{prefix}-frame must stay within viewport: {frame:?}"
        );
        // Full week Sunday 2026-12-06 .. Saturday 2026-12-12 must align in 7 non-overlapping columns.
        let mut cols = Vec::with_capacity(7);
        for day in 6..=12_u8 {
            let id = item_name(Item::Day(example, 2026, 12, day));
            let b = self.ensure_visible(&id);
            assert!(
                b.left >= frame.left && b.right <= frame.right,
                "{id} {b:?} must fit inside {prefix}-frame {frame:?}"
            );
            cols.push((id, b));
        }
        let widths: Vec<i32> = cols.iter().map(|(_, b)| b.width()).collect();
        let min_w = *widths.iter().min().unwrap();
        let max_w = *widths.iter().max().unwrap();
        assert!(
            min_w >= 84 && (max_w - min_w) <= 18,
            "{prefix} 7-column widths must be uniform and uncrowded: {widths:?}"
        );
        for pair in cols.windows(2) {
            assert_eq!(
                pair[0].1.center().1,
                pair[1].1.center().1,
                "{} and {} must share a row",
                pair[0].0,
                pair[1].0
            );
            assert!(
                pair[0].1.right <= pair[1].1.left + 2,
                "{} ({:?}) must not overlap {} ({:?})",
                pair[0].0,
                pair[0].1,
                pair[1].0,
                pair[1].1
            );
        }
        let row_span = cols.last().unwrap().1.right - cols.first().unwrap().1.left;
        let frame_span = frame.width().max(1);
        assert!(
            (row_span * 100) / frame_span >= 70,
            "{prefix} calendar grid must fill card width cleanly ({row_span}px / {frame_span}px)"
        );

        if matches!(example, Example::Multiple) {
            for region in [
                "calendar-multiple-december",
                "calendar-multiple-january",
                "calendar-multiple-february",
            ] {
                let bounds = self.ensure_visible(region);
                assert!(
                    bounds.left >= frame.left && bounds.right <= frame.right,
                    "{region} {bounds:?} must fit within calendar-multiple-frame {frame:?} without horizontal clipping"
                );
            }
        }
    }

    fn verify_navigation(&self) {
        for example in [Example::Single, Example::Multiple, Example::Disabled] {
            let prefix = example_prefix(example);
            let frame = self.ensure_visible(&format!("{prefix}-frame"));
            let prev = self.ensure_visible(&item_name(Item::Previous(example)));
            let next = self.ensure_visible(&item_name(Item::Next(example)));
            assert!(
                prev.left >= frame.left && prev.right <= frame.right,
                "{prefix}-previous must stay inside frame"
            );
            assert!(
                next.left >= frame.left && next.right <= frame.right,
                "{prefix}-next must stay inside frame: {next:?} vs {frame:?}"
            );
            assert_eq!(prev.center().1, next.center().1);
            assert!(prev.right < next.left);
        }
    }

    fn verify_choices(&self, years: bool) {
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
        let count = if years { 20 } else { 12 };
        let frame = self.ensure_visible("calendar-single-frame");
        let mut centers = Vec::with_capacity(count);
        for i in 0..count {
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
            let id = item_name(item);
            let b = self.ensure_visible(&id);
            assert!(
                b.bottom <= frame.bottom + 8,
                "{id} {b:?} must fit inside calendar-single-frame {frame:?}"
            );
            assert_eq!(self.text_of(&id), label);
            let node = self
                .driver
                .node(&id)
                .ok()
                .flatten()
                .unwrap_or_else(|| panic!("Missing node {id}"));
            assert_eq!(node.selected || node.checked, active, "{id} selected state");
            centers.push(b.center());
            if i % columns != 0 {
                assert!(
                    (centers[i].1 - centers[i - 1].1).abs() <= 4,
                    "{id} must align on {columns}-column row"
                );
                assert!(centers[i].0 > centers[i - 1].0);
            }
            if i >= columns {
                assert!(centers[i].1 > centers[i - columns].1);
            }
        }
    }
}

impl CalendarPanel for AndroidCalendar {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let accepted = match input {
            Input::Activate(item) | Input::Click(item) => {
                let id = item_name(item);
                self.ensure_visible(&id);
                let Ok(Some(node)) = self.driver.node(&id) else {
                    return ready(false);
                };
                if node.is_disabled() {
                    return ready(false);
                }
                self.driver
                    .tap(&id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
                let _ = self.driver.wait_for_settled();
                true
            }
            Input::Reveal(example) => {
                self.ensure_visible(&format!("{}-heading", example_prefix(example)));
                true
            }
            Input::ScrollToFebruary => {
                self.ensure_visible("calendar-multiple-february");
                true
            }
            Input::Appearance { dark } => {
                let toggle = self
                    .driver
                    .wait_for("theme toggle", |h| h.by_id("mobile-theme-toggle").cloned())
                    .expect("Locate mobile-theme-toggle");
                let currently_dark = toggle.effective_text() == "Light";
                if currently_dark != dark {
                    self.driver
                        .tap("mobile-theme-toggle")
                        .expect("Toggle Android theme");
                    let _ = self.driver.wait_for_settled();
                }
                true
            }
            Input::NarrowWindow | Input::Inspect => true,
            _ => false,
        };
        ready(accepted)
    }

    fn focused(&mut self, item: Item) -> impl Future<Output = bool> {
        let id = item_name(item);
        ready(
            self.driver
                .node(&id)
                .ok()
                .flatten()
                .is_some_and(|node| node.focused),
        )
    }

    #[allow(clippy::too_many_lines)]
    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::PageDescription => {
                assert_eq!(
                    self.text_of("panel-description"),
                    "A calendar to select a date or date range."
                );
            }
            Check::SectionText => self.verify_section_text(),
            Check::SectionOrder => self.verify_section_order(),
            Check::GridGeometry(example) => self.verify_grid_geometry(example),
            Check::NoExtraControls => self.verify_no_extra_controls(),
            Check::Navigation => self.verify_navigation(),
            Check::Months(example, labels) => self.verify_months(example, labels),
            Check::Selection(example, year, month, count, selected) => {
                self.verify_selection(example, year, month, count, selected);
            }
            Check::Week(days) => {
                for item in days {
                    let Item::Day(_, _, _, day) = item else {
                        unreachable!()
                    };
                    assert_eq!(self.text_of(&item_name(item)), day.to_string());
                }
            }
            Check::Today(_, _) => {}
            Check::Choices(years) => self.verify_choices(years),
            Check::FebruaryInView => {
                let frame = self.ensure_visible("calendar-multiple-frame");
                let grid = self.ensure_visible("calendar-multiple-february");
                assert!(grid.left >= frame.left && grid.right <= frame.right);
            }
            Check::Blocked(item) => {
                let id = item_name(item);
                self.ensure_visible(&id);
                let node = self
                    .driver
                    .node(&id)
                    .ok()
                    .flatten()
                    .unwrap_or_else(|| panic!("Missing blocked day {id}"));
                assert!(node.is_disabled(), "{id} must be disabled");
                assert!(
                    !(node.selected || node.checked),
                    "{id} must stay unselected"
                );
            }
        }
        ready(())
    }
}

impl AndroidCalendar {
    fn verify_section_text(&self) {
        assert_eq!(self.text_of("panel-title"), "Calendar");
        for (example, title, description) in [
            (Example::Single, "Single month", "Single-date selection."),
            (
                Example::Multiple,
                "Multiple months",
                "Three months shown together.",
            ),
            (
                Example::Disabled,
                "Disabled dates",
                "Recurring unavailable weekdays.",
            ),
        ] {
            let prefix = example_prefix(example);
            assert_eq!(self.text_of(&format!("{prefix}-heading")), title);
            assert_eq!(self.text_of(&format!("{prefix}-description")), description);
        }
    }

    fn verify_section_order(&self) {
        let desc = self.ensure_visible("panel-description");
        let first_heading = self.ensure_visible("calendar-single-heading");
        assert!(
            desc.bottom < first_heading.top,
            "panel-description ({desc:?}) must precede calendar-single-heading ({first_heading:?})"
        );
        for example in [Example::Single, Example::Multiple, Example::Disabled] {
            let prefix = example_prefix(example);
            let heading_id = format!("{prefix}-heading");
            let desc_id = format!("{prefix}-description");
            let frame_id = format!("{prefix}-frame");
            self.ensure_visible(&heading_id);
            let hierarchy = self
                .driver
                .dump_hierarchy()
                .unwrap_or_else(|error| panic!("Dump hierarchy for {prefix}: {error}"));
            let h = hierarchy
                .by_id(&heading_id)
                .unwrap_or_else(|| panic!("Missing {heading_id} after scroll"))
                .bounds;
            let c = hierarchy
                .by_id(&desc_id)
                .unwrap_or_else(|| panic!("Missing {desc_id} after scroll"))
                .bounds;
            assert!(
                h.bottom <= c.top,
                "{heading_id} ({h:?}) must precede {desc_id} ({c:?})"
            );
            if let Some(frame_node) = hierarchy.by_id(&frame_id) {
                assert!(
                    c.bottom < frame_node.bounds.top,
                    "{desc_id} ({c:?}) must precede {frame_id} ({:?})",
                    frame_node.bounds
                );
            } else {
                let frame = self.ensure_visible(&frame_id);
                assert!(frame.height() > 0, "{frame_id} must render");
            }
        }
    }

    fn verify_no_extra_controls(&self) {
        for extra in [
            "calendar-travel-heading",
            "calendar-reset",
            "calendar-reset-single",
            "calendar-reset-multiple",
            "calendar-reset-disabled",
            "calendar-example-single",
        ] {
            assert!(
                !self.driver.is_visible(extra).unwrap_or(false),
                "{extra} must not exist"
            );
        }
    }

    fn verify_selection(
        &self,
        example: Example,
        year: u16,
        month: u8,
        count: u8,
        selected: Option<u8>,
    ) {
        if let Some(target_day) = selected {
            let target_id = item_name(Item::Day(example, year, month, target_day));
            self.ensure_visible(&target_id);
            self.driver
                .wait_for(&format!("Android {target_id} selected"), |hierarchy| {
                    let node = hierarchy.by_id(&target_id)?;
                    (node.selected || node.checked).then_some(())
                })
                .unwrap_or_else(|error| {
                    panic!("Wait for Android {target_id} selected: {error}")
                });
        }
        for day in 1..=count {
            let id = item_name(Item::Day(example, year, month, day));
            let node = if let Some(found) = self.driver.node(&id).ok().flatten() {
                found
            } else {
                self.ensure_visible(&id);
                self.driver
                    .node(&id)
                    .ok()
                    .flatten()
                    .unwrap_or_else(|| panic!("Missing day node {id}"))
            };
            assert_eq!(
                node.selected || node.checked,
                selected == Some(day),
                "{id} selected state"
            );
        }
    }
}

fn run_android_scenario(mode: VisualRenderMode, steps: &[Step], name: &str) {
    let mut panel = AndroidCalendar::open(mode);
    block_on_future_scoped(CalendarSpec::new(&mut panel).act_and_observe(steps, name));
    panel
        .driver
        .close()
        .expect("Close Android Component Explorer after Calendar scenario");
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

macro_rules! android_case {
    ($mode:expr, $group:ident, $name:ident) => {
        #[valtron_test]
        fn $name() {
            run_android_scenario($mode, $group, stringify!($name));
        }
    };
}

macro_rules! register_mode {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            android_case!($mode, OPEN, open_calendar);
            android_case!($mode, PAGE_DESCRIPTION, page_description);
            android_case!($mode, ORDER, section_order_and_alignment);
            android_case!($mode, SINGLE_FRAME, single_month_geometry);
            android_case!($mode, MULTIPLE_FRAME, multiple_months_geometry);
            android_case!($mode, DISABLED_FRAME, disabled_dates_geometry);
            android_case!($mode, ARROWS, navigation_icons_and_placement);
            android_case!($mode, EXTRAS, exclude_extra_controls);
            android_case!($mode, COPY, headings_and_descriptions);
            android_case!($mode, INITIAL, today_without_selection);
            android_case!($mode, FIRST_WEEK, november_precedes_december);
            android_case!($mode, SINGLE, select_december_fifteen);
            android_case!($mode, PAGING, next_crosses_year);
            android_case!($mode, PAGING, previous_restores_december);
            android_case!($mode, RECURRING, select_available_tuesday);
            android_case!($mode, RECURRING, reject_wednesday);
            android_case!($mode, RECURRING, reject_saturday);
            android_case!($mode, RECURRING, reject_sunday);
            android_case!($mode, WIDE, advance_three_months_by_one);
            android_case!($mode, WIDE, select_multiple_month_day);
            android_case!($mode, SCROLL, scroll_to_february);
            android_case!($mode, MONTHS, show_twelve_months);
            android_case!($mode, MONTHS, choose_february);
            android_case!($mode, YEARS, show_twenty_years);
            android_case!($mode, YEARS, choose_year_2028);
            android_case!($mode, LEAP, select_leap_day);
        }
    };
}

register_mode!(server_rendered, VisualRenderMode::ServerRendered);
register_mode!(on_device, VisualRenderMode::OnDevice);
