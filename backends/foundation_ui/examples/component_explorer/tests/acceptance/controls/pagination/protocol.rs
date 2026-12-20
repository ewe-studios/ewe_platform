//! Page choices and observable navigation results.

#[derive(Clone, Copy)]
pub(super) enum Results {
    Large,
    Disabled,
    Default,
    Compact,
}

#[derive(Clone, Copy)]
pub(super) enum Destination {
    Number(usize),
    Previous,
    Next,
}

#[derive(Debug)]
pub(super) struct Page {
    pub number: usize,
    pub total: usize,
    pub changes: usize,
    pub next_enabled: bool,
}

pub(super) trait PaginationProtocol {
    async fn open_pages(&mut self, results: Results) -> Page;
    async fn navigate(&mut self, results: Results, destination: Destination, before: &Page)
        -> Page;
}
