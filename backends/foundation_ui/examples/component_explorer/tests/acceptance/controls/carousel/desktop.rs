use super::{protocol::*, spec};
use crate::simulated_carousel::Desktop;
use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use gpui::{point, px, Pixels, ScrollDelta, ScrollEvent, TouchPhase};
use std::time::Duration;
use Section::*;

macro_rules! register {
    ($mode:ident, $server:literal, $($case:ident),+) => {
        mod $mode {
            use super::*;
            $(
                #[valtron_test]
                fn $case() {
                    block_on_future_scoped(async {
                        let mut desktop = Desktop::open($server).await;
                        spec::$case(&mut desktop);
                    });
                }
            )+
        }
    };
}

macro_rules! cases {
    ($($name:ident),+) => {
        register!(desktop_local, false, $($name),+);
        register!(desktop_in_process_server, true, $($name),+);
    };
}

cases!(
    opening,
    copy,
    right,
    left,
    third,
    forward,
    back,
    row_next,
    down,
    up,
    wrap_next,
    wrap_previous,
    last,
    first,
    row_end,
    row_back,
    ignore_right,
    ignore_down,
    home,
    end,
    page_one,
    page_two,
    controlled_right,
    controlled_previous,
    long_drag,
    short_drag,
    previous_arrow,
    bounded,
    vertical_upper_bound,
    vertical_lower_bound,
    vertical_home,
    vertical_up_from_end,
    multiple_end,
    multiple_right_bound,
    multiple_left,
    pointer_then_left,
    space_on_next,
    repeat_page,
    hover_forward,
    cross_axis,
    pass_scroll,
    keep_scroll,
    cancel_scroll,
    wheel_pair,
    drag_below_threshold,
    drag_wrap_previous,
    drag_wrap_next,
    repeat_last,
    controlled_drag,
    reduced_motion,
    reopen_large,
    independent_vertical,
    size_xsmall,
    size_small,
    size_large,
    size_medium
);

#[track_caller]
fn near(a: Pixels, b: Pixels) {
    assert!(
        (f32::from(a) - f32::from(b)).abs() <= 1.,
        "Expected {b:?}, got {a:?}"
    );
}

impl Section {
    fn id(self) -> &'static str {
        match self {
            Basic => "carousel-horizontal",
            Custom => "carousel-custom-controls",
            Multiple => "carousel-multiple",
            Vertical => "carousel-vertical",
            Looping => "carousel-looped",
            Controlled => "carousel-controlled",
        }
    }
}

