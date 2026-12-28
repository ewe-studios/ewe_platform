#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenMessageScroller,
    Click(&'static str),
    Hover(&'static str),
    ScrollTo(&'static str, f32),
    TypeInto(&'static str, &'static str),
    TypeDraft(&'static str, &'static str),
    AdvanceMs(u64),
    Redraw,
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
}

pub(super) trait MessageScrollerPanel {
    async fn act(&mut self, input: Input) -> bool;
    async fn text(&mut self, name: &str) -> Option<String>;
    async fn bounds(&mut self, name: &str) -> Option<Rect>;
    async fn enabled(&mut self, name: &str) -> Option<bool>;
    async fn has_node(&mut self, name: &str) -> bool;
    async fn draft(&mut self, name: &str) -> Option<String>;
    async fn scroll_offset(&mut self, name: &str) -> Option<f32>;
    async fn text_count(&mut self, needle: &str) -> usize;
    async fn has_scrollbar(&mut self, name: &str) -> bool;
}
