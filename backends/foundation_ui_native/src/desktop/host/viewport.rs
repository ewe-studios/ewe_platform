//! Restore a named row to its previous position after a desktop frame update.

use std::collections::BTreeMap;

use gpui::{
    point, px, AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, ScrollHandle, Window,
};

use foundation_ui::shared::rows::VirtualListViewport;

use super::{DesktopNode, Surface};
use crate::desktop::view::VirtualViewport;
use gpui::WeakEntity;

pub(super) struct Anchor {
    scope: Option<String>,
    region: String,
    row: Option<String>,
    inset: Pixels,
    horizontal: Option<Pixels>,
}

#[derive(Clone, Copy)]
pub(super) struct Restore {
    row: Option<usize>,
    inset: Pixels,
    horizontal: Option<Pixels>,
}

pub(super) fn capture(node: &DesktopNode, handles: &BTreeMap<u32, ScrollHandle>) -> Vec<Anchor> {
    let mut anchors = Vec::new();
    capture_into(node, handles, None, &mut anchors);
    anchors
}

pub(super) fn capture_route(
    node: &DesktopNode,
    handles: &BTreeMap<u32, ScrollHandle>,
    scope: &str,
) -> Vec<Anchor> {
    let mut anchors = Vec::new();
    capture_into(node, handles, Some(scope), &mut anchors);
    anchors
}

fn capture_into(
    node: &DesktopNode,
    handles: &BTreeMap<u32, ScrollHandle>,
    scope: Option<&str>,
    anchors: &mut Vec<Anchor>,
) {
    if node.is_hidden() || (scope.is_none() && super::route_history::is_scope(node)) {
        return;
    }
    if let Some((region, handle)) = node
        .preserves_viewport()
        .then(|| node.name().zip(handles.get(&node.id())))
        .flatten()
    {
        let offset = handle.offset();
        // A themed scroll region can move horizontally without an explicit scrollbar.
        let horizontal = (offset.x != px(0.)
            || super::scrollbar::axes(node).is_some_and(|axes| axes.horizontal))
        .then_some(offset.x);
        let (index, inset) = handle.logical_scroll_top();
        let row = node
            .virtual_viewport()
            .is_none()
            .then(|| node.viewport_rows().nth(index).and_then(DesktopNode::name))
            .flatten();
        if row.is_some() || node.virtual_viewport().is_some() || horizontal.is_some() {
            anchors.push(Anchor {
                scope: scope.map(str::to_owned),
                region: region.to_owned(),
                row: row.map(str::to_owned),
                inset: if row.is_some() { inset } else { offset.y },
                horizontal,
            });
        }
    }
    for child in node.children() {
        capture_into(child, handles, scope, anchors);
    }
}

pub(super) fn resolve(node: &DesktopNode, anchors: Vec<Anchor>) -> BTreeMap<u32, Restore> {
    anchors
        .into_iter()
        .filter_map(|anchor| {
            let root = match anchor.scope.as_deref() {
                Some(name) => super::route_history::find_scope(node, name)?,
                None => node,
            };
            let region = named_viewport(root, &anchor.region)?;
            let row = match anchor.row {
                Some(name) => Some(
                    region
                        .viewport_rows()
                        .position(|row| row.name() == Some(&name))?,
                ),
                None => None,
            };
            Some((
                region.id(),
                Restore {
                    row,
                    inset: anchor.inset,
                    horizontal: anchor.horizontal,
                },
            ))
        })
        .collect()
}

pub(super) fn resolve_jumps(
    root: &DesktopNode,
    previous: &mut BTreeMap<String, usize>,
    restores: &mut BTreeMap<u32, Restore>,
) {
    let mut next = BTreeMap::new();
    collect_jumps(root, previous, &mut next, restores);
    *previous = next;
}

fn collect_jumps(
    node: &DesktopNode,
    previous: &BTreeMap<String, usize>,
    next: &mut BTreeMap<String, usize>,
    restores: &mut BTreeMap<u32, Restore>,
) {
    if node.is_hidden() {
        return;
    }
    if let Some((name, spec)) = node.name().zip(node.virtual_viewport()) {
        if let Some(row) = spec.jump.filter(|&row| row < spec.total) {
            next.insert(name.to_owned(), row);
            if previous.get(name) != Some(&row) {
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "Virtual row offsets are measured in GPUI pixel coordinates"
                )]
                let inset = px(-(row as f32) * spec.height);
                restores.insert(
                    node.id(),
                    Restore {
                        row: None,
                        inset,
                        horizontal: None,
                    },
                );
            }
        }
    }
    for child in node.children() {
        collect_jumps(child, previous, next, restores);
    }
}

pub(super) fn resolve_scroll_jumps(
    root: &DesktopNode,
    previous: &mut BTreeMap<String, String>,
    restores: &mut BTreeMap<u32, Restore>,
) {
    let mut next = BTreeMap::new();
    collect_scroll_jumps(root, previous, &mut next, restores);
    *previous = next;
}

