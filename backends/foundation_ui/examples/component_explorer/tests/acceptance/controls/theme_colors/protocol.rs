//! Define the `ThemeColors` acceptance protocol and observations.

use std::future::Future;

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) width: f32,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenThemeColors,
    Click(&'static str),
    ContextClick(&'static str, &'static str),
    Hover(&'static str),
    Search(&'static str),
    ClearSearch,
    ScrollSamplePane(f32),
}

pub(super) trait ThemeColorsPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn value(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn placeholder(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn menu_checked(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn clipboard(&mut self) -> impl Future<Output = Option<String>>;
    fn is_dark_window(&mut self) -> impl Future<Output = bool>;
    fn checker_color(&mut self, row: u16, col: u16) -> impl Future<Output = Option<u32>>;
    fn checker_bounds(
        &mut self,
        row: u16,
        col: u16,
    ) -> impl Future<Output = Option<Vec<[f32; 2]>>>;
    fn swatch_color(&mut self, slug: &str) -> impl Future<Output = Option<u32>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
}
