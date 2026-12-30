//! Send desktop input and return plain measurements.
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

pub(super) struct Gallery(HeadlessDesktop);
impl Gallery {
    pub(super) async fn preview(server: bool) -> Self {
        let mut catalog = crate::simulated_owned_outcomes::FrameCatalog::setup(server).await;
        catalog.tap("gallery-category").await;
        catalog.tap("category-settings").await;
        let (view, core) = catalog.into_view();
        let mut host = HeadlessDesktop::open_with_launch(
            view,
            Some(core),
            size(px(1141.), px(1399.)),
            crate::native_theme().unwrap(),
            &crate::launch_assets(),
            !server,
        );
        host.set_reduce_motion(true);
        host.redraw();
        Self(host)
    }
    fn reveal_in_catalog(&mut self, id: &str) -> bool {
        let Some(area) = self.0.named_bounds("component-results-scroll") else {
            return false;
        };
        let Some(card) = self.0.named_bounds(id) else {
            return false;
        };
        if !area.contains(&card.center()) {
            self.0.scroll_to_offset(
                "component-results-scroll",
                area.center().y - card.center().y,
            );
            self.0.redraw();
        }
        self.catalog_point(id).is_some()
    }
    fn catalog_point(&self, id: &str) -> Option<gpui::Point<gpui::Pixels>> {
        let area = self.0.named_bounds("component-results-scroll")?;
        let point = self.0.named_bounds(id)?.center();
        area.contains(&point).then_some(point)
    }
    fn select_in_catalog(&mut self, id: &str) -> bool {
        let Some(point) = self.catalog_point(id) else {
            return false;
        };
        self.0.pointer_press(point);
        self.0.pointer_release(point);
        self.0.redraw();
        true
    }
    pub(super) fn reveal_card(&mut self) -> bool {
        self.reveal_in_catalog("Combobox")
    }
    pub(super) fn open_card(&mut self) -> bool {
        self.select_in_catalog("Combobox")
    }
    pub(super) fn scroll_one_page(&mut self) {
        use gpui::{point, ScrollDelta, ScrollEvent, TouchPhase};
        let bounds = self
            .0
            .named_bounds("panel-detail-scroll")
            .expect("Measure the detail viewport");
        self.0.scroll_event(ScrollEvent {
            position: bounds.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-1233.))),
            touch_phase: TouchPhase::Moved,
            ..Default::default()
        });
        self.0.redraw();
    }
    fn measure(&self, target: Target) -> Option<Rect> {
        let b = self.0.named_bounds(&name(target))?;
        Some(Rect {
            x: b.left().into(),
            y: b.top().into(),
            w: b.size.width.into(),
            h: b.size.height.into(),
        })
    }
    fn text(&mut self, target: Target) -> Option<String> {
        if let Target::Item(p, Part::Placeholder) = target {
            return self
                .0
                .named_input_placeholder(&name(Target::Item(p, Part::Query)));
        }
        self.0.named_text(&name(target))
    }
    fn source(&self, target: Target) -> Option<String> {
        let mut id = name(target);
        if matches!(target, Target::Item(_, Part::Close)) {
            id.push_str("-icon");
        }
        self.0.image_source(&id)
    }
    fn focused(&mut self, target: Target) -> bool {
        self.0.focused_name().as_deref() == Some(&name(target))
    }
    fn checked(&self, target: Target) -> Option<bool> {
        self.0.selected_flag(&name(target))
    }
    fn disabled(&self, target: Target) -> Option<bool> {
        self.0.checked_control_accessibility_disabled(&name(target))
    }
    fn fill(&mut self, target: Target) -> Option<u32> {
        let bounds = self
            .0
            .named_bounds(&name(target))?
            .scale(self.0.scale_factor());
        self.0
            .painted_quads()
            .into_iter()
            .filter(|q| q.bounds == bounds)
            .filter_map(|q| q.background.as_solid())
            .find(|c| c.a > 0.)
            .map(|c| u32::from(c.to_rgb()))
    }
    fn query(&self, p: Picker) -> Option<String> {
        let id = name(Target::Item(p, Part::Query));
        self.0.draft_value(&id).or_else(|| self.0.named_value(&id))
    }
    fn activate(&mut self, target: Target) -> bool {
        let result = self.0.enter_named(&name(target));
        self.0.redraw();
        result
    }
    fn click(&mut self, target: Target) -> bool {
        let id = name(target);
        let view = self
            .0
            .named_bounds("panel-detail-scroll")
            .expect("Measure the example viewport");
        let Some(bounds) = self.0.named_bounds(&id) else {
            return false;
        };
        if !view.contains(&bounds.center()) {
            self.0.scroll_to_offset(
                "panel-detail-scroll",
                self.0
                    .named_bounds("combobox-default-title")
                    .expect("Measure first heading")
                    .top()
                    - view.top()
                    + view.center().y
                    - bounds.center().y,
            );
            self.0.redraw();
        }
        let Some(b) = self.0.named_bounds(&id) else {
            return false;
        };
        if !view.contains(&b.center()) {
            return false;
        }
        self.0.pointer_press(b.center());
        self.0.pointer_release(b.center());
        self.0.redraw();
        true
    }
    pub(super) fn key(&mut self, key: Key) {
        self.0.press_key(match key {
            Key::Enter => "enter",
            Key::Escape => "escape",
            Key::Down => "down",
            Key::Up => "up",
        });
        self.0.redraw();
    }
    pub(super) fn type_query(&mut self, text: &str) {
        for c in text.chars() {
            let key = match c {
                ' ' => "space".to_string(),
                c if c.is_ascii_uppercase() => format!("shift-{}", c.to_ascii_lowercase()),
                _ => c.to_string(),
            };
            self.0.press_key(&key);
            self.0.redraw();
        }
    }
}
use super::protocol::{Key, Picker, Rect, Report, SurfaceFrame};
fn name(target: Target) -> String {
    use Part::*;
    let (picker, part) = match target {
        Target::PageTitle => return "panel-title".into(),
        Target::PageDescription => return "panel-description".into(),
        Target::Viewport => return "panel-detail-scroll".into(),
        Target::Value(report) => {
            return format!(
                "combobox-values-{}",
                match report {
                    Report::Basic => "basic",
                    Report::Grouped => "grouped",
                    Report::Badges => "multi_badges",
                    Report::Count => "multi_count",
                }
            )
        }
        Target::Item(p, part) => (p, part),
    };
    let base = match picker {
        Picker::Default => "default",
        Picker::Multiple => "multiple",
        Picker::Groups => "groups",
        Picker::Disabled => "disabled",
        Picker::Icons => "icons",
        Picker::Check => "check",
        Picker::Footer => "footer",
        Picker::Custom => "custom",
        Picker::Badges => "badges",
        Picker::Maximum => "maximum",
        Picker::Pinned => "pinned",
        Picker::Rich => "rich",
        Picker::Overflow => "overflow",
        Picker::Count => "count",
        Picker::Values => "values",
    };
    let suffix = match part {
        Heading(i) => format!("heading-{i}"),
        Row(i) => format!("row-{i}"),
        RowLabel(i) => format!("row-{i}-label"),
        RowMark(i) => format!("row-{i}-mark"),
        RowIcon(i) => format!("row-{i}-icon"),
        RowBadge(i) => format!("row-{i}-badge"),
        _ => match part {
            Frame => "frame",
            Trigger => "trigger",
            Label => "label",
            Caret => "caret",
            Query | Placeholder => "query",
            Clear => "clear",
            QueryClear => "query-clear",
            Title => "title",
            Description => "description",
            Icon => "icon",
            Close => "close",
            More => "more",
            MoreClose => "more-close",
            First => "first",
            Second => "second",
            Circle => "circle",
            Number => "number",
            Add => "add",
            AddLabel => "add-label",
            AddIcon => "add-icon",
            EmptyIcon => "empty-icon",
            _ => unreachable!(),
        }
        .to_string(),
    };
    format!("combobox-{base}-{suffix}")
}

