//! The sector shapes and reading visible during one pointer visit.
use super::{ChartPanel, Example};

pub(crate) trait SectorPanel: ChartPanel {
    fn visit_sectors(&mut self, chart: Example) -> Result<SectorVisit, String>;
}

#[derive(Debug)]
pub(crate) struct Slice {
    pub outer: f32,
    pub inner: f32,
    pub start: f32,
    pub sweep: f32,
    pub rgb: u32,
    pub alpha: u8,
}

#[derive(Debug)]
pub(crate) struct Frame {
    pub slices: Vec<Slice>,
    pub tooltip: Option<String>,
}

pub(crate) struct SectorVisit {
    pub chart: Example,
    pub dark: bool,
    pub rest: Frame,
    pub entry: Frame,
    pub rising: Frame,
    pub selected: Frame,
    pub crossing: Frame,
    pub reversal: Frame,
    pub returning: Frame,
    pub restored: Frame,
    pub leaving: Frame,
    pub outside: Frame,
    pub reduced: Frame,
    pub switched: Frame,
    pub released: Frame,
    pub hole: Option<Frame>,
    pub gaps: Vec<Frame>,
}
