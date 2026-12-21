//! Capture the gallery after input. The step language compares the saved values.
use super::{
    Gallery,
    Part::*,
    Picker, Rect, Report,
    Target::{self, *},
};
use std::collections::BTreeMap;

#[derive(Debug)]
pub(in super::super) struct Reading {
    pub area: Option<Rect>,
    pub text: Option<String>,
    pub symbol: Option<String>,
}
impl Reading {
    pub fn bounds(&self) -> Rect {
        self.area.unwrap_or_else(|| panic!("Missing item {self:?}"))
    }
    pub fn above(&self, other: &Self) -> bool {
        self.bounds().bottom() <= other.bounds().y
    }
    pub fn leads(&self, other: &Self) -> bool {
        let (left, right) = (self.bounds(), other.bounds());
        left.right() <= right.x && (right.y..=right.bottom()).contains(&left.center().1)
    }
    pub fn gap_to(&self, other: &Self) -> f32 {
        other.bounds().x - self.bounds().right()
    }
    pub fn pitch_to(&self, other: &Self) -> f32 {
        other.bounds().center().1 - self.bounds().center().1
    }
    pub fn top_delta(&self, other: &Self) -> f32 {
        other.bounds().y - self.bounds().y
    }
}
#[derive(Debug)]
pub(in super::super) struct OptionReading {
    pub entry: Reading,
    pub label: Reading,
    pub symbol: Reading,
    pub selected_mark: Reading,
    pub badge: Reading,
    pub checked: Option<bool>,
    pub unavailable: Option<bool>,
    pub fill: Option<u32>,
}
#[derive(Debug)]
pub(in super::super) struct Section {
    pub frame: Reading,
    pub title: Reading,
    pub description: Reading,
    pub label: Reading,
    pub trigger: Reading,
    pub search: Reading,
    pub prompt: Reading,
    pub caret: Reading,
    pub clear_query: Reading,
    pub clear_selection: Reading,
    pub symbol: Reading,
    pub remove_badge: Reading,
    pub summary: Reading,
    pub remove_summary: Reading,
    pub first: Reading,
    pub second: Reading,
    pub counter_fill: Option<u32>,
    pub number_color: Option<String>,
    pub counter: Reading,
    pub count: Reading,
    pub add: Reading,
    pub new_label: Reading,
    pub plus: Reading,
    pub empty: Reading,
    pub choices: Vec<OptionReading>,
    pub headings: [Reading; 4],
    pub query: Option<String>,
    pub search_focused: bool,
    pub trigger_focused: bool,
}
impl Section {
    pub fn caret_alignment(&self) -> (f32, f32) {
        let caret = self.caret.bounds().center();
        (self.trigger.bounds().right() - caret.0, caret.1)
    }
}
#[derive(Default)]
pub(in super::super) struct Page {
    pub error: Option<String>,
    pub frames: Vec<Option<Picker>>,
    pub lines: Vec<Option<Report>>,
    pub sections: BTreeMap<Picker, Section>,
    pub reports: BTreeMap<Report, Reading>,
    pub title: Option<Reading>,
    pub description: Option<Reading>,
    pub viewport: Option<Reading>,
}
impl Page {
    pub fn title(&self) -> &Reading {
        self.title.as_ref().expect("Page title observation")
    }
    pub fn description(&self) -> &Reading {
        self.description
            .as_ref()
            .expect("Page description observation")
    }
    pub fn viewport_origin(&self) -> f32 {
        self.viewport.as_ref().expect("Page viewport").bounds().x
    }
    pub fn insets(&self, picker: Picker) -> (f32, f32) {
        let frame = self.sections[&picker].frame.bounds();
        let viewport = self.viewport.as_ref().expect("Page viewport").bounds();
        (frame.x - viewport.x, viewport.right() - frame.right())
    }
}
impl Gallery {
    fn reading(&mut self, t: Target) -> Reading {
        let area = self.measure(t);
        let mut text = None;
        let mut symbol = None;
        if area.is_some() {
            match t {
                Item(_, Caret | Icon | RowIcon(_) | RowMark(_) | AddIcon | EmptyIcon | Close) => {
                    symbol = self.source(t).and_then(|path| {
                        Some(
                            path.strip_prefix("/explorer-media/")?
                                .strip_suffix(".svg")?
                                .to_string(),
                        )
                    });
                }
                PageTitle
                | PageDescription
                | Value(_)
                | Item(
                    _,
                    Label | Title | Description | Heading(_) | Placeholder | AddLabel | More
                    | Number | First | Second | RowLabel(_) | RowBadge(_),
                ) => text = self.text(t),
                _ => {}
            }
        }
        Reading { area, text, symbol }
    }
    fn section(&mut self, p: Picker) -> Section {
        let mut choices = Vec::new();
        let prefix = format!(
            "{}-row-",
            super::name(Item(p, Trigger)).trim_end_matches("-trigger")
        );
        let popup = prefix.replace("-row-", "-popup");
        for i in self
            .0
            .displayed_descendants(&popup)
            .into_iter()
            .filter_map(|(id, _)| id.strip_prefix(&prefix)?.parse::<usize>().ok())
        {
            let target = Item(p, Row(i));
            choices.push(OptionReading {
                entry: self.reading(target),
                label: self.reading(Item(p, RowLabel(i))),
                symbol: self.reading(Item(p, RowIcon(i))),
                selected_mark: self.reading(Item(p, RowMark(i))),
                badge: self.reading(Item(p, RowBadge(i))),
                checked: self.checked(target),
                unavailable: self.disabled(target),
                fill: if p == Picker::Groups {
                    self.fill(target)
                } else {
                    None
                },
            });
        }
        Section {
            frame: self.reading(Item(p, Frame)),
            title: self.reading(Item(p, Title)),
            description: self.reading(Item(p, Description)),
            label: self.reading(Item(p, Label)),
            trigger: self.reading(Item(p, Trigger)),
            search: self.reading(Item(p, Query)),
            prompt: self.reading(Item(p, Placeholder)),
            caret: self.reading(Item(p, Caret)),
            clear_query: self.reading(Item(p, QueryClear)),
            clear_selection: self.reading(Item(p, Clear)),
            symbol: self.reading(Item(p, Icon)),
            remove_badge: self.reading(Item(p, Close)),
            summary: self.reading(Item(p, More)),
            remove_summary: self.reading(Item(p, MoreClose)),
            first: self.reading(Item(p, First)),
            second: self.reading(Item(p, Second)),
            counter_fill: self.fill(Item(p, Circle)),
            number_color: self.0.named_text_color(&super::name(Item(p, Number))),
            counter: self.reading(Item(p, Circle)),
            count: self.reading(Item(p, Number)),
            add: self.reading(Item(p, Add)),
            new_label: self.reading(Item(p, AddLabel)),
            plus: self.reading(Item(p, AddIcon)),
            empty: self.reading(Item(p, EmptyIcon)),
            choices,
            headings: std::array::from_fn(|i| self.reading(Item(p, Heading(i)))),
            query: self.query(p),
            search_focused: self.focused(Item(p, Query)),
            trigger_focused: self.focused(Item(p, Trigger)),
        }
    }
    pub(in super::super) fn observe_page(&mut self) -> Page {
        use Picker::*;
        let pickers = [
            Default, Multiple, Groups, Disabled, Icons, Check, Footer, Custom, Badges, Maximum,
            Pinned, Rich, Overflow, Count, Values,
        ];
        let fields = [
            Report::Basic,
            Report::Grouped,
            Report::Badges,
            Report::Count,
        ];
        let frames: Vec<_> = self
            .0
            .displayed_descendants("combobox-gallery")
            .into_iter()
            .filter(|(id, _)| id.ends_with("-frame"))
            .map(|(id, _)| {
                pickers
                    .into_iter()
                    .find(|p| super::name(Item(*p, Frame)) == id)
            })
            .collect();
        let lines: Vec<_> = self
            .0
            .displayed_descendants(&super::name(Item(Values, Frame)))
            .into_iter()
            .map(|(id, _)| fields.into_iter().find(|r| super::name(Value(*r)) == id))
            .collect();
        let sections = frames
            .iter()
            .flatten()
            .map(|&p| (p, self.section(p)))
            .collect();
        let reports = lines
            .iter()
            .flatten()
            .map(|&r| (r, self.reading(Value(r))))
            .collect();
        Page {
            error: self.0.surface_error(),
            frames,
            lines,
            sections,
            reports,
            title: Some(self.reading(PageTitle)),
            description: Some(self.reading(PageDescription)),
            viewport: Some(self.reading(Viewport)),
        }
    }
}
