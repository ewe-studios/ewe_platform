//! The application owns these inputs. Each reading records the two summary texts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Inputs {
    pub alpha: [u32; 6],
    pub beta: [u32; 6],
    pub accounts: [(i64, i64); 3],
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Reading {
    pub products: String,
    pub cash: String,
    pub source: Inputs,
}

pub(super) trait Report {
    fn cash_columns(&self, axis: Option<(i64, i64)>) -> Option<Vec<Column>>;
    fn load_report(&mut self) -> Inputs;
    fn update_performance(&mut self, score: u32);
    fn read_summaries(&self) -> Reading;
}

#[derive(Debug, PartialEq)]
pub(super) struct Column {
    pub start: f32,
    pub end: f32,
    pub ink: u32,
}

/// Observed interactive tooltip and accessibility state on a live chart surface.
#[cfg(feature = "web-acceptance")]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct ChartInteractionState {
    pub tooltip_visible: bool,
    pub tooltip_text: String,
    pub aria_description: String,
    pub tabindex: Option<String>,
}

/// Observed canvas pixel and Cascading Style Sheets (CSS) token evidence on a live chart surface.
#[cfg(feature = "web-acceptance")]
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct ChartVisualProbe {
    pub plot_grid_intervals: String,
    pub bar_corners: String,
    pub bar_radius: String,
    pub grid_line_alpha: u8,
    pub area_top_alpha: u8,
    pub area_bottom_alpha: u8,
    pub replay_settled_ink_pixels: u32,
}

/// Live chart surface protocol for pointer, keyboard, grid, gradient, and replay checks.
#[cfg(feature = "web-acceptance")]
pub(super) trait ChartSurface {
    fn mount_interactive_charts(&mut self);
    fn hover_bar_datum(&mut self, index: usize) -> ChartInteractionState;
    fn leave_bar_chart(&mut self) -> ChartInteractionState;
    fn focus_bar_chart(&mut self) -> ChartInteractionState;
    fn press_bar_chart_key(&mut self, key: &str) -> ChartInteractionState;
    fn probe_grid_and_gradient(&mut self) -> ChartVisualProbe;
    fn trigger_replay_entrance(&mut self) -> ChartVisualProbe;
}