impl Gallery for Desktop {
    fn read_copy(&mut self) -> Vec<(String, String)> {
        let mut copy = vec![(self.text("panel-title"), self.text("panel-description"))];
        assert_eq!(self.text("story-size"), "Size: Medium");
        let mut bottom = self.bounds("story-size").bottom();
        for section in [Basic, Custom, Multiple, Vertical, Looping, Controlled] {
            let id = section.id();
            let title = format!("{id}-title");
            let description = format!("{id}-description");
            let heading = self.bounds(&title);
            let caption = self.bounds(&description);
            let frame = self.bounds(&format!("{id}-frame"));
            near(frame.left(), px(271.));
            near(frame.size.width, px(854.));
            if section == Basic {
                near(frame.top(), px(243.));
                near(frame.size.height, px(466.));
                let card = self.bounds(id);
                near(card.left(), px(506.));
                near(card.top(), px(260.));
            }
            if section == Custom {
                near(frame.top(), px(800.));
                near(frame.size.height, px(418.));
            }
            assert!(
                heading.top() >= bottom
                    && caption.top() >= heading.bottom()
                    && frame.top() >= caption.bottom(),
                "{id}"
            );
            near(heading.left(), caption.left());
            bottom = frame.bottom();
            copy.push((self.text(&title), self.text(&description)));
        }
        copy
    }
    fn act(&mut self, section: Section, action: Action) {
        let id = section.id();
        let frame = self.reveal(id);
        match action {
            Action::PointerThenLeft => {
                assert!(self.0.focus_named("story-size"));
                self.act(Basic, Action::Click("next"));
                assert_eq!(self.visible(Basic), ["2"]);
                self.0.press_key("left");
            }
            Action::SpaceOnNext => {
                let next = "carousel-horizontal-next";
                assert!(self.0.focus_named(next));
                self.0.press_key("space");
                self.0.redraw();
                assert_eq!(self.0.focused_name().as_deref(), Some(next));
            }
            Action::HoverForward => {
                let target = "carousel-custom-controls-next";
                self.0.pointer_hover(self.bounds(target).center());
                self.0.advance_animation(Duration::from_secs(1));
                self.0.redraw();
                assert_eq!(
                    self.text("carousel-custom-controls-next-tooltip"),
                    "Next project"
                );
                assert_eq!(self.text(target), "Forward");
            }
            Action::CrossAxis => {
                let from = frame.center();
                self.0.pointer_press(from);
                self.0
                    .pointer_drag(point(from.x - px(3.), from.y + px(12.)));
                self.0
                    .pointer_drag(point(from.x - px(250.), from.y + px(12.)));
                self.0
                    .pointer_release(point(from.x - px(250.), from.y + px(12.)));
            }
            Action::CheckLarge => {
                self.custom_padding(14., 10.);
                self.choose_size("Medium", "Large");
                self.menu("Large");
                self.0.press_key("escape");
                self.0.redraw();
                self.custom_padding(16., 12.);
            }
            Action::WheelPair | Action::PassScroll | Action::KeepScroll | Action::CancelScroll => {
                self.scroll(id, action, frame);
            }
            Action::Key(key) => {
                assert!(self.0.focus_named(id));
                self.0.press_key(key);
            }
            Action::Click(name) => {
                let target = match name {
                    "first" | "last" => format!("controlled-{name}"),
                    _ => format!("{id}-{name}"),
                };
                let center = self.reveal(&target).center();
                self.0.pointer_press(center);
                self.0.pointer_release(center);
            }
            Action::Reject(name) => assert!(!self.0.enter_named(&format!("{id}-{name}"))),
            Action::Drag(fraction) => self.drag(section, fraction, frame),
        }
        self.0.redraw();
    }
    fn visible(&mut self, section: Section) -> Vec<String> {
        let id = section.id();
        let frame = self.reveal(id);
        near(
            frame.center().x,
            self.bounds("panel-detail-scroll").center().x,
        );
        if section != Basic {
            assert!(self.0.named_bounds(&format!("{id}-page-1")).is_none());
        }
        let (width, height, count, gap): (f32, f32, u8, f32) = match section {
            Vertical => (256., 192., 2, 16.),
            Multiple => (384., 384., 3, 4.),
            _ => (384., 384., 1, 0.),
        };
        near(frame.size.width, px(width));
        let extent = if section == Vertical { height } else { width };
        let side = (extent - gap * f32::from(count - 1)) / f32::from(count);
        near(
            frame.size.height,
            px(if section == Multiple { side } else { height }),
        );
        let mut values = Vec::new();
        for index in 1..=6 {
            let name = format!("{id}-slide-{index}");
            let Some(card) = self.0.named_bounds(&name) else {
                continue;
            };
            if card.right() <= frame.left()
                || card.left() >= frame.right()
                || card.bottom() <= frame.top()
                || card.top() >= frame.bottom()
            {
                continue;
            }
            let offset = px((side + gap) * f32::from(u8::try_from(values.len()).unwrap()));
            let vertical = section == Vertical;
            near(
                card.left(),
                frame.left() + if vertical { px(0.) } else { offset },
            );
            near(
                card.top(),
                frame.top() + if vertical { offset } else { px(0.) },
            );
            near(card.size.width, px(if vertical { width } else { side }));
            near(card.size.height, px(side));
            let label = format!("{name}-label");
            let center = self.bounds(&label).center();
            near(center.x, card.center().x);
            near(center.y, card.center().y);
            let value = self.text(&label);
            assert_eq!(value, index.to_string());
            values.push(value);
        }
        values
    }
    fn choose_size(&mut self, current: &str, next: &str) {
        self.menu(current);
        let id = format!("carousel-size-{}", next.to_lowercase());
        let center = self.bounds(&id).center();
        self.0.pointer_press(center);
        self.0.pointer_release(center);
        self.0.redraw();
        assert_eq!(self.text("story-size"), format!("Size: {next}"));
        assert!(self.0.named_bounds(&id).is_none(), "Close the size menu");
    }

