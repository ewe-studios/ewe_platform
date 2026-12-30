//! Position, collapse, expand, and time notification stacks on the desktop host.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
    time::{Duration, Instant},
};

use gpui::{
    div, px, AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window,
};

use super::{element, find_node_id, motion::SpringPolicy, popup, DesktopNode, Surface};
use crate::desktop::keyboard::has_class;

#[derive(Clone, Copy, Eq, PartialEq)]
enum Edge {
    TopLeft,
    TopCenter,
    TopRight,
    LeftCenter,
    RightCenter,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

impl Edge {
    fn from_node(node: &DesktopNode) -> Self {
        node.classes()
            .split_ascii_whitespace()
            .find_map(|class| match class {
                "toast-top-left" => Some(Self::TopLeft),
                "toast-top-center" => Some(Self::TopCenter),
                "toast-top-right" => Some(Self::TopRight),
                "toast-left-center" => Some(Self::LeftCenter),
                "toast-right-center" => Some(Self::RightCenter),
                "toast-bottom-left" => Some(Self::BottomLeft),
                "toast-bottom-center" => Some(Self::BottomCenter),
                "toast-bottom-right" => Some(Self::BottomRight),
                _ => None,
            })
            .unwrap_or(Self::TopRight)
    }

    const fn is_bottom(self) -> bool {
        matches!(
            self,
            Self::BottomLeft | Self::BottomCenter | Self::BottomRight
        )
    }
}

struct TimerEntry {
    stack_id: String,
    remaining: Duration,
    started_at: Option<Instant>,
    ticket: Arc<()>,
}

#[derive(Default)]
pub(super) struct State {
    hovered_stacks: BTreeSet<String>,
    timers: BTreeMap<String, TimerEntry>,
}

impl State {
    pub(super) fn is_active(&self, stack_id: &str, focused_in_stack: bool) -> bool {
        self.hovered_stacks.contains(stack_id) || focused_in_stack
    }

    pub(super) fn reconcile(
        &mut self,
        root: &DesktopNode,
        focused: Option<u32>,
        window: &Window,
        cx: &Context<Surface>,
    ) {
        let mut active_cards: BTreeMap<String, (String, Duration, bool)> = BTreeMap::new();
        collect_timed_cards(
            root,
            focused,
            &self.hovered_stacks,
            &mut active_cards,
        );
        self.timers.retain(|key, _| active_cards.contains_key(key));
        let now = cx.background_executor().now();
        for (key, (stack_id, initial, paused)) in active_cards {
            let entry = self.timers.entry(key.clone()).or_insert_with(|| TimerEntry {
                stack_id: stack_id.clone(),
                remaining: initial,
                started_at: None,
                ticket: Arc::new(()),
            });
            entry.stack_id = stack_id;
            if paused {
                if let Some(started) = entry.started_at.take() {
                    entry.remaining = entry.remaining.saturating_sub(now.saturating_duration_since(started));
                }
                entry.ticket = Arc::new(());
            } else if entry.started_at.is_none() && !entry.remaining.is_zero() {
                let ticket = Arc::new(());
                entry.ticket = ticket.clone();
                entry.started_at = Some(now);
                let delay = entry.remaining;
                let card_key = key.clone();
                let timer = cx.background_executor().timer(delay);
                cx.spawn_in(window, async move |surface, cx| {
                    timer.await;
                    let _closed_surface = surface.update_in(cx, |surface, window, cx| {
                        if !surface.is_mounted() {
                            return;
                        }
                        let should_fire = surface
                            .toast_state
                            .timers
                            .get(&card_key)
                            .is_some_and(|current| {
                                current.started_at.is_some()
                                    && Arc::ptr_eq(&current.ticket, &ticket)
                            });
                        if !should_fire {
                            return;
                        }
                        if let Some((action, event)) =
                            find_expire_action(surface.view.root(), &card_key)
                        {
                            surface.toast_state.timers.remove(&card_key);
                            surface.activate(action.to_owned(), event, window, cx);
                        }
                    });
                })
                .detach();
            }
        }
    }
}

fn collect_timed_cards(
    node: &DesktopNode,
    focused: Option<u32>,
    hovered: &BTreeSet<String>,
    out: &mut BTreeMap<String, (String, Duration, bool)>,
) {
    if node.is_hidden() {
        return;
    }
    if has_class(node, "notification-stack") {
        if let Some(stack_id) = node.name() {
            let stack_paused = hovered.contains(stack_id)
                || focused.is_some_and(|id| find_node_id(node, id).is_some());
            for card in node.children() {
                if let Some(key) = card.name() {
                    if let Some(delay) = card.classes().split_ascii_whitespace().find_map(|token| {
                        token
                            .strip_prefix("toast-auto-ms-")?
                            .parse::<u64>()
                            .ok()
                            .map(Duration::from_millis)
                    }) {
                        if find_expire_action_in_card(card).is_some() {
                            out.insert(
                                key.to_owned(),
                                (stack_id.to_owned(), delay, stack_paused),
                            );
                        }
                    }
                }
            }
        }
        return;
    }
    for child in node.children() {
        collect_timed_cards(child, focused, hovered, out);
    }
}

fn find_expire_action<'a>(
    root: &'a DesktopNode,
    card_key: &str,
) -> Option<(&'a str, crate::EventInput)> {
    let card = super::tabs_focus::find_control(root, card_key)?;
    find_expire_action_in_card(card)
}

