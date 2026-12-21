//! Check the named examples against the approved Kit measurements.
use super::protocol::{
    Gallery, Icon,
    Item::{self, *},
    Rect,
    Section::{self, *},
    SECTIONS,
};

pub(super) struct Steps<D>(pub(super) D);

#[track_caller]
fn near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= 1.,
        "Expected {expected} points, got {actual}"
    );
}
impl<D: Gallery> Steps<D> {
    fn rect(&self, item: Item) -> Rect {
        let r = self
            .0
            .bounds(item)
            .unwrap_or_else(|| panic!("Missing {item:?}"));
        assert!(r.width > 0. && r.height > 0., "Empty {item:?}");
        r
    }
    fn reveal(&mut self, item: Item, area: Item) -> Rect {
        self.0.reveal(item, area);
        let r = self.rect(item);
        let viewport = self.rect(area);
        assert!(
            (viewport.x..viewport.right()).contains(&r.center_x())
                && (viewport.y..viewport.bottom()).contains(&r.center_y()),
            "Reveal {item:?} in {area:?}"
        );
        r
    }
    pub fn given_the_gallery_is_open(&mut self) {
        self.rect(Catalog);
        assert!(self.0.bounds(Details).is_none(), "Start in the gallery");
    }
    pub fn when_i_open_carousel(&mut self) {
        self.rect(Carousel);
        self.reveal(Carousel, Catalog);
        assert_eq!(self.0.text(CardTitle), "Carousel");
        self.0.tap(Carousel);
    }
    pub fn given_carousel_is_open(&mut self) {
        self.given_the_gallery_is_open();
        self.when_i_open_carousel();
        assert_eq!(self.0.text(Title), "Carousel");
    }
    pub fn then_i_see_the_six_examples(&mut self) {
        assert_eq!(self.0.text(Title), "Carousel");
        for section in SECTIONS {
            self.then_i_see_slide(section, if section == Controlled { 2 } else { 1 });
        }
    }
    pub fn then_i_see_the_gallery_copy(&mut self) {
        let expected = [
        ("Carousel", "A carousel for browsing a set of related items with keyboard and pointer navigation."),
        ("Basic", "Browse one full-width item at a time with Left and Right."),
        ("Custom controls", "Replace control content and accessibility labels while retaining navigation behavior."),
        ("Multiple items", "A fractional flex basis shows several items at once. Pair the content's negative margin with matching item padding to tune the gap between them."),
        ("Vertical", "Use Up and Down to navigate a vertical carousel."),
        ("Looping", "Looping navigation wraps from the last slide to the first."),
        ("Controlled", "The selected index is owned by application state and can be changed programmatically."),
    ];

        assert_eq!(
            (self.0.text(Title), self.0.text(Intro)),
            (expected[0].0.to_owned(), expected[0].1.to_owned())
        );
        assert_eq!(self.0.text(Size), "Size: Medium");
        let mut bottom = self.rect(Size).bottom();
        for (section, (title, description)) in SECTIONS.into_iter().zip(&expected[1..]) {
            assert_eq!(self.0.text(Heading(section)), *title);
            assert_eq!(self.0.text(Caption(section)), *description);
            let heading = self.rect(Heading(section));
            let caption = self.rect(Caption(section));
            let frame = self.rect(Frame(section));
            near(frame.x, 271.);
            near(frame.width, 854.);
            if section == Basic {
                near(frame.y, 243.);
                near(frame.height, 466.);
                let track = self.rect(Track(section));
                near(track.x, 506.);
                near(track.y, 260.);
            }
            if section == Custom {
                near(frame.y, 800.);
                near(frame.height, 418.);
            }
            assert!(
                heading.y >= bottom && caption.y >= heading.bottom() && frame.y >= caption.bottom(),
                "{section:?}"
            );
            near(heading.x, caption.x);
            bottom = frame.bottom();
        }
    }
    fn check_cards(&mut self, section: Section, first: u8, frame: Rect) {
        near(frame.center_x(), self.rect(Details).center_x());
        if section != Basic {
            assert!(self.0.bounds(Page(section, 1)).is_none());
        }
        let (width, height, count, gap): (f32, f32, u8, f32) = match section {
            Vertical => (256., 192., 2, 16.),
            Multiple => (384., 384., 3, 4.),
            _ => (384., 384., 1, 0.),
        };
        let vertical = section == Vertical;
        let extent = if vertical { height } else { width };
        let side = (extent - gap * f32::from(count - 1)) / f32::from(count);
        near(frame.width, width);
        near(
            frame.height,
            if section == Multiple { side } else { height },
        );
        let mut visible = Vec::new();
        for index in 1..=6 {
            let Some(card) = self.0.bounds(Slide(section, index)) else {
                continue;
            };
            if card.right() <= frame.x
                || card.x >= frame.right()
                || card.bottom() <= frame.y
                || card.y >= frame.bottom()
            {
                continue;
            }
            let offset = (side + gap) * f32::from(u8::try_from(visible.len()).unwrap());
            near(card.x, frame.x + if vertical { 0. } else { offset });
            near(card.y, frame.y + if vertical { offset } else { 0. });
            near(card.width, if vertical { width } else { side });
            near(card.height, side);
            let label = Numeral(section, index);
            let text = self.rect(label);
            near(text.center_x(), card.center_x());
            near(text.center_y(), card.center_y());
            assert_eq!(self.0.text(label), index.to_string());
            visible.push(index);
        }
        assert_eq!(
            visible,
            (first..first + count).collect::<Vec<_>>(),
            "{section:?}"
        );
    }
    fn check_arrows(&mut self, section: Section, first: u8, height: f32, frame: Rect) {
        let last = match section {
            Vertical => 2,
            Looping => 4,
            _ => 3,
        };
        for next in [false, true] {
            let item = Arrow(section, next);
            let button = self.rect(item);
            near(button.height, height);
            if section == Vertical {
                near(button.center_x(), frame.center_x());
                near(
                    if next {
                        button.y - frame.bottom()
                    } else {
                        frame.y - button.bottom()
                    },
                    16.,
                );
            } else {
                near(button.center_y(), frame.center_y());
                near(
                    if next {
                        button.x - frame.right()
                    } else {
                        frame.x - button.right()
                    },
                    16.,
                );
            }
            if section == Custom {
                assert_eq!(self.0.text(item), if next { "Forward" } else { "Back" });
                assert!(self.0.icon(section, next).is_none());
                let label = if next {
                    "Next project"
                } else {
                    "Previous project"
                };
                assert_eq!(
                    self.0
                        .accessible_buttons()
                        .iter()
                        .filter(|s| s.as_str() == label)
                        .count(),
                    1
                );
            } else {
                near(button.width, height);
                let glyph = match (section == Vertical, next) {
                    (false, false) => Icon::Left,
                    (false, true) => Icon::Right,
                    (true, false) => Icon::Up,
                    (true, true) => Icon::Down,
                };
                assert_eq!(self.0.icon(section, next), Some(glyph));
            }
            let enabled = section == Looping || if next { first < last } else { first > 1 };
            assert_eq!(self.0.focus(item), enabled, "{item:?}");
        }
    }
    fn check_pages(&mut self, first: u8, height: f32, frame: Rect) {
        assert!(self.0.bounds(Page(Basic, 4)).is_none());
        for i in 1..=3 {
            let item = Page(Basic, i);
            let button = self.rect(item);
            near(button.width, height);
            near(button.height, height);
            near(button.y - frame.bottom(), 16.);
            near(
                button.center_x(),
                frame.center_x() + (f32::from(i) - 2.) * (height + 8.),
            );
            assert_eq!(self.0.text(item), i.to_string());
            assert_eq!(self.0.selected(item), Some(i == first));
        }
    }
    fn check_report(&mut self, first: u8, frame: Rect) {
        let report = self.rect(Report);
        assert!(report.y >= frame.bottom());
        let mut edge = report.right();
        for (item, text) in [(First, "Go to first"), (Last, "Go to last")] {
            assert_eq!(self.0.text(item), text);
            let button = self.rect(item);
            near(button.height, 32.);
            near(button.x - edge, 8.);
            near(button.center_y(), report.center_y());
            edge = button.right();
        }
        assert_eq!(self.0.text(Report), format!("Selected slide: {first}"));
    }
    fn check_size(&mut self, section: Section, first: u8, height: f32) {
        let frame = self.reveal(Track(section), Details);
        self.check_cards(section, first, frame);
        self.check_arrows(section, first, height, frame);
        if section == Basic {
            self.check_pages(first, height, frame);
        }
        if section == Controlled {
            self.check_report(first, frame);
        }
    }
    pub fn then_i_see_slide(&mut self, section: Section, first: u8) {
        self.check_size(section, first, 32.);
    }
    pub fn given_i_see_slide(&mut self, section: Section, first: u8) {
        self.given_carousel_is_open();
        self.then_i_see_slide(section, first);
    }
    pub fn when_i_press(&mut self, section: Section, key: &str) {
        self.reveal(Track(section), Details);
        assert!(self.0.focus(Track(section)));
        self.0.key(key);
    }
    pub fn when_i_click(&mut self, item: Item) {
        self.reveal(item, Details);
        self.0.tap(item);
    }
    pub fn when_i_try_the_disabled_arrow(&mut self, section: Section, next: bool) {
        assert!(!self.0.enter(Arrow(section, next)));
    }
    pub fn when_i_return_with_left(&mut self) {
        assert!(self.0.focus(Size));
        self.when_i_click(Arrow(Basic, true));
        let frame = self.rect(Track(Basic));
        self.check_cards(Basic, 2, frame);
        self.0.key("left");
    }
    pub fn when_i_activate_next_with_space(&mut self) {
        let item = Arrow(Basic, true);
        assert!(self.0.focus(item));
        self.0.key("space");
        assert!(self.0.focused(item));
    }
    pub fn when_i_hover_over_forward(&mut self) {
        self.0.hover(Arrow(Custom, true));
    }
    pub fn then_forward_keeps_its_label_and_tip(&mut self) {
        assert_eq!(self.0.text(ProjectTip), "Next project");
        assert_eq!(self.0.text(Arrow(Custom, true)), "Forward");
    }
    pub fn when_i_drag_diagonally(&mut self) {
        self.0.drag_diagonally(Basic);
    }
    pub fn when_i_drag_and_release(&mut self, section: Section, first: u8, fraction: f32) {
        let frame = self.reveal(Track(section), Details);
        self.0.start_drag(section, fraction);
        near(
            self.rect(Slide(section, first)).x,
            frame.x - frame.width * fraction,
        );
        self.0.release_drag(section, fraction);
    }
    pub fn when_i_scroll_twice(&mut self) {
        self.0.wheel_pair(Multiple);
    }
    pub fn when_i_cancel_the_swipe(&mut self) {
        let frame = self.rect(Track(Basic));
        let positions = self.0.swipe(Basic, true);
        assert_eq!(positions.len(), 2);
        assert!(
            positions.iter().all(|&x| x < frame.x),
            "Cancel an active swipe"
        );
        near(self.rect(Track(Basic)).y, frame.y);
    }
    pub fn when_i_scroll_vertically(&mut self, at_end: bool) {
        let before = self.rect(Track(Vertical)).y;
        let positions = self.0.swipe(Vertical, false);
        let after = self.rect(Track(Vertical)).y;
        if at_end {
            assert!(after < before);
        } else {
            for y in positions {
                near(y, before);
            }
            near(after, before);
        }
    }
    fn open_size_menu(&mut self, current: &str) {
        assert_eq!(self.0.text(Size), format!("Size: {current}"));
        self.when_i_click(Size);
        let mut previous = None;
        for name in ["XSmall", "Small", "Medium", "Large"] {
            let item = Item::Option(name);
            assert_eq!(self.0.text(item), name);
            assert_eq!(self.0.selected(item), Some(name == current), "{name}");
            assert_eq!(
                self.0.mark(item).as_deref(),
                (name == current).then_some("✓")
            );
            let row = self.rect(item);
            if let Some(bottom) = previous {
                assert!(row.y >= bottom, "Order {name}");
            }
            previous = Some(row.bottom());
        }
    }
    pub fn when_i_choose_size(&mut self, name: &'static str) {
        self.0.tap(Item::Option(name));
    }
    pub fn then_size_is(&mut self, name: &'static str) {
        assert_eq!(self.0.text(Size), format!("Size: {name}"));
        assert!(
            self.0.bounds(Item::Option(name)).is_none(),
            "Close the size menu"
        );
    }
    fn check_padding(&self, font: f32, padding: f32) {
        // The simulated font advances each character by 0.6 times its size.
        for (next, letters) in [(false, 4.), (true, 7.)] {
            near(
                self.rect(Arrow(Custom, next)).width,
                letters * font * 0.6 + 2. * (padding + 1.),
            );
        }
    }
    pub fn when_i_reopen_large(&mut self) {
        self.check_padding(14., 10.);
        self.open_size_menu("Medium");
        self.when_i_choose_size("Large");
        self.then_size_is("Large");
        self.open_size_menu("Large");
        self.0.key("escape");
    }
    pub fn then_large_padding_is_visible(&mut self) {
        self.check_padding(16., 12.);
    }
    pub fn given_different_positions_and_size(&mut self, current: &'static str) {
        self.given_carousel_is_open();
        for (section, control, first) in [
            (Basic, Page(Basic, 2), 2),
            (Custom, Arrow(Custom, true), 2),
            (Multiple, Arrow(Multiple, true), 2),
        ] {
            self.when_i_click(control);
            self.then_i_see_slide(section, first);
        }
        self.when_i_press(Vertical, "down");
        self.then_i_see_slide(Vertical, 2);
        self.when_i_click(Arrow(Looping, false));
        self.then_i_see_slide(Looping, 4);
        self.when_i_click(Last);
        self.then_i_see_slide(Controlled, 3);
        if current != "Medium" {
            self.open_size_menu("Medium");
            self.when_i_choose_size(current);
            self.then_size_is(current);
        }
        self.open_size_menu(current);
    }
    pub fn then_positions_survive_the_size_change(&mut self, height: f32) {
        for (section, first) in SECTIONS.into_iter().zip([2, 2, 2, 2, 4, 3]) {
            self.check_size(section, first, height);
        }
    }
}