    fn arrows(&mut self, section: Section, height: f32) -> [bool; 2] {
        let id = section.id();
        let frame = self.bounds(id);
        [false, true].map(|next| {
            let name = format!("{id}-{}", if next { "next" } else { "previous" });
            let button = self.bounds(&name);
            near(button.size.height, px(height));
            if section == Vertical {
                near(button.center().x, frame.center().x);
                near(
                    if next {
                        button.top() - frame.bottom()
                    } else {
                        frame.top() - button.bottom()
                    },
                    px(16.),
                );
            } else {
                near(button.center().y, frame.center().y);
                near(
                    if next {
                        button.left() - frame.right()
                    } else {
                        frame.left() - button.right()
                    },
                    px(16.),
                );
            }
            let icon = format!("{name}-icon");
            if section == Custom {
                assert_eq!(self.text(&name), if next { "Forward" } else { "Back" });
                assert!(self.0.image_source(&icon).is_none());
                let tree: serde_json::Value = serde_json::from_str(
                    &self.0.current_accessibility_tree().expect("Read buttons"),
                )
                .expect("Decode buttons");
                let label = if next {
                    "Next project"
                } else {
                    "Previous project"
                };
                assert_eq!(
                    tree["nodes"]
                        .as_object()
                        .expect("Read nodes")
                        .values()
                        .filter(|n| n["aria"]["role"] == "Button" && n["aria"]["label"] == label)
                        .count(),
                    1
                );
            } else {
                near(button.size.width, px(height));
                let glyph = match (section == Vertical, next) {
                    (false, false) => "/explorer-media/chevron-left.svg",
                    (false, true) => "/explorer-media/chevron-right.svg",
                    (true, false) => "/explorer-media/chevron-up.svg",
                    (true, true) => "/explorer-media/chevron-down.svg",
                };
                assert_eq!(self.0.image_source(&icon).as_deref(), Some(glyph));
            }
            self.0.focus_named(&name)
        })
    }
    fn pages(&mut self, height: f32) -> [bool; 3] {
        let frame = self.bounds(Basic.id());
        assert!(self.0.named_bounds("carousel-horizontal-page-4").is_none());
        [1_i16, 2, 3].map(|page| {
            let name = format!("carousel-horizontal-page-{page}");
            let button = self.bounds(&name);
            near(button.size.width, px(height));
            near(button.size.height, px(height));
            near(button.top() - frame.bottom(), px(16.));
            near(
                button.center().x,
                frame.center().x + px(f32::from(page - 2) * (height + 8.)),
            );
            assert_eq!(self.text(&name), page.to_string());
            self.0.selected_flag(&name).expect("Read selected page")
        })
    }
    fn report(&mut self) -> String {
        let report = self.bounds("carousel-controlled-report");
        assert!(report.top() >= self.bounds(Controlled.id()).bottom());
        let mut edge = report.right();
        for (name, text) in [
            ("controlled-first", "Go to first"),
            ("controlled-last", "Go to last"),
        ] {
            assert_eq!(self.text(name), text);
            let button = self.bounds(name);
            near(button.size.height, px(32.));
            near(button.left() - edge, px(8.));
            near(button.center().y, report.center().y);
            edge = button.right();
        }
        self.text("carousel-controlled-report")
    }
}

