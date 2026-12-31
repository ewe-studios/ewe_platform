//! Mount a fresh catalog, send desktop input, and report rendered values.
use self::Item::*;
use crate::carousel::protocol::*;
use foundation_ui_native::desktop::{px, HeadlessDesktop};
use gpui::{point, Bounds, Pixels, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};
use std::time::Duration;

pub(in crate::carousel) struct Desktop(HeadlessDesktop);

#[derive(Clone, Copy, Debug)]
enum Item {
    Catalog,
    Carousel,
    CardTitle,
    Title,
    Intro,
    Size,
    SizeChoice(&'static str),
    SectionTitle(Section),
    Caption(Section),
    Frame(Section),
    Details,
    Track(Section),
    Slide(Section, u8),
    Numeral(Section, u8),
    Arrow(Section, bool),
    Page(Section, u8),
    ProjectTip,
    First,
    Last,
    SelectionReport,
}

#[derive(Clone, Copy, Debug)]
struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
impl Rect {
    pub fn right(self) -> f32 {
        self.x + self.width
    }
    pub fn bottom(self) -> f32 {
        self.y + self.height
    }
    pub fn center_x(self) -> f32 {
        self.x + self.width / 2.
    }
    pub fn center_y(self) -> f32 {
        self.y + self.height / 2.
    }
}

impl Section {
    fn id(self) -> &'static str {
        match self {
            Self::Basic => "carousel-horizontal",
            Self::Custom => "carousel-custom-controls",
            Self::Multiple => "carousel-multiple",
            Self::Vertical => "carousel-vertical",
            Self::Looping => "carousel-looped",
            Self::Controlled => "carousel-controlled",
        }
    }
}
impl Item {
    fn name(self) -> String {
        match self {
            Self::Catalog => "component-results-scroll".into(),
            Self::Carousel => "Carousel".into(),
            Self::CardTitle => "gallery-title-Carousel".into(),
            Self::Title => "panel-title".into(),
            Self::Intro => "panel-description".into(),
            Self::Size => "story-size".into(),
            Self::SizeChoice(size) => format!("carousel-size-{}", size.to_lowercase()),
            Self::Details => "panel-detail-scroll".into(),
            Self::Frame(s) => format!("{}-frame", s.id()),
            Self::SectionTitle(s) => format!("{}-title", s.id()),
            Self::Caption(s) => format!("{}-description", s.id()),
            Self::Track(s) => s.id().into(),
            Self::Slide(s, i) => format!("{}-slide-{i}", s.id()),
            Self::Numeral(s, i) => format!("{}-slide-{i}-label", s.id()),
            Self::Arrow(s, n) => format!("{}-{}", s.id(), if n { "next" } else { "previous" }),
            Self::Page(s, i) => format!("{}-page-{i}", s.id()),
            Self::ProjectTip => "carousel-custom-controls-next-tooltip".into(),
            Self::First => "controlled-first".into(),
            Self::Last => "controlled-last".into(),
            Self::SelectionReport => "carousel-controlled-report".into(),
        }
    }
}
impl Desktop {
    pub(in crate::carousel) async fn open(server: bool) -> Self {
        let (view, core) = crate::catalog(server).await;
        let mut app = HeadlessDesktop::open_with_launch(
            view,
            Some(core),
            gpui::size(px(1141.), px(1399.)),
            crate::native_theme().unwrap(),
            &crate::launch_assets(),
            !server,
        );
        app.set_reduce_motion(true);
        app.redraw();
        Self(app)
    }
    fn measure(&self, item: Item) -> Bounds<Pixels> {
        self.0
            .named_bounds(&item.name())
            .unwrap_or_else(|| panic!("Measure {item:?}"))
    }
    fn drag_points(&self, section: Section, fraction: f32) -> [gpui::Point<Pixels>; 2] {
        let frame = self.measure(Item::Track(section));
        let from = point(
            frame.left() + frame.size.width * if fraction > 0. { 0.85 } else { 0.15 },
            frame.center().y,
        );
        [from, point(from.x - frame.size.width * fraction, from.y)]
    }
}
impl Desktop {
    fn bounds(&self, item: Item) -> Option<Rect> {
        self.0.named_bounds(&item.name()).map(|r| Rect {
            x: r.left().into(),
            y: r.top().into(),
            width: r.size.width.into(),
            height: r.size.height.into(),
        })
    }
    fn text(&mut self, item: Item) -> String {
        self.0
            .named_text(&item.name())
            .unwrap_or_else(|| panic!("Read {item:?}"))
    }
    fn reveal(&mut self, item: Item, area: Item) {
        let viewport = self.measure(area);
        let target = self.measure(item);
        if target.top() < viewport.top() || target.bottom() > viewport.bottom() {
            self.0.scroll_event(ScrollEvent {
                position: point(viewport.left() + px(8.), viewport.center().y),
                delta: ScrollDelta::Pixels(point(px(0.), viewport.center().y - target.center().y)),
                touch_phase: TouchPhase::Moved,
                source: ScrollSource::Pointer,
                ..Default::default()
            });
            self.0.redraw();
        }
    }
    fn tap(&mut self, item: Item) {
        let center = self.measure(item).center();
        self.0.pointer_press(center);
        self.0.pointer_release(center);
        self.0.redraw();
    }
    fn focus(&mut self, item: Item) -> bool {
        self.0.focus_named(&item.name())
    }
    fn focused(&mut self, item: Item) -> bool {
        self.0.focused_name().as_ref() == Some(&item.name())
    }
    fn key(&mut self, key: &str) {
        self.0.press_key(key);
        self.0.redraw();
    }
    fn enter(&mut self, item: Item) -> bool {
        let accepted = self.0.enter_named(&item.name());
        self.0.redraw();
        accepted
    }
    fn hover(&mut self, item: Item, wait: Duration) {
        self.0.pointer_hover(self.measure(item).center());
        self.0.advance_animation(wait);
        self.0.redraw();
    }
    fn selected(&self, item: Item) -> Option<bool> {
        self.0.selected_flag(&item.name())
    }
    fn mark(&self, item: Item) -> Option<String> {
        self.0.named_menu_mark(&item.name())
    }
    fn icon(&self, section: Section, next: bool) -> Option<Icon> {
        let icon = format!("{}-icon", Item::Arrow(section, next).name());
        self.0
            .image_source(&icon)
            .map(|source| match source.as_str() {
                "/explorer-media/chevron-left.svg" => Icon::Left,
                "/explorer-media/chevron-right.svg" => Icon::Right,
                "/explorer-media/chevron-up.svg" => Icon::Up,
                "/explorer-media/chevron-down.svg" => Icon::Down,
                _ => Icon::Other,
            })
    }
    fn accessible_buttons(&mut self) -> Vec<String> {
        let tree: serde_json::Value =
            serde_json::from_str(&self.0.current_accessibility_tree().expect("Read controls"))
                .expect("Decode controls");
        tree["nodes"]
            .as_object()
            .expect("Read nodes")
            .values()
            .filter(|n| n["aria"]["role"] == "Button")
            .filter_map(|n| n["aria"]["label"].as_str().map(str::to_owned))
            .collect()
    }
    fn start_drag(&mut self, section: Section, fraction: f32) {
        let [from, to] = self.drag_points(section, fraction);
        self.0.pointer_press(from);
        self.0.pointer_drag(to);
        self.0.redraw();
    }
    fn release_drag(&mut self, section: Section, fraction: f32) {
        let [_, to] = self.drag_points(section, fraction);
        self.0.advance_animation(Duration::from_millis(300));
        self.0.pointer_release(to);
        self.0.redraw();
    }
    fn drag_diagonally(&mut self, section: Section) {
        let from = self.measure(Item::Track(section)).center();
        let to = point(from.x - px(250.), from.y + px(12.));
        self.0.pointer_press(from);
        self.0.pointer_drag(point(from.x - px(3.), to.y));
        self.0.pointer_drag(to);
        self.0.pointer_release(to);
        self.0.redraw();
    }
    fn wheel_lines(&mut self, section: Section, dx: f32, dy: f32) -> bool {
        self.0.advance_animation(Duration::from_millis(40));
        let position = self.measure(Item::Track(section)).center();
        let before_y: f32 = self.measure(Item::Track(section)).top().into();
        let before_pos = self.cards(section).first().map(|c| c.number);
        self.0.scroll_event(ScrollEvent {
            position,
            delta: ScrollDelta::Lines(point(dx, dy)),
            touch_phase: TouchPhase::Moved,
            ..Default::default()
        });
        self.0.advance_animation(Duration::from_millis(100));
        self.0.redraw();
        let after_pos = self.cards(section).first().map(|c| c.number);
        if after_pos != before_pos {
            return true;
        }
        if dy != 0.0 {
            let after_y: f32 = self.measure(Item::Track(section)).top().into();
            // Unconsumed vertical wheel scrolls the parent page container.
            if (before_y - after_y).abs() > 0.5 {
                return false;
            }
        }
        false
    }
    fn wheel_pair(&mut self, section: Section) {
        let position = self.measure(Item::Track(section)).center();
        for _ in 0..2 {
            self.0.scroll_event(ScrollEvent {
                position,
                delta: ScrollDelta::Lines(point(-1., 0.)),
                touch_phase: TouchPhase::Moved,
                ..Default::default()
            });
            self.0.advance_animation(Duration::from_millis(10));
        }
        self.0.advance_animation(Duration::from_millis(100));
        self.0.redraw();
    }
    fn swipe(&mut self, section: Section, cancel: bool) -> Vec<f32> {
        let position = self.measure(Item::Track(section)).center();
        let (end, delta) = if cancel {
            (TouchPhase::Cancelled, point(px(-245.), px(0.)))
        } else {
            (TouchPhase::Ended, point(px(0.), px(-120.)))
        };
        let mut positions = Vec::new();
        for (phase, movement) in [
            (TouchPhase::Started, point(px(0.), px(0.))),
            (TouchPhase::Moved, delta),
            (TouchPhase::Moved, delta * 0.2),
            (end, point(px(0.), px(0.))),
        ] {
            self.0.scroll_event(ScrollEvent {
                position,
                delta: ScrollDelta::Pixels(movement),
                touch_phase: phase,
                ..Default::default()
            });
            self.0.redraw();
            if phase == TouchPhase::Moved {
                let position = if cancel {
                    self.measure(Item::Slide(section, 1)).center().x
                } else {
                    self.measure(Item::Track(section)).top()
                };
                positions.push(position.into());
            }
        }
        positions
    }
}
impl Desktop {
    fn area(&self, item: Item) -> Rect {
        self.bounds(item)
            .filter(|r| r.width > 0. && r.height > 0.)
            .unwrap_or_else(|| panic!("Cannot measure {item:?}"))
    }

