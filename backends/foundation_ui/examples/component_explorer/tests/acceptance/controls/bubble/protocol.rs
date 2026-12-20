//! Describe the visible parts of the gallery without naming a platform.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Part {
    Back,
    Title,
    Viewport,
    Description,
    Heading(usize),
    Caption(usize),
    Variant(usize),
    Incoming,
    Outgoing,
    Feedback,
    Like,
    Edges,
    Sparkle,
    Group(usize),
    Guide,
    Documentation,
    Report,
    OpenReport,
    Review,
    FocusRings,
    MenuAdvice,
    Disclosure,
    Delivery,
    Read,
    Failure,
    Info,
    ErrorTitle,
    ErrorReason,
    Tile,
    Preview,
    File,
    Metadata,
    Paragraph,
    Success,
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Region {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}
impl Region {
    pub fn width(&self) -> f32 {
        self.right - self.left
    }
    pub fn height(&self) -> f32 {
        self.bottom - self.top
    }
}
#[derive(Debug, Clone, Copy)]
pub(crate) struct Color(pub f32, pub f32, pub f32);
impl Color {
    pub fn green(self) -> bool {
        self.1 > self.0 && self.1 > self.2
    }
    pub fn red(self) -> bool {
        self.0 > self.1 && self.0 > self.2
    }
    pub fn gray(self) -> bool {
        (self.0 - self.1).abs() < 0.04 && (self.2 - self.1).abs() < 0.04
    }
}
pub(crate) struct Face {
    pub fill: Option<Color>,
    pub outline: Option<Color>,
    pub text: Color,
    pub radius: [f32; 4],
    pub widths: [f32; 4],
}
pub(crate) trait BubblePage {
    async fn icon(&self, part: Part) -> Option<String>;
    async fn face(&mut self, part: Part) -> Face;
    async fn text(&mut self, part: Part) -> Option<String>;
    async fn region(&mut self, part: Part) -> Region;
    async fn click(&mut self, part: Part);
    async fn reveal(&mut self, part: Part);
    async fn short_window(&mut self);
    async fn backgrounds(&mut self) -> Vec<(Region, Color)>;
    async fn has_bounds(&self, part: Part) -> bool;
    async fn painted_boxes(&mut self) -> Vec<Region>;
    async fn focused(&mut self, part: Part) -> bool;
    async fn selected(&mut self, part: Part) -> bool;
    async fn press(&mut self, key: &str);
    async fn hover(&mut self, part: Part);
    async fn shows_hint(&mut self, hint: &str) -> bool;
    async fn destinations(&mut self) -> Vec<String>;
}
