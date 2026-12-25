#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) height: f32,
}

impl Rect {
    pub(super) fn bottom(self) -> f32 {
        self.top + self.height
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenMessage,
    Focus(&'static str),
    Hover(&'static str),
    PressKey(&'static str),
    SeedClipboard(&'static str),
}

pub(super) trait MessagePanel {
    async fn act(&mut self, input: Input) -> bool;
    async fn text(&mut self, name: &str) -> Option<String>;
    async fn bounds(&mut self, name: &str) -> Option<Rect>;
    async fn has_node(&mut self, name: &str) -> bool;
    async fn image_end(&mut self, name: &str) -> Option<String>;
    async fn focused(&mut self) -> Option<String>;
    async fn clipboard(&mut self) -> Option<String>;
    async fn link_requests(&mut self) -> Vec<String>;
    async fn action_count(&mut self) -> usize;
    async fn surface_error(&mut self) -> Option<String>;
}
