//! Lay out clipped carousel tracks and keep their displayed positions across frame replacement.

mod input;

use std::{
    cell::Cell,
    collections::BTreeMap,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, Context, Div, InteractiveElement, IntoElement, ParentElement, Pixels,
    SpringConfig, SpringState, Stateful, Styled, Window, div, px, relative,
};

use super::{
    super::keyboard::has_class, ButtonFocusKey, DesktopDirection, DesktopNode, Surface, element,
    style,
};

#[derive(Default)]
pub(super) struct Tracks {
    tracks: BTreeMap<String, Track>,
    pub(super) settings: Settings,
}

#[derive(Clone, Copy)]
pub(super) struct Settings {
    pub(super) response: Duration,
    pub(super) quiet: Duration,
    pub(super) drag_lock: u16,
}

impl Default for Settings {
    fn default() -> Self {
        // The Kit move spring, wheel recognizer and pointer axis lock supply these defaults.
        Self {
            response: Duration::from_millis(280),
            quiet: Duration::from_millis(28),
            drag_lock: 2,
        }
    }
}

struct Track {
    vertical: bool,
    looping: bool,
    visible: usize,
    gap: f32,
    count: usize,
    span: Rc<Cell<Pixels>>,
    target: usize,
    spring: SpringState,
    updated: Instant,
    input: input::Input,
    settings: Settings,
}

#[expect(
    clippy::cast_precision_loss,
    reason = "Only layout coordinates use the pixel precision of GPUI"
)]
fn coordinate(value: usize) -> f32 {
    value as f32
}

fn number(node: &DesktopNode, key: &str) -> Option<usize> {
    node.classes()
        .split_ascii_whitespace()
        .find_map(|part| part.strip_prefix(key)?.parse().ok())
}

impl Tracks {
    pub(super) fn update(
        &mut self,
        root: &DesktopNode,
        pending: bool,
        window: &mut Window,
        cx: &App,
    ) {
        let mut previous = std::mem::take(&mut self.tracks);
        self.visit(root, &mut previous, pending, window, cx);
    }

    fn visit(
        &mut self,
        node: &DesktopNode,
        previous: &mut BTreeMap<String, Track>,
        pending: bool,
        window: &mut Window,
        cx: &App,
    ) {
        if node.is_hidden() {
            return;
        }
        if let Some(name) = node.name().filter(|_| has_class(node, "carousel-viewport")) {
            let now = cx.background_executor().now();
            let target = number(node, "carousel-position-").unwrap_or_default();
            let count = node.children().len();
            let visible = number(node, "carousel-visible-").unwrap_or(1).max(1);
            let vertical = has_class(node, "carousel-track-vertical");
            let looping = has_class(node, "carousel-loop");
            let mut track = previous
                .remove(name)
                .filter(|old| {
                    old.count == count
                        && old.visible == visible
                        && old.vertical == vertical
                        && old.looping == looping
                })
                .unwrap_or_else(|| Track {
                    vertical,
                    looping,
                    visible,
                    gap: 0.,
                    count,
                    span: Rc::default(),
                    target,
                    spring: SpringState {
                        position: coordinate(target),
                        velocity: 0.,
                    },
                    updated: now,
                    input: input::Input::default(),
                    settings: self.settings,
                });
            track.settings = self.settings;
            track.gap = coordinate(number(node, "carousel-gap-").unwrap_or_default());
            track.advance(target, pending, now, window, cx);
            self.tracks.insert(name.to_owned(), track);
            return;
        }
        for child in node.children() {
            self.visit(child, previous, pending, window, cx);
        }
    }
}