    fn in_view(&mut self, item: Item, area: Item) -> bool {
        if self.bounds(item).is_none() {
            return false;
        }
        self.reveal(item, area);
        self.measure(area).contains(&self.measure(item).center())
    }

    fn visit(&mut self, item: Item) {
        self.in_view(item, Details)
            .then_some(())
            .expect("Cannot reach the named control");
    }

    fn choose(&mut self, item: Item) {
        self.visit(item);
        self.tap(item);
    }

    fn keyboard(&mut self, item: Item, key: &str) {
        self.visit(item);
        self.focus(item)
            .then_some(())
            .expect("Cannot direct keyboard input to the named control");
        self.key(key);
    }

    fn introduction(&mut self) -> Introduction {
        let mut bottom = self.area(Size).bottom();
        let examples = SECTIONS
            .into_iter()
            .map(|s| {
                let title = self.area(SectionTitle(s));
                let caption = self.area(Caption(s));
                let frame = self.area(Frame(s));
                let track = self.area(Track(s));
                let title_gap = title.y - bottom;
                bottom = frame.bottom();
                crate::carousel::protocol::Heading {
                    title: self.text(SectionTitle(s)),
                    description: self.text(Caption(s)),
                    title_gap,
                    description_gap: caption.y - title.bottom(),
                    example_gap: frame.y - caption.bottom(),
                    indent: caption.x - title.x,
                    left: frame.x,
                    top: frame.y,
                    width: frame.width,
                    height: frame.height,
                    slides_start: (track.x, track.y),
                }
            })
            .collect();
        Introduction {
            title: self.text(Title),
            description: self.text(Intro),
            size: self.text(Size),
            examples,
        }
    }

