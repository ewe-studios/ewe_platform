#[derive(Clone, Copy, Debug)]
pub(crate) struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn middle(self) -> f32 {
        self.x + self.width / 2.
    }
    pub fn bottom(self) -> f32 {
        self.y + self.height
    }
}

pub(crate) trait Gallery {
    fn resize(&mut self, width: f32, height: f32);
    fn scroll(&mut self, x: f32, y: f32, delta: f32);
    fn fill(&mut self, area: Rect, rgba: u32) -> bool;
    fn background_at(&mut self, x: f32, y: f32, rgba: u32) -> bool;
    fn top_border(&mut self, area: Rect, rgb: u32, width: f32) -> bool;
    fn bounds(&self, id: &str) -> Option<Rect>;
    fn text(&mut self, id: &str) -> Option<String>;
    fn color(&mut self, id: &str) -> String;
    fn icon(&self, id: &str) -> String;
    fn click(&mut self, id: &str);
    fn key(&mut self, key: &str);
    fn focus_control(&mut self, id: &str);
    fn focus(&mut self) -> String;
}
