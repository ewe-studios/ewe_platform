//! Place deferred desktop overlays against the actual bounds of their named trigger.

use gpui::{
    anchored, point, px, Anchor, AnyElement, App, AvailableSpace, Bounds, Edges, Element,
    ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels,
    Window,
};

use super::DesktopDirection;

pub(super) struct PopupTrigger {
    trigger: AnyElement,
    popups: Vec<AnyElement>,
    direction: DesktopDirection,
}

pub(super) fn attach(
    trigger: AnyElement,
    popups: Vec<AnyElement>,
    direction: DesktopDirection,
) -> AnyElement {
    if popups.is_empty() {
        return trigger;
    }
    PopupTrigger {
        trigger,
        popups,
        direction,
    }
    .into_any_element()
}

impl Element for PopupTrigger {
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
        (self.trigger.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.trigger.prepaint(window, cx);
        let (popup_edge, trigger_edge) = match self.direction {
            DesktopDirection::LeftToRight => (Anchor::TopLeft, Anchor::BottomLeft),
            DesktopDirection::RightToLeft => (Anchor::TopRight, Anchor::BottomRight),
        };
        for popup in self.popups.drain(..) {
            let mut element = anchored()
                .anchor(popup_edge)
                .attach(bounds, trigger_edge)
                .snap_to_window_with_margin(Edges::all(px(8.)))
                .child(popup)
                .into_any_element();
            element.layout_as_root(AvailableSpace::min_size(), window, cx);
            window.defer_draw(element, point(px(0.), px(0.)), 1, None);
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
        self.trigger.paint(window, cx);
    }
}
