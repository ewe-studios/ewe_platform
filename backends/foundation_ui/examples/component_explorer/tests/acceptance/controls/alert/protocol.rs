//! Read the named parts of a gallery page after each user action.
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Text,
    Icon,
    Button,
    Choice(bool),
}

#[derive(Debug)]
pub(super) struct Item {
    pub kind: Part,
    pub label: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

pub(super) type Page = BTreeMap<String, Item>;

pub(super) trait AlertDriver {
    async fn open(&mut self) -> Page;
    async fn check_fills(&mut self, rows: &[(&str, Vec<[u8; 3]>)]);
    async fn press(&mut self, target: &str, reporting: bool) -> Page;
}
