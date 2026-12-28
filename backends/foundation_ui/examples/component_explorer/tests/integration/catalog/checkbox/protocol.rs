//! Actions and observations for the Checkbox example.
pub(super) struct Preview {
    pub(super) locked: (bool, bool, bool),
    pub(super) mixed: bool,
    pub(super) switch: bool,
    pub(super) activations: String,
    pub(super) count: String,
}
pub(super) struct Selection {
    pub(super) files: [bool; 3],
    pub(super) mixed: bool,
    pub(super) checked: bool,
    pub(super) id: u64,
}

pub(super) trait Driver: Sized {
    async fn open() -> Self;
    fn preview(&self) -> Preview;
    async fn choose_notes(&mut self);
    async fn add_cargo(&mut self) -> Selection;
    async fn visit_settings(&mut self) -> (String, Selection);
    async fn select_group(&mut self) -> Selection;
    async fn back(&mut self) -> Preview;
    async fn choose_group(&mut self) -> Preview;
    async fn reset(&mut self) -> Preview;
}