fn find_expire_action_in_card(card: &DesktopNode) -> Option<(&str, crate::EventInput)> {
    card.children()
        .iter()
        .find(|child| has_class(child, "toast-expire"))
        .and_then(DesktopNode::tap_action)
}

pub(super) fn render_stack<'a>(
    node: &'a DesktopNode,
    surface: &'a Surface,
    scope: super::render_context::RenderScope<'a>,
    focused: Option<u32>,
    cx: &Context<Surface>,
) -> Option<AnyElement> {
    let stack_id = node.name()?.to_owned();
    let edge = Edge::from_node(node);
    let focused_in_stack = focused.is_some_and(|id| find_node_id(node, id).is_some());
    let expanded = surface.toast_state.is_active(&stack_id, focused_in_stack);
    let dark = scope.viewport.dark;

    let tracked = surface.motion.reconcile_toasts(&stack_id, node.children());
    let local_cache = super::render_context::RenderCache::default();
    let mut cards: Vec<(String, AnyElement, f32)> = Vec::with_capacity(tracked.len());
    for (card_key, card_node, progress, _exiting) in &tracked {
        let local_scope = super::render_context::RenderScope::root(
            scope.viewport,
            scope.direction,
            &local_cache,
        );
        if let Some(rendered) = element(card_node, surface, local_scope, cx) {
            let slide_y = if edge.is_bottom() {
                96.0 * (1.0 - *progress)
            } else {
                -96.0 * (1.0 - *progress)
            };
            let animated = div()
                .relative()
                .top(px(slide_y))
                .opacity(*progress)
                .shadow(popup::popover_shadow(dark, progress.powi(3)))
                .child(rendered)
                .into_any_element();
            cards.push((card_key.clone(), animated, *progress));
        }
    }
    if cards.is_empty() {
        return None;
    }

    let list = layout_cards(node.id(), edge, expanded, cards, surface);
    let hovered_id = stack_id;
    let list = div()
        .id(("notification-stack-hover", node.id() as usize))
        .on_hover(cx.listener(move |surface, entered: &bool, window, cx| {
            let changed = if *entered {
                surface.toast_state.hovered_stacks.insert(hovered_id.clone())
            } else {
                surface.toast_state.hovered_stacks.remove(&hovered_id)
            };
            if changed {
                let focused = surface.focused_node(window);
                surface
                    .toast_state
                    .reconcile(surface.view.root(), focused, window, cx);
                cx.notify();
            }
        }))
        .child(list);

    let positioned = position_stack(edge, list.into_any_element());
    #[cfg(feature = "desktop-headless-tests")]
    let positioned = super::headless::measure(surface, node, positioned);
    Some(positioned)
}