    fn cards(&mut self, s: Section) -> Vec<Card> {
        let view = self.area(Track(s));
        (1..=u8::MAX)
            .map_while(|i| self.bounds(Slide(s, i)).map(|r| (i, r)))
            .collect::<Vec<_>>()
            .into_iter()
            .filter(|(_, r)| {
                r.right() > view.x
                    && r.x < view.right()
                    && r.bottom() > view.y
                    && r.y < view.bottom()
            })
            .map(|(i, r)| {
                let caption = self.area(Numeral(s, i));
                Card {
                    number: i,
                    caption: self.text(Numeral(s, i)),
                    across: r.x - view.x,
                    down: r.y - view.y,
                    width: r.width,
                    height: r.height,
                    caption_offset: (
                        caption.center_x() - r.center_x(),
                        caption.center_y() - r.center_y(),
                    ),
                }
            })
            .collect()
    }

    fn direction(&mut self, s: Section, next: bool, view: Rect) -> Direction {
        let item = Arrow(s, next);
        let r = self.area(item);
        let (offset, separation) = if s == Section::Vertical {
            (
                r.center_x() - view.center_x(),
                if next {
                    r.y - view.bottom()
                } else {
                    view.y - r.bottom()
                },
            )
        } else {
            (
                r.center_y() - view.center_y(),
                if next {
                    r.x - view.right()
                } else {
                    view.x - r.right()
                },
            )
        };
        Direction {
            available: self.0.named_enabled(&item.name()),
            icon: self.icon(s, next),
            caption: self.0.named_text(&item.name()),
            inset: self.0.named_horizontal_padding(&item.name()).map(f32::from),
            width: r.width,
            height: r.height,
            separation,
            offset,
        }
    }

