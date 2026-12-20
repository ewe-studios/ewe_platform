#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Rect {
    pub fn right(self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(self) -> f32 {
        self.y + self.h
    }
    pub fn contains(self, b: Self) -> bool {
        self.x <= b.x && self.y <= b.y && self.right() >= b.right() && self.bottom() >= b.bottom()
    }
}
pub(super) trait Gallery {
    fn value(&self, key: &str) -> Option<String>;
    fn text(&mut self, key: &str) -> Option<String>;
    fn image(&self, key: &str) -> Option<String>;
    fn color(&mut self, key: &str) -> String;
    fn rect(&self, key: &str) -> Option<Rect>;
    fn hover(&mut self, key: &str);
    fn click(&mut self, key: &str);
    fn scroll(&mut self, key: &str, horizontal: bool);
    fn advance(&mut self);
    fn paint(&mut self, key: &str) -> Vec<String>;
}