fn layout_cards(
    node_id: u32,
    edge: Edge,
    expanded: bool,
    mut cards: Vec<(String, AnyElement, f32)>,
    surface: &Surface,
) -> AnyElement {
    let stack_width = px(382.);
    let reflow_spring = SpringPolicy::new(Duration::from_millis(400), 0.85, 0.1);
    let opacity_spring = SpringPolicy::new(Duration::from_millis(400), 1.0, 0.001);
    if expanded || cards.len() == 1 {
        let col = div()
            .id(("notification-stack-inner", node_id as usize))
            .w(stack_width)
            .flex();
        let col = if edge.is_bottom() {
            col.flex_col_reverse()
        } else {
            col.flex_col()
        };
        let items = cards.into_iter().map(|(key, card, _)| {
            let _ = surface
                .motion
                .spring(format!("toast-offset:{key}"), 0.0, reflow_spring);
            let _ = surface
                .motion
                .spring(format!("toast-inset:{key}"), 0.0, reflow_spring);
            let stack_opacity =
                surface
                    .motion
                    .spring(format!("toast-opacity:{key}"), 1.0, opacity_spring);
            div().opacity(stack_opacity.clamp(0.0, 1.0)).child(card)
        });
        return col.gap(px(14.)).children(items).into_any_element();
    }

    // Place newest at index 0 at the anchor edge and tuck older cards 14px behind.
    let count = cards.len();
    let mut layers = Vec::with_capacity(count);
    for (index, (key, card, _)) in cards.drain(..).enumerate().rev() {
        #[expect(
            clippy::cast_precision_loss,
            reason = "Stack depth is bounded by max_items (at most 10)"
        )]
        let depth = index as f32;
        let target_inset = 9.55 * depth;
        let target_offset = 14.0 * depth;
        let target_opacity = (1.0 - 0.12 * depth).max(0.4);
        let inset_px =
            surface
                .motion
                .spring(format!("toast-inset:{key}"), target_inset, reflow_spring);
        let offset_px =
            surface
                .motion
                .spring(format!("toast-offset:{key}"), target_offset, reflow_spring);
        let stack_opacity = surface.motion.spring(
            format!("toast-opacity:{key}"),
            target_opacity,
            opacity_spring,
        );
        let inset = px(inset_px.max(0.0));
        let offset = px(offset_px.max(0.0));
        let width = px((382.0 - 2.0 * inset_px.max(0.0)).max(120.0));
        let wrapped = if index == 0 {
            div()
                .relative()
                .w(stack_width)
                .opacity(stack_opacity.clamp(0.0, 1.0))
                .child(card)
        } else if edge.is_bottom() {
            div()
                .absolute()
                .bottom(offset)
                .left(inset)
                .w(width)
                .opacity(stack_opacity.clamp(0.0, 1.0))
                .child(card)
        } else {
            div()
                .absolute()
                .top(offset)
                .left(inset)
                .w(width)
                .opacity(stack_opacity.clamp(0.0, 1.0))
                .child(card)
        };
        layers.push(wrapped);
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "Stack depth is bounded by max_items (at most 10)"
    )]
    let extra_pad = px(14.0 * (count.saturating_sub(1)) as f32);
    let container = div()
        .id(("notification-stack-collapsed", node_id as usize))
        .relative()
        .w(stack_width);
    let container = if edge.is_bottom() {
        container.pt(extra_pad)
    } else {
        container.pb(extra_pad)
    };
    container.children(layers).into_any_element()
}

fn position_stack(edge: Edge, list: AnyElement) -> AnyElement {
    match edge {
        Edge::TopLeft => div().absolute().top(px(50.)).left(px(16.)).child(list),
        Edge::TopCenter => div()
            .absolute()
            .top(px(50.))
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .child(list),
        Edge::TopRight => div().absolute().top(px(50.)).right(px(16.)).child(list),
        Edge::LeftCenter => div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(16.))
            .flex()
            .items_center()
            .child(list),
        Edge::RightCenter => div()
            .absolute()
            .top_0()
            .bottom_0()
            .right(px(16.))
            .flex()
            .items_center()
            .child(list),
        Edge::BottomLeft => div().absolute().bottom(px(16.)).left(px(16.)).child(list),
        Edge::BottomCenter => div()
            .absolute()
            .bottom(px(16.))
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .child(list),
        Edge::BottomRight => div().absolute().bottom(px(16.)).right(px(16.)).child(list),
    }
    .into_any_element()
}
