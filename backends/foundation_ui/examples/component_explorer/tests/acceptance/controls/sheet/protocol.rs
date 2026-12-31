//! Define the Sheet acceptance protocol, targets, and observations.

use std::future::Future;

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) width: f32,
    pub(super) height: f32,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenSheetPanel,
    OpenOptions,
    ToggleOverlayClosable,
    OpenLeft,
    OpenTop,
    OpenRight,
    OpenBottom,
    OpenScrollable,
    TypeName(&'static str),
    SearchFood(&'static str),
    SelectSushi,
    LikeSushi,
    TestNotification,
    OpenConfirmDialog,
    ConfirmOk,
    ConfirmSheet,
    CancelSheet,
    PressEscape,
    ClickBackdrop,
    ScrollToBottomLine,
    FocusDraftAndType(&'static str),
    TestAction,
}

pub(super) trait SheetPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn viewport(&mut self) -> impl Future<Output = Rect>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn is_focused(&mut self, name: &str) -> impl Future<Output = bool>;
    fn is_checked(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn input_value(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn count_prefix(&mut self, prefix: &str) -> impl Future<Output = usize>;

    /// Return whether this host enforces desktop logical pixel widths and single-row desktop layout.
    fn enforces_desktop_px(&self) -> bool {
        true
    }

    /// Return whether this host restores keyboard focus onto buttons or inputs after sheet dismissal.
    fn supports_focus_restore(&self) -> bool {
        true
    }
}
