#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Tab {
    Code,
    Decorations,
    Completions,
}
#[derive(Debug)]
pub(super) struct Rect {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}
#[derive(Debug)]
pub(super) struct Paint {
    pub rect: Rect,
    pub rgb: [u8; 3],
    pub alpha: f32,
}
pub(super) trait Panel {
    fn paint(&mut self) -> Vec<Paint>;
    fn position(&self, offset: usize) -> (f32, f32);
    fn activate(&mut self, item: &str);
    fn toggle_fold(&mut self, line: usize) -> (String, bool);
    fn click_word(&mut self, word: &str);
    fn draft(&self, tab: Tab) -> String;
    fn focus(&mut self, tab: Tab);
    fn key(&mut self, key: &str);
    fn copy(&mut self) -> String;
    fn label(&mut self, item: &str) -> String;
    fn checked(&self, item: &str) -> Option<bool>;
    fn bounds(&self, item: &str) -> Rect;
    fn suggestions(&mut self) -> Vec<(String, Rect)>;
    fn accessible(&self) -> String;
}