    fn pages(&mut self, s: Section, view: Rect) -> Vec<PageChoice> {
        (1..=u8::MAX)
            .map_while(|i| {
                let item = Page(s, i);
                let r = self.bounds(item)?;
                Some(PageChoice {
                    label: Label {
                        text: self.text(item),
                        height: r.height,
                    },
                    width: r.width,
                    selected: self.selected(item),
                    separation: r.y - view.bottom(),
                    offset: r.center_x() - view.center_x(),
                })
            })
            .collect()
    }

    fn report(&mut self, view: Rect) -> Option<crate::carousel::protocol::Report> {
        let report = self.bounds(SelectionReport)?;
        let mut edge = report.right();
        let commands = [First, Last]
            .into_iter()
            .map(|item| {
                let r = self.area(item);
                let gap = r.x - edge;
                edge = r.right();
                (
                    Label {
                        text: self.text(item),
                        height: r.height,
                    },
                    gap,
                    r.center_y() - report.center_y(),
                )
            })
            .collect();
        Some(crate::carousel::protocol::Report {
            text: self.text(SelectionReport),
            gap: report.y - view.bottom(),
            commands,
        })
    }

    fn drag(&mut self, s: Section, fraction: f32) -> Effect {
        let view = self.area(Track(s));
        let current = self
            .cards(s)
            .first()
            .expect("Find slide under pointer")
            .number;
        self.start_drag(s, fraction);
        let offset = self.area(Slide(s, current)).x - view.x;
        self.release_drag(s, fraction);
        Effect::Travel {
            direction: if offset < 0. {
                TravelDirection::Left
            } else {
                TravelDirection::Right
            },
            distance: offset.abs(),
        }
    }

