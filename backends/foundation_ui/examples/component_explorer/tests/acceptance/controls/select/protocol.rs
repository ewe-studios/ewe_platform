//! Observe the selection after a single user action.

#[derive(Clone, Copy)]
pub(super) enum Field {
    Country,
    Locked,
    Fruit,
    Interface,
    Compact,
    Language,
    Empty,
    Region,
}

pub(super) struct Selection {
    pub title: String,
    pub open: bool,
    pub width: f64,
    pub height: f64,
    pub menu: Option<(f64, f64)>,
    pub group: Option<String>,
    pub results: Vec<String>,
    pub empty: Option<String>,
    pub summary: Option<String>,
    pub phone: Option<String>,
}

pub(super) enum Action<'a> {
    Open,
    TryLocked,
    Search(&'a str),
    Choose(&'a str),
    EnterPhone(&'a str),
    Clear,
    Lock,
    Enlarge,
    Reset,
}

pub(super) trait SelectProtocol {
    async fn open_example_and_observe(&mut self, field: Field) -> Selection;
    async fn act_and_observe(&mut self, field: Field, action: Action<'_>) -> Selection;
}