impl Desktop {
    fn custom_padding(&self, font: f32, padding: f32) {
        // The simulated font advances each character by 0.6 times its size.
        for (side, letters) in [("previous", 4.), ("next", 7.)] {
            let width = self
                .bounds(&format!("carousel-custom-controls-{side}"))
                .size
                .width;
            near(width, px(letters * font * 0.6 + 2. * (padding + 1.)));
        }
    }

    fn drag(&mut self, section: Section, fraction: f32, frame: gpui::Bounds<Pixels>) {
        let id = section.id();
        let from = point(
            frame.left() + frame.size.width * if fraction > 0. { 0.85 } else { 0.15 },
            frame.center().y,
        );
        let to = point(from.x - frame.size.width * fraction, from.y);
        self.0.pointer_press(from);
        self.0.pointer_drag(to);
        self.0.redraw();
        let moving = match section {
            Controlled => 2,
            Looping if fraction > 0. => 4,
            _ => 1,
        };
        let card = self.bounds(&format!("{id}-slide-{moving}"));
        near(card.left(), frame.left() - frame.size.width * fraction);
        self.0.advance_animation(Duration::from_millis(300));
        self.0.pointer_release(to);
    }
    fn scroll(&mut self, id: &str, action: Action, frame: gpui::Bounds<Pixels>) {
        if matches!(action, Action::WheelPair) {
            for _ in 0..2 {
                self.0.scroll_event(ScrollEvent {
                    position: frame.center(),
                    delta: ScrollDelta::Lines(point(-1., 0.)),
                    touch_phase: TouchPhase::Moved,
                    ..Default::default()
                });
                self.0.advance_animation(Duration::from_millis(10));
            }
            self.0.advance_animation(Duration::from_millis(100));
        } else {
            let cancel = matches!(action, Action::CancelScroll);
            let end = if cancel {
                TouchPhase::Cancelled
            } else {
                TouchPhase::Ended
            };
            let delta = if cancel {
                point(px(-245.), px(0.))
            } else {
                point(px(0.), px(-120.))
            };
            for (phase, movement) in [
                (TouchPhase::Started, point(px(0.), px(0.))),
                (TouchPhase::Moved, delta),
                (TouchPhase::Moved, delta * 0.2),
                (end, point(px(0.), px(0.))),
            ] {
                self.0.scroll_event(ScrollEvent {
                    position: frame.center(),
                    delta: ScrollDelta::Pixels(movement),
                    touch_phase: phase,
                    ..Default::default()
                });
                self.0.redraw();
                if cancel && phase == TouchPhase::Moved {
                    let card = self.bounds("carousel-horizontal-slide-1");
                    assert!(card.center().x < frame.left(), "Cancel an active swipe");
                }
            }
            let top = self.bounds(id).top();
            if matches!(action, Action::PassScroll) {
                assert!(top < frame.top());
            } else {
                near(top, frame.top());
            }
        }
    }
    fn menu(&mut self, current: &str) {
        assert_eq!(self.text("story-size"), format!("Size: {current}"));
        let center = self.reveal("story-size").center();
        self.0.pointer_press(center);
        self.0.pointer_release(center);
        self.0.redraw();
        let mut previous = None;
        for label in ["XSmall", "Small", "Medium", "Large"] {
            let id = format!("carousel-size-{}", label.to_lowercase());
            assert_eq!(self.text(&id), label);
            assert_eq!(self.0.selected_flag(&id), Some(label == current), "{id}");
            assert_eq!(
                self.0.named_menu_mark(&id).as_deref(),
                (label == current).then_some("✓")
            );
            let row = self.bounds(&id);
            if let Some(bottom) = previous {
                assert!(row.top() >= bottom, "{id}");
            }
            previous = Some(row.bottom());
        }
    }
}