impl Gallery {
    pub(super) fn reveal_food(&mut self) -> bool {
        self.reveal_in_catalog("gallery-combobox-food-trigger")
    }
    pub(super) fn filter_food(&mut self, query: &str) -> bool {
        if !self.select_in_catalog("gallery-combobox-food-trigger")
            || !self.select_in_catalog("gallery-combobox-food-query")
        {
            return false;
        }
        self.type_query(query);
        true
    }
    pub(super) fn food_results(&self) -> Vec<String> {
        self.0
            .displayed_descendants("gallery-combobox-food-vegetables")
            .into_iter()
            .filter(|(id, _)| self.catalog_point(id).is_some())
            .map(|(id, _)| {
                self.0
                    .named_value(&id)
                    .expect("Read the visible vegetable value")
            })
            .collect()
    }
    pub(super) fn allow_motion(&mut self) {
        self.0.set_reduce_motion(false);
        self.0.redraw();
    }
    pub(super) fn upper_gap(&self) -> Option<f32> {
        let popup = self.0.named_bounds("combobox-custom-popup")?;
        let trigger = self.0.named_bounds("combobox-custom-trigger")?;
        Some((trigger.top() - popup.bottom()).into())
    }
    fn advance(&mut self, ms: u64) {
        self.0
            .advance_animation(std::time::Duration::from_millis(ms));
        self.0.redraw();
    }
    pub(super) fn popup_frame(&mut self) -> SurfaceFrame {
        let t = self
            .0
            .named_bounds("combobox-default-trigger")
            .expect("Measure Default");
        let p = self
            .0
            .named_bounds("combobox-default-popup")
            .expect("Measure popup");
        let scale = self.0.scale_factor();
        let bounds = p.scale(scale);
        let opacity = self
            .0
            .painted_quads()
            .iter()
            .filter(|quad| quad.bounds == bounds)
            .filter_map(|quad| quad.background.as_solid())
            .map(|color| color.a)
            .fold(0., f32::max);
        let shadow = self
            .0
            .painted_shadows()
            .iter()
            .filter(|layer| bounds.contains(&layer.shape_bounds.center()))
            .map(|layer| layer.color.a)
            .fold(0., f32::max);
        SurfaceFrame {
            offset: ((p.left() - t.left()).into(), (p.top() - t.bottom()).into()),
            width: p.size.width.into(),
            opacity,
            shadow,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Part {
    Frame,
    Trigger,
    Label,
    Caret,
    Query,
    Placeholder,
    Clear,
    QueryClear,
    Title,
    Description,
    Icon,
    Close,
    More,
    MoreClose,
    First,
    Second,
    Circle,
    Number,
    Add,
    AddLabel,
    AddIcon,
    EmptyIcon,
    Heading(usize),
    Row(usize),
    RowLabel(usize),
    RowMark(usize),
    RowIcon(usize),
    RowBadge(usize),
}
#[derive(Clone, Copy, Debug)]
enum Target {
    Item(Picker, Part),
    PageTitle,
    PageDescription,
    Viewport,
    Value(Report),
}

impl Rect {
    pub fn right(self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(self) -> f32 {
        self.y + self.h
    }
    pub fn center(self) -> (f32, f32) {
        (self.x + self.w / 2., self.y + self.h / 2.)
    }
}

mod evidence;
pub(super) use evidence::{Page, Reading};
impl Gallery {
    pub(super) fn show_choices(&mut self, picker: Picker) -> bool {
        self.click(Target::Item(picker, Part::Trigger))
    }
    pub(super) fn click_background(&mut self) -> bool {
        let Some(bounds) = self.0.named_bounds("panel-description") else {
            return false;
        };
        let point = gpui::point(bounds.right() - px(4.), bounds.center().y);
        self.0.pointer_press(point);
        self.0.pointer_release(point);
        self.0.redraw();
        true
    }
    pub(super) fn open_by_keyboard(&mut self, picker: Picker) -> bool {
        self.activate(Target::Item(picker, Part::Trigger))
    }
    pub(super) fn choose(&mut self, picker: Picker, label: &str) -> bool {
        let mut index = 0;
        while self
            .measure(Target::Item(picker, Part::Row(index)))
            .is_some()
        {
            if self
                .text(Target::Item(picker, Part::RowLabel(index)))
                .as_deref()
                == Some(label)
            {
                return self.click(Target::Item(picker, Part::Row(index)));
            }
            index += 1;
        }
        false
    }
    pub(super) fn add_university(&mut self) -> bool {
        self.click(Target::Item(Picker::Footer, Part::Add))
    }
    pub(super) fn remove_badge(&mut self) -> bool {
        self.click(Target::Item(Picker::Badges, Part::Close))
    }
    pub(super) fn observe_opening(&mut self) -> [SurfaceFrame; 3] {
        let start = self.popup_frame();
        self.advance(75);
        let middle = self.popup_frame();
        self.advance(75);
        [start, middle, self.popup_frame()]
    }
}

#[derive(Debug)]
pub(super) struct FoodSelection {
    pub reachable: bool,
    pub enabled: Option<bool>,
    pub field_enabled: Option<bool>,
    pub committed: Option<String>,
}
impl Gallery {
    pub(super) fn try_broccoli(&mut self) -> FoodSelection {
        let choice = "gallery-combobox-food-broccoli";
        let enabled = self.0.named_enabled(choice);
        let reachable = self.select_in_catalog(choice);
        let field_enabled = self.0.named_enabled("gallery-combobox-food");
        let committed = self.0.named_value("gallery-combobox-food");
        FoodSelection {
            reachable,
            enabled,
            field_enabled,
            committed,
        }
    }
}
