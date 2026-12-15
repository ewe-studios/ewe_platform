//! Observe the selection after a single user action.

use std::{future::Future, pin::Pin};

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

pub(super) struct VisibleOption {
    pub label: String,
    pub selected: Option<bool>,
    pub width: Option<f64>,
}

pub(super) struct Selection {
    pub title: String,
    pub open: bool,
    pub width: f64,
    pub height: f64,
    pub enabled: Option<bool>,
    pub groups: Vec<String>,
    pub results: Vec<VisibleOption>,
    pub empty: Option<String>,
    pub summary: Option<String>,
    pub phone: Option<String>,
}

pub(super) enum Action<'a> {
    Open,
    TryLocked,
    FocusSearch,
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
    fn act_and_observe<'a>(
        &'a mut self,
        field: Field,
        action: Action<'a>,
    ) -> Pin<Box<dyn Future<Output = Selection> + Send + 'a>>;
}