    #[allow(clippy::too_many_lines)]
    fn perform(&mut self, s: Section, action: Navigation) -> Effect {
        use Navigation as N;
        self.visit(Track(s));
        match action {
            N::Page(i) => self.choose(Page(s, i)),
            N::Next | N::Previous => self.choose(Arrow(s, matches!(action, N::Next))),
            N::TryPrevious | N::TryNext => {
                let arrow = Arrow(s, matches!(action, N::TryNext));
                self.choose(arrow);
                return Effect::Attempt {
                    keyboard_accepted: self.enter(arrow),
                };
            }
            N::First => self.choose(First),
            N::Last => self.choose(Last),
            N::Left => self.keyboard(Track(s), "left"),
            N::Right => self.keyboard(Track(s), "right"),
            N::Down => self.keyboard(Track(s), "down"),
            N::Up => self.keyboard(Track(s), "up"),
            N::Home => self.keyboard(Track(s), "home"),
            N::End => self.keyboard(Track(s), "end"),
            N::NextThenLeft => {
                self.focus(Size)
                    .then_some(())
                    .expect("Cannot start outside the group");
                self.choose(Arrow(s, true));
                let cards = self.cards(s);
                self.key("left");
                return Effect::PointerSelection(cards);
            }
            N::NextWithSpace => {
                let item = Arrow(s, true);
                self.keyboard(item, "space");
                return Effect::FocusRetained(self.focused(item));
            }
            N::InspectForward => {
                let item = Arrow(s, true);
                let trigger = self.area(item);
                self.hover(item, Duration::from_millis(499));
                let shown_early = self.bounds(ProjectTip).is_some();
                self.0.advance_animation(Duration::from_millis(1));
                self.0.redraw();
                let tip = self.area(ProjectTip);
                let above_and_centered =
                    tip.bottom() <= trigger.y && (tip.center_x() - trigger.center_x()).abs() <= 1.;
                return Effect::Hint {
                    tip: self.text(ProjectTip),
                    label: self.text(item),
                    shown_early,
                    above_and_centered,
                };
            }
            N::DragLeft(percent) => return self.drag(s, f32::from(percent) / 100.),
            N::DragRight(percent) => return self.drag(s, -f32::from(percent) / 100.),
            N::DiagonalDrag => self.drag_diagonally(s),
            N::WheelPair => self.wheel_pair(s),
            N::WheelNext => {
                let (dx, dy) = if s == Section::Vertical {
                    (0., -1.)
                } else {
                    (-1., 0.)
                };
                return Effect::Wheel {
                    default_prevented: self.wheel_lines(s, dx, dy),
                };
            }
            N::WheelPrevious => {
                let (dx, dy) = if s == Section::Vertical {
                    (0., 1.)
                } else {
                    (1., 0.)
                };
                return Effect::Wheel {
                    default_prevented: self.wheel_lines(s, dx, dy),
                };
            }
            N::WheelCrossAxis => {
                let (dx, dy) = if s == Section::Vertical {
                    (-1., 0.)
                } else {
                    (0., -1.)
                };
                return Effect::Wheel {
                    default_prevented: self.wheel_lines(s, dx, dy),
                };
            }
            N::WheelDiagonalCrossAxis => {
                let (dx, dy) = if s == Section::Vertical {
                    (-1., -0.2)
                } else {
                    (-0.2, -1.)
                };
                return Effect::Wheel {
                    default_prevented: self.wheel_lines(s, dx, dy),
                };
            }
            N::SwipeDown => {
                let top = self.area(Track(s)).y;
                let mut offsets = self.swipe(s, false);
                offsets.push(self.area(Track(s)).y);
                return Effect::PageMovement(offsets.into_iter().map(|y| top - y).collect());
            }
            N::CancelSwipe => {
                let view = self.area(Track(s));
                let progress = self
                    .swipe(s, true)
                    .into_iter()
                    .map(|x| view.center_x() - x)
                    .collect();
                return Effect::Cancellation {
                    progress,
                    page_movement: view.y - self.area(Track(s)).y,
                };
            }
        }
        Effect::Navigation
    }
    fn selection(&mut self) -> Selection {
        Selection {
            caption: self.text(Size),
            menu_visible: self.0.named_bounds("carousel-size-menu").is_some(),
        }
    }
}
impl Gallery for Desktop {
    fn in_gallery(&self) -> bool {
        self.bounds(Catalog)
            .is_some_and(|r| r.width > 0. && r.height > 0.)
            && self.bounds(Details).is_none()
    }
    fn open_carousel(&mut self) -> Option<(String, Introduction)> {
        if !self.in_view(Carousel, Catalog) {
            return None;
        }
        let name = self.text(CardTitle);
        self.tap(Carousel);
        self.bounds(Details)?;
        Some((name, self.introduction()))
    }
    fn example(&mut self, section: Section) -> Example {
        let focus_before = self.0.focused_name();
        self.visit(Track(section));
        let view = self.area(Track(section));
        Example {
            section,
            centered_by: view.center_x() - self.area(Details).center_x(),
            width: view.width,
            height: view.height,
            cards: self.cards(section),
            directions: [false, true].map(|next| self.direction(section, next, view)),
            accessible_names: if section == Section::Custom {
                self.accessible_buttons()
            } else {
                Vec::new()
            },
            choices: self.pages(section, view),
            report: if section == Section::Controlled {
                self.report(view)
            } else {
                None
            },
            focus_unchanged: focus_before == self.0.focused_name(),
        }
    }
    fn navigate(&mut self, section: Section, action: Navigation) -> Visit {
        let effect = self.perform(section, action);
        Visit {
            effect,
            example: self.example(section),
        }
    }
    fn size_options(&mut self) -> SizeMenu {
        let current = self.text(Size);
        self.choose(Size);
        let mut prior = None;
        let options = ["XSmall", "Small", "Medium", "Large"]
            .into_iter()
            .map(|name| {
                let item = SizeChoice(name);
                let r = self.area(item);
                let gap = prior.map(|y: f32| r.y - y);
                prior = Some(r.bottom());
                Choice {
                    name: self.text(item),
                    selected: self.selected(item),
                    mark: self.mark(item),
                    gap,
                }
            })
            .collect();
        SizeMenu { current, options }
    }
    fn choose_size(&mut self, size: &'static str) -> Selection {
        self.tap(SizeChoice(size));
        self.selection()
    }
    fn leave_size_options(&mut self) -> Selection {
        self.key("escape");
        self.selection()
    }
}
