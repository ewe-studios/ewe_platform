#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenNotification,
    Click(&'static str),
    Invoke(&'static str),
    Hover(&'static str),
    HoverAway,
    AdvanceMs(u64),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) width: f32,
    pub(super) height: f32,
}

impl Rect {
    pub(super) fn bottom(self) -> f32 {
        self.top + self.height
    }
}

pub(super) trait NotificationPanel {
    async fn act(&mut self, input: Input) -> bool;
    async fn text(&mut self, name: &str) -> Option<String>;
    async fn bounds(&mut self, name: &str) -> Option<Rect>;
    async fn has_node(&mut self, name: &str) -> bool;
    async fn focused(&mut self) -> Option<String>;
    async fn text_count(&mut self, needle: &str) -> usize;
    async fn button_fill_rgb(&mut self, name: &str) -> Option<[u8; 3]>;
    async fn link_requests(&mut self) -> Vec<String>;
}
