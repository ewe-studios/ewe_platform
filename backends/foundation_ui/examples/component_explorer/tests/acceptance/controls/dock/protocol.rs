//! Define the Dock acceptance protocol and observations.

use std::future::Future;

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) width: f32,
    pub(super) height: f32,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum DropTarget {
    Center,
    RightEdge,
}

#[derive(Clone, Debug)]
pub(super) enum Input {
    OpenDock,
    Enter(&'static str),
    DragPanelToGroup {
        tab: &'static str,
        group: &'static str,
        target: DropTarget,
    },
    DragDivider {
        name: &'static str,
        dx: f32,
        dy: f32,
    },
    ResizeWindow(f32, f32),
    HoverPoint(f32, f32),
}

pub(super) trait DockPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn enabled(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn checked(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn painted_quads(&mut self) -> impl Future<Output = Vec<Rect>>;
}
