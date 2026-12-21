//! Read the visible category highlight and the bars under it.
use super::{hover::HoverPanel, Example};
pub(crate) trait BarMotion: HoverPanel {
    fn follow_bars(&mut self, chart: Example) -> Result<BarTrace, String>;
}
#[derive(Debug)]
pub(crate) struct Band {
    pub width: f32,
    pub length: f32,
    pub across: f32,
    pub center: f32,
    pub rgb: u32,
    pub alpha: f32,
}
#[derive(Debug)]
pub(crate) struct Stop {
    pub rgb: u32,
    pub alpha: f32,
}
#[derive(Debug)]
pub(crate) struct Ink {
    pub stops: Vec<Stop>,
    pub angle: Option<f32>,
}
#[derive(Debug)]
pub(crate) struct Frame {
    pub bands: Vec<Band>,
    pub inks: Vec<Ink>,
    pub tooltip: Option<String>,
}
pub(crate) struct BarTrace {
    pub chart: Example,
    pub dark: bool,
    pub pitch: f32,
    pub length: f32,
    pub across: f32,
    pub centers: Vec<f32>,
    pub destination: usize,
    pub stack_width: f32,
    pub rest: Frame,
    pub entering: Frame,
    pub first: Frame,
    pub moving: Frame,
    pub reversal: Frame,
    pub returning: Frame,
    pub returned: Frame,
    pub second: Frame,
    pub leaving: Frame,
    pub outside: Frame,
    pub instant: Frame,
    pub jumped: Frame,
    pub cleared: Frame,
}
