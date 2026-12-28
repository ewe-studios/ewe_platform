//! Observations from the visible markers on a chart.
use super::{ChartPanel, Example};

#[derive(Debug)]
pub(crate) struct RadarTip {
    pub chart: Example,
    pub panel_width: f32,
    pub label_gaps: Vec<f32>,
    pub badge_gaps: Vec<f32>,
    pub dark: bool,
    pub label: Option<String>,
    pub rings: Vec<(f32, f32)>,
}
pub(crate) trait HoverPanel: ChartPanel {
    fn inspect_radar_scores(&mut self, chart: Example) -> Result<Vec<RadarTip>, String>;
    fn cross_midpoint(&mut self) -> Result<[Option<String>; 3], String>;
    fn follow_markers(&mut self, example: Example) -> Result<HoverTrace, String>;
    fn switch_marker_theme(&mut self) -> Result<(), String>;
}
#[derive(Debug)]
pub(crate) struct Passage {
    pub from: f32,
    pub to: f32,
    pub progress: f32,
    pub deviation: f32,
}
#[derive(Debug)]
pub(crate) struct Circle {
    pub size: [f32; 2],
    pub radius: f32,
    pub pixel: f32,
    pub ink: u32,
    pub alpha: f32,
    pub border: f32,
    pub stroke: u32,
    pub passage: Vec<Passage>,
}
#[derive(Debug)]
pub(crate) struct Snapshot {
    pub circles: Vec<Circle>,
    pub tooltip: Option<String>,
}
pub(crate) struct HoverTrace {
    pub chart: Example,
    pub dark: bool,
    pub entry: Snapshot,
    pub growing: Snapshot,
    pub first: Snapshot,
    pub moving: Snapshot,
    pub reverse: Snapshot,
    pub returned: Snapshot,
    pub fixed_before: Vec<[f32; 2]>,
    pub fixed_after: Vec<[f32; 2]>,
    pub second: Snapshot,
    pub shrinking: Snapshot,
    pub returning: Snapshot,
    pub restored: Snapshot,
    pub outside: Snapshot,
    pub reduced_start: Snapshot,
    pub reduced_end: Snapshot,
    pub reduced_exit: Snapshot,
    pub fixed: Vec<String>,
}
