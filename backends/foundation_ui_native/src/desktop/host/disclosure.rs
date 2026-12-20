//! Animate a named disclosure body and its trailing chevron together.

use std::{cell::Cell, collections::BTreeMap, rc::Rc, time::Instant};

use gpui::{
    div, AnyElement, App, IntoElement, ParentElement, Pixels, SpringConfig, SpringState, Styled,
    Window,
};

use super::{super::keyboard::has_class, DesktopNode};

#[derive(Default)]
pub(super) struct Disclosures(BTreeMap<String, Reveal>);

pub(super) struct Reveal {
    spring: SpringState,
    target: f32,
    updated: Instant,
    rendered_angle: Cell<Option<f32>>,
    height: Rc<Cell<Pixels>>,
    // Keep the last open contents only while the closing animation runs.
    contents: Option<DesktopNode>,
}

fn body_key(node: &DesktopNode) -> Option<&str> {
    let key = node.name()?.strip_suffix("-body")?;
    has_class(node, "accordion-slide").then_some(key)
}

impl Disclosures {
    pub(super) fn update(&mut self, root: &DesktopNode, window: &mut Window, cx: &App) {
        let mut previous = std::mem::take(&mut self.0);
        self.visit(root, &mut previous, window, cx);
    }

    fn visit(
        &mut self,
        node: &DesktopNode,
        previous: &mut BTreeMap<String, Reveal>,
        window: &mut Window,
        cx: &App,
    ) {
        if let Some(key) = body_key(node) {
            let open = has_class(node, "accordion-open");
            let target = f32::from(open);
            let now = cx.background_executor().now();
            let mut reveal = previous.remove(key).unwrap_or_else(|| Reveal {
                spring: SpringState {
                    position: target,
                    velocity: 0.,
                },
                target,
                updated: now,
                rendered_angle: Cell::default(),
                height: Rc::default(),
                contents: None,
            });
            // Kit uses a critically damped control spring with a 180 millisecond response.
            let frequency = std::f32::consts::TAU / 0.180;
            let config = SpringConfig::new(frequency * frequency, 2. * frequency, 1.);
            let elapsed = now.saturating_duration_since(reveal.updated).as_secs_f32();
            reveal.spring = config.step(reveal.spring, reveal.target, elapsed);
            reveal.updated = now;
            reveal.rendered_angle.set(None);
            if !open && reveal.target > 0. {
                if let Some(contents) = &mut reveal.contents {
                    contents.detach_actions();
                }
            }
            reveal.target = target;
            if cx.reduce_motion() || config.is_settled(reveal.spring, target, 0.001) {
                reveal.spring = SpringState {
                    position: target,
                    velocity: 0.,
                };
                if !open {
                    reveal.contents = None;
                }
            } else {
                window.request_animation_frame();
            }
            if open {
                reveal.contents = Some(node.clone());
            }
            self.0.insert(key.to_owned(), reveal);
        }
        for child in node.children() {
            self.visit(child, previous, window, cx);
        }
    }

    pub(super) fn body(&self, node: &DesktopNode) -> Option<&Reveal> {
        self.0.get(body_key(node)?)
    }

    #[cfg(feature = "desktop-headless-tests")]
    pub(super) fn angle(&self, name: &str) -> Option<f32> {
        self.0
            .get(name.strip_suffix("-chevron")?)?
            .rendered_angle
            .get()
    }

    pub(super) fn render_angle(&self, name: &str) -> Option<f32> {
        let reveal = self.0.get(name.strip_suffix("-chevron")?)?;
        let angle = reveal.spring.position * std::f32::consts::PI;
        reveal.rendered_angle.set(Some(angle));
        Some(angle)
    }
}

impl Reveal {
    pub(super) fn contents(&self) -> Option<&DesktopNode> {
        self.contents.as_ref()
    }

    pub(super) fn clip(&self, child: AnyElement) -> AnyElement {
        let height = self.height.clone();
        let mut outer = div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .overflow_hidden();
        if self.spring.position < 1. {
            outer = outer.h(height.get() * self.spring.position);
        }
        outer
            .child(div().w_full().flex_none().flex().flex_col().child(child))
            .on_children_prepainted(move |bounds, window, _| {
                if let Some(child) = bounds.first() {
                    if height.replace(child.size.height) != child.size.height {
                        window.request_animation_frame();
                    }
                }
            })
            .into_any_element()
    }
}
