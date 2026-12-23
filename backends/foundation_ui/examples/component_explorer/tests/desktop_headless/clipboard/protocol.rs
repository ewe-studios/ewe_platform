//! Clipboard actions and the observations visible to desktop users.
#[derive(Clone, Copy)]
pub(super) enum Action {
    Default,
    Suffix,
    PreviewCopy,
    PreviewReset,
}
#[derive(Clone, Copy)]
pub(super) enum Input {
    Pointer,
    Enter,
}
pub(super) trait Driver {
    fn seed(&mut self, text: &str);
    fn search(&mut self);
    fn open_card(&mut self);
    fn edit(&mut self, text: &str);
    fn append_to_preview(&mut self, text: &str);
    fn activate(&mut self, action: Action, by: Input);
    fn advance(&mut self, ms: u64);
    fn read(&mut self) -> Reading;
    fn layout(&mut self) -> Layout;
    fn paint(&mut self) -> Paint;
    fn narrow(&mut self);
}
#[derive(Debug)]
pub(super) struct Reading {
    pub(super) text: Option<String>,
    pub(super) writes: usize,
    pub(super) requests: usize,
    pub(super) field: Option<String>,
    pub(super) icons: [Option<String>; 2],
    pub(super) notices: Vec<String>,
    pub(super) confirmation: Option<String>,
    pub(super) preview: Option<String>,
    pub(super) status: Option<String>,
    pub(super) controls: Vec<String>,
    pub(super) reset: bool,
}
#[derive(Debug)]
pub(super) struct Layout {
    pub(super) labels: Vec<String>,
    pub(super) rows: Vec<(f32, f32)>,
    pub(super) insets: Vec<f32>,
    pub(super) frames: [(f32, f32, f32, f32); 2],
    pub(super) frame_gap: f32,
    pub(super) centers: [(f32, f32); 2],
    pub(super) field_size: (f32, f32),
    pub(super) field_gap: f32,
    pub(super) icon_sizes: [(f32, f32); 2],
    pub(super) anchors: [(f32, f32); 3],
    pub(super) spacing: [f32; 3],
    pub(super) suffix_gaps: [f32; 4],
    pub(super) vertical: [f32; 2],
    pub(super) suffix_inset: f32,
    pub(super) clearance: [f32; 4],
}
#[derive(Debug)]
pub(super) struct Paint {
    pub(super) white: [f32; 4],
    pub(super) outline: [f32; 4],
    pub(super) corners: Vec<[f32; 4]>,
    pub(super) widths: [f32; 4],
}

pub(super) struct Rejected {
    pub(super) sent: bool,
    pub(super) error: bool,
    pub(super) text: Option<String>,
    pub(super) requests: usize,
    pub(super) writes: usize,
}
pub(super) trait Rejection {
    fn initial(&self) -> Option<String>;
    fn try_copy(&mut self) -> Rejected;
}
