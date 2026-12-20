//! Read the visible example and send user input.

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

pub(super) trait Panel {
    fn click(&mut self, name: &str);
    fn enable_motion(&mut self);
    fn angle(&self, name: &str) -> Option<f32>;
    fn advance(&mut self, duration: std::time::Duration);
    fn focus(&mut self, name: &str) -> bool;
    fn key(&mut self, key: &str);
    fn focused(&mut self) -> Option<String>;
    fn text(&mut self, name: &str) -> Option<String>;
    fn image(&self, name: &str) -> Option<String>;
    fn bounds(&self, name: &str) -> Option<Rect>;
    fn expanded(&self, name: &str) -> Option<bool>;
    fn selected(&self, name: &str) -> Option<bool>;
    fn checked(&self, name: &str) -> Option<bool>;
    fn outlined(&mut self, name: &str) -> bool;
    fn outline_color(&mut self, name: &str) -> Option<[u8; 4]>;
    fn fills(&mut self, name: &str) -> Vec<[u8; 4]>;
}
