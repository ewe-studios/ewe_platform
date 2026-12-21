//! Actions and observations for the Checkbox example.
pub(super) struct Reading {
    pub(super) files: [bool; 3],
    pub(super) id: u64,
    pub(super) all: bool,
    pub(super) mixed: bool,
    pub(super) size: String,
    pub(super) signed: bool,
}

pub(super) trait Driver: Sized {
    async fn open() -> Self;
    fn read(&self) -> Reading;
    async fn select_all(&mut self);
    async fn enlarge(&mut self);
}
