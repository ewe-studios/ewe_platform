#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenHoverCard,
    Hover(&'static str),
    HoverAway,
    AdvanceMs(u64),
    ScrollInside(&'static str, f32),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) width: f32,
    pub(super) height: f32,
}

impl Rect {
    pub(super) fn right(self) -> f32 {
        self.left + self.width
    }

    pub(super) fn bottom(self) -> f32 {
        self.top + self.height
    }

    pub(super) fn center_x(self) -> f32 {
        self.left + self.width * 0.5
    }
}

pub(super) trait HoverCardPanel {
    async fn act(&mut self, input: Input) -> bool;
    async fn text(&mut self, name: &str) -> Option<String>;
    async fn bounds(&mut self, name: &str) -> Option<Rect>;
    async fn has_node(&mut self, name: &str) -> bool;
    async fn scroll_offset(&mut self, name: &str) -> Option<f32>;
    async fn image_end(&mut self, name: &str) -> Option<String>;
}