impl Track {
    fn advance(
        &mut self,
        target: usize,
        pending: bool,
        now: Instant,
        window: &mut Window,
        cx: &App,
    ) {
        let elapsed = if self.input.released {
            // Start the spring at the displayed offset when the action reply arrives.
            // A delayed reply must not pull the cards back to the old selection.
            0.
        } else {
            now.saturating_duration_since(self.updated).as_secs_f32()
        };
        self.updated = now;
        if (self.input.tracking() || self.input.released && pending) && self.target == target {
            return;
        }
        self.input.released = false;
        if self.settings.response.is_zero() || cx.reduce_motion() {
            self.target = target;
            self.spring = SpringState {
                position: coordinate(target),
                velocity: 0.,
            };
            return;
        }
        // Kit's move spring has a damping ratio of 0.85.
        let frequency = std::f32::consts::TAU / self.settings.response.as_secs_f32();
        let spring = SpringConfig::new(frequency * frequency, 2. * 0.85 * frequency, 1.);
        self.spring = spring.step(self.spring, coordinate(self.target), elapsed);
        if self.target != target {
            if self.looping && self.target.abs_diff(target) > self.count / 2 {
                self.spring.position += (coordinate(target) - coordinate(self.target)).signum()
                    * coordinate(self.count);
            }
            self.target = target;
        }
        if spring.is_settled(self.spring, coordinate(target), 0.001) {
            self.spring = SpringState {
                position: coordinate(target),
                velocity: 0.,
            };
        } else {
            window.request_animation_frame();
        }
    }

    fn offset(&self, index: usize) -> f32 {
        let delta = coordinate(index) - self.spring.position;
        let delta = if self.looping && self.count > 1 {
            let start = (coordinate(self.visible) - coordinate(self.count)) / 2.;
            (delta - start).rem_euclid(coordinate(self.count)) + start
        } else {
            delta
        };
        delta / coordinate(self.visible)
    }
}

pub(super) fn viewport<'a>(
    view: Stateful<Div>,
    node: &'a DesktopNode,
    surface: &'a Surface,
    scope: super::render_context::RenderScope<'a>,
    cx: &Context<Surface>,
) -> Option<AnyElement> {
    let name = node.name()?;
    let track = surface.carousel_tracks.tracks.get(name)?;
    let focus = surface.button_focus.get(&ButtonFocusKey::from(node))?;
    let child_scope = scope.enter(node, scope.direction);
    let cards = node
        .children()
        .iter()
        .enumerate()
        .filter_map(|(index, item)| {
            let content = element(item, surface, child_scope, cx)?;
            let d = track.offset(index);
            let card = div().absolute().flex_none().child(content);
            let card = if track.vertical {
                card.left_0().top(relative(d)).mt(px(d * track.gap))
            } else if scope.direction == DesktopDirection::RightToLeft {
                card.top_0().right(relative(d)).mr(px(d * track.gap))
            } else {
                card.top_0().left(relative(d)).ml(px(d * track.gap))
            };
            Some(card)
        });
    let view = view
        .relative()
        .overflow_hidden()
        .track_focus(focus)
        .children(cards);
    Some(input::attach(view, node, track, scope.direction, cx).into_any_element())
}

pub(super) fn place(
    mut view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    viewport: style::Viewport,
) -> Stateful<Div> {
    if has_class(node, "carousel-clip") {
        view = view.overflow_hidden();
    }
    if has_class(node, "carousel-vertical") {
        view = view.py(px(64.));
    }
    if has_class(node, "carousel-controls-x") || has_class(node, "carousel-controls-y") {
        return view.relative().items_center();
    }
    let Some(side) = node
        .classes()
        .split_ascii_whitespace()
        .find_map(|name| name.strip_prefix("carousel-arrow-"))
    else {
        return view;
    };
    let offset = style::signed_points(
        node,
        &surface.utilities,
        foundation_theme::compiled::KnownProp::CarouselArrowOffset,
        viewport.dark,
    )
    .unwrap_or_default();
    match side {
        "top" => view.absolute().bottom(relative(1.)).mb(offset),
        "bottom" => view.absolute().top(relative(1.)).mt(offset),
        "left" => view.absolute().right(relative(1.)).mr(offset),
        "right" => view.absolute().left(relative(1.)).ml(offset),
        _ => view,
    }
}
