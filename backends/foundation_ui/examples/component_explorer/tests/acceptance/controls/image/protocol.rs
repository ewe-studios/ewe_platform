#[derive(Clone, Copy, Debug)]
pub(super) enum Control {
    Open,
    Back,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Viewport {
    Wide,
    Narrow,
}

pub(super) struct Vector {
    pub title: Option<String>,
    pub help: Option<String>,
    pub source: Option<String>,
}

pub(super) struct Gallery {
    pub button_visible: bool,
    pub image_visible: bool,
    pub focus: Option<String>,
    pub filter: Option<String>,
    pub source: Option<String>,
}

pub(super) trait ImagePanel {
    async fn filter_for_image(&mut self) -> bool;
    async fn press(&mut self, control: Control) -> bool;
    async fn click(&mut self, control: Control);
    async fn resize(&mut self, viewport: Viewport);
    async fn vector(&mut self) -> Vector;
    async fn gallery(&mut self) -> Gallery;
}
