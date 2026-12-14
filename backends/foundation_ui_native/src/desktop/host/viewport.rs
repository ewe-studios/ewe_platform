//! Restore a named row to its previous position after a desktop frame update.

use std::collections::BTreeMap;

use gpui::{
    point, px, AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, ScrollHandle, Window,
};

use super::DesktopNode;

pub(super) struct Anchor {
    region: String,
    row: String,
    inset: Pixels,
}

#[derive(Clone, Copy)]
pub(super) struct Restore {
    row: usize,
    inset: Pixels,
}

pub(super) fn capture(node: &DesktopNode, handles: &BTreeMap<u32, ScrollHandle>) -> Vec<Anchor> {
    let mut anchors = Vec::new();
    capture_into(node, handles, &mut anchors);
    anchors
}

fn capture_into(
    node: &DesktopNode,
    handles: &BTreeMap<u32, ScrollHandle>,
    anchors: &mut Vec<Anchor>,
) {
    if node.is_hidden() {
        return;
    }
    if let Some((region, handle)) = node
        .preserves_viewport()
        .then(|| node.name().zip(handles.get(&node.id())))
        .flatten()
    {
        let (index, inset) = handle.logical_scroll_top();
        if let Some(row) = node.viewport_rows().nth(index).and_then(DesktopNode::name) {
            anchors.push(Anchor {
                region: region.to_owned(),
                row: row.to_owned(),
                inset,
            });
        }
    }
    for child in node.children() {
        capture_into(child, handles, anchors);
    }
}

pub(super) fn resolve(node: &DesktopNode, anchors: Vec<Anchor>) -> BTreeMap<u32, Restore> {
    anchors
        .into_iter()
        .filter_map(|anchor| {
            let region = named_viewport(node, &anchor.region)?;
            let row = region
                .viewport_rows()
                .position(|row| row.name() == Some(anchor.row.as_str()))?;
            Some((
                region.id(),
                Restore {
                    row,
                    inset: anchor.inset,
                },
            ))
        })
        .collect()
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

pub(super) fn restore(element: AnyElement, handle: ScrollHandle, restore: Restore) -> AnyElement {
    RestoreElement {
        element,
        handle,
        restore,
    }
    .into_any_element()
}

struct RestoreElement {
    element: AnyElement,
    handle: ScrollHandle,
    restore: Restore,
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
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.element.prepaint(window, cx);
        if let Some(row) = self.handle.bounds_for_item(self.restore.row) {
            let old = self.handle.offset();
            let max_offset = self.handle.max_offset().y;
            let offset = (self.handle.bounds().top() - row.top() + self.restore.inset)
                .clamp(-max_offset, px(0.));
            if old.y != offset {
                self.handle.set_offset(point(old.x, offset));
                window.defer(cx, |window, _| window.refresh());
            }
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.element.paint(window, cx);
    }
}