fn collect_scroll_jumps(
    node: &DesktopNode,
    previous: &BTreeMap<String, String>,
    next: &mut BTreeMap<String, String>,
    restores: &mut BTreeMap<u32, Restore>,
) {
    if node.is_hidden() {
        return;
    }
    if node.preserves_viewport() && node.virtual_viewport().is_none() {
        if let Some(name) = node.name() {
            if let Some(token) = node.classes().split_ascii_whitespace().find(|class| {
                class.starts_with("scroll-jump-end-") || class.starts_with("scroll-jump-row-")
            }) {
                next.insert(name.to_owned(), token.to_owned());
                if previous.get(name).map(String::as_str) != Some(token) {
                    if token.starts_with("scroll-jump-end-") {
                        restores.insert(
                            node.id(),
                            Restore {
                                row: None,
                                inset: px(-1_000_000.0),
                                horizontal: None,
                            },
                        );
                    } else if let Some(rest) = token.strip_prefix("scroll-jump-row-") {
                        if let Some((row_str, _)) = rest.split_once('-') {
                            if let Ok(index) = row_str.parse::<usize>() {
                                restores.insert(
                                    node.id(),
                                    Restore {
                                        row: Some(index),
                                        inset: px(0.0),
                                        horizontal: None,
                                    },
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    for child in node.children() {
        collect_scroll_jumps(child, previous, next, restores);
    }
}

fn named_viewport<'a>(node: &'a DesktopNode, name: &str) -> Option<&'a DesktopNode> {
    if node.is_hidden() {
        return None;
    }
    if node.preserves_viewport() && node.name() == Some(name) {
        return Some(node);
    }
    node.children()
        .iter()
        .find_map(|child| named_viewport(child, name))
}

pub(super) fn track(
    element: AnyElement,
    handle: ScrollHandle,
    restore: Option<Restore>,
    observe: Option<(u32, VirtualViewport, WeakEntity<Surface>)>,
    tail_observe: Option<(u32, bool, WeakEntity<Surface>)>,
) -> AnyElement {
    RestoreElement {
        element,
        handle,
        restore,
        observe,
        tail_observe,
    }
    .into_any_element()
}

struct RestoreElement {
    element: AnyElement,
    handle: ScrollHandle,
    restore: Option<Restore>,
    observe: Option<(u32, VirtualViewport, WeakEntity<Surface>)>,
    tail_observe: Option<(u32, bool, WeakEntity<Surface>)>,
}

impl Element for RestoreElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.element.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.element.prepaint(window, cx);
        if let Some(restore) = self.restore {
            let old = self.handle.offset();
            let offset = match restore.row {
                Some(index) => self
                    .handle
                    .bounds_for_item(index)
                    .map(|row| self.handle.bounds().top() - row.top() + restore.inset),
                None => Some(restore.inset),
            };
            let maximum = self.handle.max_offset();
            let next = point(
                restore
                    .horizontal
                    .map_or(old.x, |value| value.clamp(-maximum.x, px(0.))),
                offset.map_or(old.y, |value| value.clamp(-maximum.y, px(0.))),
            );
            if old != next {
                self.handle.set_offset(next);
                window.defer(cx, |window, _| window.refresh());
            }
        }
        if let Some((id, spec, surface)) = &self.observe {
            let offset = f32::from(-self.handle.offset().y);
            let height = f32::from(self.handle.bounds().size.height);
            if height <= 0. || spec.total == 0 {
                return;
            }
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "The viewport start rounds down and saturates at the row boundaries"
            )]
            let first = ((offset / spec.height).floor() as usize).min(spec.total - 1);
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "The viewport end rounds up and saturates at the row boundaries"
            )]
            let end = (((offset + height) / spec.height).ceil() as usize)
                .min(spec.total)
                .min(first.saturating_add(spec.limit));
            let range = VirtualListViewport::new(first, end)
                .filter(|_| (first, end) != (spec.start, spec.end));
            if let Some(range) = range {
                let id = *id;
                let surface = surface.clone();
                window.defer(cx, move |window, cx| {
                    if let Some(surface) = surface.upgrade() {
                        surface.update(cx, |surface, cx| {
                            surface.scroll_viewport(id, range, window, cx);
                        });
                    }
                });
            }
        }
        if let Some((id, was_scrolled_up, surface)) = &self.tail_observe {
            if self.restore.is_none() {
                let max_y = f32::from(self.handle.max_offset().y);
                let offset_y = f32::from(-self.handle.offset().y);
                let scrolled_up = max_y > 1.0 && (max_y - offset_y) > 2.0;
                if scrolled_up != *was_scrolled_up && (max_y > 1.0 || *was_scrolled_up) {
                    let id = *id;
                    let surface = surface.clone();
                    window.defer(cx, move |window, cx| {
                        if let Some(surface) = surface.upgrade() {
                            surface.update(cx, |surface, cx| {
                                surface.scroll_tail_state(id, scrolled_up, window, cx);
                            });
                        }
                    });
                }
            }
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.element.paint(window, cx);
    }
}
