//! Read the visible example and send user input.

use std::future::Future;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

pub(super) trait Panel {
    fn click(&mut self, name: &str) -> impl Future<Output = ()>;
    fn enable_motion(&mut self) -> impl Future<Output = ()>;
    fn angle(&self, name: &str) -> impl Future<Output = Option<f32>>;
    fn advance(&mut self, duration: std::time::Duration) -> impl Future<Output = ()>;
    fn focus(&mut self, name: &str) -> impl Future<Output = bool>;
    fn key(&mut self, key: &str) -> impl Future<Output = ()>;
    fn focused(&mut self) -> impl Future<Output = Option<String>>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn image(&self, name: &str) -> impl Future<Output = Option<String>>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn expanded(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn selected(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn checked(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn outlined(&mut self, name: &str) -> impl Future<Output = bool>;
    fn outline_color(&mut self, name: &str) -> impl Future<Output = Option<[u8; 4]>>;
    fn fills(&mut self, name: &str) -> impl Future<Output = Vec<[u8; 4]>>;

    fn enforces_desktop_px(&self) -> bool {
        true
    }

    fn supports_paint_inspection(&self) -> bool {
        true
    }

    fn supports_image_names(&self) -> bool {
        true
    }

    fn supports_expanded_attr(&self) -> bool {
        true
    }
}
