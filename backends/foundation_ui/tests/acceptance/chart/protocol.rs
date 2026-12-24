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
